#!/bin/sh
# Builds the site into ./site (used by GitHub Actions and for local play: python3 -m http.server -d site)
set -e; cd "$(dirname "$0")/.."; cargo build --release --target wasm32-unknown-unknown
mkdir -p site/data; cp -r web/. site/; cp data/*.bin site/data/; cp target/wasm32-unknown-unknown/release/rvk.wasm site/; ls -la site/rvk.wasm
