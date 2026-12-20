#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_NAME="df-decode"
APP_VERSION="1.1.0"
ARCH="amd64"
LAUNCHER_BIN="$ROOT_DIR/launcher/target/release/df-decode-launcher"
OUT_DIR="$ROOT_DIR/dist-installer"
OUT_DEB="$OUT_DIR/${APP_NAME}_${APP_VERSION}_${ARCH}.deb"

[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

if ! command -v cargo >/dev/null 2>&1; then
  echo "Error: 'cargo' (Rust) is required." >&2
  exit 1
fi
if ! command -v dpkg-deb >/dev/null 2>&1; then
  echo "Error: 'dpkg-deb' is required." >&2
  exit 1
fi

echo "[1/3] Compilando df-decode-launcher en Rust (release)..."
cargo build --manifest-path "$ROOT_DIR/launcher/Cargo.toml" --release

mkdir -p "$OUT_DIR"
TMP_DEB="$(mktemp -d)"
trap 'rm -rf "$TMP_DEB"' EXIT

PKG_DIR="$TMP_DEB/${APP_NAME}_${APP_VERSION}_${ARCH}"
mkdir -p "$PKG_DIR/DEBIAN" \
         "$PKG_DIR/opt/$APP_NAME" \
         "$PKG_DIR/usr/share/icons/hicolor/512x512/apps" \
         "$PKG_DIR/usr/share/applications" \
         "$PKG_DIR/usr/share/mime/packages"

install -m 0755 "$LAUNCHER_BIN" "$PKG_DIR/opt/$APP_NAME/df-decode-launcher"
cp -a "$ROOT_DIR/index.html" "$ROOT_DIR/tests.html" "$ROOT_DIR/manifest.json" "$ROOT_DIR/sw.js" "$ROOT_DIR/LICENSE" "$ROOT_DIR/README.md" "$ROOT_DIR/CHANGELOG.md" "$PKG_DIR/opt/$APP_NAME/"
cp -a "$ROOT_DIR/css" "$ROOT_DIR/js" "$ROOT_DIR/assets" "$ROOT_DIR/tests" "$PKG_DIR/opt/$APP_NAME/"
cp -a "$ROOT_DIR/assets/icon-512.png" "$PKG_DIR/usr/share/icons/hicolor/512x512/apps/${APP_NAME}.png"

cat > "$PKG_DIR/usr/share/applications/${APP_NAME}.desktop" << 'DESKTOP_EOF'
[Desktop Entry]
Name=df-decode
Exec=/opt/df-decode/df-decode-launcher %U
Terminal=false
Type=Application
Icon=df-decode
StartupWMClass=df-decode-launcher
Comment=Launcher nativo y entorno DFD para el diseño, ejecución y depuración de diagramas de flujo.
MimeType=application/x-dfx;application/x-dfd;application/x-dfdx;
Categories=Education;Development;
DESKTOP_EOF

cat > "$PKG_DIR/usr/share/mime/packages/${APP_NAME}.xml" << 'MIME_EOF'
<?xml version="1.0" encoding="utf-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
<mime-type type="application/x-dfx">
  <glob pattern="*.dfx"/>
  <comment>Archivo de diagrama de flujo de datos df-decode</comment>
  <icon name="x-office-document" />
</mime-type>
<mime-type type="application/x-dfd">
  <glob pattern="*.dfd"/>
  <comment>Archivo de diagrama de flujo clásico DFD</comment>
  <icon name="x-office-document" />
</mime-type>
<mime-type type="application/x-dfdx">
  <glob pattern="*.dfdx"/>
  <comment>Archivo de diagrama df-decode formato JSON</comment>
  <icon name="x-office-document" />
</mime-type>
</mime-info>
MIME_EOF

cat > "$PKG_DIR/DEBIAN/control" << EOF
Package: ${APP_NAME}
Version: ${APP_VERSION}
Section: education
Priority: optional
Architecture: ${ARCH}
Maintainer: Walther Curo De La Cruz <walther@dfdecode.app>
Depends: libgtk-3-0, libgl1, xdg-utils
Homepage: https://github.com/walthercurodelacruz/DF-DECODE
Description: Launcher Nativo y Entorno de Diagramas de Flujo df-decode v1.1
 df-decode v1.1 es una implementación original desde cero, inspirada en el clásico
 software educativo DFD, con launcher nativo en Rust y servidor HTTP local para
 trabajar en el navegador 100% offline.
EOF

install -m 0755 "$ROOT_DIR/scripts/postinst" "$PKG_DIR/DEBIAN/postinst"
install -m 0755 "$ROOT_DIR/scripts/postrm" "$PKG_DIR/DEBIAN/postrm"

echo "[2/3] Empaquetando DEB..."
dpkg-deb --build "$PKG_DIR" "$OUT_DEB"
echo "[3/3] Generado: $OUT_DEB"
