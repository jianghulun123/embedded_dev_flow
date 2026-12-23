//! flow-check 核心: 弥补 skill 原有门禁覆盖不到的机器检查。
//! - bom:     BOM 完整性(LCSC 编号/替代来源/DNP/位号唯一)
//! - mem:     Flash/RAM 预算(size 输出对账)
//! - stack:   栈用量(-fstack-usage 的 .su 文件)
//! - dfm:     PCB 几何粗查(光学点/测试点/最小线宽/最小钻孔/板框)
//! - waivers: ERC 豁免纪律(PWR_FLAG / no_erc 必须有豁免记录)
//! 全部是"查得出的问题才报"的保守检查, 不替代人工审查。

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub level: &'static str, // error | warn
    pub msg: String,
}

fn err(msg: String) -> Finding {
    Finding { level: "error", msg }
}
fn warn(msg: String) -> Finding {
    Finding { level: "warn", msg }
}
pub fn has_errors(findings: &[Finding]) -> bool {
    findings.iter().any(|f| f.level == "error")
}

// ---------- BOM ----------

fn split_csv_line(line: &str) -> Vec<String> {
    split_delim_line(line, ',')
}

fn split_delim_line(line: &str, delim: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => in_quotes = !in_quotes,
            c if c == delim && !in_quotes => {
                out.push(cur.trim().to_string());
                cur = String::new();
            }
            _ => cur.push(c),
        }
    }
    out.push(cur.trim().to_string());
    out
}

fn is_lcsc_id(s: &str) -> bool {
    s.len() > 1 && s.starts_with('C') && s[1..].chars().all(|c| c.is_ascii_digit())
}

/// 检查 BOM CSV。列名不敏感匹配: Reference/Designator, Value, Footprint,
/// LCSC, MPN/Part, Source/替代, DNP/Comment。
pub fn check_bom(csv: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut lines = csv.lines().filter(|l| !l.trim().is_empty());
    let header_line = lines.next();
    // 嘉立创 BOM 导出是 TSV, KiCad 是 CSV, 按表头自动识别
    let delim = match header_line {
        Some(h) if h.contains('\t') => '\t',
        _ => ',',
    };
    let header = match header_line {
        Some(h) => split_delim_line(h, delim),
        None => return vec![err("BOM 为空".into())],
    };
    let col = |names: &[&str]| -> Option<usize> {
        header.iter().position(|h| {
            let hl = h.to_lowercase();
            names.iter().any(|n| hl.contains(n))
        })
    };
    let c_ref = col(&["reference", "designator", "位号"]);
    let c_val = col(&["value", "值"]);
    let c_fp = col(&["footprint", "封装"]);
    let c_lcsc = col(&["lcsc", "supplier part"]);
    let c_src = col(&["source", "mpn", "manufacturer part", "来源", "替代"]);
    let c_dnp = col(&["dnp", "comment", "备注"]);
    if c_ref.is_none() {
        findings.push(err("BOM 缺 Reference/Designator 列".into()));
    }
    if c_lcsc.is_none() && c_src.is_none() {
        findings.push(err("BOM 缺 LCSC 与来源/MPN 列, 无法核查可采购性".into()));
    }
    let get = |row: &[String], c: Option<usize>| -> String {
        c.and_then(|i| row.get(i)).cloned().unwrap_or_default()
    };
    let mut seen_refs: Vec<String> = Vec::new();
    for (idx, line) in lines.enumerate() {
        let row = split_delim_line(line, delim);
        let refs = get(&row, c_ref);
        let value = get(&row, c_val);
        let dnp = value.to_uppercase().contains("DNP")
            || get(&row, c_dnp).to_uppercase().contains("DNP");
        if refs.is_empty() {
            findings.push(err(format!("第 {} 行缺位号", idx + 2)));
            continue;
        }
        for r in refs.split([',', ' ']).filter(|s| !s.is_empty()) {
            if seen_refs.iter().any(|s| s == r) {
                findings.push(err(format!("位号重复: {r}")));
            }
            seen_refs.push(r.to_string());
        }
        if dnp {
            continue; // DNP 不要求编号与封装, 但必须已标记(上面判定即标记)
        }
        let lcsc = get(&row, c_lcsc);
        let src = get(&row, c_src);
        if !lcsc.is_empty() && !is_lcsc_id(&lcsc) {
            findings.push(err(format!("{refs}: LCSC 编号格式不对: {lcsc}(应为 C+数字)")));
        } else if lcsc.is_empty() && src.is_empty() {
            findings.push(err(format!("{refs} ({value}): 无 LCSC 编号也无来源/替代料")));
        }
        if get(&row, c_fp).is_empty() {
            findings.push(err(format!("{refs} ({value}): 缺封装")));
        }
    }
    findings
}

