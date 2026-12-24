// Paneles del borde derecho: notificaciones y pendientes. Salen al tocar su botón o con
// su atajo, y con el mismo atajo se van. Solo hay uno a la vez. Se crean al abrirlos y
// se destruyen al cerrarlos, para no ocupar memoria.
const { screen } = require('electron');
const { crearSuperpuesta } = require('./superpuesta');
const cursor = require('../servicios/cursor');
const foco = require('../servicios/foco');

const ANCHO = 376;
const MARGEN = 40; // arriba y abajo, en px de pantalla
let abierto = null; // { win, vista }

function limites(escala = 1) {
  const { bounds } = screen.getPrimaryDisplay();
  const width = Math.round(ANCHO * escala);
  const height = Math.min(Math.round(760 * escala), bounds.height - MARGEN * 2);
  return { x: bounds.x + bounds.width - width, y: Math.round(bounds.y + (bounds.height - height) / 2), width, height };
}

function alternar(vista, escala) {
  if (abierto && !abierto.win.isDestroyed()) {
    if (abierto.vista === vista) return abierto.win.webContents.send('atajo', vista);
    abierto.win.webContents.send('fuera'); // el otro se desliza y se cierra solo
  }
  const win = crearSuperpuesta({ ...limites(escala), vista });
  abierto = { win, vista };
  win.setIgnoreMouseEvents(false);
  cursor.pausar('der', true); // el brillo vive en el mismo borde
  win.once('ready-to-show', async () => {
    await foco.recordar(win);
    if (!win.isDestroyed()) win.focus();
  });
  win.once('closed', () => {
    if (abierto?.win !== win) return; // ya hay otro panel en su lugar
    cursor.pausar('der', false);
    abierto = null;
  });
}

module.exports = { alternar };
