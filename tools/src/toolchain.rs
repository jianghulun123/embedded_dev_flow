//! 工具链自检 + 路线降级判定。route 语义见 SKILL.md 降级表;
//! 缺工具时禁止宣称对应阶段已验证。

use crate::json::Value;
use crate::{probe_version, python_can_import, which};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ToolInfo {
    pub found: bool,
    pub path: String,
    pub version: String,
    pub note: String,
}

impl ToolInfo {
    fn missing(note: &str) -> Self {
        ToolInfo { found: false, path: String::new(), version: String::new(), note: note.into() }
    }
    fn present(path: &Path, version: String, note: &str) -> Self {
        ToolInfo {
            found: true,
            path: path.display().to_string(),
            version,
            note: note.into(),
        }
    }
    pub fn to_json(&self) -> Value {
        Value::obj(vec![
            ("found", Value::Bool(self.found)),
            ("path", Value::s(&self.path)),
            ("version", Value::s(&self.version)),
            ("note", Value::s(&self.note)),
        ])
    }
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

/// 返回 (kicad-cli, kicad-python, symbol_dir, footprint_dir)
fn find_kicad() -> (Option<PathBuf>, Option<PathBuf>, Option<PathBuf>, Option<PathBuf>) {
    let mut cli = which("kicad-cli");
    let mut py = std::env::var_os("KICAD_PYTHON").map(PathBuf::from).filter(|p| p.is_file());
    let mut roots: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for var in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Ok(base) = std::env::var(var) {
                let kicad_dir = Path::new(&base).join("KiCad");
                if let Ok(entries) = std::fs::read_dir(&kicad_dir) {
                    let mut versions: Vec<PathBuf> =
                        entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
                    versions.sort();
                    versions.reverse(); // 新版本优先, 但 skill 钉 10, 报告里会显示实际版本
                    roots.extend(versions);
                }
            }
        }
    } else if cfg!(target_os = "macos") {
        // brew cask / DMG 都装到 /Applications/KiCad/KiCad.app;
        // brew 版还把 kicad-cli 链接进 brew bin, which() 已能找到
        roots.push(PathBuf::from("/Applications/KiCad/KiCad.app/Contents"));
    } else {
        roots.push(PathBuf::from("/usr"));
        roots.push(PathBuf::from("/usr/local"));
    }
    for root in &roots {
        // Windows/Linux: <root>/bin/kicad-cli; macOS bundle: Contents/MacOS/kicad-cli
        for rel in ["bin", "MacOS"] {
            let cand_cli = root.join(rel).join(exe("kicad-cli"));
            if cli.is_none() && cand_cli.is_file() {
                cli = Some(cand_cli);
            }
        }
        if py.is_none() {
            // Windows: <root>/bin/python.exe
            // macOS: Contents/Frameworks/Python.framework/Versions/Current/bin/python3
            let candidates = [
                root.join("bin").join(exe("python")),
                root.join("bin/python3"), // Linux: pcbnew 装进系统 python3
                root.join("Frameworks/Python.framework/Versions/Current/bin/python3"),
                root.join("Frameworks/python3"),
            ];
            for cand_py in candidates {
                if cand_py.is_file() {
                    py = Some(cand_py);
                    break;
                }
            }
        }
    }
    let mut sym = std::env::var_os("KICAD10_SYMBOL_DIR")
        .or_else(|| std::env::var_os("KICAD_SYMBOL_DIR"))
        .map(PathBuf::from);
    let mut fp = std::env::var_os("KICAD10_FOOTPRINT_DIR")
        .or_else(|| std::env::var_os("KICAD_FOOTPRINT_DIR"))
        .map(PathBuf::from);
    for root in &roots {
        if sym.is_none() {
            for rel in ["share/kicad/symbols", "SharedSupport/symbols"] {
                let p = root.join(rel);
                if p.is_dir() {
                    sym = Some(p);
                    break;
                }
            }
        }
        if fp.is_none() {
            for rel in ["share/kicad/footprints", "SharedSupport/footprints"] {
                let p = root.join(rel);
                if p.is_dir() {
                    fp = Some(p);
                    break;
                }
            }
        }
    }
    (cli, py, sym, fp)
}

