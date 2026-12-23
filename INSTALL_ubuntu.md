# INSTALL_ubuntu — Ubuntu 工具链安装清单（22.04 / 24.04 / 26.04 LTS）

与 Windows/macOS 同一套工具链，安装形态换成 apt + PPA + pipx。装完跑 `scripts/setup_ubuntu.sh` 写环境变量，新开终端跑 `check-toolchain`，route 应为 `full`。

## 0. 地基

```bash
sudo apt update
sudo apt install -y build-essential git curl cmake ninja-build python3 python3-pip pipx
sudo usermod -aG dialout $USER   # 串口权限, 注销重登生效
```

## 1. KiCad 10（必须走 PPA，别用 Ubuntu 自带仓库）

Ubuntu 自带仓库的 KiCad 严重过期：24.04 是 7.0.11、22.04 是 6.0.2、26.04 是 9.0.8，都打不开 KiCad 10 的板子文件。官方 PPA 才是正路：

```bash
sudo add-apt-repository ppa:kicad/kicad-10.0-releases
sudo apt update
sudo apt install --no-install-recommends kicad kicad-symbols kicad-footprints   # 一开始就不装3D/doc/demos
kicad-cli version    # /usr/bin/kicad-cli, 默认在 PATH
ls /usr/share/kicad/symbols | head
python3 -c "import pcbnew; print(pcbnew.Version())"
```

### 瘦身装（默认，2026-12-22 实测）

KiCad 全量装 `/usr/share/kicad` 占 5.9–6.3GB，大头是 `kicad-packages3d`（3D 模型包）+ `kicad-doc-*` + `kicad-demos`。本流程只需要本体 + symbols + footprints：

- **新装（一开始就不装 3D）**：`kicad-packages3d` 只是 Suggests，apt 默认不装；但 `kicad-doc-en`/`kicad-demos` 是 Recommends 会被默认带上，所以必须加 `--no-install-recommends`，并显式写 symbols/footprints（跳过 Recommends 后 kicad-libraries 元包不会自动带）。上面命令即是，`eflow setup kicad --yes` 配方同此。
- **已全量装的瘦身**：`sudo apt-get remove -y kicad-packages3d kicad-doc-en kicad-demos`，实测 6.3GB → **456MB**，kicad-cli/ERC/DRC/Gerber 不受影响（3D 预览无模型，只影响 STEP/渲染）。
- 需要 3D/STEP 时再单独补装 `kicad-packages3d`，不默认带。
- 依赖冲突坑：若报 `libpoppler134 ... +hatch3 is to be installed` 类版本锁，先降级回官方版再装：`sudo apt-get install -y --allow-downgrades libpoppler134=<官方版> libpoppler-glib8t64=<官方版>`（版本号以报错信息为准）。

- Linux 上 pcbnew 装进**系统 Python**（`/usr/lib/kicad/lib/python3/dist-packages` 一类路径），没有「两个 Python」问题，放置脚本直接 `python3` 跑。
- 依赖冲突（occt-misc 版本对不上）时：`sudo apt-get -y autoremove --purge occt-misc` 后 `sudo apt -f install --install-recommends kicad`。
- Flatpak 版（Flathub 官方支持）也能装 KiCad 10，但沙箱路径与文件访问对 Agent 自动化不友好，只作备选。

## 2. 系统 Python 包（SKiDL 等）

Ubuntu 23.04+ 的 Python 是 externally-managed，pip 直装会被拦（PEP 668），用 pipx：

```bash
pipx ensurepath
pipx install skidl
pipx install easyeda2kicad
pipx install platformio
pipx install ruff
```

## 3. ESP-IDF（EIM 官方 APT 源）

```bash
sudo install -m 0755 -d /etc/apt/keyrings
sudo curl -fsSL https://dl.espressif.com/dl/eim/eim.gpg -o /etc/apt/keyrings/eim.gpg
sudo chmod 0644 /etc/apt/keyrings/eim.gpg
sudo curl -fsSL https://dl.espressif.com/dl/eim/eim.sources -o /etc/apt/sources.list.d/espressif.sources
sudo apt update && sudo apt install eim-cli   # 或 eim（GUI+CLI）
eim install                                   # 或 eim install -i v6.0.1
. $HOME/.espressif/esp-idf-v6.0/export.sh     # 每开终端 source, 路径以实际版本为准
idf.py --version
```

非 APT 方式装 EIM 时先补前置：`sudo apt install git cmake ninja-build python3 python3-pip python3-venv libffi-dev libssl-dev dfu-util libusb-1.0-0`。

## 4. Wokwi CLI

```bash
curl -L https://wokwi.com/ci/install.sh | sh   # 装到 ~/.wokwi/bin
wokwi-cli --version
# token: wokwi.com/dashboard/ci 建, export WOKWI_CLI_TOKEN=<token> 写 ~/.profile, 不进仓库
```

## 5. FreeRouting + Java

```bash
sudo apt install default-jre   # 或 openjdk-21-jre; 新版 FreeRouting 要求 Java 25 以其 release 为准
java -jar freerouting.jar -de board.dsn -do board.ses
# 或下官方 Linux 安装器, freerouting 命令进 PATH
```

## 6. ngspice 与代码质量工具

```bash
sudo apt install ngspice cppcheck clang-tidy clang-format
ngspice --version    # 本名, 无 ngspice_con 之分; gates.json 统一写 ngspice
gem install ceedling # 主机单测(需 ruby-full)
```

## 7. Rust 工具（本 skill 的胶水）

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cd tools && cargo build --release --offline && cargo test --offline
```

发静态包用 `x86_64-unknown-linux-musl` target，免 glibc 版本问题（见 tools/README.md）。

## 8. 可选：Renode / openEMS / Elmer（Linux 原生主场）

```bash
# Renode: 官方 linux-portable tar.gz 解压进 PATH, 需 dotnet>=10
# openEMS/Elmer: apt 或源码, PCB 仿真可选增强
renode --version
```

## 9. 烧录/串口（Ubuntu 特有坑）

- 串口 `/dev/ttyUSB0`（CH340/CP210x/FTDI）或 `/dev/ttyACM0`（原生 USB CDC），驱动内核自带（ch341/cp210x/cdc_acm），不用装驱动。
- 权限：用户必须在 `dialout` 组（第 0 步），注销重登生效；别用 `chmod 666` 糊弄，拔插就失效。
- **brltty 抢 CH340**：Ubuntu 预装的盲文显示服务会抢占 CH340 的 USB ID，串口出现一瞬就消失。不用盲文显示就 `sudo apt remove brltty`。
- **ModemManager 抢串口**：插上后被它探测占用，烧录失败。`sudo systemctl disable --now ModemManager`，或写 udev 规则 `ENV{ID_MM_DEVICE_IGNORE}="1"` 只忽略你的板子。
- 固定串口名：udev 规则给板子 SYMLINK（如 `/dev/esp32`），或用 `/dev/serial/by-id/` 下的稳定链接写脚本，别写死 ttyUSB 编号。

## 环境配置脚本

```bash
bash scripts/setup_ubuntu.sh --dry-run   # 先预览
bash scripts/setup_ubuntu.sh             # 写 ~/.profile(幂等整块替换) + 查 dialout 组
```
