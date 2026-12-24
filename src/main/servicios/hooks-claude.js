// Instala o quita los hooks de Orilla en la configuración de Claude Code
// (~/.claude/settings.json). Solo toca las entradas de Orilla: el resto de la
// configuración queda igual, y antes de cambiar nada se guarda un respaldo.
const { app } = require('electron');
const fs = require('fs');
const os = require('os');
const path = require('path');
const nativo = require('./nativo');

const EVENTOS = ['UserPromptSubmit', 'Notification', 'Stop', 'SessionEnd'];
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

// Lo que se agrega, para mostrarlo antes de instalar.
// Con `args`, Claude Code abre el programa directo, sin terminal de por medio.
function entradas() {
  const command = programa().replace(/\\/g, '/');
  return Object.fromEntries(EVENTOS.map((ev) => [ev, [{ hooks: [{ type: 'command', command, args: [ev], timeout: 5 }] }]]));
}

async function prepararPrograma() {
  const nuevo = await nativo.compilarAviso();
  if (fs.existsSync(programa()) && fs.readFileSync(programa()).equals(fs.readFileSync(nuevo))) return;
  fs.copyFileSync(nuevo, programa());
}

async function instalar() {
  try {
    await prepararPrograma();
  } catch (e) {
    console.warn('[orilla] avisos:', e.message);
    throw new Error('No se pudo preparar el programa de avisos en este equipo.');
  }
  const datos = leer();
  const hooks = datos.hooks ?? {};
  for (const [ev, grupos] of Object.entries(entradas())) {
    hooks[ev] = [...(hooks[ev] ?? []).filter((g) => !esDeOrilla(g)), ...grupos];
  }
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

module.exports = { instalado, instalar, quitar, entradas, actualizarPrograma, AJUSTES };