fn find_freerouting() -> (Option<PathBuf>, &'static str) {
    if let Some(p) = which("freerouting") {
        return (Some(p), "bundle");
    }
    if let Ok(p) = std::env::var("FREEROUTING_EXE") {
        let pb = PathBuf::from(p);
        if pb.is_file() {
            return (Some(pb), "bundle");
        }
    }
    if cfg!(windows) {
        for var in ["ProgramFiles", "LOCALAPPDATA"] {
            if let Ok(base) = std::env::var(var) {
                for sub in ["freerouting", "FreeRouting"] {
                    let cand = Path::new(&base).join(sub).join("freerouting.exe");
                    if cand.is_file() {
                        return (Some(cand), "bundle");
                    }
                }
            }
        }
    }
    if cfg!(target_os = "macos") {
        for cand in [
            "/Applications/freerouting.app/Contents/MacOS/freerouting",
            "/Applications/FreeRouting.app/Contents/MacOS/FreeRouting",
        ] {
            let pb = PathBuf::from(cand);
            if pb.is_file() {
                return (Some(pb), "bundle");
            }
        }
    }
    if let Ok(jar) = std::env::var("FREEROUTING_JAR") {
        let pb = PathBuf::from(jar);
        if pb.is_file() && which("java").is_some() {
            return (Some(pb), "jar(needs Java 25+ for 2.4.1+)");
        }
    }
    (None, "")
}

fn record(tools: &mut BTreeMap<String, ToolInfo>, name: &str, path: Option<PathBuf>,
          version_args: &[&str], note: &str) {
    let info = match path {
        Some(p) => {
            let v = probe_version(&p, version_args);
            ToolInfo::present(&p, v, note)
        }
        None => ToolInfo::missing(note),
    };
    tools.insert(name.to_string(), info);
}

