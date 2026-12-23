#!/usr/bin/env bash
# Build the WebAssembly version into ./web/
# Requires: rustup target wasm32-unknown-unknown, wasm-bindgen-cli 0.2.130
set -euo pipefail

cd "$(dirname "$0")"

WASM_BINDGEN_VERSION="0.2.130"

rustup target add wasm32-unknown-unknown

if ! command -v wasm-bindgen >/dev/null 2>&1; then
    echo "[error] wasm-bindgen-cli not found. Install it with:"
    echo "  cargo install wasm-bindgen-cli --version ${WASM_BINDGEN_VERSION} --locked"
    exit 1
fi

FOUND_VERSION="$(wasm-bindgen --version | awk '{print $3}')"
if [ "${FOUND_VERSION}" != "${WASM_BINDGEN_VERSION}" ]; then
    echo "[error] wasm-bindgen-cli version mismatch: found ${FOUND_VERSION}, expected ${WASM_BINDGEN_VERSION}"
    echo "  cargo install wasm-bindgen-cli --version ${WASM_BINDGEN_VERSION} --locked --force"
    exit 1
fi

cargo build --release --locked --target wasm32-unknown-unknown

mkdir -p web
wasm-bindgen --target web --out-dir web --out-name poker-of-ten-half \
    target/wasm32-unknown-unknown/release/poker-of-ten-half.wasm

cp index.html web/
rm -rf web/assets
cp -r assets web/
touch web/.nojekyll

echo
echo "[ok] Web build generated in ./web/"
echo "     Serve it locally, e.g.:"
echo "       python -m http.server 8080 --directory web"
echo "     then open http://localhost:8080/"
