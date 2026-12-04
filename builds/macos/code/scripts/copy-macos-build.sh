#!/bin/sh
set -e
arch="${1:?arch}"
root="$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)"
mkdir -p "$root"
rm -rf "$root/Clover.app"
cp -R "src-tauri/target/${arch}/release/bundle/macos/Clover.app" "$root/"
find "src-tauri/target/${arch}/release/bundle/dmg" -name "*.dmg" -exec cp {} "$root/" \;
echo "Copied to ${root}"
