#!/usr/bin/env bash
# MoeStrata one-click installer (Linux/macOS)
#   curl -fsSL https://raw.githubusercontent.com/<repo>/main/scripts/install.sh | bash
#   ./install.sh --from-source
set -euo pipefail
REPO="${MOESTRATA_REPO:-humbletime/MoeStrata}"
API="https://api.github.com/repos/${REPO}/releases/latest"
OS="$(uname -s)"
ARCH="$(uname -m)"
BIN_DIR="${HOME}/.local/bin"
APP_DIR="${HOME}/.local/share/moestrata"
FROM_SOURCE=0
for a in "$@"; do [ "$a" = "--from-source" ] && FROM_SOURCE=1; done

say(){ printf '\033[1;35m==>\033[0m %s\n' "$*"; }

install_from_source(){
  say "从源码安装（需要 git / rust / node）"
  command -v git >/dev/null || { echo "缺 git"; exit 1; }
  command -v cargo >/dev/null || { echo "缺 Rust: https://rustup.rs"; exit 1; }
  command -v npm >/dev/null || { echo "缺 Node.js 18+"; exit 1; }
  TMP="$(mktemp -d)"
  git clone --depth 1 "https://github.com/${REPO}.git" "$TMP/moestrata"
  ( cd "$TMP/moestrata" && ./scripts/build-backend.sh )
  mkdir -p "$APP_DIR"
  cp -r "$TMP/moestrata/backend/target/release/moestrata" "$APP_DIR/" 2>/dev/null || true
  [ -f "$TMP/moestrata/backend/target/release/moestrata.exe" ] && cp "$TMP/moestrata/backend/target/release/moestrata.exe" "$APP_DIR/"
  cp -r "$TMP/moestrata/ui" "$APP_DIR/"
  cp -r "$TMP/moestrata/tools" "$APP_DIR/"
  ( cd "$TMP/moestrata/shell" && npm install --no-audit --no-fund )
  cp -r "$TMP/moestrata/shell/." "$APP_DIR/shell/"
  mkdir -p "$BIN_DIR"
  cat > "$BIN_DIR/moestrata" <<LAUNCH
#!/usr/bin/env bash
export MOESTRATA_HOME="\${MOESTRATA_HOME:-\$HOME/.local/share/moestrata}"
exec "$APP_DIR/shell/node_modules/.bin/electron" "$APP_DIR/shell" "\$@"
LAUNCH
  chmod +x "$BIN_DIR/moestrata"
  say "已安装到 $APP_DIR，命令：moestrata"
}

install_release(){
  say "下载最新发行版（$OS $ARCH）"
  command -v curl >/dev/null || { echo "缺 curl"; exit 1; }
  URLS="$(curl -fsSL "$API" | grep -oE '"browser_download_url": *"[^"]+"' | cut -d'"' -f4 || true)"
  [ -n "$URLS" ] || { say "没有发行版，改用源码安装"; install_from_source; return; }
  case "$OS" in
    Linux*)
      ASSET="$(echo "$URLS" | grep -E 'linux.*(AppImage|\.deb|\.tar\.gz)$' | grep -E "$ARCH|x86_64|amd64" | head -1)"
      [ -n "$ASSET" ] || ASSET="$(echo "$URLS" | grep -E 'linux.*(AppImage|\.deb|\.tar\.gz)$' | head -1)"
      ;;
    Darwin*)
      ASSET="$(echo "$URLS" | grep -E 'mac.*(\.dmg|\.zip)$' | grep -E 'arm64|x64' | head -1)"
      ;;
    *) echo "此脚本支持 Linux/macOS；Windows 用 install.ps1"; exit 1;;
  esac
  [ -n "$ASSET" ] || { say "找不到匹配的安装包"; exit 1; }
  TMP="$(mktemp -d)"; FILE="$TMP/$(basename "$ASSET")"
  say "下载 $(basename "$ASSET")"
  curl -fL --progress-bar "$ASSET" -o "$FILE"
  case "$FILE" in
    *.AppImage)
      mkdir -p "$BIN_DIR" "$APP_DIR"
      install -m 0755 "$FILE" "$BIN_DIR/moestrata-app"
      cat > "$BIN_DIR/moestrata" <<L
#!/usr/bin/env bash
exec "$BIN_DIR/moestrata-app" "\$@"
L
      chmod +x "$BIN_DIR/moestrata"
      say "已安装到 $BIN_DIR/moestrata";;
    *.deb)
      command -v sudo >/dev/null && sudo apt install -y "$FILE" || { echo "请手动安装 $FILE"; exit 1; };;
    *.dmg)
      say "打开 DMG，把 MoeStrata 拖到 Applications"; open "$FILE";;
    *.zip)
      mkdir -p "$APP_DIR"; unzip -oq "$FILE" -d "$APP_DIR"; say "已解压到 $APP_DIR";;
  esac
}

if [ "$FROM_SOURCE" = 1 ]; then install_from_source; else install_release; fi
say "完成。若命令不可用，把 $BIN_DIR 加进 PATH。"
