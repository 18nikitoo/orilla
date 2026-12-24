// Recuerda en qué ventana estaba el usuario para devolverlo ahí al cerrar un panel.
const sistema = require('./sistema');

const previas = new WeakMap(); // ventana de Orilla -> ventana de Windows

async function recordar(win) {
  if (win.isFocused()) return;
  // Si el ayudante está ocupado no se espera: abrir rápido importa más.
  previas.set(win, await Promise.race([sistema.alFrente(), new Promise((ok) => setTimeout(ok, 150, null))]));
}

async function devolver(win) {
  const h = previas.get(win);
  previas.delete(win);
  if (!win.isFocused()) return;
  // Sin ventana anterior (o ya cerrada), al menos suelta el teclado.
  if (!h || !(await sistema.ventana('traer', h))) win.blur();
}

module.exports = { recordar, devolver };
