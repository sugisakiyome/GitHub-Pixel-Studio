#!/usr/bin/env bash
# Build a compressed desktop archive for the current Unix host.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
if [[ ! -f frontend/dist/index.html ]]; then
  echo "Build the release editor first: (cd frontend && trunk build --release --locked)" >&2
  exit 1
fi
cargo build -p github-pixel-studio-desktop --release --locked --features embed
mkdir -p target/desktop
bin="target/release/github-pixel-studio-desktop"
out="target/desktop/GitHub-Pixel-Studio-desktop"
rm -rf "$out"
mkdir -p "$out"
cp "$bin" "$out/GitHub-Pixel-Studio"
cp LICENSE README.md README.zh-CN.md desktop/oauth.example.json "$out/"
cp docs/installation.md docs/troubleshooting.md "$out/"
tar -C target/desktop -czf target/desktop/GitHub-Pixel-Studio-desktop.tar.gz GitHub-Pixel-Studio-desktop
echo "Desktop binary: $bin ($(wc -c < "$bin") bytes)"
echo "Desktop archive: target/desktop/GitHub-Pixel-Studio-desktop.tar.gz ($(wc -c < target/desktop/GitHub-Pixel-Studio-desktop.tar.gz) bytes)"
