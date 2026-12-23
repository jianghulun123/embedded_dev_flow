#!/usr/bin/env bash
# embedded_dev_flow 的 macOS 环境配置: 环境变量写入 ~/.zprofile(幂等)。
# 只写用户级配置, 不装软件(安装见 INSTALL_macos.md)。
# 用法: bash scripts/setup_macos.sh [--dry-run]
set -euo pipefail

DRY=0
[ "${1:-}" = "--dry-run" ] && DRY=1
PROFILE="$HOME/.zprofile"
MARK="# embedded_dev_flow"

KICAD_APP="/Applications/KiCad/KiCad.app/Contents"
if [ -x "$KICAD_APP/MacOS/kicad-cli" ]; then
  echo "[OK]   KiCad: $KICAD_APP"
else
  echo "[MISS] 没找到 KiCad, 先 brew install --cask kicad, 再重跑本脚本"
fi

# 要写入的 export 块(整块替换, 重复跑不重复加)
BLOCK="$MARK begin
export KICAD10_SYMBOL_DIR=\"$KICAD_APP/SharedSupport/symbols\"
export KICAD10_FOOTPRINT_DIR=\"$KICAD_APP/SharedSupport/footprints\"
export KICAD_PYTHON=\"$KICAD_APP/Frameworks/Python.framework/Versions/Current/bin/python3\"
export PYTHONUTF8=1
$MARK end"

if [ "$DRY" = 1 ]; then
  echo "[DRY]  将写入 $PROFILE:"
  echo "$BLOCK"
else
  touch "$PROFILE"
  # 删旧块再追加新块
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

# 只报告不代设的项
if [ -n "${WOKWI_CLI_TOKEN:-}" ]; then
  echo "[OK]   WOKWI_CLI_TOKEN 已设(不显示值)"
else
  echo "[MISS] WOKWI_CLI_TOKEN 未设: 到 wokwi.com/dashboard/ci 建 token 后, 把 export WOKWI_CLI_TOKEN=<token> 加进 ~/.zprofile; 绝不写进仓库"
fi
command -v brew >/dev/null && echo "[OK]   Homebrew: $(brew --prefix)" || echo "[MISS] 没装 Homebrew: 见 brew.sh"
command -v cargo >/dev/null && echo "[OK]   Rust: $(cargo --version)" || echo "[MISS] 没装 Rust: curl https://sh.rustup.rs | sh"

echo ""
echo "完成。新开终端(或 source ~/.zprofile)后跑: tools/target/release/check-toolchain"
