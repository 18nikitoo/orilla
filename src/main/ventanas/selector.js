// Ventana de Alt + Tab: ocupa el lugar de la isla y se abre hacia los lados.
// Nunca toma el teclado: las teclas las reconoce el programa auxiliar.
const { screen } = require('electron');
const { crearSuperpuesta } = require('./superpuesta');

// Medidas de views/selector, en px sin escala.
const TARJETA = { ancho: 184, alto: 146 };
const ENTRE = 10;
const LADOS = 36; // relleno del panel
const CURVAS = 36; // las que lo unen al borde de la pantalla
const CABECERA = 40;
const ABAJO = 16;
const MINIMO = 420;
const MAX_COLUMNAS = 6;
const MAX_FILAS = 3;
const FOTO = { ancho: 168, alto: 102 };

// Cuántas columnas y filas se ven con esas ventanas.
function rejilla(cuantas, escala = 1) {
  const { width } = screen.getPrimaryDisplay().bounds;
  const caben = Math.max(1, Math.floor((width / escala - LADOS - CURVAS + ENTRE) / (TARJETA.ancho + ENTRE)));
  const tope = Math.min(MAX_COLUMNAS, caben);
  // Dos filas parejas en vez de una llena y otra con una sola.
  const columnas = cuantas <= tope ? cuantas : cuantas <= tope * 2 ? Math.ceil(cuantas / 2) : tope;
  return { columnas, filas: Math.min(MAX_FILAS, Math.ceil(cuantas / columnas)) };
}

function limites({ columnas, filas }, escala = 1) {
  const { bounds } = screen.getPrimaryDisplay();
  const ancho = Math.max(MINIMO, columnas * (TARJETA.ancho + ENTRE) - ENTRE + LADOS) + CURVAS;
  const alto = CABECERA + filas * (TARJETA.alto + ENTRE) - ENTRE + ABAJO;
  const width = Math.min(bounds.width, Math.ceil(ancho * escala));
  return { x: Math.round(bounds.x + (bounds.width - width) / 2), y: bounds.y, width, height: Math.min(bounds.height, Math.ceil(alto * escala)) };
}

// Tamaño de las miniaturas en píxeles reales.
function medidaFoto(escala = 1) {
  const f = screen.getPrimaryDisplay().scaleFactor * escala;
  return { ancho: Math.ceil(FOTO.ancho * f), alto: Math.ceil(FOTO.alto * f) };
}

// Queda escondida hasta que se necesita, para aparecer al instante.
function crear(escala) {
  const win = crearSuperpuesta({ ...limites({ columnas: 1, filas: 1 }, escala), vista: 'selector', escondida: true });
  win.setFocusable(false);
  win.setAlwaysOnTop(true, 'screen-saver'); // setFocusable lo quita
  win.setIgnoreMouseEvents(false);
  return win;
}

module.exports = { crear, rejilla, limites, medidaFoto };
