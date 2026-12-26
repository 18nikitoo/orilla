// Configuración de Orilla guardada en disco (userData/config.json).
const { app, nativeTheme } = require('electron');
const fs = require('fs');
const path = require('path');

const ESCALAS = { pequeno: 0.85, mediano: 1, grande: 1.15 };
const ACENTOS = {
  '#D97757': '#C96442', // Terracota
  '#C96442': '#A9502F', // Arcilla
  '#8BA888': '#6F8C6C', // Salvia
  '#9C8FD9': '#7F72BF'  // Lavanda
};

const PREDETERMINADA = {
  tamano: 'mediano',
  tema: 'sistema',
  acento: '#D97757',
  piezas: { isla: true, volumen: true, brillo: true, barra: true },
  ocultarBarraWindows: true,
  mostrarTrabajando: true,
  selector: true, // Alt + Tab de Orilla (servicios/selector.js)
  panorama: true, // Windows + Tab de Orilla (servicios/panorama.js)
  // Cuándo se ven: 'fija' siempre, 'inteligente' si nada las tapa, 'oculta' al tocar el borde.
  islaModo: 'inteligente',
  barraModo: 'fija',
  horaViaja: true, // la hora baja a la barra si algo tapa la isla (views/barra/reloj.js)
  limiteBarra: true, // cuánto queda del plan de Claude (servicios/limite.js)
  vidrio: true, // ver servicios/vidrio.js
  // Ver static/sonidos.js y modelos/sonidos.js.
  sonidos: 'todos',
  sonidoEstilo: 'burbujas',
  sonidoVolumen: 'medio',
  avisarActualizaciones: true, // ver servicios/actualizacion.js
  actualizacionOfrecida: null, // 'versión día' de la última vez que se ofreció
  claudeConectado: false,
  fijadas: null, // apps de la barra; null = las de modelos/apps.js (ver servicios/dock.js)
  atajos: { preguntar: 'Alt+Q', copiado: 'Alt+C', proyecto: 'Alt+J', notificaciones: 'Alt+N', anotar: 'Alt+T', pendientes: 'Alt+P', calendario: 'Alt+K' }, // '' = sin atajo
  temporizador: null, // ver servicios/temporizador.js
  porEnviar: [], // mensajes a un chat de Claude, ver servicios/conversaciones.js
  // Estado de la barra de Windows antes de que Orilla la escondiera (para devolverlo igual).
  barraWindowsOriginal: null,
  // Ver servicios/fondo.js.
  fondoOrilla: false,
  fondoAnterior: null
};

const MODOS = ['fija', 'inteligente', 'oculta'];
const SONIDO = { sonidos: ['todos', 'avisos', 'no'], sonidoEstilo: ['burbujas', 'madera', 'cristal'], sonidoVolumen: ['bajo', 'medio', 'alto'] };
// Lo que no se toca al volver al diseño original.
const PERSONAL = ['actualizacionOfrecida', 'claudeConectado', 'fijadas', 'atajos', 'temporizador', 'porEnviar', 'barraWindowsOriginal', 'fondoOrilla', 'fondoAnterior'];

const ARCHIVO = () => path.join(app.getPath('userData'), 'config.json');
let actual = null;

function cargar() {
  if (actual) return actual;
  try {
    const leida = JSON.parse(fs.readFileSync(ARCHIVO(), 'utf8'));
    // Antes era un sí o no.
    if (leida.barraFija === false) leida.barraModo ??= 'oculta';
    delete leida.barraFija;
    actual = { ...PREDETERMINADA, ...leida, piezas: { ...PREDETERMINADA.piezas, ...leida.piezas }, atajos: { ...PREDETERMINADA.atajos, ...leida.atajos } };
  } catch {
    actual = structuredClone(PREDETERMINADA);
  }
  return actual;
}

// Valida y mezcla solo claves conocidas.
function fijar(parcial = {}) {
  const c = cargar();
  if (parcial.tamano in ESCALAS) c.tamano = parcial.tamano;
  if (['sistema', 'oscuro', 'claro'].includes(parcial.tema)) c.tema = parcial.tema;
  if (parcial.acento in ACENTOS) c.acento = parcial.acento;
  if (typeof parcial.ocultarBarraWindows === 'boolean') c.ocultarBarraWindows = parcial.ocultarBarraWindows;
  for (const k of ['islaModo', 'barraModo']) if (MODOS.includes(parcial[k])) c[k] = parcial[k];
  for (const [k, valores] of Object.entries(SONIDO)) if (valores.includes(parcial[k])) c[k] = parcial[k];
  for (const k of ['selector', 'panorama', 'vidrio', 'horaViaja', 'limiteBarra', 'avisarActualizaciones']) if (typeof parcial[k] === 'boolean') c[k] = parcial[k];
  if (typeof parcial.mostrarTrabajando === 'boolean') c.mostrarTrabajando = parcial.mostrarTrabajando;
  if (parcial.piezas) {
    for (const k of Object.keys(c.piezas)) {
      if (typeof parcial.piezas[k] === 'boolean') c.piezas[k] = parcial.piezas[k];
    }
  }
  guardar();
  return c;
}

// Vuelve al diseño original. Se conservan la cuenta, las apps fijadas y los atajos.
function restablecer() {
  const c = cargar();
  for (const [k, v] of Object.entries(structuredClone(PREDETERMINADA))) if (!PERSONAL.includes(k)) c[k] = v;
  guardar();
}

function guardar() {
  fs.mkdirSync(path.dirname(ARCHIVO()), { recursive: true });
  fs.writeFileSync(ARCHIVO(), JSON.stringify(cargar(), null, 2));
}

// Claves que maneja Orilla por dentro (no vienen de las vistas).
function fijarInterno(clave, valor) {
  cargar()[clave] = valor;
  guardar();
}

const escala = () => ESCALAS[cargar().tamano];
const temaEfectivo = () => {
  const t = cargar().tema;
  if (t !== 'sistema') return t;
  return nativeTheme.shouldUseDarkColors ? 'oscuro' : 'claro';
};

// Lo que necesitan las vistas para pintarse.
function paraVistas() {
  const c = cargar();
  const { barraWindowsOriginal, fondoAnterior, fijadas, temporizador, porEnviar, ...resto } = c;
  return { ...resto, escala: escala(), temaEfectivo: temaEfectivo(), acentoFuerte: ACENTOS[c.acento] };
}

module.exports = { PREDETERMINADA, cargar, fijar, restablecer, fijarInterno, escala, temaEfectivo, paraVistas };
