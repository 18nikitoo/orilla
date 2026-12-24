// Paneles que salen de un borde: notificaciones y pendientes de la derecha, el
// calendario de arriba. Se abren al tocar su botón o con
// su atajo, y con el mismo atajo se van. Solo hay uno a la vez. Se crean al abrirlos y
// se destruyen al cerrarlos, para no ocupar memoria.
const { screen } = require('electron');
const { crearSuperpuesta } = require('./superpuesta');
const cursor = require('../servicios/cursor');
const foco = require('../servicios/foco');

const BORDES = { notificaciones: 'der', pendientes: 'der', calendario: 'arriba' };
const ANCHO = 376;
const CALENDARIO = { ancho: 940, alto: 390 };
const MARGEN = 40; // arriba y abajo, en px de pantalla
let abierto = null; // { win, vista }

function limites(vista, escala = 1) {
  const { bounds } = screen.getPrimaryDisplay();
  if (BORDES[vista] === 'arriba') {
    const width = Math.min(bounds.width, Math.round(CALENDARIO.ancho * escala));
    return { x: Math.round(bounds.x + (bounds.width - width) / 2), y: bounds.y, width, height: Math.min(bounds.height, Math.round(CALENDARIO.alto * escala)) };
  }
  const width = Math.round(ANCHO * escala);
  const height = Math.min(Math.round(760 * escala), bounds.height - MARGEN * 2);
  return { x: bounds.x + bounds.width - width, y: Math.round(bounds.y + (bounds.height - height) / 2), width, height };
}

function alternar(vista, escala) {
  if (abierto && !abierto.win.isDestroyed()) {
    if (abierto.vista === vista) return abierto.win.webContents.send('atajo', vista);
    abierto.win.webContents.send('fuera'); // el otro se desliza y se cierra solo
  }
  const win = crearSuperpuesta({ ...limites(vista, escala), vista });
  abierto = { win, vista };
  win.setIgnoreMouseEvents(false);
  const borde = BORDES[vista];
  cursor.pausar(borde, true); // la pieza que vive en el mismo borde espera
  win.once('ready-to-show', async () => {
    await foco.recordar(win);
    if (!win.isDestroyed()) win.focus();
  });
  win.once('closed', () => {
    const otro = abierto?.win !== win ? abierto : null; // ya hay otro panel
    if (!otro) abierto = null;
    if (!otro || BORDES[otro.vista] !== borde) cursor.pausar(borde, false);
  });
}

module.exports = { alternar, limites };
