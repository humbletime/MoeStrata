#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
CARGO_BIN="${CARGO_BIN:-$(command -v cargo || true)}"
[ -n "$CARGO_BIN" ] || CARGO_BIN="$HOME/.cargo/bin/cargo"
"$CARGO_BIN" build --release --manifest-path backend/Cargo.toml
mkdir -p dist/backend
BIN=backend/target/release/moestrata
[ -f "${BIN}.exe" ] && BIN="${BIN}.exe"
cp "$BIN" dist/backend/
echo "backend -> dist/backend/$(basename "$BIN")"
