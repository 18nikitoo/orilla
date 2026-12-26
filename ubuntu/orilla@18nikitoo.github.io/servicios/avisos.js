// Avisos de Claude Code. ganchos/avisar.sh deja cada evento como un archivo en la
// carpeta de la sesión, que solo puede leer esta persona.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Shell from 'gi://Shell';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as MessageTray from 'resource:///org/gnome/shell/ui/messageTray.js';

const MAX = 4 * 1024 * 1024; // el último mensaje de Claude viene entero
const VENCE_MS = 30 * 60 * 1000; // una tarea sin noticias ya no cuenta como activa
export const CARPETA = GLib.build_filenamev([GLib.get_user_runtime_dir(), 'orilla', 'avisos']);

const corto = (t, n = 160) => {
  const s = String(t ?? '').replace(/\[([^\]]+)\]\([^)]*\)/g, '$1').replace(/^#+\s*|\*\*|`/gm, '').replace(/\s+/g, ' ').trim();
  return s.length > n ? `${s.slice(0, n - 1)}…` : s;
};

export class Avisos {
  constructor({icono, alTrabajar}) {
    this._icono = icono;
    this._alTrabajar = alTrabajar;
    this._trabajando = new Map(); // sesión -> {proyecto, desde}
    GLib.mkdir_with_parents(CARPETA, 0o700);
    this._dir = Gio.File.new_for_path(CARPETA);
    this._mirador = this._dir.monitor_directory(Gio.FileMonitorFlags.WATCH_MOVES, null);
    this._mirador.connect('changed', (_m, f, otro, tipo) => {
      const nuevo = tipo === Gio.FileMonitorEvent.RENAMED ? otro : tipo === Gio.FileMonitorEvent.MOVED_IN ? f : null;
      if (nuevo) this._leer(nuevo);
    });
  }

  destruir() {
    this._cerrado = true;
    this._mirador.cancel();
    this._fuente?.destroy();
  }

  async _leer(archivo) {
    if (!archivo.get_basename().endsWith('.json')) return;
    try {
      const info = archivo.query_info('standard::size,standard::type', Gio.FileQueryInfoFlags.NOFOLLOW_SYMLINKS, null);
      if (info.get_file_type() !== Gio.FileType.REGULAR || info.get_size() > MAX) return;
      const datos = await new Promise((bien, mal) => archivo.load_contents_async(null, (_a, r) => {
        try { bien(archivo.load_contents_finish(r)[1]); } catch (e) { mal(e); }
      }));
      if (!this._cerrado) this._procesar(JSON.parse(new TextDecoder().decode(datos)));
    } catch (e) {
      console.warn(`[orilla] aviso: ${e.message}`);
    } finally {
      archivo.delete_async(GLib.PRIORITY_LOW, null, () => {});
    }
  }

  _procesar(e) {
    const sesion = String(e.session_id ?? '');
    const proyecto = e.cwd && e.cwd !== GLib.get_home_dir() ? GLib.path_get_basename(e.cwd) : 'Claude Code';
    switch (e.hook_event_name) {
      case 'UserPromptSubmit':
        this._trabajando.set(sesion, {proyecto, desde: Date.now()});
        break;
      case 'Stop':
        this._trabajando.delete(sesion);
        this._mostrar(`Listo: ${proyecto}`, corto(e.last_assistant_message) || 'Claude terminó de responder');
        break;
      case 'Notification':
        if (e.notification_type === 'permission_prompt' || /permission|approv/i.test(e.message ?? '')) {
          this._mostrar(`Necesita tu permiso: ${proyecto}`, corto(e.message), true);
        } else {
          this._trabajando.delete(sesion);
          this._mostrar(`Te espera: ${proyecto}`, corto(e.message));
        }
        break;
      case 'SessionEnd':
        this._trabajando.delete(sesion);
        break;
    }
    const limite = Date.now() - VENCE_MS;
    for (const [s, t] of this._trabajando) if (t.desde < limite) this._trabajando.delete(s);
    this._alTrabajar([...this._trabajando.values()].map(t => t.proyecto));
  }

  // Son avisos normales de Ubuntu: quedan en su lista y respetan No molestar.
  _mostrar(titulo, cuerpo, urgente = false) {
    if (!this._fuente) {
      this._fuente = new MessageTray.Source({title: 'Claude Code', icon: this._icono});
      this._fuente.connect('destroy', () => { this._fuente = null; });
      Main.messageTray.add(this._fuente);
    }
    const n = new MessageTray.Notification({source: this._fuente, title: titulo, body: cuerpo, urgency: urgente ? MessageTray.Urgency.HIGH : MessageTray.Urgency.NORMAL});
    n.connect('activated', () => this._irATerminal());
    this._fuente.addNotification(n);
  }

  _irATerminal() {
    const esTerminal = a => a.get_app_info()?.get_string('Categories')?.includes('TerminalEmulator');
    Shell.AppSystem.get_default().get_running().find(esTerminal)?.activate();
  }
}
