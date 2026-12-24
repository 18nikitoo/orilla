// Proyectos recientes de Claude Code y abrir Claude en uno de ellos.
// Claude Code guarda cada conversación en ~/.claude/projects/<carpeta>/*.jsonl.
// De ahí solo se saca la carpeta de trabajo ("cwd") y la fecha.
const { spawn } = require('child_process');
const fs = require('fs/promises');
const { existsSync } = require('fs');
const os = require('os');
const path = require('path');
const claudeCli = require('./claude-cli');

const RAIZ = path.join(os.homedir(), '.claude', 'projects');
const MAX = 20;
const LEER = 256 * 1024;
// Carpetas temporales o internas: no son proyectos del usuario.
const FUERA = [os.tmpdir(), path.join(process.env.LOCALAPPDATA || os.tmpdir(), 'Claude-Data'), process.env.APPDATA, path.join(os.homedir(), '.orilla')].filter(Boolean).map((d) => d.toLowerCase() + path.sep);

const rutas = new Map(); // carpeta de conversaciones -> carpeta del proyecto
let ultimos = [];

async function carpetaDe(archivo) {
  const f = await fs.open(archivo);
  try {
    const { buffer, bytesRead } = await f.read(Buffer.alloc(LEER), 0, LEER, 0);
    const m = buffer.toString('utf8', 0, bytesRead).match(/"cwd":("(?:[^"\\]|\\.)*")/);
    return m ? JSON.parse(m[1]) : null;
  } finally {
    await f.close();
  }
}

async function leerCarpeta(nombre) {
  const dir = path.join(RAIZ, nombre);
  const archivos = (await fs.readdir(dir)).filter((a) => a.endsWith('.jsonl')).map((a) => path.join(dir, a));
  const conFecha = await Promise.all(archivos.map(async (a) => ({ a, fecha: (await fs.stat(a)).mtimeMs })));
  conFecha.sort((x, y) => y.fecha - x.fecha);
  if (!conFecha.length) return null;
  for (const { a } of conFecha.slice(0, 3)) {
    if (rutas.has(nombre)) break;
    const ruta = await carpetaDe(a);
    if (ruta) rutas.set(nombre, ruta);
  }
  const ruta = rutas.get(nombre);
  return ruta ? { ruta: path.normalize(ruta), fecha: conFecha[0].fecha } : null;
}

const esProyecto = (ruta) => {
  const r = ruta.toLowerCase() + path.sep;
  return path.isAbsolute(ruta) && !FUERA.some((f) => r.startsWith(f)) && !/[\\/]\.claude[\\/]/.test(r) && existsSync(ruta);
};

const casa = os.homedir();
const corta = (ruta) => (ruta.toLowerCase().startsWith(casa.toLowerCase() + path.sep) ? `~${ruta.slice(casa.length)}` : ruta);

// [{ nombre, ruta, corta, fecha }], del más reciente al más antiguo.
async function recientes() {
  const nombres = await fs.readdir(RAIZ).catch(() => []);
  const leidos = await Promise.all(nombres.map((n) => leerCarpeta(n).catch(() => null)));
  const unicos = new Map();
  for (const p of leidos.filter(Boolean).sort((a, b) => b.fecha - a.fecha)) {
    const clave = p.ruta.toLowerCase();
    if (!unicos.has(clave) && esProyecto(p.ruta)) unicos.set(clave, p);
  }
  ultimos = [...unicos.values()].slice(0, MAX).map((p) => ({ ...p, nombre: path.basename(p.ruta) || p.ruta, corta: corta(p.ruta) }));
  return ultimos;
}

// Abre un programa de consola en una carpeta: en Windows Terminal si está, o en una consola normal.
function enTerminal(ruta, exe, args = []) {
  const wt = path.join(process.env.LOCALAPPDATA || '', 'Microsoft', 'WindowsApps', 'wt.exe');
  const hayWt = existsSync(path.dirname(wt)) && require('fs').readdirSync(path.dirname(wt)).includes('wt.exe');
  // En wt el ";" separa órdenes: en una ruta va escapado.
  const sinPuntoComa = (t) => t.replace(/;/g, '\\;');
  const [programa, lista] = hayWt
    ? [wt, ['-d', ruta, exe, ...args].map(sinPuntoComa)]
    : ['conhost.exe', [exe, ...args]];
  return new Promise((listo) => {
    const p = spawn(programa, lista, { cwd: ruta, env: claudeCli.entornoUsuario(), detached: true, stdio: 'ignore' });
    p.on('error', () => listo(false));
    p.on('spawn', () => {
      p.unref();
      listo(true);
    });
  });
}

async function abrir(ruta) {
  const p = ultimos.find((x) => x.ruta === ruta); // solo carpetas de la lista
  if (!p || !existsSync(p.ruta)) return { ok: false, texto: 'Esa carpeta ya no existe.' };
  const exe = claudeCli.ejecutable();
  if (!exe) return { ok: false, texto: 'Claude Code no está instalado en este equipo.' };
  return (await enTerminal(p.ruta, exe)) ? { ok: true } : { ok: false, texto: 'No se pudo abrir la terminal.' };
}

module.exports = { recientes, abrir, enTerminal };