// ---------- 内存预算 ----------

/// 解析 Berkeley size 输出(text data bss dec hex filename), 对账预算。
pub fn check_mem(size_output: &str, flash_kb: u64, ram_kb: u64, max_pct: u64) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut parsed = false;
    for line in size_output.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 4 {
            if let (Ok(text), Ok(data), Ok(bss)) = (
                parts[0].parse::<u64>(),
                parts[1].parse::<u64>(),
                parts[2].parse::<u64>(),
            ) {
                parsed = true;
                let flash = text + data;
                let ram = data + bss;
                let flash_budget = flash_kb * 1024 * max_pct / 100;
                let ram_budget = ram_kb * 1024 * max_pct / 100;
                findings.push(warn(format!(
                    "Flash {flash}B / {flash_kb}KB ({:.1}%), RAM {ram}B / {ram_kb}KB ({:.1}%)",
                    flash as f64 * 100.0 / (flash_kb * 1024) as f64,
                    ram as f64 * 100.0 / (ram_kb * 1024) as f64
                )));
                if flash > flash_budget {
                    findings.push(err(format!("Flash 超预算: {flash}B > {max_pct}% of {flash_kb}KB")));
                }
                if ram > ram_budget {
                    findings.push(err(format!("RAM 超预算: {ram}B > {max_pct}% of {ram_kb}KB")));
                }
            }
        }
    }
    if !parsed {
        findings.push(err("size 输出解析失败, 期望 Berkeley 格式: text data bss dec hex file".into()));
    }
    findings
}

// ---------- 栈用量 ----------

/// 解析 -fstack-usage 的 .su 内容(可多文件拼接): file:line:col:func \t size \t static|dynamic
pub fn check_stack(su_content: &str, max_frame: u64) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut worst: Vec<(u64, String)> = Vec::new();
    for line in su_content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            if let Ok(size) = parts[parts.len() - 2].parse::<u64>() {
                let func = parts[..parts.len() - 2].join(" ");
                if parts[parts.len() - 1] == "dynamic" {
                    findings.push(warn(format!("动态栈帧(变长数组/alloca?): {func}")));
                }
                worst.push((size, func));
            }
        }
    }
    worst.sort_by(|a, b| b.0.cmp(&a.0));
    for (size, func) in worst.iter().take(5) {
        findings.push(warn(format!("栈帧 {size}B: {func}")));
    }
    for (size, func) in &worst {
        if *size > max_frame {
            findings.push(err(format!("单帧栈超预算 {max_frame}B: {func} = {size}B")));
        }
    }
    if worst.is_empty() {
        findings.push(err(".su 内容为空或格式不对, 编译加 -fstack-usage 生成".into()));
    }
    findings
}

// ---------- DFM 粗查 ----------

fn extract_numbers_after(text: &str, marker: &str) -> Vec<f64> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(pos) = rest.find(marker) {
        let after = &rest[pos + marker.len()..];
        let num: String = after
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
            .collect();
        if let Ok(v) = num.parse::<f64>() {
            out.push(v);
        }
        rest = after;
    }
    out
}

pub struct DfmThresholds {
    pub min_track_mm: f64,
    pub min_drill_mm: f64,
    pub min_fiducials: usize,
}

