#!/usr/bin/env sh
# Install the latest solidspec release binary for Linux — no Rust
# toolchain required. Downloads a prebuilt binary from GitHub Releases
# (published by .github/workflows/release.yml for every `vX.Y.Z` tag).
#
#   curl -fsSL https://raw.githubusercontent.com/jyjeanne/solidspec/master/scripts/install.sh | sh
#
# Install location defaults to $HOME/.local/bin; override with INSTALL_DIR.
# macOS: no prebuilt binary, use `cargo install` (see README.md).
# Windows: download solidspec-x86_64-pc-windows-msvc.zip from
# https://github.com/jyjeanne/solidspec/releases/latest and add it to PATH
# manually (see README.md).
set -eu

REPO="jyjeanne/solidspec"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

os="$(uname -s)"
arch="$(uname -m)"

case "$os" in
  Linux)
    case "$arch" in
      x86_64) target="x86_64-unknown-linux-gnu" ;;
      *)
        echo "error: no prebuilt solidspec binary for Linux/$arch." >&2
        echo "Build from source instead: see README.md's 'Build from source' section." >&2
        exit 1
        ;;
    esac
    ext="tar.gz"
    ;;
  Darwin)
    echo "error: there is no prebuilt solidspec binary for macOS." >&2
    echo "Install it with Rust instead (https://rustup.rs):" >&2
    echo "  cargo install --git https://github.com/${REPO}" >&2
    exit 1
    ;;
  *)
    echo "error: this script supports Linux only." >&2
    echo "Windows: download solidspec-x86_64-pc-windows-msvc.zip from" >&2
    echo "  https://github.com/${REPO}/releases/latest" >&2
    exit 1
    ;;
esac

asset="solidspec-${target}.${ext}"
url="https://github.com/${REPO}/releases/latest/download/${asset}"

tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT

# download <url> <file>
download() {
  if command -v curl >/dev/null 2>&1; then
    curl -fsSL "$1" -o "$2"
  elif command -v wget >/dev/null 2>&1; then
    wget -q "$1" -O "$2"
  else
    echo "error: need curl or wget to download." >&2
    exit 1
  fi
}

# sha256 <file>: prints the hash, or fails when no tool can compute it.
sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | cut -d ' ' -f 1
  else
    return 1
  fi
}

echo "Downloading ${asset}..."
download "$url" "$tmp_dir/$asset"

# Releases up to v0.3.1 were published without checksums.
if ! download "$url.sha256" "$tmp_dir/$asset.sha256" 2>/dev/null; then
  echo "warning: this release has no checksum for ${asset}, so it wasn't verified." >&2
elif ! actual="$(sha256 "$tmp_dir/$asset")"; then
  echo "warning: need sha256sum or shasum to verify the download, skipping." >&2
else
  # sha256sum marks binary files with a `*` before the name.
  expected="$(cut -d ' ' -f 1 "$tmp_dir/$asset.sha256")"
  if [ "$actual" != "$expected" ]; then
    echo "error: ${asset} doesn't match its published checksum. Nothing was installed." >&2
    echo "  expected: ${expected}" >&2
    echo "  actual:   ${actual}" >&2
    exit 1
  fi
  echo "Checksum verified."
fi

tar -xzf "$tmp_dir/$asset" -C "$tmp_dir"

mkdir -p "$INSTALL_DIR"
cp "$tmp_dir/solidspec-${target}/solidspec" "$INSTALL_DIR/solidspec"
chmod +x "$INSTALL_DIR/solidspec"

echo "Installed solidspec to ${INSTALL_DIR}/solidspec"
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *)
    echo
    echo "${INSTALL_DIR} is not on your PATH. Add it, e.g.:"
    echo "  echo 'export PATH=\"\$PATH:${INSTALL_DIR}\"' >> ~/.bashrc && source ~/.bashrc"
    ;;
esac

"$INSTALL_DIR/solidspec" --version
