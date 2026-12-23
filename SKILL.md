---
name: embedded_dev_flow
description: Agent-driven embedded development full flow on native Windows/macOS/Ubuntu — SKiDL circuit-as-code schematic, KiCad ERC/DRC/Gerber, PlatformIO/ESP-IDF firmware, Wokwi CLI simulation tests, ngspice analog checks, FreeRouting autorouting, LCSC parts via easyeda2kicad. Single source of truth, machine-checkable gates per stage, toolchain auto-degradation. Use for 嵌入式全流程, 原理图编写, PCB绘制, SKiDL, KiCad脚本, Wokwi仿真, 自动布线, FreeRouting, 打样文件, ESP32/STM32 板子从原理图到 Gerber.
---

# 嵌入式全流程开发（原理图 → 程序 → 仿真 → PCB → PCB 仿真）

路线钉死：**原生 Windows/macOS/Ubuntu + KiCad 10 + SKiDL**，三平台同工具链、只换安装形态（见各 INSTALL 与环境配置节）。Zener/pcb 的 Windows 支持是实验性的，不做地基；tscircuit 器件库与 KiCad 导出不稳，只作备选；WSL2 仅作 Windows 上 Renode / openEMS / Elmer 等重型仿真的可选沙箱，固件编译、烧录、串口留在原生系统。

适用范围：2–4 层 MCU 板（ESP32 家族、STM32、RP2040 一类），低速数字 + 常规电源/模拟。高速 DDR、射频功放、安规隔离电源不在承诺内——这类板子本 skill 只能做流程骨架，关键设计必须由人主导。

## 不可违反的原则

- **单一事实源。** 电路只写一处：`circuit.py`（SKiDL）+ `pinmap.json`（引脚分配）。固件的 `pins.h`、Wokwi 的 `diagram.json`、BOM 全部由脚本生成，禁止手改生成物。原理图改了引脚而固件/仿真停在旧版，是全流程第一翻车点。
- **每段出口有机器门禁。** ERC/DRC 退出码、ngspice `.meas` 断言、固件编译退出码、Wokwi 场景串口断言、未连接网络数 = 0。没有门禁的阶段不算完成，只能算"写了"。
- **先查工具链，自动降级。** 动手前跑 `eflow doctor`（旧名 check-toolchain 兼容），按结果定路线与可宣称范围（见下表），不靠人工判断、不猜工具在不在。
- **结论只说到证据为止。** 仿真通过 ≠ 实物能工作。报告必须分开写：门禁实际验了什么、没验什么（电源完整性、EMC、温升、器件真实库存与批次、焊接工艺默认都没验）。
- **人工门禁不许跳。** 器件选型与库存、封装引脚对数据手册核对、布局渲染图审查、下单付款，四处必须人确认。Agent 可以备好材料和结论，不许替人点头。
- **豁免要留痕。** 禁止用 PWR_FLAG/No-ERC 标记消 ERC 警报、禁止放宽 DRC 规则硬过；每处豁免在 `waivers.md` 写明位置/规则/理由/批准人，`flow-check waivers` 做数量对账（见 `references/code-quality.md`）。
- **版本钉死。** KiCad 钉 10.x（pcbnew SWIG 接口 11 删除、IPC 无头模式 11 才有）；SKiDL、FreeRouting、PlatformIO 平台包版本记录在项目 README，升级后重跑全部门禁。

## 工具链降级表（check-toolchain 输出 route）

| route | 条件 | 允许宣称 | 禁止宣称 |
|---|---|---|---|
| `full` | kicad-cli + SKiDL + FreeRouting + pio/idf + wokwi-cli 齐全 | 全流程门禁结果 | 实物可用（仍需打样验证） |
| `no-autoroute` | 缺 FreeRouting | 原理图/固件/仿真门禁；PCB 只到放置+DRC 框架 | 已布线、Gerber 可打样 |
| `no-firmware-sim` | 缺 wokwi-cli 或无 token | 编译通过、静态检查 | 固件行为已验证 |
| `schematic-only` | 只有 SKiDL（±kicad-cli） | 网表/ERC 结果 | PCB、固件、仿真任何结论 |
| `design-only` | 工具基本缺失 | 方案、代码、模板已写好待验证 | 任何"已验证/已跑通" |

