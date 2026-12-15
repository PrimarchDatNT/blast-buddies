#!/bin/sh
# Builds the browser client into web/pkg (wasm + JS glue).
set -eu
cd "$(dirname "$0")/.."
profile=${1:-release}
if [ "$profile" = release ]; then
  cargo build -p bb-client --target wasm32-unknown-unknown --release
else
  cargo build -p bb-client --target wasm32-unknown-unknown
fi
wasm-bindgen --target web --no-typescript --out-dir web/pkg \
  "target/wasm32-unknown-unknown/$profile/bb_client.wasm"
ls -l web/pkg/bb_client_bg.wasm | awk '{print "web/pkg/bb_client_bg.wasm", $5, "bytes"}'