/// 对 .kicad_pcb 文本做保守几何粗查。查不出的问题不报, 不替代 KiCad DRC。
pub fn check_dfm(pcb_text: &str, t: &DfmThresholds) -> Vec<Finding> {
    let mut findings = Vec::new();
    if !pcb_text.contains("Edge.Cuts") {
        findings.push(err("无板框(Edge.Cuts), 板厂无法定形".into()));
    }
    let fiducials = pcb_text.matches("Fiducial").count();
    if fiducials < t.min_fiducials {
        findings.push(warn(format!(
            "光学点(Fiducial)只有 {fiducials} 个, 贴片建议 ≥{} 个全局光学点",
            t.min_fiducials
        )));
    }
    let testpoints = pcb_text.matches("TestPoint").count();
    if testpoints == 0 {
        findings.push(warn(
            "无测试点(TestPoint): 电源轨/烧录/关键信号应留测试点, 量产测试不该靠烙铁".into(),
        ));
    }
    let widths = extract_numbers_after(pcb_text, "(width ");
    if let Some(min) = widths.iter().cloned().fold(None::<f64>, |a, b| {
        Some(a.map_or(b, |x: f64| x.min(b)))
    }) {
        if min < t.min_track_mm {
            findings.push(err(format!(
                "最小线宽 {min}mm < 工艺下限 {}mm",
                t.min_track_mm
            )));
        } else {
            findings.push(warn(format!("最小线宽 {min}mm")));
        }
    }
    let drills = extract_numbers_after(pcb_text, "(drill ");
    if let Some(min) = drills.iter().cloned().fold(None::<f64>, |a, b| {
        Some(a.map_or(b, |x: f64| x.min(b)))
    }) {
        if min < t.min_drill_mm {
            findings.push(err(format!(
                "最小钻孔 {min}mm < 工艺下限 {}mm",
                t.min_drill_mm
            )));
        } else {
            findings.push(warn(format!("最小钻孔 {min}mm")));
        }
    }
    findings
}

// ---------- ERC 豁免纪律 ----------

/// 扫描源码/原理图文本里的 PWR_FLAG 与 no_erc 标记,
/// 要求豁免文件里有不少于标记数的条目(每条 "- " 开头, 写明理由)。
pub fn check_waivers(sources: &[(String, String)], waivers_text: Option<&str>) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut marks: Vec<String> = Vec::new();
    for (name, text) in sources {
        for (i, line) in text.lines().enumerate() {
            if line.contains("PWR_FLAG") || line.contains("no_erc") || line.contains("No ERC") {
                marks.push(format!("{name}:{}: {}", i + 1, line.trim()));
            }
        }
    }
    if marks.is_empty() {
        return findings;
    }
    let entries = waivers_text
        .map(|w| w.lines().filter(|l| l.trim_start().starts_with("- ")).count())
        .unwrap_or(0);
    if entries < marks.len() {
        findings.push(err(format!(
            "发现 {} 处 PWR_FLAG/no_erc 标记, 豁免记录只有 {entries} 条。\
             禁止用标记消 ERC 警报: 修根源, 或在 waivers.md 逐条写明理由",
            marks.len()
        )));
        for m in &marks {
            findings.push(warn(m.clone()));
        }
    } else {
        findings.push(warn(format!(
            "{} 处 ERC 豁免标记, 豁免记录 {entries} 条, 数量对账通过(理由是否成立仍需人审)",
            marks.len()
        )));
    }
    findings
}

// ---------- 网表对账(嘉立创/KiCad 导出 vs pinmap) ----------

/// 解析 Protel2 格式网表: 括号组第一行是网络名, 后续行是 位号-引脚。
/// 返回网络名集合(大写)。
pub fn parse_protel2_nets(text: &str) -> Vec<String> {
    let mut nets = Vec::new();
    let mut in_group = false;
    let mut first_in_group = false;
    for line in text.lines() {
        let line = line.trim();
        if line == "(" {
            in_group = true;
            first_in_group = true;
        } else if line == ")" {
            in_group = false;
        } else if in_group && first_in_group && !line.is_empty() {
            nets.push(line.to_uppercase());
            first_in_group = false;
        }
    }
    nets
}

