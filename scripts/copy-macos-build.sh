#!/bin/sh
set -e
arch="${1:?arch}"
out="builds/macos"
mkdir -p "$out"
rm -rf "$out/Clover.app"
cp -R "src-tauri/target/${arch}/release/bundle/macos/Clover.app" "$out/"
find "src-tauri/target/${arch}/release/bundle/dmg" -name "*.dmg" -exec cp {} "$out/" \;
echo "Copied to ${out}"
