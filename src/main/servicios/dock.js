// Dock: junta las apps fijadas con las ventanas abiertas de Windows.
// Cada app tiene un id estable: el del modelo ('chrome'), 'app:<AppID>' si está
// en el menú Inicio, 'exe:<ruta>' si no aparece ahí, o 'web:…' si es una página
// guardada (ver servicios/paginas.js).
const { app } = require('electron');
const { spawn } = require('child_process');
const path = require('path');
const MODELO = require('../modelos/apps');
const apps = require('./apps');
const sistema = require('./sistema');
const config = require('./config');
const paginas = require('./paginas');

const MAX_FIJADAS = 14;
const conocidas = new Map(); // id -> { id, nombre, corto, appId?, ruta? }: lo único que se puede abrir o fijar
const iconos = new Map();
let ultimas = []; // último estado leído, para validar lo que piden las vistas

for (const a of MODELO) conocidas.set(a.id, { id: a.id, nombre: a.nombre, corto: a.corto ?? a.nombre, modelo: true });

const recordar = (a) => {
  if (!conocidas.has(a.id)) conocidas.set(a.id, a);
  return conocidas.get(a.id);
};

function conocida(id) {
  const p = paginas.buscar(id);
  return p ? { id, nombre: p.nombre, corto: p.nombre, web: true } : conocidas.get(id);
}

function porAppId(appId, nombre) {
  const m = MODELO.find((a) => (a.appId ?? a.aumid) === appId);
  return m ? conocidas.get(m.id) : recordar({ id: `app:${appId}`, nombre, corto: nombre, appId });
}

// A qué app pertenece una ventana.
function deVentana(v, inicio) {
  const enInicio = v.appId && inicio.find((a) => a.appId === v.appId);
  if (enInicio) return porAppId(enInicio.appId, enInicio.nombre);
  const exe = v.exe.toLowerCase();
  const m = MODELO.find((a) => a.procesos.includes(path.basename(exe)));
  // Las webs instaladas desde Chrome comparten programa, pero son otra app.
  if (m && !/_crx_/i.test(v.appId)) return conocidas.get(m.id);
  // Muchas apps clásicas figuran en Inicio con su ruta ("{carpeta}\app.exe").
  const porRuta = exe && inicio.find((a) => /\.exe$/i.test(a.appId) && exe.endsWith(a.appId.replace(/^\{[^}]+\}/, '').toLowerCase()));
  if (porRuta) return porAppId(porRuta.appId, porRuta.nombre);
  if (!exe) return null;
  return recordar({ id: `exe:${exe}`, nombre: v.programa, corto: v.programa, ruta: v.exe });
}

function fijadas() {
  const guardadas = config.cargar().fijadas;
  if (!Array.isArray(guardadas)) return MODELO.map((a) => conocidas.get(a.id));
  return guardadas
    .filter((a) => a && typeof a.id === 'string')
    .map((a) => conocida(a.id) ?? (a.appId || a.ruta ? recordar(a) : null))
    .filter(Boolean);
}

function guardar(lista) {
  // Las del modelo y las páginas se guardan solo con su id; las demás, con lo necesario para abrirlas.
  config.fijarInterno('fijadas', lista.map((a) => (a.modelo || a.web ? { id: a.id } : a)));
}

// [{ id, nombre, corto, fijada, activa, ventanas: [{ h, titulo, min }] }]
async function estado() {
  const [ventanas, inicio] = await Promise.all([sistema.ventanas(), apps.todas()]);
  const propias = ventanas.filter((v) => v.exe.toLowerCase() !== process.execPath.toLowerCase());
  // Vienen de la más reciente a la más antigua: la primera a la vista es la activa.
  const activa = propias.find((v) => !v.min && !v.encima) ?? propias.find((v) => !v.min);
  const lista = fijadas().map((a) => ({ ...a, fijada: true, activa: false, ventanas: [] }));
  const abiertas = new Map(lista.map((a) => [a.id, a]));
  for (const v of propias) {
    const a = deVentana(v, inicio);
    if (!a) continue;
    if (!abiertas.has(a.id)) {
      const nueva = { ...a, fijada: false, activa: false, ventanas: [] };
      abiertas.set(a.id, nueva);
      lista.push(nueva);
    }
    const e = abiertas.get(a.id);
    e.ventanas.push({ h: v.h, titulo: v.titulo, min: v.min });
    if (v === activa) e.activa = true;
  }
  // Las no fijadas, en orden fijo: por antigüedad cambiarían de lugar a cada rato.
  const sueltas = lista.filter((a) => !a.fijada);
  const orden = new Map(ultimas.filter((a) => !a.fijada).map((a, i) => [a.id, i]));
  sueltas.sort((a, b) => (orden.get(a.id) ?? 99) - (orden.get(b.id) ?? 99));
  ultimas = [...lista.filter((a) => a.fijada), ...sueltas];
  return ultimas;
}

// "Descargas - Google Chrome" queda en "Descargas": el ícono ya dice qué app es.
function sinApp(titulo, ...nombres) {
  const n = nombres.find((x) => x && titulo.endsWith(x) && /\s[-–—]\s$/.test(titulo.slice(0, -x.length)));
  return n ? titulo.slice(0, -n.length).replace(/\s+[-–—]\s+$/, '') || titulo : titulo;
}

