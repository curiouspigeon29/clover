#!/bin/sh
set -e
out="$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)"
mkdir -p "$out"

copy_bundles() {
  dir="$1"
  [ -d "$dir" ] || return 0
  if [ -d "$dir/macos/Clover.app" ]; then
    rm -rf "$out/Clover.app"
    cp -R "$dir/macos/Clover.app" "$out/"
  fi
  find "$dir" \( \
    -name "*.dmg" -o \
    -name "*.exe" -o \
    -name "*.msi" -o \
    -name "*.deb" -o \
    -name "*.rpm" -o \
    -name "*.AppImage" \
  \) -exec cp {} "$out/" \;
}

copy_bundles "src-tauri/target/release/bundle"
for dir in src-tauri/target/*/release/bundle; do
  copy_bundles "$dir"
done

echo "Copied to ${out}"
