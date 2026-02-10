#!/bin/bash
set -e

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$PROJECT_ROOT"

PORT=${1:-8080}

echo "=== Starting server on port $PORT ==="
cargo run -p server -- --port "$PORT" --static-dir static
