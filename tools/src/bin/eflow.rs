//! eflow — 嵌入式全流程统一 CLI(熔铸版)
//! 把 check-toolchain / gen-pins / pipeline / flow-check 四把散刀
//! 熔成一把: 一个二进制, 一套子命令, 零依赖, 全平台。
//!
//!   eflow doctor [--json]              工具链自检 + 路线降级
//!   eflow init <dir>                   新项目脚手架(pinmap/intent/gates/brief)
//!   eflow pins <pinmap.json> [outdir]  生成 pins.h + diagram.json
//!   eflow gates <gates.json> [--cwd D] 门禁执行(skip 不算 pass)
//!   eflow check bom|mem|stack|dfm|waivers|netlist|intent ...
//!   eflow erc <sch.kicad_sch>          kicad-cli ERC(0 error 才算过)
//!   eflow drc <board.kicad_pcb>        kicad-cli DRC
//!   eflow gerber <board.kicad_pcb> [outdir]
//!   eflow build [dir]                  固件构建(make, 透传输出)
//!   eflow test [dir]                   主机测试(make host-test)
//!   eflow version | help
use embedded_flow_tools::flowcheck::*;
use embedded_flow_tools::gates::{all_required_pass, run_gates};
use embedded_flow_tools::json::{self, Value};
use embedded_flow_tools::pinmap;
use embedded_flow_tools::toolchain::{check, decide_route};
use embedded_flow_tools::{run_with_timeout, which};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

const VERSION: &str = "eflow 1.0.0 (embedded_dev_flow 熔铸版)";

/// 命令表: (名, 用法, 说明, 示例) —— help 与补全共用
const COMMANDS: &[(&str, &str, &str, &str)] = &[
    ("doctor", "eflow doctor [--json]", "工具链自检 + 路线降级结论(full/no-autoroute/...)", "eflow doctor --json"),
    ("init", "eflow init <dir>", "新项目脚手架(pinmap/intent/eflow.toml/gates/waivers)", "eflow init my-board"),
    ("pins", "eflow pins <pinmap.json> [outdir]", "pinmap -> pins.h + Wokwi diagram.json(生成物勿手改)", "eflow pins pinmap.json firmware/include"),
    ("gates", "eflow gates <gates.json> [--cwd D] [--json]", "门禁链执行, skip 永远不算 pass", "eflow gates gates.json --json"),
    ("check", "eflow check <bom|mem|stack|dfm|waivers|netlist|intent> ...", "静态核查子命令组, eflow help check 看详情", "eflow check bom docs/bom.csv"),
    ("erc", "eflow erc [sch.kicad_sch]", "原理图 ERC 门禁(无参读 eflow.toml)", "eflow erc"),
    ("drc", "eflow drc [board.kicad_pcb]", "PCB DRC 门禁(无参读 eflow.toml)", "eflow drc"),
    ("gerber", "eflow gerber [board.kicad_pcb] [outdir]", "导出 Gerber+钻孔+坐标文件", "eflow gerber hardware/board.kicad_pcb fab/"),
    ("build", "eflow build [dir]", "固件构建(make)", "eflow build firmware"),
    ("test", "eflow test [dir]", "主机测试(make host-test)", "eflow test"),
    ("all", "eflow all", "一键全流程门禁链(项目感知, 汇总报告)", "eflow all"),
    ("tool", "eflow tool", "工具链入口清单(18 入口发现状态)", "eflow tool"),
    ("setup", "eflow setup <工具|all> [--yes]", "工具本体一键安装配方(默认只打印)", "eflow setup kicad --yes"),
    ("completion", "eflow completion <bash|zsh|powershell>", "输出 shell 补全脚本", "eflow completion powershell >> $PROFILE"),
    ("help", "eflow help [命令]", "本帮助; 带命令名看详情", "eflow help check"),
    ("version", "eflow version", "版本", "eflow version"),
];
const CHECKS: &[(&str, &str, &str)] = &[
    ("bom", "eflow check bom <bom.csv>", "BOM 完整性/LCSC 编号格式/位号唯一"),
    ("mem", "eflow check mem <size.txt> --flash-kb N --ram-kb N", "Flash/RAM 预算对账"),
    ("stack", "eflow check stack <file.su> [--max-frame N]", "-fstack-usage 栈帧上限"),
    ("dfm", "eflow check dfm <board.kicad_pcb>", "DFM 粗查: 光学点/测试点/最小线宽钻孔"),
    ("waivers", "eflow check waivers [--waivers waivers.md] <file...>", "ERC/DRC 豁免数量对账, 防消警报"),
    ("netlist", "eflow check netlist <board.net> <pinmap.json>", "导出网表与 pinmap 对账"),
    ("intent", "eflow check intent <board.net> <intent.csv>", "意图审计: ref,pin,expected_net 逐行比对"),
];

