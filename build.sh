#!/bin/bash
# Vercel build: install Rust + wasm target + Trunk, then build to dist/.
set -euo pipefail
if ! command -v cargo >/dev/null 2>&1; then
  curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
fi
. "$HOME/.cargo/env"
rustup target add wasm32-unknown-unknown
if ! command -v trunk >/dev/null 2>&1; then
  curl -sSfL https://github.com/trunk-rs/trunk/releases/download/v0.21.14/trunk-x86_64-unknown-linux-gnu.tar.gz \
    | tar -xz -C "$HOME/.cargo/bin"
fi
trunk build --release
