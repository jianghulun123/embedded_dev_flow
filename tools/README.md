# tools — Rust 跨平台工具（零外部依赖）

统一 CLI `eflow`（熔铸版，一个二进制打天下）+ 四个兼容单二进制，零依赖：

| 子命令 | 用途 |
|---|---|
| `eflow doctor [--json]` | 工具链自检 + 路线降级 |
| `eflow init <dir>` | 新项目脚手架 |
| `eflow pins <pinmap.json> [outdir]` | pins.h + diagram.json（gpio 支持 ESP 数字与 STM32 "PB0" 字符串） |
| `eflow gates <gates.json>` | 门禁执行，skip≠pass |
| `eflow check bom/mem/stack/dfm/waivers/netlist/intent` | 盲区检查全家桶 |
| `eflow erc/drc/gerber` | kicad-cli 门禁与打样导出 |
| `eflow build/test [dir]` | 固件构建 / 主机测试 |
| `eflow tool` | 工具链入口清单(18 个入口发现状态) |
| `eflow kicad/route/lceda/lcsc/cc/lint/spice/wokwi/pio/idf/flash/...` | 工具链透传: 只熔入口不熔本体, 缺失给安装提示; route 自动识别 freerouting.jar+java |

旧四刀保留兼容：

| 二进制 | 用途 |
|---|---|
| `check-toolchain [--json]` | 工具链自检 + 路线降级判定（route / 禁止宣称清单） |
| `gen-pins <pinmap.json> [--pins-h P] [--diagram P] [--check]` | 单一事实源生成器：pins.h + Wokwi diagram.json |
| `pipeline <gates.json> [--cwd DIR] [--json]` | 门禁执行器，skip 不算 pass；ngspice/python 跨平台别名 |
| `flow-check bom/mem/stack/dfm/waivers` | 盲区检查：BOM 完整性、Flash/RAM 预算、栈帧、DFM 几何粗查、ERC 豁免对账 |

## 构建（任何平台同一条命令）

```bash
cargo build --release --offline   # 零依赖, 不需要联网拉 crates
cargo test --offline              # 20 个测试: 降级/生成器/门禁/JSON
```

产物在 `target/release/`（Windows 上带 `.exe`）。建议把三个二进制加进 PATH 或拷到项目 `tools/bin/`，gates.json 里直接写命令名。

## 交叉编译（在一台机器出全平台包）

```bash
rustup target add x86_64-pc-windows-msvc aarch64-apple-darwin x86_64-unknown-linux-musl
cargo build --release --offline --target x86_64-pc-windows-msvc
cargo build --release --offline --target aarch64-apple-darwin
cargo build --release --offline --target x86_64-unknown-linux-musl   # 静态链接, 免 glibc 版本问题
```

## 设计约束

- **零外部依赖**：JSON 解析/序列化、which、带超时子进程全部手写在 `src/` 里，`cargo build --offline` 处处可复现，不依赖 crates.io 可达性。
- **平台差异只在两处**：`which` 的 PATHEXT 扩展名、KiCad 安装目录探测（Program Files / /usr / .app bundle），都用 `cfg!(windows)` 收口，逻辑层全平台一致。
- **不改写工具自身的 Python**：SKiDL 的 circuit.py、KiCad pcbnew 放置脚本、idf.py 是工具接口面，保持原样；本工具只替代 skill 自己的胶水。
