//! gen-pins <pinmap.json> [--pins-h PATH] [--diagram PATH] [--check]
//! 从 pinmap.json 生成固件 pins.h 与 Wokwi diagram.json(单一事实源生成器)。
use embedded_flow_tools::json;
use embedded_flow_tools::pinmap;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut pinmap_path: Option<String> = None;
    let mut pins_h: Option<String> = None;
    let mut diagram: Option<String> = None;
    let mut check_only = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--pins-h" => {
                i += 1;
                pins_h = args.get(i).cloned();
            }
            "--diagram" => {
                i += 1;
                diagram = args.get(i).cloned();
            }
            "--check" => check_only = true,
            other if !other.starts_with("--") && pinmap_path.is_none() => {
                pinmap_path = Some(other.to_string());
            }
            other => {
                eprintln!("未知参数: {other}");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let pinmap_path = match pinmap_path {
        Some(p) => p,
        None => {
            eprintln!("用法: gen-pins <pinmap.json> [--pins-h PATH] [--diagram PATH] [--check]");
            return ExitCode::from(2);
        }
    };
    let text = match std::fs::read_to_string(&pinmap_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("读不了 {pinmap_path}: {e}");
            return ExitCode::from(1);
        }
    };
    let pinmap = match json::parse(&text) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("pinmap.json 解析失败: {e}");
            return ExitCode::from(1);
        }
    };
    let errors = pinmap::validate(&pinmap);
    if !errors.is_empty() {
        for e in &errors {
            eprintln!("ERROR: {e}");
        }
        return ExitCode::from(1);
    }
    if check_only {
        let n = pinmap.get("pins").and_then(|v| v.as_arr()).map(|a| a.len()).unwrap_or(0);
        println!("pinmap OK: {n} pins");
        return ExitCode::SUCCESS;
    }
    if let Some(out) = &pins_h {
        if let Err(e) = write_file(out, &pinmap::render_pins_h(&pinmap)) {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
        println!("wrote {out}");
    }
    if let Some(out) = &diagram {
        let text = json::to_string_pretty(&pinmap::render_diagram(&pinmap));
        if let Err(e) = write_file(out, &text) {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
        println!("wrote {out}");
    }
    ExitCode::SUCCESS
}

fn write_file(path: &str, content: &str) -> Result<(), String> {
    let p = Path::new(path);
    if let Some(parent) = p.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("建目录 {} 失败: {e}", parent.display()))?;
        }
    }
    std::fs::write(p, content).map_err(|e| format!("写 {path} 失败: {e}"))
}
