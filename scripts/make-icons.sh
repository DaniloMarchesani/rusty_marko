#!/usr/bin/env bash
# Regenerates the app icon files in assets/icon/ from the drawing in scripts/make-icons.swift
# (the same shapes as assets/icon/rusty-marko.svg). macOS only: it uses Swift and iconutil.
# The generated files are committed, so building the app does not need this script.
set -euo pipefail
cd "$(dirname "$0")/.."

out=assets/icon
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
swiftc -O scripts/make-icons.swift -o "$tmp/draw" 2>/dev/null

# macOS: .icns from an iconset, every size at 1x and 2x, on Apple's icon grid.
set_dir="$tmp/AppIcon.iconset"
mkdir "$set_dir"
for s in 16 32 128 256 512; do
    "$tmp/draw" "$set_dir/icon_${s}x${s}.png" "$s" macos
    "$tmp/draw" "$set_dir/icon_${s}x${s}@2x.png" $((s * 2)) macos
done
iconutil -c icns "$set_dir" -o "$out/AppIcon.icns"

# The window icon (macOS shows it in the Dock while running from cargo) and the Linux icon.
"$tmp/draw" "$out/rusty-marko-macos.png" 512 macos
"$tmp/draw" "$out/rusty-marko.png" 512 full

# Windows: an .ico holding PNG images of the sizes Explorer and the taskbar use.
sizes=(16 24 32 48 64 128 256)
for s in "${sizes[@]}"; do "$tmp/draw" "$tmp/ico-$s.png" "$s" full; done
python3 - "$out/rusty-marko.ico" "${sizes[@]/#/$tmp/ico-}" <<'PY'
import struct, sys
out, files = sys.argv[1], sys.argv[2:]
images = [open(f if f.endswith(".png") else f + ".png", "rb").read() for f in files]
header = struct.pack("<HHH", 0, 1, len(images))
offset = len(header) + 16 * len(images)
entries, data = b"", b""
for png in images:
    w, h = struct.unpack(">II", png[16:24])
    entries += struct.pack("<BBBBHHII", w % 256, h % 256, 0, 0, 1, 32, len(png), offset + len(data))
    data += png
open(out, "wb").write(header + entries + data)
PY
echo "Icons written to $out/"
