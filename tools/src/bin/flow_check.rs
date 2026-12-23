//! flow-check: 弥补 skill 门禁盲区的机器检查(零依赖, 全平台)。
//!   flow-check bom <bom.csv>
//!   flow-check mem <size.txt> --flash-kb N --ram-kb N [--max-pct 90]
//!   flow-check stack <dir-or-file.su> [--max-frame 512]
//!   flow-check dfm <board.kicad_pcb> [--min-track 0.15] [--min-drill 0.3] [--min-fiducials 3]
//!   flow-check waivers [--waivers waivers.md] <file...>
//!   flow-check netlist <board.net> <pinmap.json>\n  flow-check intent <board.net> <intent.csv>   (Protel2 网表 vs 引脚分配对账)
//! 有 error 级发现退出码 1, 只有 warn/无发现退出码 0。
use embedded_flow_tools::flowcheck::{
    check_bom, check_dfm, check_intent, check_mem, check_netlist, check_stack, check_waivers, has_errors,
    DfmThresholds, Finding,
};
use std::process::ExitCode;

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

fn read(path: &str) -> Result<String, ExitCode> {
    std::fs::read_to_string(path).map_err(|e| {
        eprintln!("读不了 {path}: {e}");
        ExitCode::from(2)
    })
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == name).map(|w| w[1].clone())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    let rest = &args[1.min(args.len())..];
    let positional: Vec<&String> = rest
        .iter()
        .filter(|a| !a.starts_with("--"))
        .filter(|a| {
            // 排除选项的值(紧跟在 --xxx 后面的)
            let pos = rest.iter().position(|x| x == *a).unwrap_or(0);
            pos == 0 || !rest[pos - 1].starts_with("--")
        })
        .collect();
    match cmd {
        "bom" => match positional.first() {
            Some(p) => match read(p) {
                Ok(text) => report(&check_bom(&text)),
                Err(c) => c,
            },
            None => usage(),
        },
        "mem" => match positional.first() {
            Some(p) => {
                let flash: u64 = arg_value(rest, "--flash-kb").and_then(|v| v.parse().ok()).unwrap_or(0);
                let ram: u64 = arg_value(rest, "--ram-kb").and_then(|v| v.parse().ok()).unwrap_or(0);
                let pct: u64 = arg_value(rest, "--max-pct").and_then(|v| v.parse().ok()).unwrap_or(90);
                if flash == 0 || ram == 0 {
                    eprintln!("mem 需要 --flash-kb 与 --ram-kb(芯片容量)");
                    return ExitCode::from(2);
                }
                match read(p) {
                    Ok(text) => report(&check_mem(&text, flash, ram, pct)),
                    Err(c) => c,
                }
            }
            None => usage(),
        },
        "stack" => match positional.first() {
            Some(p) => {
                let max_frame: u64 =
                    arg_value(rest, "--max-frame").and_then(|v| v.parse().ok()).unwrap_or(512);
                let path = std::path::Path::new(p);
                let mut content = String::new();
                if path.is_dir() {
                    fn collect(dir: &std::path::Path, out: &mut String) {
                        if let Ok(entries) = std::fs::read_dir(dir) {
                            for e in entries.flatten() {
                                let ep = e.path();
                                if ep.is_dir() {
                                    collect(&ep, out);
                                } else if ep.extension().map(|x| x == "su").unwrap_or(false) {
                                    if let Ok(t) = std::fs::read_to_string(&ep) {
                                        out.push_str(&t);
                                        out.push('\n');
                                    }
                                }
                            }
                        }
                    }
                    collect(path, &mut content);
                } else {
                    match read(p) {
                        Ok(t) => content = t,
                        Err(c) => return c,
                    }
                }
                report(&check_stack(&content, max_frame))
            }
            None => usage(),
        },
        "dfm" => match positional.first() {
            Some(p) => {
                let t = DfmThresholds {
                    min_track_mm: arg_value(rest, "--min-track")
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0.15),
                    min_drill_mm: arg_value(rest, "--min-drill")
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0.3),
                    min_fiducials: arg_value(rest, "--min-fiducials")
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(3),
                };
                match read(p) {
                    Ok(text) => report(&check_dfm(&text, &t)),
                    Err(c) => c,
                }
            }
            None => usage(),
        },
        "netlist" => {
            // flow-check netlist <board.net> <pinmap.json>\n  flow-check intent <board.net> <intent.csv>
            match (positional.first(), positional.get(1)) {
                (Some(net_path), Some(pinmap_path)) => {
                    let net_text = match read(net_path) { Ok(t) => t, Err(c) => return c };
                    let pinmap_text = match read(pinmap_path) { Ok(t) => t, Err(c) => return c };
                    match embedded_flow_tools::json::parse(&pinmap_text) {
                        Ok(pinmap) => report(&check_netlist(&net_text, &pinmap)),
                        Err(e) => { eprintln!("pinmap 解析失败: {e}"); ExitCode::from(2) }
                    }
                }
                _ => usage(),
            }
        }
        "intent" => {
            // flow-check intent <board.net> <intent.csv>
            match (positional.first(), positional.get(1)) {
                (Some(net_path), Some(intent_path)) => {
                    let net_text = match read(net_path) { Ok(t) => t, Err(c) => return c };
                    let intent_text = match read(intent_path) { Ok(t) => t, Err(c) => return c };
                    report(&check_intent(&net_text, &intent_text))
                }
                _ => usage(),
            }
        }
        "waivers" => {
            let waivers = arg_value(rest, "--waivers")
                .and_then(|p| std::fs::read_to_string(p).ok());
            let mut sources = Vec::new();
            for p in &positional {
                match read(p) {
                    Ok(t) => sources.push((p.to_string(), t)),
                    Err(c) => return c,
                }
            }
            if sources.is_empty() {
                return usage();
            }
            report(&check_waivers(&sources, waivers.as_deref()))
        }
        _ => usage(),
    }
}

fn usage() -> ExitCode {
    eprintln!(
        "用法:\n  flow-check bom <bom.csv>\n  flow-check netlist <board.net> <pinmap.json>\n  flow-check intent <board.net> <intent.csv>\n  flow-check mem <size.txt> --flash-kb N --ram-kb N [--max-pct 90]\n  \
         flow-check stack <dir-or-file.su> [--max-frame 512]\n  \
         flow-check dfm <board.kicad_pcb> [--min-track 0.15] [--min-drill 0.3] [--min-fiducials 3]\n  \
         flow-check waivers [--waivers waivers.md] <file...>"
    );
    ExitCode::from(2)
}
