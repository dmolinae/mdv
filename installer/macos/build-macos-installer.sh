#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

BIN_PATH=""
VERSION=""
OUT_DIR="$REPO_ROOT/dist"
APP_ONLY=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --bin)
      BIN_PATH="$2"
      shift 2
      ;;
    --version)
      VERSION="$2"
      shift 2
      ;;
    --out-dir)
      OUT_DIR="$2"
      shift 2
      ;;
    --app-only)
      APP_ONLY=1
      shift
      ;;
    *)
      echo "Argumento desconocido: $1" >&2
      exit 1
      ;;
  esac
done

if [[ -z "$VERSION" ]]; then
  VERSION="$(grep -E '^version\s*=\s*"' "$REPO_ROOT/Cargo.toml" | head -n 1 | cut -d'"' -f2)"
fi
VERSION="${VERSION#v}"

if [[ -z "$BIN_PATH" ]]; then
  BIN_PATH="$REPO_ROOT/target/release/mdv"
fi

if [[ ! -f "$BIN_PATH" ]]; then
  echo "Error: no existe el binario '$BIN_PATH'" >&2
  exit 1
fi

mkdir -p "$OUT_DIR"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

echo "==> Generando icono nativo AppIcon.icns desde assets/icon.ico..."
BASE_PNG="$WORK_DIR/icon-base.png"
python3 - "$REPO_ROOT/assets/icon.ico" "$REPO_ROOT/assets/icon-64.rgba" "$BASE_PNG" <<'PY'
import struct, sys, zlib

ico_path, rgba_path, out_png = sys.argv[1], sys.argv[2], sys.argv[3]

best_png = None
best_w = 0
with open(ico_path, "rb") as f:
    ico = f.read()

if len(ico) >= 6:
    count = struct.unpack_from("<H", ico, 4)[0]
    for i in range(count):
        off = 6 + i * 16
        if off + 16 > len(ico):
            break
        raw_w = ico[off]
        w = 256 if raw_w == 0 else raw_w
        size, data_off = struct.unpack_from("<II", ico, off + 8)
        if data_off + size <= len(ico) and ico[data_off:data_off + 8] == b"\x89PNG\r\n\x1a\n":
            if w >= best_w:
                best_w = w
                best_png = ico[data_off:data_off + size]

if best_png is not None:
    with open(out_png, "wb") as out:
        out.write(best_png)
else:
    with open(rgba_path, "rb") as f:
        rgba = f.read()
    w = h = 64
    raw_rows = b"".join(b"\x00" + rgba[y * w * 4:(y + 1) * w * 4] for y in range(h))
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw_rows, 9))
        + chunk(b"IEND", b"")
    )
    with open(out_png, "wb") as out:
        out.write(png)
PY

ICONSET_DIR="$WORK_DIR/AppIcon.iconset"
mkdir -p "$ICONSET_DIR"
for sz in 16 32 128 256 512; do
  sz2=$((sz * 2))
  /usr/bin/sips -s format png -z "$sz" "$sz" "$BASE_PNG" --out "$ICONSET_DIR/icon_${sz}x${sz}.png" >/dev/null
  /usr/bin/sips -s format png -z "$sz2" "$sz2" "$BASE_PNG" --out "$ICONSET_DIR/icon_${sz}x${sz}@2x.png" >/dev/null
done

ICNS_PATH="$WORK_DIR/AppIcon.icns"
/usr/bin/iconutil -c icns "$ICONSET_DIR" -o "$ICNS_PATH"

echo "==> Ensamblando bundle mdv.app (v$VERSION)..."
APP_BUNDLE="$WORK_DIR/mdv.app"
mkdir -p "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Resources"

sed "s/__APP_VERSION__/$VERSION/g" "$SCRIPT_DIR/Info.plist" > "$APP_BUNDLE/Contents/Info.plist"
cp "$ICNS_PATH" "$APP_BUNDLE/Contents/Resources/AppIcon.icns"
cp "$BIN_PATH" "$APP_BUNDLE/Contents/MacOS/mdv"
chmod 755 "$APP_BUNDLE/Contents/MacOS/mdv"

/usr/bin/xattr -cr "$APP_BUNDLE" 2>/dev/null || true
/usr/bin/codesign --force --deep --sign - "$APP_BUNDLE"

rm -rf "$OUT_DIR/mdv.app"
cp -R "$APP_BUNDLE" "$OUT_DIR/mdv.app"