// Alt + Tab y Windows + Tab: la app de cada ventana, en el mismo orden. Si la lista del menú Inicio
// aún no está leída no la espera: ahí importa más aparecer al instante.
let inicioListo = [];
const preparar = () => apps.todas().then((l) => { inicioListo = l; });
const describir = (ventanas) => ventanas.map((v) => deVentana(v, inicioListo));

// Apps que corren de fondo: [{ id, nombre }]
async function deFondo() {
  const [lista, inicio] = await Promise.all([sistema.deFondo(), apps.todas()]);
  const suyas = lista.filter((v) => v.exe.toLowerCase() !== process.execPath.toLowerCase()).map((v) => deVentana(v, inicio)).filter(Boolean);
  return [...new Map(suyas.map((a) => [a.id, { id: a.id, nombre: a.nombre }])).values()]
    .sort((a, b) => a.nombre.localeCompare(b.nombre, 'es', { sensitivity: 'base' }));
}

async function icono(id) {
  if (paginas.buscar(id)) return paginas.icono(id);
  if (iconos.has(id)) return iconos.get(id);
  const a = conocidas.get(id);
  if (!a) return null;
  let img = null;
  if (a.modelo) img = await apps.iconoModelo(id);
  else if (a.appId) img = await sistema.icono(a.appId);
  else if (a.ruta) img = await app.getFileIcon(a.ruta, { size: 'large' }).then((i) => i.toDataURL(), () => null);
  if (img) iconos.set(id, img);
  return img;
}

function abrir(id) {
  if (paginas.buscar(id)) return paginas.abrir(id);
  const a = conocidas.get(id);
  if (!a) return;
  if (a.modelo) apps.abrir(id);
  else if (a.appId) apps.abrirPorId(a.appId);
  else if (a.ruta) spawn(a.ruta, [], { detached: true, stdio: 'ignore', cwd: path.dirname(a.ruta) }).on('error', () => {}).unref();
}

// Tocar una app: la abre, la trae al frente o, si ya estaba al frente, la minimiza.
// Devuelve qué hizo, para que la vista anime.
async function tocar(id, { minimizar = true } = {}) {
  if (!conocida(id)) return null;
  const a = (await estado()).find((x) => x.id === id);
  if (!a?.ventanas.length) {
    abrir(id);
    return 'abierta';
  }
  const v = a.ventanas.find((x) => !x.min) ?? a.ventanas[0];
  if (a.activa && minimizar) {
    await sistema.ventana('minimizar', v.h);
    return 'minimizada';
  }
  await sistema.ventana('traer', v.h);
  return 'traida';
}

const esConocida = (h) => ultimas.some((a) => a.ventanas.some((v) => v.h === h));

async function traer(h) {
  if (esConocida(h)) await sistema.ventana('traer', h);
}

// La app desde donde corre una sesión de Claude Code, si está abierta.
const ORIGENES = {
  'claude-desktop': (a) => /^Claude_/.test(a.appId ?? '') || a.nombre === 'Claude',
  'claude-vscode': (a) => a.id === 'vscode',
  cli: (a) => a.id === 'terminal'
};
async function appDeOrigen(origen) {
  const es = Object.hasOwn(ORIGENES, origen ?? '') && ORIGENES[origen];
  return es ? (await estado()).find((x) => es(x) && x.ventanas.length) : undefined;
}
const origenAlFrente = async (origen) => !!(await appDeOrigen(origen))?.activa;

async function traerOrigen(origen) {
  const a = await appDeOrigen(origen);
  if (!a) return false;
  return sistema.ventana('traer', (a.ventanas.find((v) => !v.min) ?? a.ventanas[0]).h);
}

async function cerrar(id) {
  const a = (await estado()).find((x) => x.id === id);
  for (const v of a?.ventanas ?? []) await sistema.ventana('cerrar', v.h);
}

function fijar(id) {
  const lista = fijadas();
  if (!conocida(id) || lista.some((a) => a.id === id) || lista.length >= MAX_FIJADAS) return false;
  guardar([...lista, conocida(id)]);
  return true;
}

async function fijarDeInicio(appId) {
  const a = (await apps.todas()).find((x) => x.appId === appId);
  return a ? fijar(porAppId(a.appId, a.nombre).id) : false;
}

const estaFijada = (id) => fijadas().some((a) => a.id === id);
const quitar = (id) => guardar(fijadas().filter((a) => a.id !== id));

function ordenar(ids) {
  if (!Array.isArray(ids)) return;
  const lista = fijadas();
  const lugar = (a) => (ids.includes(a.id) ? ids.indexOf(a.id) : ids.length);
  guardar(lista.sort((a, b) => lugar(a) - lugar(b)));
}

module.exports = { estado, preparar, describir, sinApp, deFondo, porAppId, icono, abrir, tocar, traer, traerOrigen, origenAlFrente, cerrar, fijar, estaFijada, fijarDeInicio, quitar, ordenar };
