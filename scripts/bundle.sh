#!/bin/bash
# Builds target/Pausetrim.app using only cargo and the Xcode Command Line
# Tools. No Xcode project needed.
#
#   scripts/bundle.sh              build the app for this machine
#   scripts/bundle.sh --universal  build for both Apple silicon and Intel
#                                  (needs both rustup targets installed)
#   scripts/bundle.sh --install    also copy the app to /Applications
set -euo pipefail
cd "$(dirname "$0")/.."

universal=false
install=false
for arg in "$@"; do
  case "$arg" in
    --universal) universal=true ;;
    --install) install=true ;;
    *) echo "unknown option: $arg" >&2; exit 2 ;;
  esac
done

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
app="target/Pausetrim.app"

if $universal; then
  cargo build --release --target aarch64-apple-darwin --target x86_64-apple-darwin
else
  cargo build --release
fi

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

if $universal; then
  lipo -create -output "$app/Contents/MacOS/Pausetrim" \
    target/aarch64-apple-darwin/release/pausetrim \
    target/x86_64-apple-darwin/release/pausetrim
else
  cp target/release/pausetrim "$app/Contents/MacOS/Pausetrim"
fi
sed "s/@VERSION@/$version/g" resources/Info.plist > "$app/Contents/Info.plist"
cp resources/AppIcon.icns "$app/Contents/Resources/AppIcon.icns"

# Ad-hoc signature: enough to run locally and to register as a login item.
codesign --force --sign - "$app"
echo "Built $app (version $version)"

if $install; then
  # Quit a running copy so the new one can replace it.
  osascript -e 'quit app id "io.github.janhoy.pausetrim"' >/dev/null 2>&1 || true
  rm -rf /Applications/Pausetrim.app
  cp -R "$app" /Applications/Pausetrim.app
  echo "Installed /Applications/Pausetrim.app"
fi