/// pinmap 里的每个 net 必须在导出网表中存在(原理图与固件引脚分配对账)。
pub fn check_netlist(netlist_text: &str, pinmap: &crate::json::Value) -> Vec<Finding> {
    let mut findings = Vec::new();
    let nets = parse_protel2_nets(netlist_text);
    if nets.is_empty() {
        return vec![err("网表解析为空, 期望 Protel2 格式(嘉立创 getNetlistFile('x','Protel2'))".into())];
    }
    if let Some(pins) = pinmap.get("pins").and_then(|v| v.as_arr()) {
        for p in pins {
            if let Some(net) = p.get("net").and_then(|v| v.as_str()) {
                if !nets.iter().any(|n| n == &net.to_uppercase()) {
                    findings.push(err(format!(
                        "pinmap 网络 {net} 不在导出网表中: 原理图与引脚分配不一致"
                    )));
                }
            }
        }
    }
    findings.push(warn(format!("网表共 {} 个网络", nets.len())));
    findings
}

/// 解析 Protel2 网表为 (位号, 引脚) -> 网络名。
pub fn parse_protel2_pins(text: &str) -> Vec<((String, String), String)> {
    let mut out = Vec::new();
    let mut net: Option<String> = None;
    let mut first = false;
    for line in text.lines() {
        let line = line.trim();
        if line == "(" { first = true; net = None; }
        else if line == ")" { net = None; }
        else if first && !line.is_empty() { net = Some(line.to_uppercase()); first = false; }
        else if let Some(n) = &net {
            if let Some(tok) = line.split_whitespace().next() {
                if let Some((r, pin)) = tok.rsplit_once('-') {
                    out.push(((r.to_uppercase(), pin.to_uppercase()), n.clone()));
                }
            }
        }
    }
    out
}

/// intent.csv 意图审计: ref,pin,expected_net 逐行与导出网表比对。
/// ERC/DRC 查规则不查意图; 晶振电容悬空这类"规则全绿但接错"靠它抓。
/// 解析 KiCad 网表 (net (name "X") (node (ref "U1") (pin "11"))) 为 (位号,引脚)->网络
pub fn parse_kicad_pins(text: &str) -> Vec<((String, String), String)> {
    let mut out = Vec::new();
    let mut current_net: Option<String> = None;
    let mut current_ref: Option<String> = None;
    for tok in text.replace('(', " ( ").replace(')', " ) ").split_whitespace() {
        // 简化状态机在下方逐行版本实现, 此处占位避免未用警告
        let _ = tok;
        break;
    }
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("(name \"") {
            if let Some(end) = rest.find('"') {
                current_net = Some(rest[..end].trim_start_matches('/').to_uppercase());
            }
        } else if let Some(rest) = line.strip_prefix("(ref \"") {
            if let Some(end) = rest.find('"') {
                current_ref = Some(rest[..end].to_uppercase());
            }
        } else if let Some(rest) = line.strip_prefix("(pin \"") {
            if let (Some(end), Some(r), Some(n)) = (rest.find('"'), &current_ref, &current_net) {
                out.push(((r.clone(), rest[..end].to_uppercase()), n.clone()));
            }
        }
    }
    out
}

pub fn check_intent(netlist_text: &str, intent_csv: &str) -> Vec<Finding> {
    // 双格式: Protel2(嘉立创) 与 KiCad 网表自动识别
    let mut pins = parse_protel2_pins(netlist_text);
    if pins.is_empty() {
        pins = parse_kicad_pins(netlist_text);
    }
    let mut findings = Vec::new();
    let mut checked = 0usize;
    for (i, line) in intent_csv.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || i == 0 && line.to_lowercase().starts_with("ref") { continue; }
        let cols: Vec<&str> = line.split(',').map(|c| c.trim()).collect();
        if cols.len() < 3 { findings.push(err(format!("intent 第{}行格式错误, 期望 ref,pin,expected_net", i + 1))); continue; }
        checked += 1;
        let key = (cols[0].to_uppercase(), cols[1].to_uppercase());
        match pins.iter().find(|(k, _)| *k == key) {
            Some((_, net)) if *net == cols[2].to_uppercase() => {}
            Some((_, net)) => findings.push(err(format!(
                "意图不符: {}-{} 期望 {} 实际 {}", cols[0], cols[1], cols[2], net))),
            None => findings.push(err(format!(
                "意图引脚 {}-{} 不在网表中(悬空或位号错误)", cols[0], cols[1]))),
        }
    }
    findings.push(warn(format!("意图审计 {checked} 条")));
    findings
}
