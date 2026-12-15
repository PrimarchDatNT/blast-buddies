#!/bin/sh
# Builds the client and runs the server on the LAN.
#   BB_PASSWORD=xyz scripts/dev.sh        # team password
#   BB_ADDR=127.0.0.1:8080 scripts/dev.sh # this machine only
set -eu
cd "$(dirname "$0")/.."
scripts/build-web.sh
export BB_ADDR="${BB_ADDR:-0.0.0.0:8080}"
exec cargo run -p bb-server --release
