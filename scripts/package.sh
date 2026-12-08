#!/usr/bin/env bash
# 本地打包：先编后端，再用 electron-builder 出安装包
set -euo pipefail
cd "$(dirname "$0")/.."
PATH="$HOME/.cargo/bin:$PATH" ./scripts/build-backend.sh
cd shell
if [ ! -d node_modules ]; then npm install; fi
case "$(uname -s)" in
  Linux*)  npx electron-builder --linux AppImage deb --publish never ;;
  Darwin*) npx electron-builder --mac dmg zip --publish never ;;
  *)       npx electron-builder --win nsis zip --publish never ;;
esac
