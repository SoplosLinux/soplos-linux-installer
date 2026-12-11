#!/usr/bin/env bash
# =============================================================================
# package.sh
# Builds Soplos Linux Installer's .deb, moves it to the shared Descargas folder
# and then removes the whole
# Rust build folder (src-tauri/target) to give the disk space back. The next
# build compiles everything again from scratch.
#
# Usage: ./package.sh
# =============================================================================

set -e

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEST_DIR="$HOME/Descargas/SoplosApps"
TARGET_DIR="$PROJECT_DIR/src-tauri/target"
BUNDLE_DIR="$TARGET_DIR/release/bundle"

cd "$PROJECT_DIR"
npm run tauri build

mkdir -p "$DEST_DIR"
DEB="$(find "$BUNDLE_DIR/deb" -maxdepth 1 -name '*.deb' -print -quit)"
[[ -n "$DEB" ]] || { echo "ERROR: no .deb found in $BUNDLE_DIR/deb" >&2; exit 1; }

NAME="$(basename "$DEB")"
mv -f "$DEB" "$DEST_DIR/"
echo "Moved: $DEST_DIR/$NAME"

# Only ever this project's own build folder.
[[ "$TARGET_DIR" == */soplos-linux-installer-3.0/src-tauri/target ]] || { echo "ERROR: unexpected target path $TARGET_DIR" >&2; exit 1; }
rm -rf "$TARGET_DIR"
echo "Removed: $TARGET_DIR"
