// Conexión con la cuenta de Claude.
// El usuario inicia sesión él mismo en claude.ai, dentro de una ventana de Orilla
// con su propia sesión guardada (partición persist:claude). Orilla nunca lee
// contraseñas ni tokens: solo mira a qué página llegó la ventana.
const { BrowserWindow, session } = require('electron');
const fs = require('fs');
const os = require('os');
const path = require('path');
const config = require('./config');

const PARTICION = 'persist:claude';
const INICIO = 'https://claude.ai/login';
let win = null;

// Llegó a una página que claude.ai solo muestra con la sesión iniciada.
function esSesionIniciada(url) {
  try {
    const u = new URL(url);
    return u.hostname === 'claude.ai' && /^\/(new|chat|chats|recents|projects?)(\/|$)/.test(u.pathname);
  } catch {
    return false;
  }
}

function abrir(alCambiar) {
  if (win && !win.isDestroyed()) {
    win.show();
    win.focus();
    return;
  }
  win = new BrowserWindow({
    width: 1000,
    height: 760,
    title: 'Claude',
    icon: path.join(__dirname, '..', '..', 'static', 'icono', 'orilla.ico'),
    autoHideMenuBar: true,
    backgroundColor: '#262624',
    webPreferences: { partition: PARTICION, sandbox: true, contextIsolation: true }
  });
  const revisar = (_e, url) => {
    if (esSesionIniciada(url) && !config.cargar().claudeConectado) {
      config.fijarInterno('claudeConectado', true);
      alCambiar();
    }
  };
  win.webContents.on('did-navigate', revisar);
  win.webContents.on('did-navigate-in-page', revisar);
  win.on('closed', () => (win = null));
  win.loadURL(config.cargar().claudeConectado ? 'https://claude.ai/new' : INICIO);
}

// Cierra la sesión de Claude dentro de Orilla (borra solo la partición de Orilla).
async function desconectar(alCambiar) {
  if (win && !win.isDestroyed()) win.close();
  await session.fromPartition(PARTICION).clearStorageData();
  config.fijarInterno('claudeConectado', false);
  alCambiar();
}

// Claude Code instalado en este equipo (carpeta ~/.claude).
const claudeCode = () => fs.existsSync(path.join(os.homedir(), '.claude'));

module.exports = { abrir, desconectar, claudeCode };
