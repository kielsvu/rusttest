#!/bin/bash
# Vercel build: ensure Rust + wasm target + Trunk, then build to dist/.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
if ! command -v rustup >/dev/null 2>&1; then
  curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  export PATH="$HOME/.cargo/bin:$PATH"
fi
# Vercel's image may ship cargo without rustup; only add the target when rustup exists.
command -v rustup >/dev/null 2>&1 && rustup target add wasm32-unknown-unknown
mkdir -p "$HOME/.cargo/bin"
if ! command -v trunk >/dev/null 2>&1; then
  curl -sSfL https://github.com/trunk-rs/trunk/releases/download/v0.21.14/trunk-x86_64-unknown-linux-musl.tar.gz \
    | tar -xz -C "$HOME/.cargo/bin"
fi
cargo --version; rustc --version; trunk --version
trunk build --release
