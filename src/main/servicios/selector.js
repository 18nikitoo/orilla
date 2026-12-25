// Alt + Tab de Orilla: qué ventanas se muestran, cuál está elegida y abrirla.
// Las teclas y las miniaturas llegan de nativo/Selector.cs. Las miniaturas solo pasan
// a la vista: no se guardan en disco ni salen del equipo.
const { powerMonitor } = require('electron');
const ventana = require('../ventanas/selector');
const config = require('./config');
const dock = require('./dock');
const vidrio = require('./vidrio');
const enviar = require('./ayudante').canal('selector');

const DEMORA = 50; // ms: si Alt se suelta antes, se cambia sin mostrar nada
const SALIDA = 160; // ms de la animación al irse (ver static/selector.css)

let win = null;
let sesion = null; // { pasos, soltada, ventanas, indice, columnas, visible }
let esconder = null;

const vuelta = (i, n) => ((i % n) + n) % n;
// "Descargas - Google Chrome" queda en "Descargas": el ícono ya dice qué app es.
function sinApp(titulo, ...nombres) {
  const n = nombres.find((x) => x && titulo.endsWith(x) && /\s[-–—]\s$/.test(titulo.slice(0, -x.length)));
  return n ? titulo.slice(0, -n.length).replace(/\s+[-–—]\s+$/, '') || titulo : titulo;
}
const aVista = (canal, datos) => win && !win.isDestroyed() && win.webContents.send(canal, datos);

// Prende o apaga según Configuración. También se llama si el auxiliar se reinició.
function aplicar() {
  const si = config.cargar().selector;
  if (si && (!win || win.isDestroyed())) {
    win = ventana.crear(config.escala());
    dock.preparar();
  }
  if (!si) {
    cerrar();
    if (win && !win.isDestroyed()) win.destroy();
    win = null;
  }
  return enviar(`vigilar ${si ? 1 : 0}`);
}

function iniciar() {
  // Al volver de suspender, Windows puede haber soltado el teclado.
  for (const e of ['resume', 'unlock-screen']) powerMonitor.on(e, () => config.cargar().selector && enviar('vigilar 1'));
  return aplicar();
}

function cerrar() {
  const estaba = sesion?.visible;
  clearTimeout(sesion?.espera);
  sesion = null;
  if (!estaba) return;
  aVista('selector', null);
  clearTimeout(esconder);
  esconder = setTimeout(() => !sesion && win && !win.isDestroyed() && win.hide(), SALIDA);
}

async function abrir(d) {
  cerrar();
  const s = { pasos: d, soltada: false };
  sesion = s;
  const r = await enviar('ventanas');
  if (sesion !== s) return; // se canceló o empezó otra
  const nuestras = new Set(vidrio.piezas());
  const lista = (r.ventanas ?? []).filter((v) => !nuestras.has(v.h));
  if (!lista.length) {
    enviar('cerrar');
    return cerrar();
  }
  // Se parte de la ventana en uso. Si no hay ninguna, la primera ya es otra.
  const base = lista[0].h === r.frente || s.pasos < 0 ? 0 : -1;
  s.ventanas = lista;
  s.indice = vuelta(base + s.pasos, lista.length);
  if (s.soltada) return elegir();
  s.espera = setTimeout(() => mostrar(s), DEMORA);
}

function mostrar(s) {
  const escala = config.escala();
  const apps = dock.describir(s.ventanas);
  if (sesion !== s || !win || win.isDestroyed()) return;
  const r = ventana.rejilla(s.ventanas.length, escala);
  s.columnas = r.columnas;
  s.visible = true;
  clearTimeout(esconder);
  win.setBounds(ventana.limites(r, escala));
  aVista('selector', {
    columnas: r.columnas,
    indice: s.indice,
    ventanas: s.ventanas.map((v, i) => ({ h: v.h, titulo: sinApp(v.titulo, v.programa, apps[i]?.nombre), min: v.min, app: apps[i]?.id ?? null, nombre: apps[i]?.nombre ?? v.programa }))
  });
  win.showInactive();
  win.moveTop();
  const abiertas = s.ventanas.filter((v) => !v.min).map((v) => v.h);
  const f = ventana.medidaFoto(escala);
  if (abiertas.length) enviar(`fotos ${f.ancho} ${f.alto} ${abiertas.join(',')}`);
}

function mover(d) {
  if (!sesion?.ventanas) return sesion && (sesion.pasos += d);
  sesion.indice = vuelta(sesion.indice + d, sesion.ventanas.length);
  if (sesion.visible) aVista('selector-indice', sesion.indice);
}

// Arriba y abajo: misma columna de la otra fila; sin otra fila no hace nada.
function moverFila(d) {
  const i = (sesion?.indice ?? 0) + d * (sesion?.columnas ?? Infinity);
  const n = sesion?.ventanas?.length ?? 0;
  if (i >= 0 && i < n) mover(i - sesion.indice);
  else if (d > 0 && sesion?.visible && Math.floor(sesion.indice / sesion.columnas) < Math.floor((n - 1) / sesion.columnas)) mover(n - 1 - sesion.indice);
}

function elegir(h = sesion?.ventanas?.[sesion.indice]?.h) {
  if (!sesion?.ventanas?.some((v) => v.h === h)) return;
  cerrar();
  return enviar(`traer ${h}`);
}

// Lo que cuenta el programa auxiliar.
function recibir({ paso, d, h, jpg }) {
  if (paso === 'foto') return sesion?.visible && aVista('selector-foto', { h, jpg });
  if (paso === 'abrir') return abrir(d);
  if (!sesion) return;
  if (paso === 'mover') return mover(d);
  if (paso === 'fila') return moverFila(d);
  if (paso === 'cancelar') return cerrar();
  if (paso !== 'soltar') return;
  if (sesion.ventanas) return elegir();
  sesion.soltada = true; // la lista viene en camino
}

module.exports = { iniciar, aplicar, recibir, elegir };
