#!/usr/bin/env bash
# Builds "Rusty Marko.app" and a .dmg to download, in dist/.
#
#   scripts/package-macos.sh
#
# The app is universal (Apple Silicon + Intel) when both Rust targets are installed
# (`rustup target add aarch64-apple-darwin x86_64-apple-darwin`), otherwise it is built for this
# Mac only. It is signed ad hoc: free, enough for the app to run, but not notarized by Apple, so
# macOS asks for confirmation the first time it is opened (see docs/releasing.md).
#
# The license list is THIRD-PARTY-LICENSES.txt if it exists (the release workflow makes it once for
# every platform), otherwise it is generated with cargo-about
# (`cargo install --locked cargo-about --features cli`).
set -euo pipefail

cd "$(dirname "$0")/.."

readonly APP_NAME="Rusty Marko"
readonly BINARY="rusty_marko"
readonly BUNDLE_ID="io.github.danilomarchesani.rustymarko"
readonly MIN_MACOS="11.0"
readonly OUT="dist"

version=$(cargo pkgid -p rusty-marko-desktop | sed 's/.*[#@]//')
sysroot=$(rustc --print sysroot)

targets=()
for target in aarch64-apple-darwin x86_64-apple-darwin; do
    if [[ -d "$sysroot/lib/rustlib/$target" ]]; then
        targets+=("$target")
    fi
done
if [[ ${#targets[@]} -eq 0 ]]; then
    echo "error: no macOS Rust target installed" >&2
    exit 1
fi

rm -rf "$OUT"
mkdir -p "$OUT"

# 1. Compile, one binary per target, then merge them.
binaries=()
for target in "${targets[@]}"; do
    MACOSX_DEPLOYMENT_TARGET="$MIN_MACOS" \
        cargo build --release --locked -p rusty-marko-desktop --target "$target"
    binaries+=("target/$target/release/$BINARY")
done
if [[ ${#targets[@]} -eq 2 ]]; then
    arch="universal"
    lipo -create -output "$OUT/$BINARY" "${binaries[@]}"
else
    arch="${targets[0]%%-*}"
    cp "${binaries[0]}" "$OUT/$BINARY"
fi

# 2. The app bundle.
app="$OUT/$APP_NAME.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
mv "$OUT/$BINARY" "$app/Contents/MacOS/$BINARY"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>                 <string>$APP_NAME</string>
    <key>CFBundleDisplayName</key>          <string>$APP_NAME</string>
    <key>CFBundleIdentifier</key>           <string>$BUNDLE_ID</string>
    <key>CFBundleExecutable</key>           <string>$BINARY</string>
    <key>CFBundlePackageType</key>          <string>APPL</string>
    <key>CFBundleIconFile</key>             <string>AppIcon</string>
    <key>CFBundleShortVersionString</key>   <string>$version</string>
    <key>CFBundleVersion</key>              <string>$version</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>LSMinimumSystemVersion</key>       <string>$MIN_MACOS</string>
    <key>LSApplicationCategoryType</key>    <string>public.app-category.productivity</string>
    <key>NSHighResolutionCapable</key>      <true/>
    <key>NSHumanReadableCopyright</key>     <string>MIT OR Apache-2.0</string>
</dict>
</plist>
PLIST

# 3. Licenses travel with the app.
cp assets/icon/AppIcon.icns "$app/Contents/Resources/AppIcon.icns"

licenses="$app/Contents/Resources/Licenses"
mkdir -p "$licenses"
cp LICENSE-MIT LICENSE-APACHE assets/fonts/*-LICENSE.txt "$licenses/"
if [[ -f THIRD-PARTY-LICENSES.txt ]]; then
    cp THIRD-PARTY-LICENSES.txt "$licenses/"
else
    cargo about generate --workspace about.hbs -o "$licenses/THIRD-PARTY-LICENSES.txt"
fi

# 4. Ad-hoc signature: required for the arm64 binary to launch, costs nothing.
codesign --force --deep --sign - "$app"
codesign --verify --strict "$app"

# 5. Disk image: the app, a shortcut to Applications, and the licenses.
stage="$OUT/dmg"
mkdir -p "$stage"
cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
cp -R "$licenses" "$stage/Licenses"
dmg="$OUT/Rusty-Marko-$version-macos-$arch.dmg"
hdiutil create -quiet -volname "$APP_NAME $version" -srcfolder "$stage" -ov -format UDZO "$dmg"
rm -rf "$stage"

echo "Built $dmg"
