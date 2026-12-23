# Windows 工具链安装清单（按顺序装）

装完先跑环境配置脚本（写环境变量/PATH/目录，幂等），新开终端再自检，route 应为 `full`：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\setup_windows.ps1
tools\target\release\check-toolchain.exe
```

路径约定先行：项目放 `C:\dev\<project>`（纯 ASCII、短路径、避开 OneDrive），全程开 `PYTHONUTF8=1`。环境配置的完整说明（变量表、两个 Python、安装形态）在 SKILL.md「Windows 环境配置」一节。

## 1. KiCad 10（钉版本，不要装 11）

- 官网下载 Windows 安装器，默认路径 `C:\Program Files\KiCad\10.0\`。
- 把 `C:\Program Files\KiCad\10.0\bin` 加进用户 PATH（kicad-cli 默认不在 PATH）。
- 设环境变量（用户级）：
  - `KICAD10_SYMBOL_DIR=C:\Program Files\KiCad\10.0\share\kicad\symbols`
  - `KICAD10_FOOTPRINT_DIR=C:\Program Files\KiCad\10.0\share\kicad\footprints`
- 验证：`kicad-cli version`；`"C:\Program Files\KiCad\10.0\bin\python.exe" -c "import pcbnew; print('pcbnew ok')"`
- 注意：pcbnew 只能用 KiCad 自带 Python；系统 Python 里 import 必挂，这是正常现象不是装坏了。
- **瘦身装**：安装器组件页取消勾选 3D Models（packages3d）与 Demos，只留本体+Symbols+Footprints；全量数 GB，瘦身后 <1GB，ERC/DRC/Gerber 不受影响。已全量装的可删 `share\kicad\3dmodels` 目录瘦身（只丢 3D 预览）。

## 2. 系统 Python 包（SKiDL 等）

```powershell
pip install skidl easyeda2kicad platformio
```

- 验证：`python -c "from skidl import Part; print(Part('Device','R').name)"`（能解析说明符号库路径对了）。
- PlatformIO 防 MAX_PATH：设 `PLATFORMIO_CORE_DIR=C:\pio`，或开启 Windows 长路径支持（管理员 PowerShell 设注册表 `LongPathsEnabled=1` 后重启）。

## 3. ESP-IDF（做 ESP32 才需要；只做 STM32 可跳过）

- 用官方安装器 / EIM（6.0 起 Windows Installer 弃用，改 EIM 安装管理器）。
- 安装路径短、无空格、无中文（官方限制：路径 ≤90 字符）。
- 验证：在 ESP-IDF PowerShell 环境里 `idf.py --version`。

## 4. Wokwi CLI

```powershell
iwr https://wokwi.com/ci/install.ps1 -useb | iex
```

- 到 wokwi.com/dashboard/ci 建 token，设用户环境变量 `WOKWI_CLI_TOKEN`（只进环境变量，绝不写进仓库/聊天）。
- 验证：`wokwi-cli --version`。

## 5. FreeRouting（下 MSI 版，不要裸 jar）

- GitHub freerouting/freerouting Releases 下 Windows MSI，内含 Java 运行时。
- 裸 jar 版 2.4.1+ 要求 Java 25+，自己装 Java 是自找麻烦。
- 验证：`freerouting --help` 或自检脚本能找到 `freerouting.exe`。

## 6. ngspice

- SourceForge 下 Windows 版，批处理用 `ngspice_con.exe`，把其 `bin` 加 PATH。
- 验证：`ngspice_con --version`（或自检脚本 found）。

## 7. Rust 工具（本 skill 的胶水，单二进制）

```powershell
# 装 rustup 后:
cd tools
cargo build --release --offline
cargo test --offline
```

产物 `tools\target\release\check-toolchain.exe` / `gen-pins.exe` / `pipeline.exe`，建议加进 PATH。零外部依赖，离线可构建；交叉编译出全平台包见 `tools/README.md`。

## 8. 可选（WSL2 沙箱，低频仿真）

- Renode（STM32 深度外设测试）：Windows 本体有安装器，但 Robot 测试需 Cygwin，建议 WSL2 里装 Linux 版。
- openEMS / gerber2ems（走线 S 参数）、Gmsh + Elmer（热仿真）：WSL2 里装，文件与 Windows 项目目录互通。
- 固件烧录/串口/USB 调试不要进 WSL2，USB 直通是坑。

## 装完自检

```powershell
tools\target\release\check-toolchain.exe
```

route 不是 `full` 时，看每项 MISS 后面的 `->` 提示补装；补齐前按 SKILL.md 降级表限制可宣称范围。
