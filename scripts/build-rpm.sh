#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_NAME="df-decode"
if command -v node >/dev/null 2>&1; then
  APP_VERSION="$(node -p "require('$ROOT_DIR/package.json').version")"
else
  APP_VERSION="1.1.0"
fi
RPM_ARCH="$(uname -m)"
LAUNCHER_BIN="$ROOT_DIR/launcher/target/release/df-decode-launcher"
OUT_DIR="$ROOT_DIR/dist-installer"
OUT_RPM="$OUT_DIR/${APP_NAME}-${APP_VERSION}-1.${RPM_ARCH}.rpm"

[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

if ! command -v cargo >/dev/null 2>&1; then
  echo "Error: 'cargo' (Rust) is required." >&2
  exit 1
fi
if ! command -v rpmbuild >/dev/null 2>&1; then
  echo "Error: 'rpmbuild' is not installed. Install 'rpm-build' (Fedora/RHEL) or 'rpm' (Debian/Ubuntu)." >&2
  exit 1
fi

echo "[1/3] Compilando df-decode-launcher en Rust (release)..."
cargo build --manifest-path "$ROOT_DIR/launcher/Cargo.toml" --release

mkdir -p "$OUT_DIR"
TMP_TOPDIR="$(mktemp -d)"
trap 'rm -rf "$TMP_TOPDIR"' EXIT

mkdir -p "$TMP_TOPDIR"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS,tmp,rpmdb}

cat > "$TMP_TOPDIR/SPECS/${APP_NAME}.spec" << EOF
%global _build_id_links none
%global debug_package %{nil}
%global __strip /bin/true
%global __os_install_post %{nil}

Name:           ${APP_NAME}
Version:        ${APP_VERSION}
Release:        1
Summary:        Launcher Nativo y Entorno de Diagramas de Flujo df-decode v1.1
License:        GPL-3.0-only
URL:            https://github.com/walthercurodelacruz/DF-DECODE
Group:          Applications/Engineering
BuildArch:      ${RPM_ARCH}
AutoReqProv:    no
Requires:       (libGL or libGL1 or libEGL or libEGL1), (libxkbcommon or libxkbcommon0), xdg-utils

%description
df-decode v1.1 es una implementación original desde cero, inspirada en el clásico
software educativo DFD, con launcher nativo en Rust y servidor HTTP local para trabajar
en el navegador 100% offline.

%install
mkdir -p %{buildroot}/opt/${APP_NAME}
mkdir -p %{buildroot}/usr/bin
install -m 0755 "${LAUNCHER_BIN}" %{buildroot}/opt/${APP_NAME}/df-decode-launcher
if command -v strip >/dev/null 2>&1; then
  strip --strip-unneeded %{buildroot}/opt/${APP_NAME}/df-decode-launcher 2>/dev/null || true
fi

ln -sf /opt/${APP_NAME}/df-decode-launcher %{buildroot}/usr/bin/df-decode
ln -sf df-decode %{buildroot}/usr/bin/decod

cp -a "${ROOT_DIR}/index.html" "${ROOT_DIR}/tests.html" "${ROOT_DIR}/manifest.json" "${ROOT_DIR}/sw.js" "${ROOT_DIR}/LICENSE" "${ROOT_DIR}/README.md" "${ROOT_DIR}/CHANGELOG.md" %{buildroot}/opt/${APP_NAME}/
cp -a "${ROOT_DIR}/css" "${ROOT_DIR}/js" "${ROOT_DIR}/assets" "${ROOT_DIR}/tests" %{buildroot}/opt/${APP_NAME}/

mkdir -p %{buildroot}/usr/share/icons/hicolor/512x512/apps
mkdir -p %{buildroot}/usr/share/icons/hicolor/scalable/apps
cp -a "${ROOT_DIR}/assets/icon-512.png" %{buildroot}/usr/share/icons/hicolor/512x512/apps/${APP_NAME}.png
cp -a "${ROOT_DIR}/assets/icon.svg" %{buildroot}/usr/share/icons/hicolor/scalable/apps/${APP_NAME}.svg
find %{buildroot} -not -type l -exec chmod go-w {} +

