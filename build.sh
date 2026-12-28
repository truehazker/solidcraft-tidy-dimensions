#!/bin/sh
# Builds the plugin, checks it and packs tidy-dimensions.zip, the file SolidCraft installs.
set -eu
cd "$(dirname "$0")"
cargo build --release --locked --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/tidy_dimensions.wasm -o tidy-dimensions/tidy-dimensions.wasm
solidcraft-cli plugin check tidy-dimensions
solidcraft-cli plugin test tidy-dimensions
rm -f tidy-dimensions.zip
(cd tidy-dimensions && zip -qr ../tidy-dimensions.zip plugin.json tidy-dimensions.wasm icons)
