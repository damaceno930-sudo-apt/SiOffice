#!/usr/bin/env bash
# Gera o pacote RPM do SiOffice para o host x86_64.
# O release Fedora deve ser executado em runner/container x86_64.
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
VERSION=${SIOFFICE_VERSION:-0.1.0}
OUT=${SIOFFICE_RPM_OUT:-"$ROOT/dist/rpm"}
ARCH=$(uname -m)

if [[ "$ARCH" != "x86_64" ]]; then
  echo "erro: este script de release RPM exige host x86_64; arquitetura detectada: $ARCH" >&2
  exit 2
fi
command -v rpmbuild >/dev/null || {
  echo "erro: rpmbuild não está instalado" >&2
  exit 2
}

rm -rf "$OUT"
TOP="$OUT/rpmbuild"
mkdir -p "$TOP/BUILD" "$TOP/BUILDROOT" "$TOP/RPMS" "$TOP/SOURCES" "$TOP/SPECS" "$TOP/SRPMS"

cargo build --release --locked -p sioffice
BIN="$ROOT/target/release/sioffice"
test -x "$BIN"
file -b "$BIN" | grep -Eqi 'x86-64' || {
  echo "erro: o binário não é x86-64" >&2
  file "$BIN" >&2
  exit 3
}

cat > "$TOP/SPECS/sioffice.spec" <<EOF
Name:           sioffice
Version:        $VERSION
Release:        1%{?dist}
Summary:        Suíte de escritório SiOffice
License:        Apache-2.0
URL:            https://github.com/damaceno930-sudo-apt/SiOffice
BuildArch:      x86_64

%description
Aplicativo SiOffice para teste do workspace atual.

%prep

%build

%install
install -D -m 0755 $BIN %{buildroot}%{_bindir}/sioffice
install -D -m 0644 $ROOT/LICENSE %{buildroot}%{_docdir}/sioffice/LICENSE
install -D -m 0644 $ROOT/NOTICE %{buildroot}%{_docdir}/sioffice/NOTICE
install -D -m 0644 $ROOT/apps/sioffice/assets/sioffice.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/sioffice.png
install -D -m 0644 /dev/stdin %{buildroot}%{_datadir}/applications/sioffice.desktop <<'DESKTOP'
[Desktop Entry]
Name=SiOffice
Comment=Suíte de escritório SiOffice
Exec=sioffice
Terminal=false
Type=Application
Categories=Office;
DESKTOP

%files
%{_bindir}/sioffice
%{_datadir}/applications/sioffice.desktop
%{_datadir}/icons/hicolor/256x256/apps/sioffice.png
%doc %{_docdir}/sioffice/LICENSE
%doc %{_docdir}/sioffice/NOTICE

%changelog
* Tue Dec 30 2026 SiOffice Team - $VERSION-1
- Pacote de teste Fedora AMD64.
EOF

rpmbuild --define "_topdir $TOP" -bb "$TOP/SPECS/sioffice.spec"
RPM=$(find "$TOP/RPMS/x86_64" -maxdepth 1 -type f -name '*.rpm' -print -quit)
test -n "$RPM"
mkdir -p "$OUT"
cp "$RPM" "$OUT/sioffice-$VERSION-1.x86_64.rpm"
(cd "$OUT" && sha256sum "sioffice-$VERSION-1.x86_64.rpm" > SHA256SUMS)
rpm -qpi "$OUT/sioffice-$VERSION-1.x86_64.rpm"
echo "artefato: $OUT/sioffice-$VERSION-1.x86_64.rpm"