ngspice 缺失时模拟子电路降级为手算 + 数据手册典型值核对，并在报告里明说未仿真。Renode/openEMS/Elmer 永远是可选增强，缺失不降级主线。

## 精华原则（社区开源 skill 提炼，来源与取舍见 references/community-essence.md）

1. **Netlist-first**：改完原理图必导出网表断言，不信画布、不信 API 的 ok。
2. **No-Guess Pin**：引脚/封装/脚序只来自 datasheet 或库读回，查不到停下问。
3. **Spec Review Gate**：画图前填 `templates/design-brief.md`，硬/软约束分开，关键歧义先问清。
4. **对抗性审查**：每段结束只读复核，重推关键数字不读报告，终止条件先写明。
5. **先验工具**：坐标变换用已知不对称对象校准；产物核对时间戳/哈希，防检查器测旧文件。
6. **视觉反馈环**：放置布线后必渲染必看图，永不盲放盲布。
7. **电路块复用**：成熟拓扑沉淀为块（`templates/blocks/`），只重绑端口+黄金网表对账。
8. **证据标注**：结论标 datasheet-backed/计算/估算/实测，价格标 VERIFIED/ESTIMATE。
9. **三原则前置**：性价比（扣库存）、好装配（手焊可达）、免费打样包络从草图起。
10. **独立验证**：Gerber 独立解析核对、原理图网表==PCB 网表 diff、DRC 规则不动。

11. **意图审计**：画图前写 intent.csv（ref,pin,expected_net），导出后 `flow-check intent` 机械比对——ERC/DRC 查规则不查意图。
12. **仿真断言**：ngspice/Wokwi 门禁断言测量值，退出码 0 不算过。
13. **事务纪律**：改前 checkpoint 快照、验证失败自动回滚、已有铜默认保留；写盘守卫（锁文件/git 未提交拒绝/备份/写后报告）。
14. **DRC 熔断**：违规集合连续两次未缩小即停下回滚上报，防死循环；门禁比集合不比计数。
15. **权限分级**：读/写/导出分权，写需显式确认+工程作用域；阶段推进先重跑门禁，现场 hash 不一致先复检。
16. **Design-lint**：DRC 之外过 `references/design-lint.md` 工程常识清单；证据六级标注，没跑写 unverified。

拒绝：自动下单支付、自动批准权限、GUI 兜底画板、猜 API/引脚、放宽规则过关、宣称合规。

## 双轨 EDA 后端（嘉立创优先 / KiCad 其次）

原理图与 PCB 有两条可互换的后端，**同一块板只许一轨为事实源**，另一轨只做导出核对，禁止双写：

- **轨 B 嘉立创EDA专业版 CLI**（**默认/最高优先级**，Jian 2026-12-22 定）：国内元器件库与立创库存原生一体，选型即库存、打样链路最短；`lceda-pro` 桌面客户端 V4.1.70+ 内置，在线版不支持。
  模型用 `invoke --code-file` 执行 JS 调扩展 API，直接在嘉立创里画原理图/PCB、用内置极速引擎自动布线。API 签名用 `lceda-pro doc api` 现查不许猜；会话纪律（自己开的 `--destroy`、绝不关用户会话）、Source 类优先、异步等待接口等细则见 `references/lceda-cli.md`，JS 模板在 `templates/lceda/`。
