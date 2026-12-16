#!/bin/sh
# Generic local build helper (public).
# Builds the release binary and copies it to ./bin/civsim.
set -e
cd "$(dirname "$0")/.."
cargo build --release
mkdir -p bin
cp target/release/civsim bin/civsim
echo "built: $(pwd)/bin/civsim"
