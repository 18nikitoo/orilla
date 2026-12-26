// Preguntas a Claude a través de Claude Code, con la sesión de la persona. Orilla no lee
// ni guarda credenciales: solo pregunta si hay una sesión iniciada.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

const MODELO = 'sonnet';
const LIMITE_S = 120;
const VUELTAS = 6; // de la conversación, como contexto
const INSTRUCCIONES = [
  'Respondes desde un panel pequeño del escritorio de Ubuntu.',
  'Sé breve y directo, en el idioma de la pregunta.',
  'Escribe texto plano: sin Markdown, sin tablas y sin encabezados.',
].join(' ');
const SIN_SESION = /log ?in|authenticat|oauth|credential/i;

// GNOME no carga el perfil de la terminal: se busca donde lo dejan los instaladores.
export function ejecutable() {
  const casa = GLib.get_home_dir();
  const nvm = `${casa}/.nvm/versions/node`;
  const deNvm = [];
  try {
    const dir = Gio.File.new_for_path(nvm).enumerate_children('standard::name', Gio.FileQueryInfoFlags.NONE, null);
    for (const i of dir) deNvm.push(`${nvm}/${i.get_name()}/bin/claude`);
  } catch {}
  const candidatos = [`${casa}/.local/bin/claude`, `${casa}/.claude/local/claude`, `${casa}/.npm-global/bin/claude`, ...deNvm.sort().reverse(), '/usr/local/bin/claude', '/usr/bin/claude'];
  return candidatos.find(c => GLib.file_test(c, GLib.FileTest.IS_EXECUTABLE)) ?? GLib.find_program_in_path('claude');
}

// Sin claves de API ni variables de otra sesión: siempre la cuenta de la persona.
function lanzador(exe, banderas) {
  const l = new Gio.SubprocessLauncher({flags: banderas});
  for (const v of GLib.listenv()) if (/^(ANTHROPIC_|CLAUDECODE$|CLAUDE_CODE_)/i.test(v)) l.unsetenv(v);
  l.setenv('ORILLA_INTERNO', '1', true);
  // Instalado con npm, claude necesita encontrar a node al lado suyo.
  l.setenv('PATH', `${GLib.path_get_dirname(exe)}:${GLib.getenv('PATH') ?? '/usr/bin:/bin'}`, true);
  l.set_cwd(GLib.get_user_runtime_dir());
  return l;
}

const {STDIN_PIPE, STDOUT_PIPE, STDERR_SILENCE} = Gio.SubprocessFlags;

export async function sesion() {
  const exe = ejecutable();
  if (!exe) return {instalado: false, iniciada: false};
  try {
    const p = lanzador(exe, STDOUT_PIPE | STDERR_SILENCE).spawnv([exe, 'auth', 'status']);
    const salida = await new Promise((bien, mal) => p.communicate_utf8_async(null, null, (_p, r) => {
      try { bien(p.communicate_utf8_finish(r)[1]); } catch (e) { mal(e); }
    }));
    return {instalado: true, iniciada: JSON.parse(salida).loggedIn === true};
  } catch {
    return {instalado: true, iniciada: false};
  }
}

function armar(texto, historial) {
  if (!historial.length) return texto;
  const previo = historial.slice(-VUELTAS).map(h => `Usuario: ${h.pregunta}\nClaude: ${h.respuesta}`).join('\n\n');
  return `Conversación hasta ahora:\n${previo}\n\nNueva pregunta del usuario:\n${texto}`;
}

const leerLinea = d => new Promise((bien, mal) => d.read_line_async(GLib.PRIORITY_DEFAULT, null, (_d, r) => {
  try { bien(d.read_line_finish_utf8(r)[0]); } catch (e) { mal(e); }
}));

export class Pregunta {
  // alAvanzar recibe el texto acumulado. Devuelve {ok, texto} o {ok: false, motivo, texto}.
  async hacer(texto, historial, alAvanzar) {
    const exe = ejecutable();
    if (!exe) return {ok: false, motivo: 'instalar', texto: 'Claude Code no está instalado en este equipo.'};
    let acumulado = '', final = null;
    try {
      this._proceso = lanzador(exe, STDIN_PIPE | STDOUT_PIPE | STDERR_SILENCE).spawnv([
        exe, '-p', '--safe-mode', '--strict-mcp-config', '--tools', '', '--no-session-persistence',
        '--model', MODELO, '--append-system-prompt', INSTRUCCIONES,
        '--output-format', 'stream-json', '--verbose', '--include-partial-messages']);
      this._reloj = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, LIMITE_S, () => { this._reloj = 0; this._proceso?.force_exit(); return GLib.SOURCE_REMOVE; });
      const entrada = this._proceso.get_stdin_pipe();
      const datos = new TextEncoder().encode(armar(texto, historial));
      await new Promise((bien, mal) => entrada.write_all_async(datos, GLib.PRIORITY_DEFAULT, null, (_e, r) => {
        try { entrada.write_all_finish(r); entrada.close(null); bien(); } catch (e) { mal(e); }
      }));
      const salida = new Gio.DataInputStream({base_stream: this._proceso.get_stdout_pipe()});
      for (let l; (l = await leerLinea(salida)) !== null;) {
        let e;
        try { e = JSON.parse(l); } catch { continue; }
        if (e.type === 'stream_event' && e.event?.type === 'content_block_delta' && e.event.delta?.type === 'text_delta') {
          acumulado += e.event.delta.text;
          if (!this._cancelada) alAvanzar(acumulado);
        } else if (e.type === 'result') {
          final = e;
        }
      }
    } catch (e) {
      if (!this._cancelada) console.warn(`[orilla] claude: ${e.message}`);
    } finally {
      if (this._reloj) GLib.source_remove(this._reloj);
      this._reloj = 0;
      this._proceso = null;
    }
    if (this._cancelada) return {ok: false, motivo: 'cancelada', texto: acumulado};
    if (final && !final.is_error) return {ok: true, texto: String(final.result || acumulado).trim()};
    const detalle = String(final?.result ?? '');
    if (SIN_SESION.test(detalle)) return {ok: false, motivo: 'sesion', texto: 'Inicia sesión con tu cuenta de Claude para preguntar desde aquí.'};
    return {ok: false, motivo: 'error', texto: detalle.slice(0, 300) || 'Claude no respondió. Inténtalo de nuevo.'};
  }

  cancelar() {
    this._cancelada = true;
    this._proceso?.force_exit();
  }
}

// Una terminal de verdad: ahí la persona inicia sesión o trabaja. Orilla no ve lo que escribe.
export function enTerminal(...args) {
  const exe = ejecutable();
  if (!exe) return false;
  const terminales = [['xdg-terminal-exec'], ['ptyxis', '--'], ['gnome-terminal', '--'], ['kgx', '--']];
  const terminal = terminales.find(([t]) => GLib.find_program_in_path(t));
  if (!terminal) return false;
  const l = new Gio.SubprocessLauncher({flags: Gio.SubprocessFlags.NONE});
  l.set_cwd(GLib.get_home_dir());
  l.setenv('PATH', `${GLib.path_get_dirname(exe)}:${GLib.getenv('PATH') ?? '/usr/bin:/bin'}`, true);
  l.spawnv([...terminal, exe, ...args]);
  return true;
}