- **轨 A KiCad + SKiDL**（其次，嘉立创不可用/需全离线 CI/文件 diff 时）：circuit.py 代码生成，全离线、CI 无头、文件可 diff。**KiCad 瘦身装（默认）**：只装本体+symbols+footprints，跳过 packages3d/doc/demos——全量 5.9–6.3GB，瘦身实测 456MB，ERC/DRC/Gerber 不受影响（只丢 3D 预览模型）。Ubuntu 命令与已装瘦身/依赖冲突处理见 `INSTALL_ubuntu.md` §1；`eflow setup kicad --yes` 配方已按瘦身写。需要 STEP/3D 时再单独补 packages3d。

轨 B 出口与轨 A 汇合：导出网表（Protel2）→ `flow-check netlist` 对账 pinmap；导出 BOM → `flow-check bom`；截图作人工门禁材料。**仿真永远在外部**（Wokwi/ngspice/主机单测），不依赖 EDA 轨。lceda-pro 缺失时降级轨 A KiCad（瘦身装），不阻塞流程；两轨都缺才 design-only。

## 五段流水线

项目布局（模板见 `templates/`，示例见 `examples/esp32s3-blinky/`）：

```text
project/
  circuit.py          # SKiDL 电路, 唯一事实源之一
  pinmap.json         # 引脚分配, 唯一事实源之二
  firmware/           # PlatformIO 或 ESP-IDF 工程, pins.h 由脚本生成
  sim/                # wokwi.toml, diagram.json(生成), scenarios/*.yaml, spice/*.cir
  pcb/                # .kicad_pcb, 放置脚本, DSN/SES, fab/ 打样输出
  gates.json          # 门禁清单, pipeline 执行
  waivers.md          # ERC/DRC 豁免记录, flow-check 对账
```

### 段 1 原理图（SKiDL → KiCad）

1. 选型先行：每个器件定 LCSC 编号（嘉立创贴片优先基础库），`easyeda2kicad --full --lcsc_id=Cxxxx` 拉符号+封装+3D 到项目库。无 LCSC 号的器件要在 BOM 里标注来源与替代料。
2. `circuit.py` 用 SKiDL 声明器件与网络，`ERC()` 后 `generate_netlist()`，并生成可编辑 `.kicad_sch` 供人审查。去耦、复位、BOOT strap、晶振负载电容、USB 差分对等按 `references/design-rules.md` 逐项过。
3. 门禁 G1：SKiDL ERC 无 error；`kicad-cli sch erc --exit-code-violations` 通过；网表与 pinmap.json 引脚逐项对账（`gen-pins --check`）。

### 段 2 程序（PlatformIO / ESP-IDF / 裸机 CMake）

1. `gen-pins` 从 pinmap.json 生成 `firmware/include/pins.h`（或 ESP-IDF 的 `board_pins.h`），固件只 include 生成物，不许手写 GPIO 号散落在代码里。
2. ESP32 家族优先 ESP-IDF（`idf.py build`），跨芯片/Arduino 生态用 PlatformIO（`pio run`），STM32 裸机用 arm-none-eabi-gcc + CMake，避开 Keil GUI 工程。
3. 门禁 G3：干净编译通过（删 build 目录重编一次），警告旗 `-Wall -Wextra -Wconversion -Wshadow -Wformat=2 -Wundef` + `-Werror`；静态分析 `pio check`（cppcheck+clang-tidy）或 clang-tidy/cppcheck 直跑（模板 `templates/.clang-tidy`）；circuit.py 过 ruff。细节见 `references/code-quality.md`。
4. 门禁 G3-mem：`-fstack-usage` + `flow-check stack` 查栈帧，size 输出 + `flow-check mem` 对账 Flash/RAM 预算（默认 90% 上限）。

### 段 3 仿真测试（Wokwi 为主，ngspice 管模拟）

