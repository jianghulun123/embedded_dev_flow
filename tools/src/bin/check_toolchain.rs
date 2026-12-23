//! check-toolchain [--json]: 工具链自检 + 路线降级结论。
use embedded_flow_tools::json::{self, Value};
use embedded_flow_tools::toolchain::{check, decide_route};

fn main() {
    let json_out = std::env::args().any(|a| a == "--json");
    let tools = check();
    let (route, forbidden) = decide_route(&tools);
    if json_out {
        let tools_json = Value::Obj(
            tools.iter().map(|(k, v)| (k.clone(), v.to_json())).collect(),
        );
        let out = Value::obj(vec![
            ("platform", Value::s(std::env::consts::OS)),
            ("tools", tools_json),
            ("route", Value::s(route)),
            (
                "forbidden_claims",
                Value::Arr(forbidden.iter().map(|s| Value::s(s)).collect()),
            ),
        ]);
        print!("{}", json::to_string_pretty(&out));
        return;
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
}
