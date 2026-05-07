#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(cd -- "$SCRIPT_DIR/.." && pwd)"
WEB_DIR="$PROJECT_DIR/web"

# Web frontend build (if web/src exists and dist is missing or stale)
if [ -d "$WEB_DIR/src" ]; then
  if [ ! -d "$WEB_DIR/dist" ] || [ "$WEB_DIR/src" -nt "$WEB_DIR/dist" ]; then
    echo "📦 Building web frontend..."
    cd "$WEB_DIR"
    if [ ! -d "node_modules" ]; then
      npm install --legacy-peer-deps
    fi
    npm run build
    echo "✓ Web build complete"
  fi
fi

# Rust CLI build + install
cd "$PROJECT_DIR"

if [ "$#" -eq 0 ]; then
  cargo build
else
  cargo build "$@"
fi

cargo install --path . --force

# Also update ~/.gido/bin/gido if it exists (takes PATH priority over ~/.cargo/bin)
if [ -f "$HOME/.gido/bin/gido" ]; then
  cp "$HOME/.cargo/bin/gido" "$HOME/.gido/bin/gido"
  echo "✓ ~/.gido/bin/gido updated"
fi
