#!/bin/sh
# Lo que abre el ícono de Orilla: la enciende o, si ya corre, muestra su Configuración.
U=orilla@18nikitoo.github.io
avisar() {
  gdbus call --session -d org.freedesktop.Notifications -o /org/freedesktop/Notifications \
    -m org.freedesktop.Notifications.Notify Orilla 0 orilla "$1" "$2" '[]' '{}' 8000 >/dev/null
}
gsettings set org.gnome.shell disable-user-extensions false
if ! gnome-extensions info "$U" >/dev/null 2>&1; then
  # Ubuntu solo descubre las extensiones nuevas al iniciar sesión: queda encendida para entonces.
  gjs -c 'const s = new imports.gi.Gio.Settings({schema_id: "org.gnome.shell"}), a = s.get_strv("enabled-extensions");
    if (!a.includes(ARGV[0])) s.set_strv("enabled-extensions", [...a, ARGV[0]]); imports.gi.Gio.Settings.sync();' "$U"
  avisar 'Falta un paso' 'Cierra sesión y vuelve a entrar: Orilla se enciende sola.'
elif gnome-extensions list --active | grep -qx "$U"; then
  exec gnome-extensions prefs "$U"
else
  gnome-extensions enable "$U"
fi
