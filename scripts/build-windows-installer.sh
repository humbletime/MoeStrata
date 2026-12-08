#!/usr/bin/env bash
# 在 Linux 上交叉编译 Windows 后端并打 NSIS 安装包
# 依赖：mingw-w64 (x86_64-w64-mingw32-gcc)、nsis (makensis)、node/npm
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="${MINGW_BIN:-/usr/bin}:$HOME/.cargo/bin:$PATH"
export CC_x86_64_pc_windows_gnu="${CC_x86_64_pc_windows_gnu:-x86_64-w64-mingw32-gcc}"
export AR_x86_64_pc_windows_gnu="${AR_x86_64_pc_windows_gnu:-x86_64-w64-mingw32-ar}"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="${CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER:-x86_64-w64-mingw32-gcc}"
rustup target add x86_64-pc-windows-gnu >/dev/null 2>&1 || true
cargo build --release --target x86_64-pc-windows-gnu --manifest-path backend/Cargo.toml
rm -rf dist/backend && mkdir -p dist/backend
cp backend/target/x86_64-pc-windows-gnu/release/moestrata.exe dist/backend/
( cd shell && npm install --no-audit --no-fund >/dev/null 2>&1 || true )
( cd shell && npx electron-builder --win zip -c.win.signAndEditExecutable=false --publish never )
NSISDIR="${NSISDIR:-/usr/share/nsis}" makensis \
  -DSRC="$PWD/shell/dist/win-unpacked" \
  -DICON="$PWD/packaging/windows/icon.ico" \
  -DLICENSEFILE="$PWD/LICENSE" \
  -DOUTFILE="$PWD/shell/dist/MoeStrata-0.1.0-win-x64-setup.exe" \
  "$PWD/packaging/windows/installer.nsi"
echo "installer -> shell/dist/MoeStrata-0.1.0-win-x64-setup.exe"
