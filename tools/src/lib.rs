//! embedded_dev_flow 工具库: 零外部依赖, 全平台同一份源码。
//!
//! 三个二进制共用本库:
//! - `check-toolchain` 工具链自检 + 路线降级判定
//! - `gen-pins`        pinmap.json -> pins.h + Wokwi diagram.json
//! - `pipeline`        gates.json 门禁执行器(skip 不算 pass)
//!
//! 注意边界: SKiDL(circuit.py)与 KiCad pcbnew 是工具自身的 Python 接口,
//! 不在本库改写范围; 本库替代的是 skill 自己的胶水脚本。

pub mod json;
pub mod pinmap;
pub mod gates;
pub mod toolchain;
pub mod flowcheck;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// 跨平台 which: 在 PATH 里找可执行文件。
/// Windows 额外按 PATHEXT 补扩展名(.EXE/.BAT/.CMD 等)。
pub fn which(name: &str) -> Option<PathBuf> {
    let direct = Path::new(name);
    if direct.components().count() > 1 {
        return if direct.is_file() { Some(direct.to_path_buf()) } else { None };
    }
    let path_var = std::env::var_os("PATH")?;
    let exts: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".EXE;.BAT;.CMD".into())
            .split(';')
            .map(|s| s.to_lowercase())
            .collect()
    } else {
        vec![String::new()]
    };
    for dir in std::env::split_paths(&path_var) {
        for ext in &exts {
            let cand = dir.join(format!("{name}{ext}"));
            if cand.is_file() {
                return Some(cand);
            }
        }
        // Windows 上名字可能已带扩展名
        let cand = dir.join(name);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

/// 跑一条命令探版本, 返回第一行(截断 120 字符); 失败返回空串。
pub fn probe_version(path: &Path, args: &[&str]) -> String {
    match run_with_timeout(path, args, None, Duration::from_secs(10)) {
        Some((_, out)) => out
            .lines()
            .next()
            .unwrap_or("")
            .chars()
            .take(120)
            .collect(),
        None => String::new(),
    }
}

/// 带超时的命令执行: 返回 (退出码, stdout+stderr 合并文本); 超时/启动失败返回 None。
/// std 没有现成超时 API, 用 spawn + 轮询 try_wait 实现, 全平台一致。
pub fn run_with_timeout(
    program: &Path,
    args: &[&str],
    cwd: Option<&Path>,
    timeout: Duration,
) -> Option<(i32, String)> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let mut child = cmd.spawn().ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if start.elapsed() > timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => return None,
        }
    }
    let out = child.wait_with_output().ok()?;
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    Some((out.status.code().unwrap_or(-1), text))
}

/// 某 Python 解释器能否 import 某模块(查 SKiDL / pcbnew 用)。
pub fn python_can_import(python: &Path, module: &str) -> bool {
    let code = format!("import {module}");
    matches!(
        run_with_timeout(python, &["-c", &code], None, Duration::from_secs(20)),
        Some((0, _))
    )
}
