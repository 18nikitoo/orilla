// Windows + Tab de Orilla: todas las ventanas y los escritorios de Windows.
// Las teclas, la lista y las miniaturas llegan de nativo/Selector.cs, y los escritorios
// de nativo/Escritorios.cs. Las miniaturas solo pasan a la vista: no se guardan en disco
// ni salen del equipo.
const { powerMonitor } = require('electron');
const ventana = require('../ventanas/panorama');
const config = require('./config');
const dock = require('./dock');
const fondo = require('./fondo');
const vidrio = require('./vidrio');
const enviar = require('./ayudante').canal('selector');

const SALIDA = 180; // ms de la animación al irse (ver static/panorama.css)
const CIERRE = 1200; // ms que se le dan a una app para cerrarse antes de mostrarla

let win = null;
let sesion = null; // { ventanas, frente, escritorios, actual, ocupada }
let esconder = null;
let avisar = () => {}; // (abierto): para que la barra quede a la vista

const viva = () => win && !win.isDestroyed();
const aVista = (canal, datos) => viva() && win.webContents.send(canal, datos);
const dormir = (ms) => new Promise((r) => setTimeout(r, ms));

// Prende o apaga según Configuración. También se llama si el auxiliar se reinició.
function aplicar() {
  const si = config.cargar().panorama;
  if (si && !viva()) {
    win = ventana.crear();
    // Tocar la barra u otra ventana también la cierra.
    win.on('blur', () => sesion?.lista && !sesion.ocupada && cerrar());
    // Al recibir el teclado sube y taparía la barra: se avisa otra vez.
    win.on('focus', () => sesion?.lista && avisar(true));
    dock.preparar();
    fondo.muestra();
  }
  if (!si) {
    cerrar();
    if (viva()) win.destroy();
    win = null;
  }
  return enviar(`vigilar-windows ${si ? 1 : 0}`);
}

function iniciar(alCambiar = avisar) {
  avisar = alCambiar;
  // Al volver de suspender, Windows puede haber soltado el teclado.
  for (const e of ['resume', 'unlock-screen']) powerMonitor.on(e, () => config.cargar().panorama && enviar('vigilar-windows 1'));
  return aplicar();
}

function cerrar() {
  const estaba = sesion?.lista;
  sesion = null;
  if (!estaba) return;
  aVista('panorama', null);
  avisar(false);
  clearTimeout(esconder);
  esconder = setTimeout(() => !sesion && viva() && win.hide(), SALIDA);
}

// Cerrar sin elegir: el teclado vuelve a donde estaba.
function salir() {
  const s = sesion;
  cerrar();
  if (!s?.lista || !win.isFocused()) return;
  if (s.frente === '0' || vidrio.piezas().includes(s.frente)) win.blur();
  else enviar(`traer ${s.frente}`);
}

// Lo que hay ahora mismo. false si no se pudo leer.
async function leer(s) {
  const r = await enviar('panorama');
  if (!r.ok) return false;
  const nuestras = new Set(vidrio.piezas());
  s.ventanas = r.ventanas.filter((v) => !nuestras.has(v.h));
  s.frente ??= r.frente;
  s.escritorios = r.escritorios;
  s.actual = r.actual;
  return true;
}

function datos(s) {
  const apps = dock.describir(s.ventanas);
  return {
    escritorios: s.escritorios,
    actual: s.actual,
    frente: s.frente,
    fondo: s.fondo,
    ventanas: s.ventanas.map((v, i) => ({
      h: v.h, min: v.min, zona: v.zona, forma: v.forma, escritorio: v.escritorio,
      titulo: dock.sinApp(v.titulo, v.programa, apps[i]?.nombre), app: apps[i]?.id ?? null, nombre: apps[i]?.nombre ?? v.programa
    }))
  };
}

async function abrir() {
  const s = { ocupada: false };
  sesion = s;
  const [bien, imagen] = await Promise.all([leer(s), fondo.muestra()]);
  if (sesion !== s) return; // se canceló
  if (!bien || !viva()) {
    sesion = null;
    return;
  }
  s.fondo = imagen;
  s.lista = true;
  clearTimeout(esconder);
  win.setBounds(ventana.limites());
  aVista('panorama', datos(s));
  win.showInactive();
  win.moveTop();
  avisar(true);
  await tomarTeclado(s);
}

// Windows no siempre deja que una app se ponga al frente sola: lo hace el auxiliar.
const tomarTeclado = (s) => sesion === s && viva() && enviar(`traer ${vidrio.manejador(win)}`);

async function actualizar(s) {
  if ((await leer(s)) && sesion === s) aVista('panorama', datos(s));
}

const tiene = (h) => sesion?.lista && sesion.ventanas.some((v) => v.h === h);

function elegir(h) {
  if (!tiene(h)) return;
  cerrar();
  return enviar(`traer ${h}`); // si está en otro escritorio, Windows cambia solo
}

// Miniaturas de ese alto, en píxeles reales, de las que no están minimizadas.
function fotos(alto) {
  const abiertas = sesion?.lista ? sesion.ventanas.filter((v) => !v.min).map((v) => v.h) : [];
  if (abiertas.length && alto > 0 && alto < 4000) enviar(`fotos 1 ${Math.round(alto)} ${abiertas.join(',')}`);
}

async function cerrarVentana(h) {
  const s = sesion;
  if (!tiene(h)) return;
  await enviar(`cerrar-ventana ${h}`);
  for (let t = 0; t < CIERRE; t += 150) {
    await dormir(150);
    if (sesion !== s) return;
    await leer(s);
    if (!tiene(h)) return aVista('panorama', datos(s));
  }
  if (sesion === s) elegir(h); // sigue abierta: seguramente pregunta algo
}

const valido = (i) => sesion?.lista && Number.isInteger(i) && i >= 0 && i < sesion.escritorios.length;

function irA(i) {
  if (!valido(i)) return;
  if (i === sesion.actual) return salir();
  cerrar();
  return enviar(`escritorio ir ${i}`);
}

function nuevo() {
  if (!sesion?.lista) return;
  cerrar();
  return enviar('escritorio crear');
}

async function quitar(i) {
  const s = sesion;
  if (!valido(i) || s.ocupada || s.escritorios.length < 2) return;
  s.ocupada = true; // al pasar por otro escritorio pierde el teclado un momento
  await enviar(`escritorio quitar ${i}`);
  await tomarTeclado(s);
  await actualizar(s);
  s.ocupada = false;
}

// Lo que cuenta el programa auxiliar.
function recibir({ paso, h, jpg }) {
  if (paso === 'foto') return sesion?.lista && aVista('panorama-foto', { h, jpg });
  if (paso !== 'panorama' || !viva()) return;
  enviar('visto');
  if (!sesion) return abrir();
  if (sesion.lista) salir();
  else sesion = null; // todavía no aparecía
}

module.exports = { iniciar, aplicar, recibir, elegir, fotos, cerrarVentana, irA, nuevo, quitar, salir };
