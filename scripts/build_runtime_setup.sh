#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
RUNTIME="$ROOT/src-tauri/python-runtime"
STANDALONE="$ROOT/python-runtime-standalone"

echo "--------------------------------"
echo "Preparing Python runtime"
echo "--------------------------------"

rm -rf "$RUNTIME"

OS=$(uname)

if [[ "$OS" == "Darwin" ]]; then
    ARCHIVE=$(ls "$STANDALONE/macos"/*.tar.gz | head -n1)
elif [[ "$OS" == "Linux" ]]; then
    ARCHIVE=$(ls "$STANDALONE/linux"/*.tar.gz | head -n1)
else
    echo "Unsupported OS"
    exit 1
fi

TMP=$(mktemp -d)

echo "Extracting runtime..."
tar -xzf "$ARCHIVE" -C "$TMP"

cp -R "$TMP/python" "$RUNTIME"

rm -rf "$TMP"

# macOS quarantine fix
if [[ "$OS" == "Darwin" ]]; then
    echo "Removing quarantine flags..."
    xattr -dr com.apple.quarantine "$RUNTIME" || true
fi

PYTHON="$RUNTIME/bin/python3"

echo "Python version:"
"$PYTHON" --version

echo "Installing dependencies..."

uv pip install \
  --python "$PYTHON" \
  .

echo "Runtime ready"