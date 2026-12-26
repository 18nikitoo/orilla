#!/bin/sh
# Lo ejecuta Claude Code: deja el evento para Orilla y sale. Nunca frena ni hace fallar a Claude.
[ -n "$ORILLA_INTERNO" ] && exit 0
d="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/orilla/avisos"
[ -d "$d" ] || exit 0
umask 077
t=$(mktemp "$d/.nuevo.XXXXXX") || exit 0
cat > "$t" && mv "$t" "$t.json" || rm -f "$t"
exit 0
