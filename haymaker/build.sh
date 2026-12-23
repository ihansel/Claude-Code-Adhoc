#!/usr/bin/env sh
# Builds the whole game into web/dist. Then: python3 -m http.server -d web/dist
# QUICK=1 ./build.sh compiles much faster and runs a little slower.
set -e
cd "$(dirname "$0")"
cargo build -q --profile quick -p haymaker-cli & A=$!
P=release; [ -z "$QUICK" ] || P=quick
cargo build -q --profile $P --target wasm32-unknown-unknown -p haymaker-web & B=$!
wait $A; wait $B
H=./target/quick/haymaker
$H check
mkdir -p target/art web/dist
$H pak target/art/art.pak
$H dist web/dist target/art/art.pak target/wasm32-unknown-unknown/$P/haymaker_web.wasm
