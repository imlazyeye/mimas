#!/usr/bin/env bash
# Builds a cart into `target/demo` and serves a page that is nothing but the game running:
#   web/demo.sh examples/pong [port]
# The cart's path is from the crate's folder. The wasm is built once and kept. Pass --build to
# rebuild it after changing lunacade's Rust.
set -euo pipefail

cd "$(dirname "$0")/.."

build=
if [ "${1:-}" = "--build" ]; then
    build=1
    shift
fi
cart=${1:-}
port=${2:-8000}
if [ ! -d "$cart" ]; then
    echo "usage: web/demo.sh [--build] <cart dir> [port]" >&2
    exit 1
fi

out=target/demo
mkdir -p "$out"

if [ -n "$build" ] || [ ! -f "$out/wasm/lunacade_bg.wasm" ]; then
    # the cli has to match the crate, or the glue it writes won't load the wasm
    version=$(grep -A1 'name = "wasm-bindgen"$' Cargo.lock | sed -n 's/version = "\(.*\)"/\1/p')
    installed=$(wasm-bindgen --version 2>/dev/null | cut -d' ' -f2 || true)
    if [ "$installed" != "$version" ]; then
        echo "wasm-bindgen $version needed, found ${installed:-nothing}:" >&2
        echo "  cargo install wasm-bindgen-cli --version $version --locked" >&2
        exit 1
    fi
    # lunacade alone, without the editor's language server
    cargo rustc --release --target wasm32-unknown-unknown -p lunacade --lib --crate-type cdylib
    wasm-bindgen --target web --no-typescript \
        --out-dir "$out/wasm" --out-name lunacade \
        target/wasm32-unknown-unknown/release/lunacade.wasm
fi

cp web/index.html web/console.js web/dom.js "$out"

cargo run -q --bin lunacade -- pack "$cart" > "$out/cart.json"

echo "serving $cart at http://localhost:$port"
python3 -m http.server "$port" --directory "$out"
