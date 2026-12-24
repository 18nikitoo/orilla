// Panel de notificaciones: sale del borde derecho al tocar la campana o con su
// atajo, y con el mismo atajo se va. Se crea al abrirlo y se destruye al cerrarlo, para no ocupar memoria.
const { screen } = require('electron');
const { crearSuperpuesta } = require('./superpuesta');
const cursor = require('../servicios/cursor');
const foco = require('../servicios/foco');

const ANCHO = 376;
const MARGEN = 40; // arriba y abajo, en px de pantalla
let win = null;

function limites(escala = 1) {
  const { bounds } = screen.getPrimaryDisplay();
  const width = Math.round(ANCHO * escala);
  const height = Math.min(Math.round(760 * escala), bounds.height - MARGEN * 2);
  return { x: bounds.x + bounds.width - width, y: Math.round(bounds.y + (bounds.height - height) / 2), width, height };
}

function alternarNotificaciones(escala) {
  if (win && !win.isDestroyed()) return win.webContents.send('atajo', 'notificaciones');
  const nueva = crearSuperpuesta({ ...limites(escala), vista: 'notificaciones' });
  win = nueva;
  win.setIgnoreMouseEvents(false);
  cursor.pausar('der', true); // el brillo vive en el mismo borde
  win.once('ready-to-show', async () => {
    await foco.recordar(nueva);
    if (!nueva.isDestroyed()) nueva.focus();
  });
  win.once('closed', () => {
    cursor.pausar('der', false);
    win = null;
  });
}

module.exports = { alternarNotificaciones };
