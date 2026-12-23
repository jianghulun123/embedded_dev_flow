//! 从原 Python 测试逐项移植: 降级判定 / 生成器校验 / 门禁 skip 语义 / JSON。
use embedded_flow_tools::gates::{resolve_program, run_gates};
use embedded_flow_tools::json::{self, Value};
use embedded_flow_tools::pinmap;
use embedded_flow_tools::toolchain::{decide_route, ToolInfo};
use std::collections::BTreeMap;
use std::path::Path;

fn tools(found: &[&str]) -> BTreeMap<String, ToolInfo> {
    let names = [
        "skidl", "kicad-cli", "freerouting", "platformio",
        "esp-idf", "wokwi-cli", "wokwi-token",
    ];
    names
        .iter()
        .map(|n| {
            (
                n.to_string(),
                ToolInfo {
                    found: found.contains(n),
                    path: String::new(),
                    version: String::new(),
                    note: String::new(),
                },
            )
        })
        .collect()
}

#[test]
fn nothing_is_design_only() {
    let (route, forbidden) = decide_route(&tools(&[]));
    assert_eq!(route, "design-only");
    assert!(!forbidden.is_empty());
}

#[test]
fn skidl_only_is_schematic_only() {
    let (route, _) = decide_route(&tools(&["skidl"]));
    assert_eq!(route, "schematic-only");
}

#[test]
fn no_freerouting_blocks_gerber_claim() {
    let (route, forbidden) = decide_route(&tools(&["skidl", "kicad-cli"]));
    assert_eq!(route, "no-autoroute");
    assert!(forbidden.contains(&"Gerber 可打样"));
}

#[test]
fn wokwi_without_token_is_no_firmware_sim() {
    let (route, _) = decide_route(&tools(&[
        "skidl", "kicad-cli", "freerouting", "platformio", "wokwi-cli",
    ]));
    assert_eq!(route, "no-firmware-sim");
}

#[test]
fn all_present_is_full_but_not_hardware_proven() {
    let (route, forbidden) = decide_route(&tools(&[
        "skidl", "kicad-cli", "freerouting", "platformio", "wokwi-cli", "wokwi-token",
    ]));
    assert_eq!(route, "full");
    assert!(forbidden.iter().any(|f| f.contains("实物")));
}

fn example_pinmap() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../examples/esp32s3-blinky/pinmap.json");
    let text = std::fs::read_to_string(&path).expect("示例 pinmap 应存在");
    json::parse(&text).expect("示例 pinmap 应可解析")
}

#[test]
fn example_pinmap_valid() {
    assert_eq!(pinmap::validate(&example_pinmap()), Vec::<String>::new());
}

#[test]
fn duplicate_gpio_rejected() {
    let mut bad = example_pinmap();
    if let Value::Obj(pairs) = &mut bad {
        for (k, v) in pairs.iter_mut() {
            if k == "pins" {
                if let Value::Arr(pins) = v {
                    pins.push(Value::obj(vec![
                        ("net", Value::s("OTHER")),
                        ("gpio", Value::Num(8.0)),
                    ]));
                }
            }
        }
    }
    assert!(pinmap::validate(&bad).iter().any(|e| e.contains("重复")));
}

#[test]
fn unknown_wokwi_part_rejected() {
    let mut bad = example_pinmap();
    if let Value::Obj(pairs) = &mut bad {
        for (k, v) in pairs.iter_mut() {
            if k == "wokwi_connections" {
                if let Value::Arr(conns) = v {
                    conns.push(Value::Arr(vec![
                        Value::s("esp:8"),
                        Value::s("ghost:A"),
                        Value::s(""),
                        Value::Arr(vec![]),
                    ]));
                }
            }
        }
    }
    assert!(pinmap::validate(&bad).iter().any(|e| e.contains("不存在")));
}

#[test]
fn pins_h_contains_all_nets() {
    let pm = example_pinmap();
    let header = pinmap::render_pins_h(&pm);
    for p in pm.get("pins").unwrap().as_arr().unwrap() {
        let net = p.get("net").unwrap().as_str().unwrap();
        assert!(header.contains(&format!("PIN_{net}")), "缺 {net}");
    }
}

