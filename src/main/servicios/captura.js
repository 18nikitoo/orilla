// Modo revisión: `npm run captura` guarda un PNG por estado de cada ventana
// en ./capturas y cierra la app. Cada vista declara sus estados en
// window.__estados y los aplica con window.__fijarEstado(estado).
const fs = require('fs');
const path = require('path');

const esperar = (ms) => new Promise((r) => setTimeout(r, ms));
const cargada = (win) =>
  win.webContents.isLoading() ? new Promise((r) => win.webContents.once('did-finish-load', r)) : Promise.resolve();

async function capturarEstados(ventanas) {
  const dir = path.join(__dirname, '..', '..', '..', 'capturas');
  fs.mkdirSync(dir, { recursive: true });
  for (const [nombre, win] of Object.entries(ventanas)) {
    if (win.isDestroyed()) continue; // la cerraron antes de llegar a ella
    await cargada(win);
    await esperar(2500);
    const estados = await win.webContents.executeJavaScript('window.__estados || []');
    for (const estado of estados) {
      if (win.isDestroyed()) break; // la cerraron mientras se capturaba
      await win.webContents.executeJavaScript(`window.__fijarEstado(${JSON.stringify(estado)})`);
      await esperar(700);
      const img = await win.webContents.capturePage();
      fs.writeFileSync(path.join(dir, `${nombre}-${estado}.png`), img.toPNG());
    }
  }
}

module.exports = { capturarEstados };