fn help() -> ExitCode {
    println!("{VERSION}
");
    println!("嵌入式全流程统一 CLI: 自有门禁 + 工具链入口(嘉立创优先, KiCad 其次)
");
    println!("用法: eflow <命令> [参数]    eflow help <命令> 看详情
");
    println!("自有命令:");
    for (name, usage, desc, _) in COMMANDS {
        println!("  {:<12} {}", name, desc);
        let _ = usage;
    }
    println!("
工具链入口(透传, eflow tool 看状态):");
    let names: Vec<&str> = TOOLS.iter().map(|(n, _, _, _)| *n).collect();
    println!("  {}", names.join(" "));
    println!("
示例:");
    println!("  eflow doctor            # 先看工具链路线");
    println!("  eflow all               # 项目目录里一键全门禁");
    println!("  eflow lceda doctor      # 嘉立创 CLI 透传");
    println!("  eflow setup all         # 新机器配齐工具链(打印配方)");
    ExitCode::SUCCESS
}

fn help_cmd(args: &[String]) -> ExitCode {
    let topic = match args.first() {
        Some(a) => a.as_str(),
        None => return help(),
    };
    if topic == "check" {
        println!("eflow check —— 静态核查子命令组
");
        for (name, usage, desc) in CHECKS {
            println!("  {:<10} {}
  {:<10} {}", name, desc, "", usage);
        }
        return ExitCode::SUCCESS;
    }
    if let Some((name, usage, desc, ex)) = COMMANDS.iter().find(|(n, _, _, _)| *n == topic) {
        println!("eflow {name} —— {desc}

用法: {usage}
示例: {ex}");
        return ExitCode::SUCCESS;
    }
    if let Some((name, _, desc, hint)) = TOOLS.iter().find(|(n, _, _, _)| *n == topic) {
        println!("eflow {name} —— {desc}

用法: eflow {name} [原工具参数...] (透传, 参数与退出码原样转发)");
        println!("本体缺失时: eflow setup {name} --yes  ({hint})");
        return ExitCode::SUCCESS;
    }
    eprintln!("未知命令: {topic}");
    suggest(topic);
    ExitCode::from(2)
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut dp: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut prev = dp[0];
        dp[0] = i;
        for j in 1..=b.len() {
            let cur = dp[j];
            dp[j] = (dp[j] + 1)
                .min(dp[j - 1] + 1)
                .min(prev + if a[i - 1] == b[j - 1] { 0 } else { 1 });
            prev = cur;
        }
    }
    dp[b.len()]
}

fn suggest(topic: &str) {
    let mut all: Vec<&str> = COMMANDS.iter().map(|(n, _, _, _)| *n).collect();
    all.extend(TOOLS.iter().map(|(n, _, _, _)| *n));
    let near: Vec<&&str> = all
        .iter()
        .filter(|n| {
            n.starts_with(topic)
                || topic.starts_with(**n)
                || edit_distance(n, topic) <= 2
        })
        .collect();
    if !near.is_empty() {
        eprintln!(
            "你是不是想敲: {}",
            near.iter().map(|s| **s).collect::<Vec<_>>().join(" / ")
        );
    }
    eprintln!("敲 eflow help 看全部命令");
}

fn read(p: &str) -> Result<String, ExitCode> {
    std::fs::read_to_string(p).map_err(|e| {
        eprintln!("读不了 {p}: {e}");
        ExitCode::from(2)
    })
}
fn report(findings: &[Finding]) -> ExitCode {
    for f in findings {
        println!("[{}] {}", f.level.to_uppercase(), f.msg);
    }
    if has_errors(findings) {
        ExitCode::from(1)
    } else {
        if findings.is_empty() {
            println!("[OK] 无发现");
        }
        ExitCode::SUCCESS
    }
}
fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == name).map(|w| w[1].clone())
}
fn positional(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i].starts_with("--") {
            i += 2;
        } else {
            out.push(args[i].clone());
            i += 1;
        }
    }
    out
}

fn doctor(args: &[String]) -> ExitCode {
    let tools = check();
    let (route, forbidden) = decide_route(&tools);
    if args.iter().any(|a| a == "--json") {
        let out = Value::obj(vec![
            ("platform", Value::s(std::env::consts::OS)),
            (
                "tools",
                Value::Obj(tools.iter().map(|(k, v)| (k.clone(), v.to_json())).collect()),
            ),
            ("route", Value::s(route)),
            (
                "forbidden_claims",
                Value::Arr(forbidden.iter().map(|s| Value::s(s)).collect()),
            ),
        ]);
        print!("{}", json::to_string_pretty(&out));
        return ExitCode::SUCCESS;
    }
    for (name, t) in &tools {
        let mark = if t.found { "OK  " } else { "MISS" };
        let mut line = format!("[{mark}] {name}");
        if !t.version.is_empty() {
            line.push_str(&format!("  {}", t.version));
        }
        if !t.path.is_empty() {
            line.push_str(&format!("  ({})", t.path));
        }
        println!("{line}");
        if !t.found && !t.note.is_empty() {
            println!("       -> {}", t.note);
        }
    }
    println!("\nroute: {route}");
    println!("禁止宣称: {}", forbidden.join("; "));
    ExitCode::SUCCESS
}

fn init(args: &[String]) -> ExitCode {
    let dir = match args.first() {
        Some(d) => PathBuf::from(d),
        None => {
            eprintln!("用法: eflow init <dir>");
            return ExitCode::from(2);
        }
    };
    let files: &[(&str, &str)] = &[
        ("eflow.toml", "name = \"my-board\"\npinmap = \"pinmap.json\"\nintent = \"intent.csv\"\nschematic = \"hardware/schematic.kicad_sch\"\npcb = \"hardware/board.kicad_pcb\"\nnetlist = \"hardware/board.net\"\nbom = \"docs/bom.csv\"\nfirmware = \"firmware\"\n"),
        ("pinmap.json", "{\n  \"mcu\": \"STM32F103C8T6\",\n  \"pins\": []\n}\n"),
        ("intent.csv", "ref,pin,expected_net\n"),
        (
            "gates.json",
            "{\n  \"gates\": [\n    {\"id\":\"G0-toolchain\",\"cmd\":[\"eflow\",\"doctor\"],\"required\":true},\n    {\"id\":\"G1-pinmap\",\"cmd\":[\"eflow\",\"pins\",\"pinmap.json\"],\"required\":true}\n  ]\n}\n",
        ),
        (
            "docs/design-brief.md",
            "# 设计简报\n\n## 硬约束\n\n## 默认假设(待确认)\n\n## 关键歧义(两个答案=两块板)\n",
        ),
        ("hardware/waivers.md", "# ERC/DRC 豁免记录\n"),
        ("firmware/Makefile", "# 见 embedded_dev_flow skill 模板\n"),
    ];
    for (rel, content) in files {
        let path = dir.join(rel);
        if path.exists() {
            println!("[SKIP] {} 已存在", path.display());
            continue;
        }
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::write(&path, content) {
            Ok(_) => println!("[OK] {}", path.display()),
            Err(e) => {
                eprintln!("写不了 {}: {e}", path.display());
                return ExitCode::from(1);
            }
        }
    }
    println!("下一步: 填 pinmap.json -> eflow pins -> 画原理图 -> eflow erc");
    ExitCode::SUCCESS
}

fn pins(args: &[String]) -> ExitCode {
    let pos = positional(args);
    let (src, outdir) = match pos.as_slice() {
        [s] => (s.clone(), ".".to_string()),
        [s, o, ..] => (s.clone(), o.clone()),
        _ => {
            eprintln!("用法: eflow pins <pinmap.json> [outdir]");
            return ExitCode::from(2);
        }
    };
    let text = match read(&src) {
        Ok(t) => t,
        Err(c) => return c,
    };
    let value = match json::parse(&text) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("pinmap 解析失败: {e}");
            return ExitCode::from(1);
        }
    };
    let errors = pinmap::validate(&value);
    if !errors.is_empty() {
        for e in &errors {
            println!("[ERROR] {e}");
        }
        return ExitCode::from(1);
    }
    let out = Path::new(&outdir);
    let _ = std::fs::create_dir_all(out);
    let h = pinmap::render_pins_h(&value);
    let d = json::to_string_pretty(&pinmap::render_diagram(&value));
    for (name, content) in [("pins.h", h), ("diagram.json", d)] {
        let p = out.join(name);
        if let Err(e) = std::fs::write(&p, content) {
            eprintln!("写不了 {}: {e}", p.display());
            return ExitCode::from(1);
        }
        println!("[OK] {}", p.display());
    }
    ExitCode::SUCCESS
}

fn gates(args: &[String]) -> ExitCode {
    let pos = positional(args);
    let path = match pos.first() {
        Some(p) => p.clone(),
        None => {
            eprintln!("用法: eflow gates <gates.json> [--cwd DIR] [--json]");
            return ExitCode::from(2);
        }
    };
    let cwd = PathBuf::from(arg_value(args, "--cwd").unwrap_or_else(|| ".".into()));
    let text = match read(&path) {
        Ok(t) => t,
        Err(c) => return c,
    };
    let config = match json::parse(&text) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("gates.json 解析失败: {e}");
            return ExitCode::from(1);
        }
    };
    let results = run_gates(&config, &cwd);
    for r in &results {
        println!("[{}] {} {}", r.status.to_uppercase(), r.id, r.detail);
    }
    if all_required_pass(&results) {
        println!("[OK] required 门禁全过");
        ExitCode::SUCCESS
    } else {
        println!("[FAIL] required 门禁未全过(skip 不算 pass)");
        ExitCode::from(1)
    }
}