#[test]
fn diagram_has_serial_monitor() {
    let diagram = pinmap::render_diagram(&example_pinmap());
    let text = json::to_string_pretty(&diagram);
    assert!(text.contains("$serialMonitor:RX"));
    let parts = diagram.get("parts").unwrap().as_arr().unwrap();
    assert_eq!(parts[0].get("type").unwrap().as_str(), Some("board-esp32-s3-devkitc-1"));
}

#[test]
fn missing_binary_is_skip_not_pass() {
    let config = json::parse(
        r#"{"gates":[{"id":"G-x","cmd":["definitely-not-a-real-binary-xyz"],"required":true}]}"#,
    )
    .unwrap();
    let results = run_gates(&config, Path::new("."));
    assert_eq!(results[0].status, "skip");
}

#[test]
fn pass_and_fail_by_exit_code() {
    // 用本测试二进制自身当命令? 不行。用跨平台都有的工具: cargo --version 必过,
    // 一个必失败的: cargo 带非法子命令。cargo 在跑测试的环境必然存在。
    let config = json::parse(
        r#"{"gates":[
            {"id":"ok","cmd":["cargo","--version"]},
            {"id":"bad","cmd":["cargo","definitely-not-a-subcommand-xyz"]}
        ]}"#,
    )
    .unwrap();
    let results = run_gates(&config, Path::new("."));
    assert_eq!(results[0].status, "pass");
    assert_eq!(results[1].status, "fail");
}

#[test]
fn json_roundtrip_with_escapes_and_unicode() {
    let src = r#"{"a":[1,-2.5,true,null,"x\ny\"z","中文"],"b":{"c":"\u7940"}}"#;
    let v = json::parse(src).unwrap();
    assert_eq!(v.get("b").unwrap().get("c").unwrap().as_str(), Some("祀"));
    let out = json::to_string_pretty(&v);
    let v2 = json::parse(&out).unwrap();
    assert_eq!(v, v2);
}

#[test]
fn json_rejects_garbage() {
    assert!(json::parse("{not json}").is_err());
    assert!(json::parse("[1,]").is_err());
    assert!(json::parse("{} extra").is_err());
}

#[test]
fn program_aliases_resolve_cross_platform() {
    // 本机(Linux)有 python3 无 python 时, 写 python 也应解析到 python3;
    // 反之 Windows 上写 python3 解析到 python。至少一边成立才断言。
    let has_py = embedded_flow_tools::which("python").is_some();
    let has_py3 = embedded_flow_tools::which("python3").is_some();
    if has_py3 && !has_py {
        assert!(resolve_program("python").is_some());
    }
    if has_py && !has_py3 {
        assert!(resolve_program("python3").is_some());
    }
    assert!(resolve_program("definitely-not-a-real-binary-xyz").is_none());
}

use embedded_flow_tools::flowcheck::{
    check_bom, check_dfm, check_mem, check_stack, check_waivers, has_errors, DfmThresholds,
};

#[test]
fn bom_good_passes_bad_fails() {
    let good = "Reference,Value,Footprint,LCSC\nR1,10k,R_0603,C25804\nU1,ESP32-S3,QFN-56,C2913201\nTP1,DNP,,\n";
    assert!(!has_errors(&check_bom(good)));
    let bad = "Reference,Value,Footprint,LCSC\nR1,10k,R_0603,\nR1,1k,,XYZ\n";
    let f = check_bom(bad);
    assert!(has_errors(&f));
    assert!(f.iter().any(|x| x.msg.contains("重复")));
    assert!(f.iter().any(|x| x.msg.contains("无 LCSC")));
}

#[test]
fn mem_budget_enforced() {
    let size = "   text    data     bss     dec     hex filename\n  100000    1000    5000  106000   19e10 fw.elf\n";
    assert!(!has_errors(&check_mem(size, 4096, 512, 90)));
    assert!(has_errors(&check_mem(size, 64, 512, 90))); // Flash 超
    assert!(has_errors(&check_mem("garbage", 4096, 512, 90)));
}

