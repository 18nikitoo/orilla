// Recarga en vivo para desarrollo:
// - cambios en views/ o static/  -> recarga las ventanas
// - cambios en main/ o preload/  -> reinicia la app
const { app, BrowserWindow } = require('electron');
const fs = require('fs');
const path = require('path');

const SRC = path.join(__dirname, '..', '..');

function activarRecarga() {
  let espera;
  let reiniciar = false; // basta un cambio en main/ o preload/ dentro del grupo
  fs.watch(SRC, { recursive: true }, (_evento, archivo) => {
    if (!archivo) return;
    const raiz = archivo.split(/[\\/]/)[0];
    if (raiz === 'main' || raiz === 'preload') reiniciar = true;
    clearTimeout(espera);
    espera = setTimeout(() => {
      if (reiniciar) {
        app.relaunch();
        app.exit(0);
      } else {
        for (const win of BrowserWindow.getAllWindows()) win.webContents.reloadIgnoringCache();
      }
    }, 150);
  });
  console.log('[orilla] recarga en vivo activa');
}

module.exports = { activarRecarga };