if [[ "$APP_ONLY" -eq 1 ]]; then
  echo "✓ Bundle creado en $OUT_DIR/mdv.app"
  exit 0
fi

echo "==> Creando archivo CLI / Updater: mdv-macos-universal.tar.gz..."
TAR_STAGE="$WORK_DIR/tar-stage"
mkdir -p "$TAR_STAGE"
cp "$APP_BUNDLE/Contents/MacOS/mdv" "$TAR_STAGE/mdv"
chmod 755 "$TAR_STAGE/mdv"
COPYFILE_DISABLE=1 tar -czf "$OUT_DIR/mdv-macos-universal.tar.gz" -C "$TAR_STAGE" mdv

echo "==> Creando instalador gráfico (.pkg): mdv-macos-universal.pkg..."
PKGROOT="$WORK_DIR/pkgroot"
mkdir -p "$PKGROOT"
cp -R "$APP_BUNDLE" "$PKGROOT/mdv.app"

SCRIPTS_STAGE="$WORK_DIR/scripts"
mkdir -p "$SCRIPTS_STAGE"
cp "$SCRIPT_DIR/scripts/postinstall" "$SCRIPTS_STAGE/postinstall"
chmod 755 "$SCRIPTS_STAGE/postinstall"

COMPONENT_PKG="$WORK_DIR/mdv-component.pkg"
/usr/bin/pkgbuild \
  --root "$PKGROOT" \
  --install-location "/Applications" \
  --scripts "$SCRIPTS_STAGE" \
  --identifier "com.danielmolina.mdv.pkg" \
  --version "$VERSION" \
  "$COMPONENT_PKG"

RES_STAGE="$WORK_DIR/resources"
mkdir -p "$RES_STAGE"
cp "$SCRIPT_DIR/welcome.html" "$RES_STAGE/welcome.html"
cp "$SCRIPT_DIR/conclusion.html" "$RES_STAGE/conclusion.html"

DIST_XML="$WORK_DIR/distribution.xml"
cat > "$DIST_XML" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
  <title>mdv $VERSION</title>
  <organization>com.danielmolina</organization>
  <domains enable_anywhere="false" enable_currentUserHome="false" enable_localSystem="true"/>
  <options customize="never" require-scripts="false" hostArchitectures="x86_64,arm64"/>
  <welcome file="welcome.html" mime-type="text/html"/>
  <conclusion file="conclusion.html" mime-type="text/html"/>
  <choices-outline>
    <line choice="default">
      <line choice="com.danielmolina.mdv.pkg"/>
    </line>
  </choices-outline>
  <choice id="default"/>
  <choice id="com.danielmolina.mdv.pkg" visible="false">
    <pkg-ref id="com.danielmolina.mdv.pkg"/>
  </choice>
  <pkg-ref id="com.danielmolina.mdv.pkg" version="$VERSION" onConclusion="none">mdv-component.pkg</pkg-ref>
</installer-gui-script>
EOF

rm -f "$OUT_DIR/mdv-macos-universal.pkg"
/usr/bin/productbuild \
  --distribution "$DIST_XML" \
  --resources "$RES_STAGE" \
  --package-path "$WORK_DIR" \
  "$OUT_DIR/mdv-macos-universal.pkg"

echo "==> Creando imagen de disco (.dmg): mdv-macos-universal.dmg..."
DMG_STAGE="$WORK_DIR/dmg-stage"
mkdir -p "$DMG_STAGE"
touch "$DMG_STAGE/.metadata_never_index"
cp -R "$APP_BUNDLE" "$DMG_STAGE/mdv.app"
ln -s /Applications "$DMG_STAGE/Applications"

DMG_OUT="$OUT_DIR/mdv-macos-universal.dmg"
rm -f "$DMG_OUT"
DMG_OK=0
for attempt in 1 2 3 4 5; do
  if /usr/bin/hdiutil create \
    -volname "mdv" \
    -srcfolder "$DMG_STAGE" \
    -ov \
    -format UDZO \
    "$DMG_OUT"; then
    DMG_OK=1
    break
  fi
  echo "Reintentando hdiutil create (intento $attempt/5)..."
  sleep 2
done

if [[ "$DMG_OK" -ne 1 ]]; then
  echo "Error: falló la creación de $DMG_OUT" >&2
  exit 1
fi

rm -rf "$OUT_DIR/mdv.app"
echo "✓ Instaladores de macOS listos en $OUT_DIR:"
ls -lh "$OUT_DIR"/mdv-macos-universal.*
