#!/bin/sh
# clobak installer - macOS, Linux, Termux (Android)
# Usage: curl -fsSL https://raw.githubusercontent.com/rootmykel/clobak/main/install.sh | sh
set -e
REPO="rootmykel/clobak"
VERSION="${CLOBAK_VERSION:-0.1.0}"

OS="$(uname -s)"
ARCH="$(uname -m)"
case "$ARCH" in
  x86_64|amd64) ARCH="x86_64" ;;
  aarch64|arm64) ARCH="aarch64" ;;
  *) echo "Unsupported arch: $ARCH"; exit 1 ;;
esac

if [ -n "$PREFIX" ] && echo "$PREFIX" | grep -q termux; then
  TARGET="$PREFIX/bin"
  TRIPLE="aarch64-linux-android"
  EXT="tar.gz"
elif [ "$OS" = "Darwin" ]; then
  TARGET="${INSTALL_DIR:-/usr/local/bin}"
  if [ "$ARCH" = "aarch64" ]; then TRIPLE="aarch64-apple-darwin"; else TRIPLE="x86_64-apple-darwin"; fi
  EXT="tar.gz"
elif [ "$OS" = "Linux" ]; then
  TARGET="${INSTALL_DIR:-$HOME/.local/bin}"
  TRIPLE="${ARCH}-unknown-linux-gnu"
  EXT="tar.gz"
else
  echo "Use install.ps1 on Windows"; exit 1
fi

URL="https://github.com/$REPO/releases/download/v$VERSION/clobak-${TRIPLE}.${EXT}"
echo "Installing clobak v$VERSION for $TRIPLE -> $TARGET"
mkdir -p "$TARGET"
TMP="$(mktemp -d)"
curl -fsSL "$URL" -o "$TMP/clobak.tar.gz"
tar -xzf "$TMP/clobak.tar.gz" -C "$TMP"
mv "$TMP/clobak" "$TARGET/clobak" 2>/dev/null || mv "$TMP"/clobak* "$TARGET/clobak"
chmod +x "$TARGET/clobak"
rm -rf "$TMP"
echo ""
echo "clobak installed. Run:"
echo "  clobak login"
echo "  clobak \"hello @Cargo.toml\""
case ":$PATH:" in *":$TARGET:"*) ;; *) echo "Add to PATH: export PATH=\"\$PATH:$TARGET\"" ;; esac
