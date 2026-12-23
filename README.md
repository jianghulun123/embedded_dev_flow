# embedded_dev_flow

## Skill 介绍

Agent 驱动的嵌入式全流程 skill：原理图 → 固件 → 仿真测试 → PCB → 打样输出，每段出口有机器可查的门禁，工具缺失自动降级并划定可宣称范围。适用 2–4 层 MCU 板（ESP32 家族、STM32、RP2040 一类），低速数字 + 常规电源/模拟。

双轨 EDA，同一块板只许一轨为事实源：**嘉立创EDA专业版 CLI 优先**（`lceda-pro`，选型即库存、打样链路最短），**KiCad 10 + SKiDL 其次**（代码生成原理图、全离线、文件可 diff，瘦身装不带 3D 包）。仿真永远在外部（Wokwi/ngspice/主机单测）。

核心纪律：单一事实源（`circuit.py` + `pinmap.json`，生成物禁止手改）、每段机器门禁（skip 不算 pass）、意图审计（`intent.csv` 机械比对）、降级诚实、人工门禁不跳、豁免留痕。

## 构成

- `SKILL.md` — 流程、门禁、降级表、环境配置（agent 入口）
- `tools/` — `eflow` 统一 CLI 源码（零依赖 Rust，22 项测试）：自有门禁命令 + 18 个工具链入口透传（lceda/kicad/route/cc/flash/pio/idf/wokwi 等），只熔入口不熔本体
- `INSTALL_windows.md` / `INSTALL_macos.md` / `INSTALL_ubuntu.md` — 三平台安装清单
- `templates/` — circuit.py / gates.json / wokwi.toml / 设计简报 / 电路块 / 嘉立创 JS / CI 等模板
- `references/` — 工具链速查、设计规则、代码质量、DFM/DFT、嘉立创 CLI、design-lint、社区精华提炼
- `scripts/` — 三平台环境配置脚本（幂等，支持 dry-run）
- `examples/esp32s3-blinky/` — 生成器示例

## 使用方式

1. 按对应平台 `INSTALL_*.md` 装工具链，或构建 eflow 后一条命令配齐：

   ```bash
   cd tools && cargo build --release --offline
   ./target/release/eflow doctor       # 工具链自检 + 路线降级结论
   ./target/release/eflow setup all    # 打印全部工具安装配方（--yes 执行）
   ```

2. 新项目脚手架，之后在项目目录一键全门禁：

   ```bash
   eflow init my-board
   cd my-board && eflow all            # doctor/pins/erc/intent/drc/bom/build/test 汇总
   ```

3. 日常命令：`eflow erc` / `eflow drc`（无参读 `eflow.toml`）、`eflow check bom|intent|...`、`eflow tool` 看工具链状态、`eflow help [命令]` 看帮助；工具透传如 `eflow lceda doctor`、`eflow kicad sch erc board.kicad_sch`。

4. 让 agent 使用本 skill 时，把本目录作为 skill 加载即可，agent 按 `SKILL.md` 的流程与门禁执行。

## 开源声明

MIT License，见 [LICENSE](LICENSE)。