fn check_cmd(args: &[String]) -> ExitCode {
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    let rest = &args[1.min(args.len())..];
    let pos = positional(rest);
    match cmd {
        "bom" => match pos.first() {
            Some(p) => match read(p) {
                Ok(t) => report(&check_bom(&t)),
                Err(c) => c,
            },
            None => help(),
        },
        "mem" => {
            let (flash, ram) = (
                arg_value(rest, "--flash-kb").and_then(|v| v.parse().ok()),
                arg_value(rest, "--ram-kb").and_then(|v| v.parse().ok()),
            );
            match (pos.first(), flash, ram) {
                (Some(p), Some(f), Some(r)) => match read(p) {
                    Ok(t) => report(&check_mem(&t, f, r, 90)),
                    Err(c) => c,
                },
                _ => {
                    eprintln!("用法: eflow check mem <size.txt> --flash-kb N --ram-kb N");
                    ExitCode::from(2)
                }
            }
        }
        "stack" => match pos.first() {
            Some(p) => match read(p) {
                Ok(t) => report(&check_stack(&t, 512)),
                Err(c) => c,
            },
            None => help(),
        },
        "dfm" => match pos.first() {
            Some(p) => match read(p) {
                Ok(t) => report(&check_dfm(&t, &DfmThresholds { min_track_mm: 0.15, min_drill_mm: 0.3, min_fiducials: 3 })),
                Err(c) => c,
            },
            None => help(),
        },
        "waivers" => {
            let wpath = arg_value(rest, "--waivers");
            let wtext = wpath.as_deref().and_then(|p| std::fs::read_to_string(p).ok());
            let mut sources = Vec::new();
            for p in &pos {
                match read(p) {
                    Ok(t) => sources.push((p.clone(), t)),
                    Err(c) => return c,
                }
            }
            report(&check_waivers(&sources, wtext.as_deref()))
        }
        "netlist" => match pos.as_slice() {
            [net, pin, ..] => {
                let (n, p) = match (read(net), read(pin)) {
                    (Ok(n), Ok(p)) => (n, p),
                    (Err(c), _) | (_, Err(c)) => return c,
                };
                match json::parse(&p) {
                    Ok(v) => report(&check_netlist(&n, &v)),
                    Err(e) => {
                        eprintln!("pinmap 解析失败: {e}");
                        ExitCode::from(1)
                    }
                }
            }
            _ => help(),
        },
        "intent" => match pos.as_slice() {
            [net, intent, ..] => match (read(net), read(intent)) {
                (Ok(n), Ok(i)) => report(&check_intent(&n, &i)),
                (Err(c), _) | (_, Err(c)) => c,
            },
            _ => help(),
        },
        other => {
            eprintln!("未知命令: {other}");
            suggest(other);
            ExitCode::from(2)
        }
    }
}

