#!/bin/bash
set -e

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$PROJECT_ROOT"

echo "=== Building WASM UI ==="
cd wasm-ui
wasm-pack build --target web --out-dir ../static/pkg
cd ..

echo "=== Copying index.html ==="
cp wasm-ui/index.html static/

echo "=== Building Server ==="
cargo build --release -p server

echo "=== Build Complete ==="
echo "Run with: ./target/release/server --port 8080"
