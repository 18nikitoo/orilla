// Ventana del menú superior: pegada al borde de arriba, centrada.
const { screen } = require('electron');
const { crearSuperpuesta } = require('./superpuesta');
const config = require('../servicios/config');
const foco = require('../servicios/foco');

const ANCHO = 520;
const ALTO = 620; // espacio para el panel con la sección de Claude

function limites(escala = 1) {
  const { bounds } = screen.getPrimaryDisplay();
  const width = Math.round(ANCHO * escala);
  const height = Math.round(ALTO * escala);
  return { x: Math.round(bounds.x + (bounds.width - width) / 2), y: bounds.y, width, height };
}

// Lo que ocupa asomada: si una ventana pasa por aquí, la isla se esconde.
function zona(escala = 1) {
  const { bounds } = screen.getPrimaryDisplay();
  const width = Math.round(244 * escala);
  return { x: Math.round(bounds.x + (bounds.width - width) / 2), y: bounds.y, width, height: Math.round(36 * escala) };
}

const crearIsla = (escala) => crearSuperpuesta({ ...limites(escala), vista: 'isla' });

// Abre la isla desde un atajo, con el teclado listo para escribir.
async function invocar(win, accion, datos) {
  if (win.isDestroyed()) return;
  await foco.recordar(win);
  if (!win.isVisible()) {
    // Pieza apagada en Configuración: aparece solo mientras se usa.
    win.showInactive();
    win.once('blur', () => setTimeout(() => {
      if (!win.isDestroyed() && !win.isFocused() && !config.cargar().piezas.isla) win.hide();
    }, 400));
  }
  win.focus();
  win.webContents.send('atajo', accion, datos);
}

// Un recordatorio se muestra aunque la pieza esté apagada en Configuración.
// La vista avisa con 'isla-lista' cuando ya no queda ninguno.
const asegurar = (win) => win && !win.isDestroyed() && !win.isVisible() && win.showInactive();
function avisar(win, canal, datos) {
  if (win.isDestroyed()) return;
  asegurar(win);
  win.webContents.send(canal, datos);
}
function lista(win) {
  if (!win.isDestroyed() && !win.isFocused() && !config.cargar().piezas.isla) win.hide();
}

module.exports = { crearIsla, limites, zona, invocar, asegurar, avisar, lista };
