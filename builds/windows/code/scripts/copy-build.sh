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
    -name "Clover*.AppImage" \
  \) -exec cp {} "$out/" \;
}

copy_bundles "src-tauri/target/release/bundle"
for dir in src-tauri/target/*/release/bundle; do
  copy_bundles "$dir"
done

if [ "$(uname)" = Darwin ] && [ -d "$out/Clover.app" ]; then
  xattr -cr "$out/Clover.app" 2>/dev/null || true
  codesign --force --deep --sign - "$out/Clover.app"
  codesign --verify --deep --strict "$out/Clover.app"
  stage="$(mktemp -d)"
  cp -R "$out/Clover.app" "$stage/"
  ln -s /Applications "$stage/Applications"
  cat > "$stage/Install Clover.command" <<'EOF'
#!/bin/bash
set -e
cd "$(dirname "$0")"
xattr -cr "Clover.app"
rm -rf /Applications/Clover.app
cp -R "Clover.app" /Applications/
xattr -cr /Applications/Clover.app
open /Applications/Clover.app
EOF
  chmod +x "$stage/Install Clover.command"
  rm -f "$out"/Clover_*.dmg "$out"/rw.*.dmg
  hdiutil create -fs HFS+ -volname Clover -srcfolder "$stage" -ov -format UDZO "$out/Clover_0.1.0_aarch64.dmg"
  rm -rf "$stage"
fi

echo "Copied to ${out}"
