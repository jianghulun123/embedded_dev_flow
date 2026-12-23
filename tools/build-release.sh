#!/bin/sh
# eflow 三平台打包: Linux musl 静态 / Windows exe(mingw) / macOS(需 osxcross 或在 Mac 上跑)
set -e
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p dist
echo "== linux musl =="
cargo build --release --offline --target x86_64-unknown-linux-musl --bin eflow
cp target/x86_64-unknown-linux-musl/release/eflow dist/eflow-linux-x86_64
echo "== windows gnu =="
cargo build --release --offline --target x86_64-pc-windows-gnu --bin eflow
cp target/x86_64-pc-windows-gnu/release/eflow.exe dist/eflow-windows-x86_64.exe
echo "== macos (best effort) =="
if cargo build --release --offline --target aarch64-apple-darwin --bin eflow 2>/dev/null; then
  cp target/aarch64-apple-darwin/release/eflow dist/eflow-macos-arm64
else
  echo "macOS 交叉链接缺 osxcross SDK, 在 Mac 上 cargo build --release 即可"
fi
ls -la dist/
