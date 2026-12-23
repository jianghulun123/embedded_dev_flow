//! 门禁执行器核心: 按 gates.json 逐项跑命令, 汇总 pass/fail/skip。
//! 规则: 二进制不存在 -> skip(明说, 不算 pass); required 门禁非 pass -> 整体失败。

use crate::json::Value;
use crate::{run_with_timeout, which};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// 跨平台命令别名: gates.json 写一个名字, 三平台都能跑。
/// ngspice: Windows 批处理版叫 ngspice_con, macOS/Linux 叫 ngspice。
/// python: macOS/Linux 只有 python3, Windows 只有 python(或 py)。
pub fn resolve_program(name: &str) -> Option<PathBuf> {
    if let Some(p) = which(name) {
        return Some(p);
    }
    let aliases: &[&str] = match name {
        "ngspice" => &["ngspice_con"],
        "ngspice_con" => &["ngspice"],
        "python" => &["python3"],
        "python3" => &["python"],
        _ => &[],
    };
    aliases.iter().find_map(|a| which(a))
}

#[derive(Debug, Clone, PartialEq)]
pub struct GateResult {
    pub id: String,
    pub status: String, // pass | fail | skip
    pub required: bool,
    pub detail: String,
}

pub fn run_gates(config: &Value, cwd: &Path) -> Vec<GateResult> {
    let mut results = Vec::new();
    let gates = match config.get("gates").and_then(|v| v.as_arr()) {
        Some(g) => g,
        None => return results,
    };
    for gate in gates {
        let id = gate.get("id").and_then(|v| v.as_str()).unwrap_or("?").to_string();
        let required = gate.get("required").and_then(|v| v.as_bool()).unwrap_or(true);
        let cmd: Vec<String> = gate
            .get("cmd")
            .and_then(|v| v.as_arr())
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        if cmd.is_empty() {
            results.push(GateResult {
                id,
                status: "fail".into(),
                required,
                detail: "cmd 为空".into(),
            });
            continue;
        }
        let program = match resolve_program(&cmd[0]) {
            Some(p) => p,
            None => {
                results.push(GateResult {
                    id,
                    status: "skip".into(),
                    required,
                    detail: format!("二进制不存在: {}", cmd[0]),
                });
                continue;
            }
        };
        let args: Vec<&str> = cmd[1..].iter().map(|s| s.as_str()).collect();
        let timeout = gate
            .get("timeout")
            .and_then(|v| v.as_i64())
            .unwrap_or(600)
            .max(1) as u64;
        match run_with_timeout(&program, &args, Some(cwd), Duration::from_secs(timeout)) {
            Some((code, out)) => {
                let tail: Vec<&str> = out.lines().rev().take(5).collect();
                let detail = tail.into_iter().rev().collect::<Vec<_>>().join("\n");
                results.push(GateResult {
                    id,
                    status: if code == 0 { "pass" } else { "fail" }.into(),
                    required,
                    detail,
                });
            }
            None => results.push(GateResult {
                id,
                status: "fail".into(),
                required,
                detail: "超时或启动失败".into(),
            }),
        }
    }
    results
}

pub fn all_required_pass(results: &[GateResult]) -> bool {
    results.iter().all(|r| !r.required || r.status == "pass")
}
