#!/usr/bin/env bash
# Build Serpantinum's helper programs for this machine and install the shell for every user.
# Runs as root inside the tablet root (aarch64 Fedora). Upstream only ships x86_64 binaries,
# so everything is compiled here from the commits pinned in sources.lock.
# usage: build.sh SRC   (SRC holds the checkouts named as in sources.lock)
set -euo pipefail
src=$(realpath -e "$1") kit=$(cd "$(dirname "$0")" && pwd)
export CARGO_HOME=${CARGO_HOME:-/tmp/cargo} CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/tmp/cargo-target}

for crate in serpantinum-core serpantinum-gamma matugen; do
    cargo build --release --locked --manifest-path "$src/$crate/Cargo.toml"
    install -Dm755 "$CARGO_TARGET_DIR/release/$crate" "/usr/bin/$crate"
done
make -C "$src/serpantinum-audio" -j"$(nproc)"
make -C "$src/serpantinum-audio" PREFIX=/usr install

# Same layout as upstream's own packages. package-managed turns the self-updater off:
# versions only move when this image is rebuilt.
share=/usr/share/serpantinum
rm -rf "$share"; install -d "$share"
cp -a "$src/serpantinum"/{bin,src,config,compositors} "$share/"
install -m644 "$src/serpantinum/version.txt" "$src/serpantinum/LICENSE.md" "$share/"
echo dnf > "$share/package-managed"
chmod 755 "$share"/bin/*
find "$share/src" -type f \( -name '*.sh' -o -name '*.py' \) -exec chmod 755 {} +
ln -sfn ../share/serpantinum/bin/serpantinum /usr/bin/serpantinum
ln -sfn ../share/serpantinum/bin/serpantinumd /usr/bin/serpantinumd
install -Dm644 /dev/stdin /etc/pam.d/serpantinum <<'EOF'
auth        include      system-auth
account     include      system-auth
EOF

# Tablet defaults, merged into each user's settings on first login by uke-shell.
install -Dm644 "$kit/settings.json" /usr/share/uke/serpantinum-settings.json

for bin in serpantinum serpantinumd serpantinum-core serpantinum-gamma serpantinum-audio matugen; do
    command -v "$bin" > /dev/null
done
matugen --version | grep -q '^matugen 4\.'
echo "serpantinum $(cat "$share/version.txt") installed"