1. `gen-pins` 同步生成 `sim/diagram.json`（器件与连线来自 pinmap 的 wokwi 映射），`wokwi.toml` 指向编译产物，场景 YAML 写断言：等串口关键行、按键/传感器激励、查 LED/输出状态。
2. 门禁 G4：`wokwi-cli . --scenario sim/scenarios/smoke.yaml --timeout 30000` 退出码 0。需要 token（`WOKWI_CLI_TOKEN` 环境变量，绝不写进仓库）。
3. 模拟子电路（电源、滤波、采样前端）单独抽 SPICE 网表，`ngspice -b` + `.meas` 断言纹波/截止频率/建立时间，门禁 G2。厂商加密模型跑不了 ngspice 时，换行为模型并在报告标注模型等级。
4. 主机单元测试（与 Wokwi 并行）：纯逻辑模块 Unity/CMock/Ceedling 主机测，带 ASan/UBSan，骨架 `templates/host-test/`；分工为主机测逻辑、Wokwi/Renode 测外设、真机测时序电气，报告分开写。
5. Wokwi 覆盖不到的（蓝牙、真实时序、模拟前端）明说未验；STM32 深度外设测试可选 Renode（macOS 原生，Windows 走 WSL2，见 INSTALL）。

### 段 4 PCB 绘制（脚本放置 + FreeRouting）

1. 网表导入 KiCad PCB；板框、安装孔、连接器位置先定（机械约束来自外壳/接口，人确认）。
2. 放置用脚本按规则摆：连接器靠边、去耦贴电源引脚、晶振贴 MCU 且下方禁布、开关电源环路最小、模拟/数字分区。放置脚本必须用 **KiCad 自带 Python** 跑（系统 Python 导不了 pcbnew），脚本自带重执行逻辑。
3. `kicad-cli pcb render` 出 PNG，Agent 看图迭代放置；渲染图同时是人工门禁材料。
4. 布线：导出 DSN → FreeRouting 无头布线（MSI 版自带运行时，命令见 `references/toolchain-windows.md`）→ 导回 SES → 铺铜（GND 平面）→ DRC。
5. 门禁 G5：`kicad-cli pcb drc --schematic-parity --exit-code-violations` 通过且未连接网络 = 0。布不通先改放置，不许靠放宽线宽/间距规则硬过 DRC；规则按嘉立创工艺能力设（见 design-rules）。

### 段 5 PCB 仿真与打样输出

1. 常规板：ERC/DRC + ngspice 已覆盖主要风险；阻抗控制线（USB/以太网）用叠层计算核对线宽间距，记录计算输入。
2. 可选增强（WSL2）：gerber2ems + openEMS 算关键走线 S 参数/阻抗；Gmsh + Elmer 算热。做了才写结论，没做明说未做。
3. 门禁 G6 打样清单：Gerber 全层 + 钻孔、BOM（含 LCSC 编号）、坐标文件 CPL、板厚/层数/表面处理写明；`kicad-cli pcb export gerbers/drill/pos` 一次出齐并打包，文件名带版本日期。机器预检先行：`flow-check bom pcb/fab/bom.csv`（编号/替代料/位号唯一）+ `flow-check dfm pcb/board.kicad_pcb`（板框/光学点/测试点/最小线宽钻孔），再按 `references/dfm-dft-checklist.md` 人审；DRC 规则按目标板厂实际能力设并写进 .kicad_dru，不用 KiCad 默认值。
4. 人工门禁 G7：封装引脚 vs 数据手册逐个核对（尤其二极管/三极管/连接器方向）、渲染图审查、BOM 库存复查，然后才许下单。

## Windows 环境配置（本 skill 的运行地基，先配再干活）

安装顺序与下载入口见 `INSTALL_windows.md`；装完跑 `scripts/setup_windows.ps1` 一键写环境变量/PATH/目录（幂等、只写用户级、支持 `-DryRun` 预览），再跑 `check-toolchain` 验证 route。

### 目录约定

- 项目放 `C:\dev\<project>`：纯 ASCII、短路径。路径三忌——中文、空格、过长——是 ESP-IDF/PlatformIO/KiCad 脚本的共同翻车源。
- `C:\pio` 作 PlatformIO 数据目录（避 260 字符 MAX_PATH）；或管理员开启 Windows 长路径支持（注册表 `LongPathsEnabled=1` 后重启），二选一，短路径兜底优先。
- 避开 OneDrive 同步目录与杀毒实时扫描目录：会锁 build 产物、拖慢编译、偶发 Access denied。项目目录加杀毒排除。
- ESP-IDF 安装路径 ≤90 字符、无空格无中文（官方限制）。

