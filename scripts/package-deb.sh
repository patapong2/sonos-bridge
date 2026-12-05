#!/usr/bin/env bash
# Pack the daemon + desktop app into an installable .deb.
#
#   ./scripts/package-deb.sh
#
# Output: dist/sonos-bridge_<version>_<arch>.deb
# Install: sudo apt install ./dist/sonos-bridge_<version>_<arch>.deb
#
# The package carries both binaries (the GUI embeds the daemon), a menu
# entry, and an icon. No cargo-deb needed - just dpkg-deb, which ships
# with dpkg.
set -euo pipefail
cd "$(dirname "$0")/.."

# ~/.cargo can end up root-owned; fall back to a user-writable cargo home.
if [ ! -w "$HOME/.cargo" ] && [ -d "$HOME/.cargo-user" ]; then
  export CARGO_HOME="$HOME/.cargo-user"
fi

say() { printf '\033[1m==>\033[0m %s\n' "$*"; }

VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
ARCH=$(uname -m)
case "$ARCH" in
  x86_64) DEBARCH=amd64 ;;
  aarch64) DEBARCH=arm64 ;;
  *) echo "unsupported architecture: $ARCH" >&2; exit 1 ;;
esac

say "building core (release)"
cargo build --release
say "offline self checks"
./target/release/sonos-bridge selftest

say "building desktop app (release)"
(cd gui && cargo build --release --bin sonos-bridge-gui)

STAGE="target/deb/sonos-bridge_${VERSION}_${DEBARCH}"
rm -rf "$STAGE"
say "staging $STAGE"

install -Dm 755 target/release/sonos-bridge      "$STAGE/usr/bin/sonos-bridge"
install -Dm 755 gui/target/release/sonos-bridge-gui "$STAGE/usr/bin/sonos-bridge-gui"
install -Dm 644 assets/sonos-bridge.svg          "$STAGE/usr/share/icons/hicolor/scalable/apps/sonos-bridge.svg"

mkdir -p "$STAGE/usr/share/applications"
cat > "$STAGE/usr/share/applications/sonos-bridge.desktop" <<'EOF'
[Desktop Entry]
Name=Sonos Bridge
GenericName=Sonos audio bridge
Comment=Route system audio to Sonos speakers over your LAN
Exec=sonos-bridge-gui
Icon=sonos-bridge
Type=Application
Categories=AudioVideo;Audio;Settings;
Terminal=false
StartupNotify=true
Keywords=sonos;audio;bridge;speaker;stream;
EOF

install -Dm 644 LICENSE "$STAGE/usr/share/doc/sonos-bridge/copyright" 2>/dev/null || \
  { mkdir -p "$STAGE/usr/share/doc/sonos-bridge"; \
    printf 'License: MIT (see Cargo.toml)\n' > "$STAGE/usr/share/doc/sonos-bridge/copyright"; }

mkdir -p "$STAGE/DEBIAN"
cat > "$STAGE/DEBIAN/control" <<EOF
Package: sonos-bridge
Version: $VERSION
Architecture: $DEBARCH
Section: sound
Priority: optional
Maintainer: patapong2 <171484637+patapong2@users.noreply.github.com>
Homepage: https://github.com/patapong2/sonos-bridge
Depends: ffmpeg, pulseaudio-utils, libxkbcommon0, libxkbcommon-x11-0, libxcb1
Description: Route desktop audio to Sonos speakers over the LAN
 Registers a virtual output device, captures it, and streams it to
 Sonos players as a low-latency WAV stream. Ships a daemon (also
 embedded in the GUI) and a GTK/GPUI control panel.
EOF

say "building deb"
mkdir -p dist
rm -f "dist/sonos-bridge_${VERSION}_${DEBARCH}.deb"
dpkg-deb --build --root-owner-group "$STAGE" "dist/sonos-bridge_${VERSION}_${DEBARCH}.deb"

DEB="dist/sonos-bridge_${VERSION}_${DEBARCH}.deb"
say "packed $DEB ($(du -h "$DEB" | cut -f1))"
echo
echo "  install:  sudo apt install ./$DEB"
echo "  then:     launch \"Sonos Bridge\" from the app menu"
echo "  remove:   sudo apt remove sonos-bridge"