// Fábrica de ventanas transparentes, sin borde y siempre encima.
// Dejan pasar los clics a lo que hay debajo salvo cuando el mouse
// está sobre un elemento interactivo (el renderer avisa por IPC).
const { BrowserWindow } = require('electron');
const path = require('path');
const vidrio = require('../servicios/vidrio');

const PRELOAD = path.join(__dirname, '..', '..', 'preload', 'index.js');

// escondida: no aparece al cargar, sino cuando quien la creó la muestre.
// enVidrio: las demás piezas la ven a través de su vidrio.
function crearSuperpuesta({ x, y, width, height, vista, query = {}, escondida = false, enVidrio = false }) {
  const win = new BrowserWindow({
    x, y, width, height,
    frame: false,
    transparent: true,
    backgroundColor: '#00000000',
    hasShadow: false,
    resizable: false,
    movable: false,
    minimizable: false,
    maximizable: false,
    fullscreenable: false,
    skipTaskbar: true,
    alwaysOnTop: true,
    show: false,
    webPreferences: { preload: PRELOAD, sandbox: true, contextIsolation: true }
  });

  vidrio.registrar(win, enVidrio);
  win.setAlwaysOnTop(true, 'screen-saver');
  win.setIgnoreMouseEvents(true);
  win.loadFile(path.join(__dirname, '..', '..', 'views', vista, 'index.html'), { query });
  if (!escondida) win.once('ready-to-show', () => win.showInactive());

  // Al perder el foco (clic fuera), el renderer cierra lo que tenga abierto.
  win.on('blur', () => win.webContents.send('fuera'));
  return win;
}

module.exports = { crearSuperpuesta };
