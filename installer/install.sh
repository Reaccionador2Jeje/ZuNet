#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
prefix="${PREFIX:-$HOME/.local}"
mkdir -p "$prefix/bin"
cargo build --release
install -m 755 target/release/zunet "$prefix/bin/zunet"
cmake -S navigator -B navigator/build -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$prefix"
cmake --build navigator/build --parallel
cmake --install navigator/build
printf 'Installed in %s/bin\n' "$prefix"