### 环境变量（用户级，setup_windows.ps1 自动写）

| 变量 | 值 | 用途 |
|---|---|---|
| `KICAD10_SYMBOL_DIR` | `C:\Program Files\KiCad\10.0\share\kicad\symbols` | SKiDL 解析符号库，缺了报 No libraries found |
| `KICAD10_FOOTPRINT_DIR` | `C:\Program Files\KiCad\10.0\share\kicad\footprints` | SKiDL/放置脚本找封装 |
| `KICAD_PYTHON` | `C:\Program Files\KiCad\10.0\bin\python.exe` | pcbnew 放置脚本的重执行目标 |
| `PYTHONUTF8` | `1` | 控制台与脚本统一 UTF-8，不依赖 GBK |
| `PLATFORMIO_CORE_DIR` | `C:\pio` | PlatformIO 包与工具链短路径 |
| `WOKWI_CLI_TOKEN` | （用户自设，脚本只查存在不读值） | Wokwi CI 仿真；只进环境变量，绝不进仓库/聊天 |
| `FREEROUTING_EXE` / `FREEROUTING_JAR` | （可选覆盖） | FreeRouting 非标准安装位置时指路；jar 版需 Java 25+ |

PATH 追加 `C:\Program Files\KiCad\10.0\bin`（kicad-cli 默认不在 PATH）；即便加了，脚本仍解析完整路径兜底，不假设命令能直接敲。改完环境变量必须新开终端才生效。

### 两个 Python（最容易混的一条）

- **系统 Python**：装 SKiDL、easyeda2kicad、PlatformIO，跑 circuit.py 与全部胶水脚本。
- **KiCad 自带 Python**（`KICAD_PYTHON`）：只有它能 `import pcbnew`。放置/DSN/SES 脚本若在系统 Python 里 import 失败，自动用 `KICAD_PYTHON` 重执行自己，不报错给用户当谜题。
- 本 skill 自己的胶水工具全用 **Rust**（`tools/`，零外部依赖、单二进制）：`check-toolchain` / `gen-pins` / `pipeline`，同一份源码 Windows/Linux/macOS 编译，`cargo build --release --offline` 可复现，不在目标机伺候 Python 环境。命令一律参数数组传递，不拼 shell 字符串；PowerShell 只用于 setup_windows.ps1 这类本机配置。
- Python 只剩工具自身的接口面：SKiDL 的 `circuit.py`、KiCad pcbnew 放置脚本、PlatformIO/ESP-IDF 的 `idf.py`——这些是工具的语言，不是本 skill 的胶水，不改写也不假装能改写。

### 工具安装形态（下错形态是常见坑）

- KiCad 钉 **10.x** 官方安装器（11 删除 pcbnew SWIG、IPC 无头模式未到）。
- FreeRouting 下 **Windows MSI 版**（自带 Java 运行时），不要裸 jar（2.4.1+ 要求 Java 25+）。
- Wokwi CLI 用官方 PowerShell 脚本装（`iwr https://wokwi.com/ci/install.ps1 -useb | iex`），装到 `%USERPROFILE%\.wokwi\bin`。
- ESP-IDF 用官方安装器/EIM（6.0 起旧 Windows Installer 弃用）；ngspice 批处理用 `ngspice_con.exe` 不是 GUI 版。
- Renode/openEMS/Elmer 放 WSL2 沙箱；固件烧录、串口、USB 调试留原生 Windows（WSL2 USB 直通是坑）。烧录前关串口监视器，COM 口号以设备管理器为准不写死。

细节与命令速查见 `references/toolchain-windows.md`。

