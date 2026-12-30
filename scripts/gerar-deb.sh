#!/usr/bin/env bash
# Gera o pacote DEB do SiOffice para a arquitetura do host.
# O release AMD64 deve ser executado em runner Ubuntu x86_64.
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
VERSION=${SIOFFICE_VERSION:-0.1.0}
OUT=${SIOFFICE_DEB_OUT:-"$ROOT/dist/deb"}
ARCH=$(dpkg --print-architecture)

if [[ "$ARCH" != "amd64" ]]; then
  echo "erro: este script de release DEB exige host amd64; arquitetura detectada: $ARCH" >&2
  exit 2
fi

rm -rf "$OUT"
PKG="$OUT/sioffice-$VERSION-amd64"
mkdir -p "$PKG/DEBIAN" "$PKG/usr/bin" \
  "$PKG/usr/share/applications" "$PKG/usr/share/doc/sioffice" \
  "$PKG/usr/share/icons/hicolor/256x256/apps"

cargo build --release --locked -p sioffice
BIN="$ROOT/target/release/sioffice"
test -x "$BIN"
file -b "$BIN" | grep -Eqi 'x86-64' || {
  echo "erro: o binário não é x86-64" >&2
  file "$BIN" >&2
  exit 3
}

cat > "$PKG/DEBIAN/control" <<EOF
Package: sioffice
Version: $VERSION
Section: office
Priority: optional
Architecture: amd64
Maintainer: SiOffice <sioffice@localhost>
Description: Suíte de escritório SiOffice
 Aplicativo SiOffice para teste do workspace atual.
EOF

install -m 0755 "$BIN" "$PKG/usr/bin/sioffice"
cat > "$PKG/usr/share/applications/sioffice.desktop" <<'EOF'
[Desktop Entry]
Name=SiOffice
Comment=Suíte de escritório SiOffice
Exec=sioffice
Terminal=false
Type=Application
Categories=Office;
EOF
install -m 0644 "$ROOT/LICENSE" "$PKG/usr/share/doc/sioffice/LICENSE"
install -m 0644 "$ROOT/NOTICE" "$PKG/usr/share/doc/sioffice/NOTICE"
cat > "$PKG/usr/share/doc/sioffice/README.md" <<'EOF'
# SiOffice — pacote de teste

Pacote gerado a partir do checkout SiOffice para validação manual.
Consulte o repositório e `NOTICE` para o estado de licenças e limitações.
EOF

if [[ -f "$ROOT/apps/sioffice/assets/sioffice.png" ]]; then
  install -m 0644 "$ROOT/apps/sioffice/assets/sioffice.png" \
    "$PKG/usr/share/icons/hicolor/256x256/apps/sioffice.png"
fi

dpkg-deb --build --root-owner-group -Zgzip "$PKG" "$OUT/sioffice-$VERSION-amd64.deb"
dpkg-deb --info "$OUT/sioffice-$VERSION-amd64.deb" | grep -E 'Package:|Version:|Architecture:'
(cd "$OUT" && sha256sum "sioffice-$VERSION-amd64.deb" > SHA256SUMS)
echo "artefato: $OUT/sioffice-$VERSION-amd64.deb"
