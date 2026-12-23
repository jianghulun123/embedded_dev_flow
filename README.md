# embedded_dev_flow

Agent 驱动的嵌入式全流程 skill：原理图 → 固件 → 仿真测试 → PCB → 打样输出，每段出口有机器可查的门禁，工具缺失自动降级并划定可宣称范围。

适用 2–4 层 MCU 板（ESP32 家族、STM32、RP2040 一类），低速数字 + 常规电源/模拟。高速 DDR、射频功放、安规隔离电源不在承诺内。

## 双轨 EDA（嘉立创优先，KiCad 其次）

同一块板只许一轨为事实源，另一轨只做导出核对，禁止双写：

- **轨 B 嘉立创EDA专业版 CLI**（默认/最高优先级）：`lceda-pro`（桌面客户端 V4.1.70+ 内置，在线版不支持）经 JS 扩展 API 直接绘制原理图/PCB，内置极速引擎自动布线，立创库选型即库存。细则见 `references/lceda-cli.md`，JS 模板在 `templates/lceda/`。
- **轨 A KiCad 10 + SKiDL**（其次）：`circuit.py` 代码生成原理图，全离线、CI 无头、文件可 diff。KiCad 瘦身装（只装本体+symbols+footprints，跳过 3D 包，实测 456MB），方法见各 INSTALL。

两轨出口汇合：导出网表/BOM → eflow 对账门禁；仿真永远在外部（Wokwi/ngspice/主机单测）。

## eflow —— 统一 CLI

skill 的全部工具入口熔成一个零依赖 Rust 单二进制 `eflow`（`tools/`，22 项测试）：

```text
eflow doctor            工具链自检 + 路线降级结论
eflow init <dir>        新项目脚手架
eflow all               项目感知一键全流程门禁链
eflow erc / drc         ERC/DRC 门禁（无参读 eflow.toml）
eflow check <子命令>     bom/mem/stack/dfm/waivers/netlist/intent 核查
eflow tool              工具链入口清单（18 入口发现状态）
eflow setup <工具|all>   工具本体一键安装配方（--yes 才执行）
eflow help [命令]        帮助；敲错命令有模糊建议
eflow <工具入口> ...     透传：lceda/kicad/route/cc/flash/pio/idf/wokwi/...
```

只熔入口不熔本体：工具缺失时给安装提示并降级，不装死。构建与三平台打包见 `tools/README.md`、`tools/build-release.sh`（Linux musl 静态 / Windows exe 已实测产出，macOS 需原生编译）。

## 核心原则

- **单一事实源**：`circuit.py` + `pinmap.json`；`pins.h`、Wokwi `diagram.json`、BOM 由脚本生成，禁止手改生成物
- **每段机器门禁**：ERC/DRC、ngspice 断言、编译退出码、Wokwi 场景断言；skip 永远不算 pass
- **意图审计**：画图前写 `intent.csv`，导出网表后机械比对——ERC/DRC 查规则不查意图
- **降级诚实**：`full/no-autoroute/no-firmware-sim/schematic-only/design-only` 五档路线，每档明说禁止宣称什么
- **人工门禁**：选型库存、封装对数据手册、布局渲染审查、下单付款必须人确认
- **豁免留痕**：禁止消警报式 PWR_FLAG/No-ERC 与放宽 DRC，豁免逐条记 `waivers.md` 并对账

社区开源 PCB/schematic agent skill 的精华提炼与取舍（方法论，带出处）见 `references/community-essence.md`。

## 目录

- `SKILL.md` — 流程、门禁、降级表、环境配置（agent 入口）
- `INSTALL_windows.md` / `INSTALL_macos.md` / `INSTALL_ubuntu.md` — 三平台安装清单（含 KiCad 瘦身装）
- `tools/` — eflow 及旧四二进制源码（Rust 零依赖，`cargo build --release --offline`）
- `templates/` — circuit.py / gates.json / wokwi.toml / 设计简报 / 电路块 / 嘉立创 JS / CI 等模板
- `references/` — 工具链速查、设计规则、代码质量、DFM/DFT、嘉立创 CLI、design-lint、社区精华
- `scripts/` — 三平台环境配置脚本（幂等，支持 dry-run）
- `examples/esp32s3-blinky/` — 生成器示例

Python 只保留工具自身的接口面：SKiDL 的 circuit.py、KiCad pcbnew 放置脚本、idf.py。

## 状态

已验证：eflow 全命令与 22 项测试；一块 STM32 毕设板全流程实跑（SKiDL 原理图 ERC 0 错误、intent 8/8、FreeRouting 布线 DRC 0/0、固件交叉编译、主机测试全过，`eflow all` 8/8）。
未验证：嘉立创轨尚未在真实客户端端到端跑通；Windows/macOS 真机全链待验；仿真通过 ≠ 实物可用，打样验证不可跳。
