# 工具链细节与 Windows 坑

## KiCad 自动化三条面（按任务选，不要混用）

- **kicad-cli（无头，主力）**：ERC、DRC、网表/BOM/Gerber/钻孔/坐标/STEP 导出、PCB 渲染 PNG。门禁命令：
  - `kicad-cli sch erc --exit-code-violations board.kicad_sch`
  - `kicad-cli pcb drc --schematic-parity --exit-code-violations board.kicad_pcb`
  - `kicad-cli pcb export gerbers -o fab/ board.kicad_pcb`（另加 `export drill`、`export pos`）
  - `kicad-cli sch export netlist --format spice -o sim/board.cir board.kicad_sch`
  - 旗标随版本微调，以本机 `kicad-cli <cmd> --help` 为准，不背命令。
- **pcbnew Python（KiCad 自带解释器）**：脚本放置、板框、导出 DSN / 导入 SES（注意 kicad-cli 不做 DSN/SES 转换，这步走 pcbnew 的 `ExportSpecctraDSN` / `ImportSpecctraSES`）。坐标是内部单位（纳米），换算别忘。SWIG 接口 KiCad 11 删除，所以脚本尽量薄：放置坐标逻辑放普通 Python 数据文件，pcbnew 只做执行。
- **文件级解析**：`.kicad_sch` / `.kicad_pcb` 是 S 表达式文本，可解析做对账（网表 vs pinmap、BOM 提取），但不要手写生成整张原理图——生成归 SKiDL，解析只做校验。

## SKiDL 要点

- `pip install skidl`，符号库靠 `KICAD10_SYMBOL_DIR`（或 `KICAD_SYMBOL_DIR`）定位；报 "No libraries found" 先查这个变量指的目录真实存在。
- 器件声明带 footprint 与 LCSC 编号属性，BOM 从同一份描述出，不另维护表格。
- `ERC()` 查未连接引脚/驱动冲突；它不知道你的设计意图，电源域、strap 电平这类要靠 design-rules 清单人工过。
- 生成物：网表 `.net`、可编辑 `.kicad_sch`、SVG 预览。原理图自动布局可读性有限，交付审查以网表对账 + ERC 为准，图面整理是可选人工活。

## FreeRouting 无头布线

```powershell
freerouting -de pcb\board.dsn -do pcb\board.ses --gui.enabled=false
```

- GND/VCC 等平面网络用 `--router.autorouter.ignore_net_classes=GND` 一类参数跳过，靠铺铜连接。
- 布通率差先改放置（器件太密、连接器朝向、过孔扇出空间），不要先放宽规则。
- DSN 里只有网络类间距，KiCad 自定义规则（.kicad_dru）会丢；关键规则在 FreeRouting 侧用 .rules 或参数补。

## Wokwi 要点

- `wokwi.toml` 指固件产物（PlatformIO: `.pio/build/<env>/firmware.bin` + `.elf`；ESP-IDF: `build/flasher_args.json`），`diagram.json` 由 gen-pins 生成。
- `$serialMonitor` 连线是无头断言前提，生成器自动补；场景 YAML 用 wait-serial / set-control 做断言，`--expect-text` / `--fail-text` 做冒烟。
- 边界：蓝牙不仿真、CPU 频率受限（重计算慢于实物）、只仿已建模器件、Wi-Fi 走公共网关（别在仿真里放真实凭据）。仿真过 ≠ 时序/功耗/射频过。

## ngspice 要点

- `ngspice_con -b -o run.log circuit.cir`，`.meas` 输出断言量，pipeline 查日志或退出码。
- 地节点是 `0` 不是 `GND`（除非自己定义）；`M` 是毫，兆欧写 `meg`。
- 厂商模型先查兼容模式（PSpice/LTspice 语法用 `.spiceinit` 的 ngbehavior）；加密模型跑不了，换行为模型并标注。

## Windows 通用坑

- 路径：中文/空格/超长是三连坑。项目 `C:\dev\`，`PLATFORMIO_CORE_DIR=C:\pio`，ESP-IDF 路径 ≤90 字符。
- 杀毒与 OneDrive 会锁 build 目录造成 Access denied / 编译奇慢：项目目录加杀毒排除、避开同步目录。
- 编码：`PYTHONUTF8=1`；脚本 subprocess 一律 `encoding="utf-8", errors="replace"`。
- 串口占用：烧录前关串口监视器；COM 口号以设备管理器为准，不写死在脚本里。