## macOS 环境配置（同工具链，Homebrew 形态）

安装清单见 `INSTALL_macos.md`；装完跑 `scripts/setup_macos.sh` 写 `~/.zprofile`（幂等整块替换，支持 `--dry-run`），再跑 `check-toolchain` 验证 route。与 Windows 的差异只有安装形态与路径，流程、门禁、降级表完全一致：

- KiCad 10 universal 包 `brew install --cask kicad`，kicad-cli 自动进 PATH；bundle 路径 `Contents/MacOS/kicad-cli`，库在 `Contents/SharedSupport/{symbols,footprints}`，自带 Python 在 `Contents/Frameworks/Python.framework/Versions/Current/bin/python3`（`KICAD_PYTHON` 指向它）。
- 系统 Python 是 externally-managed，SKiDL/easyeda2kicad/PlatformIO 用 **pipx** 装，不用 pip 直装。
- ESP-IDF 用 EIM（`brew tap espressif/eim && brew install eim`），5.0+ 原生 arm64 无需 Rosetta；每开终端 source export.sh。
- Wokwi CLI 官方 sh 脚本自动选 arm64/x64；ngspice 是本名（无 ngspice_con 之分，gates.json 统一写 `ngspice`，pipeline 跨平台别名解析，`python`/`python3` 同理）。
- FreeRouting 用 macOS 安装器或 Temurin Java + jar；brew openjdk 不在系统 java 路径，找不到 Java 时指 `/opt/homebrew/opt/openjdk/bin/java` 或设 JAVA_HOME。
- Renode 在 mac 上原生可用（`brew install renode/tap/renode`，需 dotnet≥10），不用 WSL2/Cygwin 沙箱。
- 没有 MAX_PATH/GBK/OneDrive 三件套；串口用 `/dev/cu.*` 不用 `/dev/tty.*`；CP210x 驱动内置、CH340 装 WCH 驱动；下载二进制被 Gatekeeper 隔离时 `xattr -dr com.apple.quarantine`（仅限确认来源的文件）。
- Rust 工具同源码编译，universal 包用 lipo 合并 aarch64/x86_64 两个 target。

## Ubuntu 环境配置（同工具链，apt + PPA 形态）

安装清单见 `INSTALL_ubuntu.md`；装完跑 `scripts/setup_ubuntu.sh` 写 `~/.profile` 并查串口组。差异只有安装形态与路径，流程/门禁/降级表一致：

- **KiCad 必须走官方 PPA** `ppa:kicad/kicad-10.0-releases`：Ubuntu 自带仓库是 6/7/9 旧版，打不开 KiCad 10 文件。PPA 版 kicad-cli 在 `/usr/bin`、库在 `/usr/share/kicad/{symbols,footprints}`，pcbnew 装进系统 python3——Linux 没有「两个 Python」问题。
- SKiDL/easyeda2kicad/PlatformIO/ruff 用 **pipx**（PEP 668 externally-managed，pip 直装被拦）。
- ESP-IDF 用 EIM 官方 APT 源（签名 key + deb822 源），`apt install eim-cli` 后 `eim install`。
- ngspice/cppcheck/clang-tidy/clang-format 直接 apt 装；Renode/openEMS/Elmer 在 Linux 原生跑，不用沙箱。
- 串口三坑：用户加 `dialout` 组（注销重登）；brltty 抢 CH340（不用就卸载）；ModemManager 抢串口（禁用或 udev 忽略规则）。脚本用 `/dev/serial/by-id/` 稳定名，不写死 ttyUSB 编号。
- Rust 工具同源码编译；发静态包用 musl target。

## 报告格式

每块板交付时按四格写：**门禁结果**（G1–G6 逐项 pass/fail/未跑及原因）、**人工确认项**（G7 清单状态）、**未覆盖面**（仿真没验的、模型等级、库存时效）、**打样文件**（路径、版本、层数工艺）。禁止用"全流程跑通"概括未跑的门禁。
