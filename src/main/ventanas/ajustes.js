// Ventana de Configuración de Orilla (la abre la tuerca). Una sola instancia.
const { BrowserWindow, screen } = require('electron');
const path = require('path');

const ANCHO = 760;
const ALTO = 540;
let win = null;

// seccion (opcional): 'apariencia' | 'piezas' | 'claude' | 'acerca'
function abrirAjustes(seccion = '') {
  if (win && !win.isDestroyed()) {
    if (seccion) win.webContents.send('ajustes-ir', seccion);
    win.show();
    win.focus();
    return win;
  }
  const { workArea } = screen.getPrimaryDisplay();
  win = new BrowserWindow({
    x: Math.round(workArea.x + (workArea.width - ANCHO) / 2),
    y: Math.round(workArea.y + (workArea.height - ALTO) / 2),
    width: ANCHO,
    height: ALTO,
    frame: false,
    transparent: true,
    backgroundColor: '#00000000',
    resizable: false,
    maximizable: false,
    fullscreenable: false,
    alwaysOnTop: true,
    show: false,
    title: 'Configuración de Orilla',
    icon: path.join(__dirname, '..', '..', 'static', 'icono', 'orilla.ico'),
    webPreferences: { preload: path.join(__dirname, '..', '..', 'preload', 'index.js'), sandbox: true, contextIsolation: true }
  });
  win.loadFile(path.join(__dirname, '..', '..', 'views', 'ajustes', 'index.html'), { hash: seccion });
  win.once('ready-to-show', () => win.show());
  win.on('closed', () => (win = null));
  return win;
}

// Deja de estar encima, para no tapar el navegador.
function ajustesAtras() {
  if (win && !win.isDestroyed()) win.setAlwaysOnTop(false);
}

module.exports = { abrirAjustes, ajustesAtras };
