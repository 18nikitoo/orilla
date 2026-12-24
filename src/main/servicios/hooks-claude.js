// Instala o quita los hooks de Orilla en la configuración de Claude Code
// (~/.claude/settings.json). Solo toca las entradas de Orilla: el resto de la
// configuración queda igual, y antes de cambiar nada se guarda un respaldo.
const { app } = require('electron');
const fs = require('fs');
const os = require('os');
const path = require('path');
const nativo = require('./nativo');

const EVENTOS = ['UserPromptSubmit', 'Notification', 'Stop', 'SessionEnd'];
// Responder desde Orilla: el permiso espera hasta 10 min; el chat que terminó, hasta 8 h.
const ESPERA_PERMISO = 600;
const ESPERA_MENSAJE = 8 * 3600;
// Las dos últimas son de versiones anteriores, que usaban un script de Node.js.
const MARCAS = ['orilla-aviso.exe', 'orilla-hook.js', 'bloom-hook.js'];
const AJUSTES = path.join(os.homedir(), '.claude', 'settings.json');
// Copia con ruta fija: queda escrita en la configuración de Claude Code.
const programa = () => path.join(app.getPath('userData'), 'orilla-aviso.exe');

function leer() {
  if (!fs.existsSync(AJUSTES)) return {};
  return JSON.parse(fs.readFileSync(AJUSTES, 'utf8')); // si no es JSON válido, no se toca
}

function escribir(datos) {
  fs.mkdirSync(path.dirname(AJUSTES), { recursive: true });
  if (fs.existsSync(AJUSTES)) fs.copyFileSync(AJUSTES, `${AJUSTES}.orilla-respaldo`);
  fs.writeFileSync(AJUSTES, `${JSON.stringify(datos, null, 2)}\n`);
}

const esDeOrilla = (grupo) => (grupo?.hooks ?? []).some((h) => MARCAS.some((m) => String(h.command ?? '').includes(m)));

function instalado() {
  try {
    const hooks = leer().hooks ?? {};
    return EVENTOS.every((ev) => (hooks[ev] ?? []).some(esDeOrilla));
  } catch {
    return false;
  }
}

// "Responder desde Orilla" es aparte: la persona lo activa por separado.
function responde() {
  try {
    return instalado() && (leer().hooks.PermissionRequest ?? []).some(esDeOrilla);
  } catch {
    return false;
  }
}

// Lo que se agrega, para mostrarlo antes de instalar.
// Con `args`, Claude Code abre el programa directo, sin terminal de por medio.
const gancho = (uso, mas) => ({ hooks: [{ type: 'command', command: programa().replace(/\\/g, '/'), args: [uso], ...mas }] });
const entradasResponder = () => ({
  PermissionRequest: [gancho('PermissionRequest', { timeout: ESPERA_PERMISO })],
  Stop: [gancho('Esperar', { timeout: ESPERA_MENSAJE, asyncRewake: true })]
});
function entradas(responder = false) {
  const e = Object.fromEntries(EVENTOS.map((ev) => [ev, [gancho(ev, { timeout: 5 })]]));
  if (responder) for (const [ev, grupos] of Object.entries(entradasResponder())) e[ev] = [...(e[ev] ?? []), ...grupos];
  return e;
}

async function prepararPrograma() {
  const nuevo = await nativo.compilarAviso();
  if (fs.existsSync(programa()) && fs.readFileSync(programa()).equals(fs.readFileSync(nuevo))) return;
  // Puede estar abierto, esperando un mensaje: se aparta y se borra cuando termine.
  const carpeta = path.dirname(programa());
  if (fs.existsSync(programa())) fs.renameSync(programa(), path.join(carpeta, `orilla-aviso-anterior-${Date.now()}.exe`));
  fs.copyFileSync(nuevo, programa());
  for (const f of fs.readdirSync(carpeta)) if (/^orilla-aviso-anterior-\d+\.exe$/.test(f)) fs.rm(path.join(carpeta, f), () => {});
}

// Sin decir nada, conserva si se podía responder desde Orilla.
async function instalar(responder = responde()) {
  try {
    await prepararPrograma();
  } catch (e) {
    console.warn('[orilla] avisos:', e.message);
    throw new Error('No se pudo preparar el programa de avisos en este equipo.');
  }
  const datos = leer();
  const hooks = datos.hooks ?? {};
  for (const ev of Object.keys(hooks)) {
    hooks[ev] = hooks[ev].filter((g) => !esDeOrilla(g));
    if (!hooks[ev].length) delete hooks[ev];
  }
  for (const [ev, grupos] of Object.entries(entradas(responder))) hooks[ev] = [...(hooks[ev] ?? []), ...grupos];
  datos.hooks = hooks;
  escribir(datos);
}

function quitar() {
  const datos = leer();
  if (!datos.hooks) return;
  for (const ev of Object.keys(datos.hooks)) {
    datos.hooks[ev] = datos.hooks[ev].filter((g) => !esDeOrilla(g));
    if (!datos.hooks[ev].length) delete datos.hooks[ev];
  }
  if (!Object.keys(datos.hooks).length) delete datos.hooks;
  escribir(datos);
}

// Mantiene al día el programa si Orilla se actualiza.
async function actualizarPrograma() {
  if (instalado()) await prepararPrograma();
}

module.exports = { instalado, responde, instalar, quitar, entradas, entradasResponder, actualizarPrograma, AJUSTES };
