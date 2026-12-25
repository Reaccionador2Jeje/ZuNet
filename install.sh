#!/bin/sh
set -eu
prefix="${PREFIX:-$HOME/.local}"
base="${ZUNET_HOME:-$HOME/.local/share/zunet}"
repo=https://github.com/Reaccionador2Jeje/ZuNet.git
action="${1:-install}"
case "$action" in
 uninstall)
  rm -f "$prefix/bin/zunet" "$prefix/bin/zunet-navigator" "$prefix/bin/zunetctl"
  printf '%s\n' "Executables removed. Source and user data retained in $base."
  exit 0;;
 install|update) ;;
 *) echo "Usage: install.sh [install|update|uninstall]" >&2; exit 2;;
esac
if [ -f "$HOME/.cargo/env" ]; then
 . "$HOME/.cargo/env"
fi
if ! command -v rustc >/dev/null 2>&1 || ! rustc --version | awk '{split($2,v,"."); exit !(v[1]>1 || (v[1]==1 && v[2]>=88))}'; then
 echo "[ZuNet] Rust 1.88 or newer required."
 if command -v rustup >/dev/null 2>&1; then
  rustup update stable
  rustup default stable
 else
  echo "Install Rustup: https://rustup.rs/ and rerun this installer." >&2
  exit 1
 fi
fi
for cmd in git cargo rustc cmake c++ python3; do
 command -v "$cmd" >/dev/null 2>&1 || { echo "Missing dependency: $cmd" >&2; echo "Debian: sudo apt install git build-essential cmake qt6-base-dev python3; install stable Rust from rustup.rs" >&2; exit 1; }
done
mkdir -p "$base" "$prefix/bin"
tmp=$(mktemp -d "$base/build.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
echo "[ZuNet] Downloading source..."
git clone --depth 1 --branch main "$repo" "$tmp/source"
cd "$tmp/source"
echo "[ZuNet] Building Rust core..."
cargo build --release
echo "[ZuNet] Building Navigator..."
cmake -S navigator -B navigator/build -DCMAKE_BUILD_TYPE=Release
cmake --build navigator/build --parallel "${JOBS:-2}"
echo "[ZuNet] Installing..."
install -m 755 target/release/zunet "$prefix/bin/zunet.new"
install -m 755 navigator/build/zunet-navigator "$prefix/bin/zunet-navigator.new"
install -m 755 tools/zunetctl.py "$prefix/bin/zunetctl.new"
mv "$prefix/bin/zunet.new" "$prefix/bin/zunet"
mv "$prefix/bin/zunet-navigator.new" "$prefix/bin/zunet-navigator"
mv "$prefix/bin/zunetctl.new" "$prefix/bin/zunetctl"
mkdir -p "$base/example"
cp -R example/. "$base/example/"
git rev-parse HEAD > "$base/installed-commit"
printf '[ZuNet] Installed in %s/bin\n' "$prefix"
printf 'Start: cd "%s" && "%s/bin/zunet" example identity.key names.tsv zunet.sock\n' "$base" "$prefix"
printf 'Navigator: ZUNET_SOCKET="%s/zunet.sock" "%s/bin/zunet-navigator"\n' "$base" "$prefix"
case ":$PATH:" in *":$prefix/bin:"*) ;; *) echo "Add $prefix/bin to PATH.";; esac
