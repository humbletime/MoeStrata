#!/usr/bin/env bash
# 冒烟测试：用临时数据目录启动后端，验证健康检查和 UI 静态文件
set -euo pipefail
cd "$(dirname "$0")/.."
BIN="${1:-backend/target/release/moestrata}"
[ -f "$BIN" ] || { echo "找不到 $BIN"; exit 1; }
PORT="${SMOKE_PORT:-18888}"
TMP="$(mktemp -d)"
export MOESTRATA_HOME="$TMP" MOESTRATA_UI="$PWD/ui" MOESTRATA_ADDR="127.0.0.1:$PORT"
"$BIN" >"$TMP/server.log" 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null || true; rm -rf "$TMP"' EXIT
for _ in $(seq 1 50); do
  if curl -fsS -m 1 "http://127.0.0.1:$PORT/api/health" >/dev/null 2>&1; then break; fi
  sleep 0.2
done
HEALTH="$(curl -fsS -m 3 "http://127.0.0.1:$PORT/api/health")"
grep -q '"ok":true' <<<"$HEALTH"
HTML="$(curl -fsS -m 3 "http://127.0.0.1:$PORT/")"
grep -q 'MoeStrata' <<<"$HTML"
echo "smoke ok: health + UI on :$PORT"
