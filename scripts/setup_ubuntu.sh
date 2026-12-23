#!/usr/bin/env bash
# embedded_dev_flow 的 Ubuntu 环境配置: 环境变量写入 ~/.profile(幂等) + 串口组检查。
# 只写用户级配置, 不装软件(安装见 INSTALL_ubuntu.md), 不擅自改用户组(只报告命令)。
# 用法: bash scripts/setup_ubuntu.sh [--dry-run]
set -euo pipefail

DRY=0
[ "${1:-}" = "--dry-run" ] && DRY=1
PROFILE="$HOME/.profile"
MARK="# embedded_dev_flow"

if command -v kicad-cli >/dev/null; then
  echo "[OK]   KiCad: $(kicad-cli version 2>/dev/null || echo found)"
else
  echo "[MISS] 没找到 kicad-cli, 先按 INSTALL_ubuntu.md 走 KiCad 10 PPA(别用 Ubuntu 自带仓库的旧版)"
fi

BLOCK="$MARK begin
export KICAD10_SYMBOL_DIR=\"/usr/share/kicad/symbols\"
export KICAD10_FOOTPRINT_DIR=\"/usr/share/kicad/footprints\"
export PYTHONUTF8=1
$MARK end"

if [ "$DRY" = 1 ]; then
  echo "[DRY]  将写入 $PROFILE:"
  echo "$BLOCK"
else
  touch "$PROFILE"
  python3 - "$PROFILE" "$MARK" <<'PY'
import re, sys
path, mark = sys.argv[1], sys.argv[2]
text = open(path).read()
text = re.sub(re.escape(mark) + r" begin.*?" + re.escape(mark) + r" end\n?", "", text, flags=re.S)
open(path, "w").write(text.rstrip() + "\n")
PY
  printf '%s\n' "$BLOCK" >> "$PROFILE"
  echo "[SET]  环境变量已写入 $PROFILE"
fi

# 串口权限: 只报告, 不擅自 usermod
if id -nG "$USER" 2>/dev/null | grep -qw dialout; then
  echo "[OK]   用户在 dialout 组, 串口权限正常"
else
  echo "[MISS] 用户不在 dialout 组, 串口会 Permission denied。执行: sudo usermod -aG dialout \$USER 然后注销重登"
fi
if command -v brltty >/dev/null; then
  echo "[WARN] 检测到 brltty, 它会抢 CH340 串口; 不用盲文显示建议 sudo apt remove brltty"
fi

if [ -n "${WOKWI_CLI_TOKEN:-}" ]; then
  echo "[OK]   WOKWI_CLI_TOKEN 已设(不显示值)"
else
  echo "[MISS] WOKWI_CLI_TOKEN 未设: 到 wokwi.com/dashboard/ci 建 token 后, 把 export WOKWI_CLI_TOKEN=<token> 加进 ~/.profile; 绝不写进仓库"
fi
command -v cargo >/dev/null && echo "[OK]   Rust: $(cargo --version)" || echo "[MISS] 没装 Rust: curl https://sh.rustup.rs | sh"

echo ""
echo "完成。新开终端(或 source ~/.profile)后跑: tools/target/release/check-toolchain"
