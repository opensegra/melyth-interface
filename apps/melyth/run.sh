#!/bin/bash
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
bundle="$here/build/Melyth.app"

export PATH=/opt/homebrew/opt/rustup/bin:$PATH

cargo build --manifest-path "$root/Cargo.toml" -p melyth-app --bin melyth-host -j 4

rm -rf "$bundle"
mkdir -p "$bundle/Contents/MacOS"
if ! file "$root/target/debug/melyth-host" | grep -q "Mach-O"; then
    echo "the built host is not an executable" >&2
    exit 1
fi

cp "$root/target/debug/melyth-host" "$bundle/Contents/MacOS/Melyth"

artwork="$here/Icon/melyth-1024.png"
icns="$here/build/Melyth.icns"
if [ ! -f "$icns" ] || [ "$artwork" -nt "$icns" ]; then
    set_dir="$here/build/Melyth.iconset"
    rm -rf "$set_dir" && mkdir -p "$set_dir"
    for side in 16 32 128 256 512; do
        sips -z "$side" "$side" "$artwork" --out "$set_dir/icon_${side}x${side}.png" >/dev/null
        sips -z $((side * 2)) $((side * 2)) "$artwork" --out "$set_dir/icon_${side}x${side}@2x.png" >/dev/null
    done
    iconutil -c icns "$set_dir" -o "$icns"
fi

mkdir -p "$bundle/Contents/Resources"
cp "$icns" "$bundle/Contents/Resources/Melyth.icns"
cat > "$bundle/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key><string>Melyth</string>
    <key>CFBundleIdentifier</key><string>com.opensegra.melyth.rust</string>
    <key>CFBundleIconFile</key><string>Melyth</string>
    <key>CFBundleName</key><string>Melyth</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>0.0.1</string>
    <key>CFBundleVersion</key><string>1</string>
    <key>LSMinimumSystemVersion</key><string>13.0</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --force --sign - "$bundle" >/dev/null 2>&1 || true

echo "$bundle"

if [ "${NO_OPEN:-0}" != "1" ]; then
    if [ "${BACKGROUND:-0}" = "1" ]; then
        open -j -g -n --env MELYTH_HOST_IN_BACKGROUND=1 "$bundle"
    else
        open -n "$bundle"
    fi
fi