mkdir -p %{buildroot}/usr/share/applications
cat > %{buildroot}/usr/share/applications/${APP_NAME}.desktop << 'DESKTOP_EOF'
[Desktop Entry]
Name=df-decode
GenericName=Editor de Diagramas de Flujo
Exec=/opt/df-decode/df-decode-launcher %U
Terminal=false
Type=Application
Icon=df-decode
StartupWMClass=df-decode
Comment=Launcher nativo y entorno DFD para el diseño, ejecución y depuración de diagramas de flujo.
Keywords=dfd;algoritmo;diagrama;flujo;pseudocodigo;
MimeType=application/x-dfx;application/x-dfd;application/x-dfdx;
Categories=Education;Development;
DESKTOP_EOF

mkdir -p %{buildroot}/usr/share/mime/packages
cat > %{buildroot}/usr/share/mime/packages/${APP_NAME}.xml << 'MIME_EOF'
<?xml version="1.0" encoding="utf-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
<mime-type type="application/x-dfx">
  <glob pattern="*.dfx"/>
  <comment>Archivo de diagrama de flujo de datos df-decode</comment>
  <icon name="df-decode" />
</mime-type>
<mime-type type="application/x-dfd">
  <glob pattern="*.dfd"/>
  <comment>Archivo de diagrama de flujo clásico DFD</comment>
  <icon name="df-decode" />
</mime-type>
<mime-type type="application/x-dfdx">
  <glob pattern="*.dfdx"/>
  <comment>Archivo de diagrama df-decode formato JSON</comment>
  <icon name="df-decode" />
</mime-type>
</mime-info>
MIME_EOF

%post
if [ -f "/etc/apparmor.d/df-decode" ]; then
  if command -v apparmor_parser >/dev/null 2>&1; then
    apparmor_parser -R /etc/apparmor.d/df-decode 2>/dev/null || true
  fi
  rm -f "/etc/apparmor.d/df-decode" 2>/dev/null || true
fi

if hash update-mime-database 2>/dev/null; then
  update-mime-database /usr/share/mime || true
fi
if hash update-desktop-database 2>/dev/null; then
  update-desktop-database /usr/share/applications || true
fi
if hash gtk-update-icon-cache 2>/dev/null; then
  gtk-update-icon-cache -f -t /usr/share/icons/hicolor 2>/dev/null || true
fi

%postun
if [ "\$1" = "0" ]; then
  if hash update-mime-database 2>/dev/null; then
    update-mime-database /usr/share/mime || true
  fi
  if hash update-desktop-database 2>/dev/null; then
    update-desktop-database /usr/share/applications || true
  fi
  if hash gtk-update-icon-cache 2>/dev/null; then
    gtk-update-icon-cache -f -t /usr/share/icons/hicolor 2>/dev/null || true
  fi
fi

%files
%defattr(-,root,root,-)
/opt/${APP_NAME}
/usr/bin/df-decode
/usr/bin/decod
/usr/share/icons/hicolor/512x512/apps/${APP_NAME}.png
/usr/share/icons/hicolor/scalable/apps/${APP_NAME}.svg
/usr/share/applications/${APP_NAME}.desktop
/usr/share/mime/packages/${APP_NAME}.xml
EOF

echo "[2/3] Empaquetando RPM..."
rpmbuild -bb \
  --define "_topdir $TMP_TOPDIR" \
  --define "_tmppath $TMP_TOPDIR/tmp" \
  --define "_dbpath $TMP_TOPDIR/rpmdb" \
  --define "_binary_payload w6.xzdio" \
  "$TMP_TOPDIR/SPECS/${APP_NAME}.spec"

BUILT_RPM="$(find "$TMP_TOPDIR/RPMS" -name '*.rpm' | head -n 1)"
if [ -z "$BUILT_RPM" ] || [ ! -f "$BUILT_RPM" ]; then
  echo "Error: RPM build completed but no .rpm file was found." >&2
  exit 1
fi

cp -f "$BUILT_RPM" "$OUT_RPM"
echo "[3/3] Generado: $OUT_RPM"