#[test]
fn stack_frame_budget_enforced() {
    let su = "main.c:10:5:main\t64\tstatic\nbuf.c:3:5:parse\t2048\tstatic\nx.c:1:1:f\t32\tdynamic\n";
    let f = check_stack(su, 512);
    assert!(has_errors(&f));
    assert!(f.iter().any(|x| x.msg.contains("动态栈帧")));
    assert!(!has_errors(&check_stack("a.c:1:1:f\t64\tstatic\n", 512)));
}

#[test]
fn dfm_catches_thin_track_and_missing_outline() {
    let pcb = "(kicad_pcb (footprint \"Fiducial\") (segment (width 0.1)) (via (drill 0.2)))";
    let f = check_dfm(pcb, &DfmThresholds { min_track_mm: 0.15, min_drill_mm: 0.3, min_fiducials: 3 });
    assert!(has_errors(&f));
    assert!(f.iter().any(|x| x.msg.contains("板框")));
    assert!(f.iter().any(|x| x.msg.contains("最小线宽")));
    let good = "(kicad_pcb (layer Edge.Cuts) Fiducial Fiducial Fiducial TestPoint (segment (width 0.25)) (via (drill 0.4)))";
    assert!(!has_errors(&check_dfm(good, &DfmThresholds { min_track_mm: 0.15, min_drill_mm: 0.3, min_fiducials: 3 })));
}

#[test]
fn waivers_must_cover_marks() {
    let src = vec![("circuit.py".to_string(), "pwr = Part('power:PWR_FLAG')\n".to_string())];
    assert!(has_errors(&check_waivers(&src, None)));
    assert!(!has_errors(&check_waivers(&src, Some("- PWR_FLAG: 电源来自 USB 连接器, 无驱动引脚\n"))));
    assert!(!has_errors(&check_waivers(&[("a.py".into(), "x=1\n".into())], None)));
}

#[test]
fn jlc_bom_tsv_and_netlist_reconcile() {
    // 嘉立创导出 BOM: TSV, Supplier Part 是 LCSC 编号
    let bom = "No.\tQuantity\tComment\tDesignator\tFootprint\tValue\tManufacturer Part\tManufacturer\tSupplier Part\tSupplier\n1\t1\t100nF\tC1\tC0603\t100nF\tCC0603KRX7R9BB104\tYAGEO\tC14663\tLCSC\n2\t2\t1k\tR1,R3\tR0603\t1k\t0603WAF1001T5E\tUNI-ROYAL\tC21190\tLCSC\n";
    assert!(!has_errors(&check_bom(bom)));
    let netlist = "(\nGND \nR2-2 0603-2 Input \n)\n(\nLED_STATUS \nR1-1 0603-1 Passive \n)\n";
    let pinmap = json::parse(r#"{"pins":[{"net":"LED_STATUS","gpio":8},{"net":"GND","gpio":0}]}"#).unwrap();
    assert!(!has_errors(&embedded_flow_tools::flowcheck::check_netlist(netlist, &pinmap)));
    let bad = json::parse(r#"{"pins":[{"net":"MISSING_NET","gpio":9}]}"#).unwrap();
    assert!(has_errors(&embedded_flow_tools::flowcheck::check_netlist(netlist, &bad)));
}

#[test]
fn intent_audit_catches_floating_crystal_cap() {
    let netlist = "(\nGND \nC5-2 CC-2 Passive \n)\n(\nXTAL_IN \nU1-5 ESP-5 Input \n)\n";
    // C5-1 期望接 XTAL_IN 实际悬空(不在网表), U1-5 正确
    let intent = "ref,pin,expected_net\nU1,5,XTAL_IN\nC5,1,XTAL_IN\nC5,2,GND\n";
    let f = embedded_flow_tools::flowcheck::check_intent(netlist, intent);
    assert!(has_errors(&f));
    let ok_intent = "ref,pin,expected_net\nU1,5,XTAL_IN\nC5,2,GND\n";
    assert!(!has_errors(&embedded_flow_tools::flowcheck::check_intent(netlist, ok_intent)));
}
