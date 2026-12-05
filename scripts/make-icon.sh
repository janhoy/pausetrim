#!/bin/bash
# Regenerates resources/AppIcon.icns. Only needed when the icon design in
# examples/make_icon.rs changes; the result is checked in.
set -euo pipefail
cd "$(dirname "$0")/.."

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
iconset="$work/AppIcon.iconset"
mkdir -p "$iconset"

cargo run --quiet --example make_icon -- "$work/icon.png"

for size in 16 32 128 256 512; do
  sips -z "$size" "$size" "$work/icon.png" --out "$iconset/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z "$double" "$double" "$work/icon.png" --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done

iconutil --convert icns "$iconset" --output resources/AppIcon.icns
echo "Wrote resources/AppIcon.icns"