pub fn check() -> BTreeMap<String, ToolInfo> {
    let mut tools = BTreeMap::new();
    let (kicad_cli, kicad_py, sym_dir, fp_dir) = find_kicad();
    record(&mut tools, "kicad-cli", kicad_cli, &["version"],
           if cfg!(target_os = "macos") { "brew install --cask kicad (10.x universal)" }
           else if cfg!(target_os = "linux") { "走 KiCad 10 PPA: ppa:kicad/kicad-10.0-releases, 别用 Ubuntu 自带旧版" }
           else { "装 KiCad 10, 并把 bin 目录加 PATH 或靠本工具解析" });
    record(&mut tools, "kicad-python", kicad_py.clone(), &["--version"],
           "pcbnew 只能用它导入; 系统 Python 导不了");
    let pcbnew_python = kicad_py
        .clone()
        .or_else(|| which("python3"))
        .or_else(|| which("python"));
    let pcbnew_ok = pcbnew_python
        .as_deref()
        .map(|p| python_can_import(p, "pcbnew"))
        .unwrap_or(false);
    tools.insert("pcbnew".into(), ToolInfo {
        found: pcbnew_ok,
        path: String::new(),
        version: String::new(),
        note: "KiCad 11 删除 SWIG 接口, 本 skill 钉 KiCad 10".into(),
    });
    for (name, dir, note) in [
        ("kicad-symbol-dir", sym_dir, "SKiDL 靠 KICAD10_SYMBOL_DIR 找符号库"),
        ("kicad-footprint-dir", fp_dir, ""),
    ] {
        let info = match dir {
            Some(d) if d.is_dir() => ToolInfo::present(&d, String::new(), note),
            _ => ToolInfo::missing(note),
        };
        tools.insert(name.into(), info);
    }

    let sys_python = which("python3").or_else(|| which("python"));
    let skidl_ok = sys_python
        .as_deref()
        .map(|p| python_can_import(p, "skidl"))
        .unwrap_or(false);
    tools.insert("skidl".into(), ToolInfo {
        found: skidl_ok,
        path: String::new(),
        version: String::new(),
        note: if cfg!(windows) { "pip install skidl (系统 Python)" } else { "pipx install skidl (PEP 668, 别 pip 直装)" }.into(),
    });
    record(&mut tools, "easyeda2kicad", which("easyeda2kicad"), &["--version"],
           "pip install easyeda2kicad, 按 LCSC 编号拉符号/封装");
    record(&mut tools, "platformio", which("pio").or_else(|| which("platformio")),
           &["--version"], if cfg!(windows) { "pip install platformio; 设 PLATFORMIO_CORE_DIR=C:\\pio 避 MAX_PATH" } else { "pipx install platformio" });
    record(&mut tools, "esp-idf", which("idf.py"), &["--version"],
           "官方安装器/EIM; 路径短、无空格、无中文");
    record(&mut tools, "wokwi-cli", which("wokwi-cli"), &["--version"],
           if cfg!(windows) { "iwr https://wokwi.com/ci/install.ps1 -useb | iex" } else { "curl -L https://wokwi.com/ci/install.sh | sh" });
    tools.insert("wokwi-token".into(), ToolInfo {
        found: std::env::var_os("WOKWI_CLI_TOKEN").is_some(),
        path: String::new(),
        version: String::new(),
        note: "只查存在与否, 不读值; 绝不写进仓库".into(),
    });
    let (fr_path, fr_kind) = find_freerouting();
    let fr_info = match fr_path {
        Some(p) => ToolInfo::present(&p, String::new(), fr_kind),
        None => ToolInfo::missing(if cfg!(windows) { "下 Windows MSI 版(自带运行时), 别用裸 jar" } else if cfg!(target_os = "macos") { "下 macOS 安装器, 或 brew install --cask temurin + jar" } else { "下官方安装器或 jar + Java" }),
    };
    tools.insert("freerouting".into(), fr_info);
    record(&mut tools, "ngspice", which("ngspice_con").or_else(|| which("ngspice")),
           &["--version"], if cfg!(windows) { "Windows 用 ngspice_con.exe 跑批处理" } else if cfg!(target_os = "macos") { "brew install ngspice" } else { "包管理器装 ngspice" });
    let renode_path = which("renode").or_else(|| {
        let p = PathBuf::from("/Applications/Renode.app/Contents/MacOS/renode");
        if p.is_file() { Some(p) } else { None }
    });
    record(&mut tools, "renode", renode_path, &["--version"],
           if cfg!(target_os = "macos") { "可选; brew install renode/tap/renode (需 dotnet>=10)" }
           else { "可选; Robot 测试在 Windows 需 Cygwin, 建议 WSL2 里跑" });
    // 嘉立创EDA专业版 CLI(双轨后端 B, 可选): 桌面客户端 V4.1.70+ 内置
    let lceda_path = which("lceda-pro").or_else(|| {
        let candidates = [
            "C:\\Program Files\\lceda-pro\\lceda-pro.exe",
            "/Applications/LCEDA-Pro.app/Contents/MacOS/lceda-pro",
            "/opt/lceda-pro/lceda-pro",
            "/usr/local/bin/lceda-pro",
        ];
        candidates.iter().map(PathBuf::from).find(|p| p.is_file())
    });
    record(&mut tools, "lceda-pro", lceda_path, &["--help"],
           "嘉立创EDA专业版桌面客户端 V4.1.70+ 内置 CLI(在线版不支持); 双轨后端 B, 见 references/lceda-cli.md");
    // 代码质量层(P0): 静态检查/主机单测工具, 缺失不降级主线但报告要明说
    record(&mut tools, "cppcheck", which("cppcheck"), &["--version"],
           "静态分析; PlatformIO 内置 pio check 也可, 或 brew/apt/官网装");
    record(&mut tools, "clang-tidy", which("clang-tidy"), &["--version"],
           "静态分析; 需 compile_commands.json, 模板见 templates/.clang-tidy");
    record(&mut tools, "clang-format", which("clang-format"), &["--version"],
           "代码格式化门禁");
    record(&mut tools, "ceedling", which("ceedling"), &["version"],
           "主机单元测试(Unity/CMock); gem install ceedling");
    record(&mut tools, "ruff", which("ruff"), &["--version"],
           "circuit.py 等 Python 代码检查; pipx install ruff");
    tools
}

/// 路线降级判定: 返回 (route, 禁止宣称清单)
pub fn decide_route(tools: &BTreeMap<String, ToolInfo>) -> (&'static str, Vec<&'static str>) {
    let has = |name: &str| tools.get(name).map(|t| t.found).unwrap_or(false);
    let firmware_build = has("platformio") || has("esp-idf");
    let firmware_sim = has("wokwi-cli") && has("wokwi-token");
    if !has("skidl") && !has("kicad-cli") {
        ("design-only", vec!["任何阶段已验证/已跑通"])
    } else if !has("kicad-cli") {
        ("schematic-only", vec!["PCB 已完成", "Gerber 可打样", "固件行为已验证"])
    } else if !has("freerouting") {
        ("no-autoroute", vec!["已布线", "Gerber 可打样"])
    } else if !firmware_build || !firmware_sim {
        ("no-firmware-sim", vec!["固件行为已验证"])
    } else {
        ("full", vec!["实物可用(仍需打样验证)"])
    }
}
