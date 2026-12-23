//! pinmap.json 校验与生成: pins.h + Wokwi diagram.json。
//! 生成物禁止手改; 改引脚只改 pinmap.json 后重跑 gen-pins。

use crate::json::Value;
use std::collections::HashMap;

pub fn validate(pinmap: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let mut seen_gpio: HashMap<String, String> = HashMap::new();
    let mut seen_net: HashMap<String, String> = HashMap::new();
    if let Some(pins) = pinmap.get("pins").and_then(|v| v.as_arr()) {
        for p in pins {
            let net = p.get("net").and_then(|v| v.as_str());
            // gpio 两种写法: ESP 数字(8) 与 STM32 字符串("PB0")
            let gpio = p.get("gpio").and_then(|v| {
                v.as_i64().map(|n| n.to_string()).or_else(|| v.as_str().map(|s| s.to_string()))
            });
            let (net, gpio) = match (net, gpio) {
                (Some(n), Some(g)) => (n, g),
                _ => {
                    errors.push(format!("pin 缺 net/gpio: {p:?}"));
                    continue;
                }
            };
            if !is_macro_name(net) {
                errors.push(format!("net 名须大写下划线(生成 C 宏): {net}"));
            }
            if let Some(prev) = seen_gpio.get(&gpio) {
                errors.push(format!("GPIO {gpio} 重复分配: {prev} 与 {net}"));
            }
            if seen_net.contains_key(net) {
                errors.push(format!("net 重复: {net}"));
            }
            seen_gpio.insert(gpio.clone(), net.to_string());
            seen_net.insert(net.to_string(), gpio);
        }
    }
    let board_id = pinmap
        .get("wokwi_board")
        .and_then(|b| b.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let mut part_ids: Vec<&str> = vec![board_id];
    if let Some(parts) = pinmap.get("wokwi_parts").and_then(|v| v.as_arr()) {
        for p in parts {
            if let Some(id) = p.get("id").and_then(|v| v.as_str()) {
                part_ids.push(id);
            }
        }
    }
    if let Some(conns) = pinmap.get("wokwi_connections").and_then(|v| v.as_arr()) {
        for conn in conns {
            if let Some(items) = conn.as_arr() {
                for endpoint in items.iter().take(2) {
                    if let Some(ep) = endpoint.as_str() {
                        let part = ep.split(':').next().unwrap_or("");
                        if !part_ids.contains(&part) && !part.starts_with('$') {
                            errors.push(format!("diagram 连线引用了不存在的器件: {ep}"));
                        }
                    }
                }
            }
        }
    }
    errors
}

fn is_macro_name(net: &str) -> bool {
    let mut chars = net.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_uppercase())
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

pub fn render_pins_h(pinmap: &Value) -> String {
    let mcu = pinmap.get("mcu").and_then(|v| v.as_str()).unwrap_or("unknown");
    let mut out = String::new();
    out.push_str("/* 由 gen-pins 从 pinmap.json 生成, 禁止手改。改引脚改 pinmap.json。 */\n");
    out.push_str("#pragma once\n\n");
    out.push_str(&format!("/* MCU: {mcu} */\n"));
    if let Some(pins) = pinmap.get("pins").and_then(|v| v.as_arr()) {
        for p in pins {
            let net = p.get("net").and_then(|v| v.as_str()).unwrap_or("");
            let gpio = p.get("gpio").and_then(|v| {
                v.as_i64().map(|n| n.to_string()).or_else(|| v.as_str().map(|s| format!("\"{s}\"")))
            }).unwrap_or_else(|| "-1".into());
            let func = p.get("func").or_else(|| p.get("function")).and_then(|v| v.as_str()).unwrap_or("");
            out.push_str(&format!("#define PIN_{net:<24} {gpio}"));
            if !func.is_empty() {
                out.push_str(&format!("  /* {func} */"));
            }
            out.push('\n');
        }
    }
    out.push('\n');
    out
}

pub fn render_diagram(pinmap: &Value) -> Value {
    let board = pinmap.get("wokwi_board").cloned().unwrap_or(Value::Null);
    let board_id = board.get("id").and_then(|v| v.as_str()).unwrap_or("esp");
    let board_type = board.get("type").and_then(|v| v.as_str()).unwrap_or("");
    let mut parts = vec![Value::obj(vec![
        ("id", Value::s(board_id)),
        ("type", Value::s(board_type)),
        ("top", Value::Num(0.0)),
        ("left", Value::Num(0.0)),
    ])];
    if let Some(wp) = pinmap.get("wokwi_parts").and_then(|v| v.as_arr()) {
        for (i, p) in wp.iter().enumerate() {
            let mut pairs = vec![
                ("id", p.get("id").cloned().unwrap_or(Value::Null)),
                ("type", p.get("type").cloned().unwrap_or(Value::Null)),
                (
                    "top",
                    p.get("top").cloned().unwrap_or(Value::Num(((i + 1) * 60) as f64)),
                ),
                (
                    "left",
                    p.get("left").cloned().unwrap_or(Value::Num(300.0)),
                ),
            ];
            if let Some(attrs) = p.get("attrs") {
                pairs.push(("attrs", attrs.clone()));
            }
            parts.push(Value::obj(pairs));
        }
    }
    let mut connections: Vec<Value> = pinmap
        .get("wokwi_connections")
        .and_then(|v| v.as_arr())
        .map(|a| a.to_vec())
        .unwrap_or_default();
    // 串口监视器是无头断言的前提, 缺了就补上(ESP32 默认 TX0/RX0, 可在 pinmap 覆盖)
    let has_serial = connections
        .iter()
        .any(|c| format!("{c:?}").contains("$serialMonitor"));
    if !has_serial {
        let tx = pinmap.get("serial_tx_pin").and_then(|v| v.as_str()).unwrap_or("TX0");
        let rx = pinmap.get("serial_rx_pin").and_then(|v| v.as_str()).unwrap_or("RX0");
        connections.push(Value::Arr(vec![
            Value::s(&format!("{board_id}:{tx}")),
            Value::s("$serialMonitor:RX"),
            Value::s(""),
            Value::Arr(vec![]),
        ]));
        connections.push(Value::Arr(vec![
            Value::s(&format!("{board_id}:{rx}")),
            Value::s("$serialMonitor:TX"),
            Value::s(""),
            Value::Arr(vec![]),
        ]));
    }
    Value::obj(vec![
        ("version", Value::Num(1.0)),
        ("author", Value::s("gen-pins")),
        ("editor", Value::s("wokwi")),
        ("parts", Value::Arr(parts)),
        ("connections", Value::Arr(connections)),
        ("dependencies", Value::obj(vec![])),
    ])
}
