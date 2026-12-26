#!/bin/bash
# Arma el .deb de Orilla para Ubuntu 26.04. Uso, desde Linux: ubuntu/empaquetar.sh carpeta-de-salida
set -euo pipefail
AQUI=$(cd "$(dirname "$0")" && pwd); SALIDA=$(realpath "$1")
U=orilla@18nikitoo.github.io
VERSION=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["version-name"])' "$AQUI/$U/metadata.json")
R=$(mktemp -d); trap 'rm -rf "$R"' EXIT
E=$R/usr/share/gnome-shell/extensions/$U
mkdir -p "$R/DEBIAN" "$R/usr/bin" "$R/usr/share/"{applications,doc/orilla,gnome-shell/extensions} "$R/usr/share/icons/hicolor/scalable/apps"
cp -r "$AQUI/$U" "$E"
sh "$AQUI/estilos.sh" "$E"
glib-compile-schemas --strict "$E/schemas"
cp "$E/img/orilla.svg" "$R/usr/share/icons/hicolor/scalable/apps/orilla.svg"
cp "$AQUI/../LICENSE" "$R/usr/share/doc/orilla/copyright"
cp "$AQUI/orilla.sh" "$R/usr/bin/orilla"
cat > "$R/usr/share/applications/orilla.desktop" <<'FIN'
[Desktop Entry]
Type=Application
Name=Orilla
Comment=Tu escritorio en los bordes, centrado en Claude
Exec=/usr/bin/orilla
Icon=orilla
Categories=Settings;GNOME;
Keywords=Claude;escritorio;dock;
FIN
cat > "$R/DEBIAN/control" <<FIN
Package: orilla
Version: $VERSION
Architecture: all
Maintainer: 18nikitoo <170916726+18nikitoo@users.noreply.github.com>
Section: gnome
Priority: optional
Depends: gnome-shell (>= 50), gnome-shell (<< 51~), gjs, libglib2.0-bin, gnome-shell-extension-prefs | gnome-shell-common
Installed-Size: $(du -sk "$R" | cut -f1)
Homepage: https://github.com/18nikitoo/orilla
Description: Orilla, escritorio en los bordes y centrado en Claude
 Isla arriba con Claude, hora, calendario y avisos; dock al costado y sistema a
 la derecha. Usa las piezas reales de Ubuntu y las devuelve al apagarse.
FIN
find "$R" -type d -exec chmod 755 {} +
find "$R" -type f -exec chmod 644 {} +
chmod 755 "$R/usr/bin/orilla"
dpkg-deb --root-owner-group -Zxz -b "$R" "$SALIDA/orilla_${VERSION}_ubuntu.deb"