fn run_tool(name: &str, args: &[&str], cwd: Option<&Path>) -> ExitCode {
    let prog = match which(name) {
        Some(p) => p,
        None => {
            eprintln!("[MISS] {name} 未安装, 先跑 eflow doctor 看路线");
            return ExitCode::from(1);
        }
    };
    match run_with_timeout(&prog, args, cwd, Duration::from_secs(600)) {
        Some((code, out)) => {
            print!("{out}");
            if code == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        None => {
            eprintln!("[FAIL] {name} 超时或启动失败");
            ExitCode::from(1)
        }
    }
}

fn erc_drc(kind: &str, args: &[String]) -> ExitCode {
    let file = match args.first() {
        Some(f) => f.clone(),
        None => match project_file(
            if kind == "erc" { "schematic" } else { "pcb" },
            if kind == "erc" { "hardware/schematic.kicad_sch" } else { "hardware/aquaponics.kicad_pcb" },
        ) {
            Some(f) => f,
            None => {
                eprintln!("用法: eflow {kind} <file> (或在项目根放 eflow.toml 后无参运行)");
                return ExitCode::from(2);
            }
        },
    };
    let (sub, report_name) = if kind == "erc" {
        ("sch", "erc.rpt")
    } else {
        ("pcb", "drc.rpt")
    };
    let code = run_tool(
        "kicad-cli",
        &[sub, kind, &file, "-o", report_name],
        None,
    );
    if let Ok(rpt) = std::fs::read_to_string(report_name) {
        for line in rpt.lines() {
            if line.contains("Found") || line.contains("messages:") {
                println!("{}", line.trim());
            }
        }
        let zero = rpt.contains("Errors 0") || rpt.contains("Found 0 violations") || (rpt.contains("Found 0 DRC violations") && rpt.contains("Found 0 unconnected"));
        if zero {
            println!("[OK] {kind} 0 errors");
            return ExitCode::SUCCESS;
        }
        println!("[FAIL] {kind} 有 error, 看 {report_name}");
        return ExitCode::from(1);
    }
    code
}

fn gerber(args: &[String]) -> ExitCode {
    let pos = positional(args);
    let (board, outdir) = match pos.as_slice() {
        [b] => (b.clone(), "gerber".to_string()),
        [b, o, ..] => (b.clone(), o.clone()),
        _ => {
            eprintln!("用法: eflow gerber <board.kicad_pcb> [outdir]");
            return ExitCode::from(2);
        }
    };
    let _ = std::fs::create_dir_all(&outdir);
    let mut ok = true;
    for sub in [
        vec!["pcb", "export", "gerbers", "-o", &outdir, &board],
        vec!["pcb", "export", "drill", "-o", &outdir, &board],
    ] {
        if run_tool("kicad-cli", &sub, None) != ExitCode::SUCCESS {
            ok = false;
        }
    }
    if ok {
        println!("[OK] Gerber+钻孔 -> {outdir}/");
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn make_cmd(target: Option<&str>, args: &[String]) -> ExitCode {
    let dir = args.first().cloned().unwrap_or_else(|| ".".into());
    let mut a: Vec<&str> = vec!["-C", &dir];
    if let Some(t) = target {
        a.push(t);
    }
    run_tool("make", &a, None)
}


/// 工具链入口注册表: (eflow子命令, 候选可执行名, 用途, 安装提示)
/// 只熔入口不熔软件本体: 发现/透传/环境注入由 eflow 统一管。
const TOOLS: &[(&str, &[&str], &str, &str)] = &[
    ("lceda", &["lceda-pro"], "嘉立创EDA专业版 CLI(默认/最高优先级)", "嘉立创EDA专业版桌面客户端 V4.1.70+"),
    ("kicad", &["kicad-cli"], "KiCad CLI(其次,瘦身装): erc/drc/gerber 全透传", "KiCad 10 PPA / brew cask / 官网安装器"),
    ("skidl", &["python3", "python"], "SKiDL 原理图生成(circuit.py)", "pipx install skidl"),
    ("route", &["freerouting"], "FreeRouting 自动布线(DSN->SES)", "freerouting.jar + Java 25, 或官方安装器"),
    ("lcsc", &["easyeda2kicad"], "按 LCSC 编号拉符号/封装", "pipx install easyeda2kicad"),
    ("cc", &["arm-none-eabi-gcc"], "ARM 交叉编译器", "apt gcc-arm-none-eabi / Arm GNU Toolchain"),
    ("lint", &["cppcheck"], "C 静态分析", "apt/brew cppcheck"),
    ("tidy", &["clang-tidy"], "clang-tidy 静态分析", "apt/brew clang-tidy"),
    ("fmt", &["clang-format"], "代码格式化", "apt/brew clang-format"),
    ("spice", &["ngspice", "ngspice_con"], "ngspice 模拟仿真", "apt/brew ngspice"),
    ("wokwi", &["wokwi-cli"], "Wokwi 固件仿真", "curl -L https://wokwi.com/ci/install.sh | sh"),
    ("pio", &["pio", "platformio"], "PlatformIO 构建/烧录", "pipx install platformio"),
    ("idf", &["idf.py"], "ESP-IDF 构建", "ESP-IDF 官方安装器/EIM"),
    ("flash", &["openocd"], "OpenOCD 烧录/调试", "apt/brew openocd"),
    ("stflash", &["st-flash"], "ST-Link 烧录", "stlink-tools"),
    ("probe", &["probe-rs"], "probe-rs 烧录/调试(Rust)", "cargo install probe-rs-tools"),
    ("cargo", &["cargo"], "Rust 构建(OmniCrawl/eflow 本身)", "rustup"),
    ("ceedling", &["ceedling"], "Unity/CMock 主机单测", "gem install ceedling"),
];

fn find_tool(cands: &[&str]) -> Option<PathBuf> {
    if let Some(p) = cands.iter().find_map(|c| which(c)) {
        return Some(p);
    }
    // 便携包发现: EFLOW_TOOLS 目录或 ~/workspace/tools 下的工具本体
    let roots: Vec<PathBuf> = std::env::var("EFLOW_TOOLS")
        .map(|v| vec![PathBuf::from(v)])
        .unwrap_or_else(|_| {
            vec![PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("workspace/tools")]
        });
    for root in roots {
        for cand in cands {
            for rel in [
                format!("{cand}"),
                format!("kicad/bin/{cand}"),
                format!("KiCad/bin/{cand}"),
                format!("{cand}/bin/{cand}"),
            ] {
                let p = root.join(&rel);
                if p.is_file() {
                    return Some(p);
                }
                let exe = root.join(format!("{rel}.exe"));
                if exe.is_file() {
                    return Some(exe);
                }
            }
        }
    }
    None
}

/// eflow setup <tool>: 打印该平台的本体安装命令(--yes 才真执行)
fn setup_cmd(args: &[String]) -> ExitCode {
    let name = match args.first() {
        Some(n) => n.as_str(),
        None => {
            eprintln!("用法: eflow setup <kicad|route|cc|lint|spice|wokwi|pio> [--yes]");
            return ExitCode::from(2);
        }
    };
    if name == "all" {
        let mut rc = ExitCode::SUCCESS;
        for (n, _, _, _) in TOOLS {
            println!("--- setup {n} ---");
            let mut a = vec![n.to_string()];
            a.extend(args[1..].iter().cloned());
            if setup_cmd(&a) != ExitCode::SUCCESS {
                rc = ExitCode::from(1);
            }
        }
        return rc;
    }
    let os = std::env::consts::OS;
    let cmds: Vec<&str> = match (name, os) {
        ("kicad", "linux") => vec![
            "sudo add-apt-repository -y ppa:kicad/kicad-10.0-releases",
            "sudo apt-get update",
            "sudo apt-get install -y --no-install-recommends kicad kicad-symbols kicad-footprints",
        ],
        ("kicad", "macos") => vec!["brew install --cask kicad"],
        ("kicad", _) => vec!["winget install KiCad.KiCad"],
        ("route", "linux") => vec!["sudo apt-get install -y openjdk-25-jre-headless"],
        ("cc", "linux") => vec!["sudo apt-get install -y gcc-arm-none-eabi"],
        ("cc", "macos") => vec!["brew install --cask gcc-arm-embedded"],
        ("lint", _) => vec!["sudo apt-get install -y cppcheck"],
        ("spice", "linux") => vec!["sudo apt-get install -y ngspice"],
        ("spice", "macos") => vec!["brew install ngspice"],
        ("wokwi", _) => vec!["curl -L https://wokwi.com/ci/install.sh | sh"],
        ("pio", _) => vec!["pipx install platformio"],
        ("skidl", _) => vec!["pipx install skidl"],
        ("lcsc", _) => vec!["pipx install easyeda2kicad"],
        ("tidy", "linux") => vec!["sudo apt-get install -y clang-tidy"],
        ("tidy", "macos") => vec!["brew install llvm"],
        ("fmt", "linux") => vec!["sudo apt-get install -y clang-format"],
        ("fmt", "macos") => vec!["brew install clang-format"],
        ("flash", "linux") => vec!["sudo apt-get install -y openocd"],
        ("flash", "macos") => vec!["brew install open-ocd"],
        ("stflash", "linux") => vec!["sudo apt-get install -y stlink-tools"],
        ("stflash", "macos") => vec!["brew install stlink"],
        ("probe", _) => vec!["cargo install probe-rs-tools"],
        ("cargo", _) => vec!["curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"],
        ("ceedling", _) => vec!["gem install ceedling"],
        ("lceda", _) => vec!["echo 嘉立创EDA专业版桌面客户端 V4.1.70+ 官网下载安装, lceda-pro 内置"],
        ("idf", _) => vec!["echo ESP-IDF 官方 EIM 安装器: https://dl.espressif.com/dl/esp-idf/"],
        ("route", "macos") => vec!["brew install --cask temurin", "echo freerouting.jar 放 ~/workspace/tools/"],
        ("cc", _) => vec!["echo Arm GNU Toolchain 官网下载 arm-none-eabi-gcc"],
        _ => {
            eprintln!("{name} 暂无自动安装配方, 看 eflow tool 的提示手动装");
            return ExitCode::from(2);
        }
    };
    if !args.iter().any(|a| a == "--yes") {
        println!("将执行({os}):");
        for c in &cmds {
            println!("  {c}");
        }
        println!("确认执行加 --yes: eflow setup {name} --yes");
        return ExitCode::SUCCESS;
    }
    for c in cmds {
        println!("$ {c}");
        let shell = if cfg!(windows) { "cmd" } else { "sh" };
        let flag = if cfg!(windows) { "/C" } else { "-c" };
        match which(shell).and_then(|s| {
            run_with_timeout(&s, &[flag, c], None, Duration::from_secs(1800))
        }) {
            Some((0, out)) => print!("{out}"),
            Some((code, out)) => {
                print!("{out}");
                eprintln!("[FAIL] 退出码 {code}, 停在这里");
                return ExitCode::from(1);
            }
            None => return ExitCode::from(1),
        }
    }
    println!("[OK] {name} 安装完成, 跑 eflow tool 确认");
    ExitCode::SUCCESS
}

fn tool_list() -> ExitCode {
    println!("{:<10} {:<8} {}", "入口", "状态", "用途 / 路径");
    for (name, cands, desc, hint) in TOOLS {
        match find_tool(cands) {
            Some(p) => println!("{:<10} {:<8} {}  ({})", name, "OK", desc, p.display()),
            None => println!("{:<10} {:<8} {}  -> {}", name, "MISS", desc, hint),
        }
    }
    println!("\n用法: eflow <入口> [原工具参数...]  例: eflow kicad sch erc board.kicad_sch");
    ExitCode::SUCCESS
}

/// 工具链透传: 找到本体就原样转发参数与退出码; 找不到给安装提示不装死。
fn tool_passthrough(name: &str, args: &[String]) -> ExitCode {
    inject_env();
    let entry = TOOLS.iter().find(|(n, _, _, _)| *n == name);
    let (_, cands, _, hint) = match entry {
        Some(e) => e,
        None => return help(),
    };
    // freerouting jar 形态: ~/workspace/tools/freerouting.jar + java
    if name == "route" && find_tool(cands).is_none() {
        let jar = PathBuf::from(std::env::var("HOME").unwrap_or_default())
            .join("workspace/tools/freerouting.jar");
        if jar.is_file() {
            if let Some(java) = which("java") {
                let mut a: Vec<String> = vec![
                    "-Djava.awt.headless=true".into(),
                    "-jar".into(),
                    jar.display().to_string(),
                ];
                a.extend(args.iter().cloned());
                let refs: Vec<&str> = a.iter().map(|s| s.as_str()).collect();
                return match run_with_timeout(&java, &refs, None, Duration::from_secs(1800)) {
                    Some((code, out)) => {
                        print!("{out}");
                        if code == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
                    }
                    None => ExitCode::from(1),
                };
            }
        }
    }
    match find_tool(cands) {
        Some(prog) => {
            let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
            match run_with_timeout(&prog, &refs, None, Duration::from_secs(1800)) {
                Some((code, out)) => {
                    print!("{out}");
                    if code == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
                }
                None => {
                    eprintln!("[FAIL] {name} 超时或启动失败");
                    ExitCode::from(1)
                }
            }
        }
        None => {
            eprintln!("[MISS] {name} 本体未安装 -> {hint}");
            eprintln!("       先跑 eflow doctor 看整体路线降级");
            ExitCode::from(1)
        }
    }
}


/// 项目感知: 从 cwd 向上找 eflow.toml, 解析简单 key="value"
fn find_project() -> Option<(PathBuf, std::collections::HashMap<String, String>)> {
    let mut dir = std::env::current_dir().ok()?;
    loop {
        let cand = dir.join("eflow.toml");
        if cand.is_file() {
            let text = std::fs::read_to_string(&cand).unwrap_or_default();
            let mut map = std::collections::HashMap::new();
            for line in text.lines() {
                let line = line.trim();
                if line.starts_with('#') || line.starts_with('[') { continue; }
                if let Some((k, v)) = line.split_once('=') {
                    map.insert(
                        k.trim().to_string(),
                        v.trim().trim_matches('"').to_string(),
                    );
                }
            }
            return Some((dir, map));
        }
        if !dir.pop() { return None; }
    }
}
fn project_file(key: &str, default_rel: &str) -> Option<String> {
    let (root, map) = find_project()?;
    let rel = map.get(key).cloned().unwrap_or_else(|| default_rel.to_string());
    Some(root.join(rel).display().to_string())
}

/// 环境注入: 透传前把工具链环境变量备好(SKiDL/KiCad 库路径等)
fn inject_env() {
    for (var, cand) in [
        ("KICAD10_SYMBOL_DIR", "/usr/share/kicad/symbols"),
        ("KICAD10_FOOTPRINT_DIR", "/usr/share/kicad/footprints"),
        ("KICAD9_SYMBOL_DIR", "/usr/share/kicad/symbols"),
        ("KICAD8_SYMBOL_DIR", "/usr/share/kicad/symbols"),
    ] {
        if std::env::var(var).is_err() && Path::new(cand).is_dir() {
            std::env::set_var(var, cand);
        }
    }
    std::env::set_var("PYTHONUTF8", "1");
}

/// eflow all: 一键全流程门禁链, 汇总报告, 任一 required 失败退出码 1
fn all_cmd() -> ExitCode {
    inject_env();
    let (root, map) = match find_project() {
        Some(x) => x,
        None => {
            eprintln!("[MISS] 当前目录向上没找到 eflow.toml, 先 eflow init 或在项目根放 eflow.toml");
            return ExitCode::from(2);
        }
    };
    println!("项目: {} ({})", map.get("name").cloned().unwrap_or_default(), root.display());
    let get = |k: &str, d: &str| root.join(map.get(k).cloned().unwrap_or_else(|| d.into()));
    let mut results: Vec<(&str, bool, String)> = Vec::new();
    let mut step = |name: &'static str, ok: bool, detail: String| {
        println!("[{}] {} {}", if ok { "PASS" } else { "FAIL" }, name, detail);
        results.push((name, ok, detail));
    };
    // G0 doctor 路线
    let tools = check();
    let (route, _) = decide_route(&tools);
    step("G0-toolchain", route != "design-only", format!("route={route}"));
    // G1 pins
    let pinmap_path = get("pinmap", "pinmap.json");
    if pinmap_path.is_file() {
        let ok = pins(&[pinmap_path.display().to_string(), root.display().to_string()])
            == ExitCode::SUCCESS;
        step("G1-pins", ok, pinmap_path.display().to_string());
    }
    // G1 erc
    let sch = get("schematic", "hardware/schematic.kicad_sch");
    if sch.is_file() {
        let ok = erc_drc("erc", &[sch.display().to_string()]) == ExitCode::SUCCESS;
        step("G1-erc", ok, sch.display().to_string());
    }
    // G1 intent
    let net = get("netlist", "hardware/aquaponics.net");
    let intent = get("intent", "intent.csv");
    if net.is_file() && intent.is_file() {
        let ok = check_cmd(&[
            "intent".into(),
            net.display().to_string(),
            intent.display().to_string(),
        ]) == ExitCode::SUCCESS;
        step("G1-intent", ok, String::new());
    }
    // G5 drc
    let pcb = get("pcb", "hardware/aquaponics.kicad_pcb");
    if pcb.is_file() {
        let ok = erc_drc("drc", &[pcb.display().to_string()]) == ExitCode::SUCCESS;
        step("G5-drc", ok, pcb.display().to_string());
    }
    // G6 bom
    let bom = get("bom", "docs/bom-draft.csv");
    if bom.is_file() {
        let ok = check_cmd(&["bom".into(), bom.display().to_string()]) == ExitCode::SUCCESS;
        step("G6-bom", ok, String::new());
    }
    // G3 build + test
    let fw = get("firmware", "firmware");
    if fw.join("Makefile").is_file() {
        let ok = make_cmd(None, &[fw.display().to_string()]) == ExitCode::SUCCESS;
        step("G3-build", ok, String::new());
        let ok = make_cmd(Some("host-test"), &[fw.display().to_string()]) == ExitCode::SUCCESS;
        step("G3-host-test", ok, String::new());
    }
    let passed = results.iter().filter(|(_, ok, _)| *ok).count();
    println!("\n=== eflow all: {}/{} 门禁通过 ===", passed, results.len());
    if passed == results.len() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}


/// eflow completion <bash|zsh|powershell>: 输出补全脚本
fn completion_cmd(args: &[String]) -> ExitCode {
    let shell = args.first().map(|s| s.as_str()).unwrap_or("bash");
    let mut subs: Vec<&str> = vec![
        "doctor", "init", "pins", "gates", "check", "erc", "drc", "gerber",
        "build", "test", "all", "tool", "setup", "completion", "version", "help",
    ];
    for (n, _, _, _) in TOOLS {
        subs.push(n);
    }
    let list = subs.join(" ");
    match shell {
        "bash" => println!(
            "_eflow() {{ COMPREPLY=( $(compgen -W \"{list}\" -- \"${{COMP_WORDS[COMP_CWORD]}}\") ); }}; complete -F _eflow eflow"
        ),
        "zsh" => println!(
            "#compdef eflow\n_eflow() {{ local -a cmds; cmds=({}); _describe 'eflow' cmds; }}; _eflow \"$@\"",
            subs.iter().map(|s| format!("'{s}'")).collect::<Vec<_>>().join(" ")
        ),
        "powershell" | "pwsh" => println!(
            "Register-ArgumentCompleter -CommandName eflow -ScriptBlock {{ param($w,$a,$p) '{}' -split ' ' | Where-Object {{ $_ -like \"$p*\" }} | ForEach-Object {{ [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) }} }}",
            list
        ),
        _ => {
            eprintln!("用法: eflow completion <bash|zsh|powershell>");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    let rest = &args[1.min(args.len())..];
    if cmd == "help" || cmd == "--help" || cmd == "-h" {
        return help_cmd(rest);
    }
    // 自有命令的 --help/-h 统一走详情(工具透传不拦截, 原工具自己的 help)
    if COMMANDS.iter().any(|(n, _, _, _)| *n == cmd)
        && rest.iter().any(|a| a == "--help" || a == "-h")
    {
        return help_cmd(&[cmd.to_string()]);
    }
    match cmd {
        "doctor" | "check-toolchain" => doctor(rest),
        "init" => init(rest),
        "pins" | "gen-pins" => pins(rest),
        "gates" | "pipeline" => gates(rest),
        "check" => check_cmd(rest),
        "erc" => erc_drc("erc", rest),
        "drc" => erc_drc("drc", rest),
        "gerber" => gerber(rest),
        "build" => make_cmd(None, rest),
        "test" => make_cmd(Some("host-test"), rest),
        "tool" | "tools" => tool_list(),
        "setup" => setup_cmd(rest),
        "all" => all_cmd(),
        "completion" => completion_cmd(rest),
        name if TOOLS.iter().any(|(n, _, _, _)| *n == name) => tool_passthrough(name, rest),
        "version" | "--version" | "-V" => {
            println!("{VERSION}");
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("未知命令: {other}");
            suggest(other);
            ExitCode::from(2)
        }
    }
}
