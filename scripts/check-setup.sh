#!/bin/bash
set -e

echo "=== Checking Development Environment ==="

echo -n "Rust: "
rustc --version || { echo "MISSING - install from rustup.rs"; exit 1; }

echo -n "Cargo: "
cargo --version || { echo "MISSING"; exit 1; }

echo -n "wasm-pack: "
wasm-pack --version || { echo "MISSING - install with: cargo install wasm-pack"; exit 1; }

echo -n "wasm32 target: "
if rustup target list --installed | grep -q wasm32-unknown-unknown; then
    echo "installed"
else
    echo "MISSING - install with: rustup target add wasm32-unknown-unknown"
    exit 1
fi

echo ""
echo "=== All checks passed! ==="
