# INSTALL_macos — macOS 工具链安装清单（Apple Silicon / Intel 通用）

与 Windows 同一套工具链，安装形态换成 Homebrew。顺序即依赖顺序；每步有验证命令。装完跑 `scripts/setup_macos.sh` 写环境变量，新开终端跑 `check-toolchain`，route 应为 `full`。

## 0. 地基

```bash
xcode-select --install          # clang/make/git
# Homebrew 见 brew.sh; Apple Silicon 装到 /opt/homebrew, Intel 到 /usr/local
brew --version
```

## 1. KiCad 10（钉版本，理由同 Windows：pcbnew SWIG 在 11 删除）

```bash
brew install --cask kicad       # universal 包, kicad-cli 自动链接进 brew bin
kicad-cli version
ls /Applications/KiCad/KiCad.app/Contents/SharedSupport/symbols | head
# 瘦身: brew cask 是整包无法选组件; 装后可删 SharedSupport/3dmodels 瘦身(只丢3D预览, ERC/DRC/Gerber不受影响)
```

- KiCad 自带 Python：`/Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/Current/bin/python3`，只有它能 `import pcbnew`。
- 手动 DMG 安装也行，但 kicad-cli 不进 PATH，靠 check-toolchain 解析 bundle 路径。

## 2. 系统 Python 包（SKiDL 等）

macOS 的 Python 是 externally-managed，pip 直装会被拦，用 pipx：

```bash
brew install python@3.12 pipx
pipx install skidl
pipx install easyeda2kicad
pipx install platformio
```

## 3. ESP-IDF（EIM）

```bash
brew install libgcrypt glib pixman sdl2 libslirp dfu-util cmake python
brew tap espressif/eim
brew install eim
eim install                     # 或 eim install -i v6.0.1 指定版本
. $HOME/.espressif/esp-idf-v6.0/export.sh   # 每开新终端 source 一次(路径以实际版本为准)
idf.py --version
```

ESP-IDF 5.0+ 工具链原生 arm64，无需 Rosetta。项目路径仍避空格（ESP-IDF 限制与平台无关）。

## 4. Wokwi CLI

```bash
curl -L https://wokwi.com/ci/install.sh | sh   # 自动选 arm64/x64, 装到 ~/.wokwi/bin
wokwi-cli --version
# token: wokwi.com/dashboard/ci 建, export WOKWI_CLI_TOKEN=<token> 写 ~/.zprofile, 不进仓库
```

## 5. FreeRouting + Java

```bash
brew install --cask temurin     # Java 21+(新版 FreeRouting 要 25, 以其 release 说明为准)
# FreeRouting 下官方 macOS 安装器; 或下 jar 后:
java -jar freerouting.jar -de board.dsn -do board.ses
```

坑：brew 装的 openjdk 不在系统 java 路径上，工具找不到 Java 时指 `/opt/homebrew/opt/openjdk/bin/java`（Intel 是 `/usr/local/opt/...`）或设 `JAVA_HOME`。

## 6. ngspice

```bash
brew install ngspice
ngspice --version               # 就是 ngspice 本名, 没有 Windows 的 ngspice_con 之分
```

gates.json 统一写 `ngspice`，pipeline 在 Windows 上自动别名到 `ngspice_con`。

## 7. Rust 工具（本 skill 的胶水）

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cd tools && cargo build --release --offline && cargo test --offline
```

产物 `tools/target/release/check-toolchain` 等三个二进制。发 universal 包：分别编 `aarch64-apple-darwin` 与 `x86_64-apple-darwin` 后 `lipo -create` 合并（见 tools/README.md）。

## 8. 可选：Renode（离线仿真，mac 上比 Windows 顺）

```bash
brew install renode/tap/renode  # 需 dotnet>=10; arm64 原生包
renode --version                # 不在 PATH 时: /Applications/Renode.app/Contents/MacOS/renode
```

不用 Cygwin/WSL2，Robot 测试直接跑。

## 9. 烧录/串口

- 串口设备 `/dev/cu.usbserial-*`、`/dev/cu.usbmodem*`（用 cu 不用 tty，tty 会阻塞等载波）。
- CP210x 驱动 macOS 13+ 内置；CH340/CH341 装 WCH 官方 mac 驱动。
- 下载的二进制被 Gatekeeper 隔离（"无法打开，因为无法验证开发者"）：`xattr -dr com.apple.quarantine <文件>`，只对自己确认来源的文件用。

## 环境配置脚本

```bash
bash scripts/setup_macos.sh --dry-run   # 先预览
bash scripts/setup_macos.sh             # 写 ~/.zprofile(幂等整块替换)
```
