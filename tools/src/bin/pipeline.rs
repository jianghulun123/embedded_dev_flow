//! pipeline <gates.json> [--cwd DIR] [--json]: 门禁执行器。
//! required 门禁 fail 或 skip -> 退出码 1。禁止把 skip 汇报成通过。
use embedded_flow_tools::gates::{all_required_pass, run_gates};
use embedded_flow_tools::json::{self, Value};
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut gates_path: Option<String> = None;
    let mut cwd = PathBuf::from(".");
    let mut json_out = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--cwd" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    cwd = PathBuf::from(v);
                }
            }
            "--json" => json_out = true,
            other if !other.starts_with("--") && gates_path.is_none() => {
                gates_path = Some(other.to_string());
            }
            other => {
                eprintln!("未知参数: {other}");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let gates_path = match gates_path {
        Some(p) => p,
        None => {
            eprintln!("用法: pipeline <gates.json> [--cwd DIR] [--json]");
            return ExitCode::from(2);
        }
    };
    let text = match std::fs::read_to_string(&gates_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("读不了 {gates_path}: {e}");
            return ExitCode::from(1);
        }
    };
    let config = match json::parse(&text) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("gates.json 解析失败: {e}");
            return ExitCode::from(1);
        }
    };
    let results = run_gates(&config, &cwd);
    let ok = all_required_pass(&results);
    if json_out {
        let gates_json = Value::Arr(
            results
                .iter()
                .map(|r| {
                    Value::obj(vec![
                        ("id", Value::s(&r.id)),
                        ("status", Value::s(&r.status)),
                        ("required", Value::Bool(r.required)),
                        ("detail", Value::s(&r.detail)),
                    ])
                })
                .collect(),
        );
        let out = Value::obj(vec![("gates", gates_json), ("ok", Value::Bool(ok))]);
        print!("{}", json::to_string_pretty(&out));
    } else {
        for r in &results {
            println!(
                "[{:4}] {}{}",
                r.status.to_uppercase(),
                r.id,
                if r.required { "" } else { " (optional)" }
            );
            if r.status != "pass" && !r.detail.is_empty() {
                for line in r.detail.lines() {
                    println!("       {line}");
                }
            }
        }
        if ok {
            println!("\n全部必选门禁通过");
        } else {
            let bad: Vec<&str> = results
                .iter()
                .filter(|r| r.required && r.status != "pass")
                .map(|r| r.id.as_str())
                .collect();
            println!("\n必选门禁未通过: {}", bad.join(", "));
        }
    }
    if ok { ExitCode::SUCCESS } else { ExitCode::from(1) }
}
