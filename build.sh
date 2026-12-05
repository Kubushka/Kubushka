#!/bin/sh
# Build Kubushka: compile the crate to WebAssembly, then weave program, source
# and notes into one self-contained page, kubushka.html.
#
#   ./build.sh                    a fresh notebook
#   ./build.sh --notes old.html   the new program around the notes of an old notebook
#   ./build.sh --out other.html   write somewhere else
#   ./build.sh --plain            a notebook that keeps how it works out of sight until asked
set -e
cd "$(dirname "$0")"
cargo build --release --lib --target wasm32-unknown-unknown
cargo run --quiet --release --bin weave -- "$@"
