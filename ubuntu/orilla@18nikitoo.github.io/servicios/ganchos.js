// Enciende o apaga los avisos en la configuración de Claude Code (~/.claude/settings.json).
// Solo agrega o quita lo de Orilla y deja una copia de la configuración anterior.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

const EVENTOS = ['UserPromptSubmit', 'Stop', 'Notification', 'SessionEnd'];
const MARCA = 'orilla@18nikitoo.github.io/ganchos/avisar.sh';
const carpeta = GLib.build_filenamev([GLib.get_home_dir(), '.claude']);
const ruta = GLib.build_filenamev([carpeta, 'settings.json']);

function leer() {
  if (!GLib.file_test(ruta, GLib.FileTest.EXISTS)) return {};
  const datos = JSON.parse(new TextDecoder().decode(GLib.file_get_contents(ruta)[1]));
  if (!datos || typeof datos !== 'object' || Array.isArray(datos)) throw new Error('la configuración de Claude Code no se entiende');
  return datos;
}

function guardar(datos) {
  GLib.mkdir_with_parents(carpeta, 0o700);
  const archivo = Gio.File.new_for_path(ruta);
  if (archivo.query_exists(null)) archivo.copy(Gio.File.new_for_path(`${ruta}.antes-de-orilla`), Gio.FileCopyFlags.OVERWRITE, null, null);
  archivo.replace_contents(new TextEncoder().encode(`${JSON.stringify(datos, null, 2)}\n`), null, false, Gio.FileCreateFlags.PRIVATE, null);
}

const esMio = g => g?.hooks?.some(h => String(h?.command ?? '').includes(MARCA));

// Si se desinstala Orilla sin apagar los avisos, no hace nada y Claude Code sigue igual.
const orden = extension => `f="${extension}/ganchos/avisar.sh"; [ ! -f "$f" ] || /bin/sh "$f"`;

export function encendidos() {
  try { return EVENTOS.every(e => leer().hooks?.[e]?.some(esMio)); } catch { return false; }
}

export function encender(si, extension) {
  const datos = leer(); // si no se entiende, falla antes de tocar nada
  const hooks = {...datos.hooks};
  for (const e of EVENTOS) {
    const otros = (hooks[e] ?? []).filter(g => !esMio(g));
    if (si) otros.push({hooks: [{type: 'command', command: orden(extension), timeout: 5}]});
    if (otros.length) hooks[e] = otros;
    else delete hooks[e];
  }
  if (Object.keys(hooks).length) datos.hooks = hooks;
  else delete datos.hooks;
  guardar(datos);
}
