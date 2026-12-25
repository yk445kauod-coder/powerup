#!/bin/sh
# Install a prebuilt Powerup binary. No Rust toolchain is required.
set -eu

REPO="${POWERUP_REPO:-yk445kauod-coder/powerup}"
VERSION="${POWERUP_VERSION:-}"
INSTALL_DIR="${POWERUP_INSTALL_DIR:-}"

die() {
    printf 'powerup installer: %s\n' "$1" >&2
    exit 1
}

fetch() {
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$1"
    elif command -v wget >/dev/null 2>&1; then
        wget -qO- "$1"
    else
        die "curl or wget is required to download the binary"
    fi
}

case "$(uname -s)" in
    Linux)
        case "$(uname -m)" in
            x86_64|amd64) TARGET="x86_64-unknown-linux-musl" ;;
            aarch64|arm64) die "no Linux arm64 binary yet; use a Rust build from source" ;;
            *) die "unsupported Linux architecture: $(uname -m)" ;;
        esac
        ;;
    Darwin)
        TARGET="universal-apple-darwin"
        ;;
    *)
        die "unsupported operating system: $(uname -s)"
        ;;
esac

if [ -z "$VERSION" ]; then
    VERSION="$(fetch "https://api.github.com/repos/$REPO/releases/latest" \
        | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' \
        | head -n 1)"
    [ -n "$VERSION" ] || die "could not find the latest release; set POWERUP_VERSION=v0.5.0"
fi

case "$VERSION" in
    v*) ;;
    *) VERSION="v$VERSION" ;;
esac

ASSET="powerup-${VERSION}-${TARGET}.tar.gz"
BASE="https://github.com/$REPO/releases/download/$VERSION"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/powerup-install.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT HUP INT TERM

if ! fetch "$BASE/$ASSET" > "$TMP/$ASSET"; then
    die "could not download $ASSET"
fi

if fetch "$BASE/$ASSET.sha256" > "$TMP/$ASSET.sha256" 2>/dev/null; then
    EXPECTED="$(awk '{print $1}' "$TMP/$ASSET.sha256")"
    if command -v sha256sum >/dev/null 2>&1; then
        ACTUAL="$(sha256sum "$TMP/$ASSET" | awk '{print $1}')"
    elif command -v shasum >/dev/null 2>&1; then
        ACTUAL="$(shasum -a 256 "$TMP/$ASSET" | awk '{print $1}')"
    else
        die "sha256sum or shasum is required to verify the download"
    fi
    [ "$EXPECTED" = "$ACTUAL" ] || die "checksum mismatch for $ASSET"
else
    printf 'powerup installer: warning: no checksum published for %s\n' "$ASSET" >&2
fi

if ! tar -xzf "$TMP/$ASSET" -C "$TMP"; then
    die "could not extract $ASSET"
fi
[ -f "$TMP/powerup" ] || die "archive did not contain the powerup binary"

if [ -z "$INSTALL_DIR" ]; then
    [ -n "${HOME:-}" ] || die "HOME is not set; set POWERUP_INSTALL_DIR"
    INSTALL_DIR="$HOME/.local/bin"
fi
mkdir -p "$INSTALL_DIR"

if command -v install >/dev/null 2>&1; then
    install -m 755 "$TMP/powerup" "$INSTALL_DIR/powerup"
else
    cp "$TMP/powerup" "$INSTALL_DIR/powerup"
    chmod 755 "$INSTALL_DIR/powerup"
fi

printf 'Installed powerup %s to %s/powerup\n' "$VERSION" "$INSTALL_DIR"
case ":${PATH:-}:" in
    *":$INSTALL_DIR:"*) ;;
    *)
        printf 'Add %s to PATH, for example:\n  export PATH="%s:$PATH"\n' "$INSTALL_DIR" "$INSTALL_DIR"
        ;;
esac
"$INSTALL_DIR/powerup" --version
