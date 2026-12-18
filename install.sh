#!/bin/sh
set -eu
case "$(uname -s)" in
  Linux|FreeBSD|OpenBSD|NetBSD|DragonFly) ;;
  *) echo 'Supported: Linux, FreeBSD, OpenBSD, NetBSD, DragonFly BSD' >&2; exit 1 ;;
esac
command -v cargo >/dev/null || { echo 'Install Rust and Cargo first.' >&2; exit 1; }
cd "$(dirname "$0")"
bin="${PREFIX:-$HOME/.local}/bin"
conf="${XDG_CONFIG_HOME:-$HOME/.config}/spinfetch"
# Cargo reuses the lockfile and can create or update it when needed.
cargo build --release --target-dir target
mkdir -p "$bin" "$conf"
tmp=$(mktemp "$bin/.spinfetch.XXXXXXXX")
trap 'rm -f "$tmp"' EXIT
cp target/release/spinfetch "$tmp"
chmod 755 "$tmp"
mv -f "$tmp" "$bin/spinfetch"
if [ ! -e "$conf/config.toml" ] && [ ! -L "$conf/config.toml" ]; then
    cp config.toml "$conf/config.toml"
fi
echo "Installed $bin/spinfetch"
case ":$PATH:" in
    *:"$bin":*) ;;
    *) echo "Add $bin to PATH" ;;
esac
