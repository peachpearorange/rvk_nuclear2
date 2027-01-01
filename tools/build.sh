#!/bin/sh
# Builds the site into ./site (used by GitHub Actions and for local play: python3 -m http.server -d site)
set -e; cd "$(dirname "$0")/.."; cargo build --release --target wasm32-unknown-unknown
mkdir -p site/data; cp -r web/. site/; cp data/*.bin site/data/; cp target/wasm32-unknown-unknown/release/rvk.wasm site/; ls -la site/rvk.wasm
# Each address ends with a mark made from the file's contents, so a browser never mixes a new file with an old one from its cache
mark() { f=$(sha256sum "site/$1" | cut -c1-10); sed -i "s#\(['\"]\)\(\./\)\{0,1\}$1\1#\1\2$1?$f\1#" "site/$2"; grep -q "$1?$f" "site/$2"; }
for f in dagbok.js rvk.wasm data/city.bin data/ground.bin data/far.bin music/reid.mp3 music/bardagi.mp3 music/vals.mp3 music/nott.mp3 music/krain.mp3 music/gata.mp3 music/bossa.mp3; do mark $f main.js; done; mark main.js index.html
