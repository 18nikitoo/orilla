// Sigue la posición real del cursor y le avisa a cada pieza cuándo toca su borde.
// Los eventos de mouse que Windows reenvía a ventanas "atravesables" no sirven
// para esto: al empujar contra el borde traen posiciones fuera de la pantalla.
const { screen } = require('electron');

const CADA_MS = 25;
const EN_REPOSO_MS = 80;
// Parte del largo de la ventana que reacciona, centrada en su borde.
const LARGO = { arriba: 0.7, abajo: 0.5, izq: 0.65, der: 0.65 };

let reloj = null;
const pausados = new Set(); // bordes que no reaccionan por ahora

function tocaBorde(p, b, lado) {
  const { bounds: s } = screen.getDisplayNearestPoint({ x: b.x, y: b.y });
  const vertical = lado === 'izq' || lado === 'der';
  const distancia = {
    arriba: p.y - b.y,
    abajo: b.y + b.height - 1 - p.y,
    izq: p.x - b.x,
    der: b.x + b.width - 1 - p.x
  }[lado];
  // Pegada al borde de la pantalla basta 1 px, porque el cursor choca ahí. Si no
  // (sobre la barra de Windows), se da más margen para no pasar de largo.
  const alBorde = lado !== 'abajo' || b.y + b.height >= s.y + s.height;
  if (distancia < 0 || distancia > (alBorde ? 1 : 8)) return false;
  const desvio = vertical ? p.y - (b.y + b.height / 2) : p.x - (b.x + b.width / 2);
  return Math.abs(desvio) <= ((vertical ? b.height : b.width) * LARGO[lado]) / 2;
}

// piezas: [{ win, lado: 'arriba' | 'abajo' | 'izq' | 'der', alcance? }]
// alcance(): px desde el borde de abajo que importan, si la ventana es más alta.
function vigilar(piezas) {
  const estados = piezas.map((p) => ({ ...p, dentro: false, b: p.win.getBounds() }));
  // Las medidas se guardan: pedirlas en cada vuelta sale caro.
  for (const e of estados) {
    const medir = () => { e.b = e.win.getBounds(); };
    e.win.on('resize', medir);
    e.win.on('move', medir);
  }
  let antes = { x: null, y: null };
  let quieto = 0;

  function vuelta() {
    const p = screen.getCursorScreenPoint();
    const igual = p.x === antes.x && p.y === antes.y;
    quieto = igual ? quieto + 1 : 0;
    // Con el mouse quieto hace un segundo, se mira menos seguido.
    reloj = setTimeout(vuelta, quieto > 40 ? EN_REPOSO_MS : CADA_MS);
    if (igual) return;
    antes = p;
    for (const e of estados) {
      if (pausados.has(e.lado)) continue;
      const { b } = e;
      const dentro = p.x >= b.x && p.x < b.x + b.width && p.y >= (e.alcance ? Math.max(b.y, b.y + b.height - e.alcance()) : b.y) && p.y < b.y + b.height;
      if (!dentro && !e.dentro) continue; // lejos: no hay nada que avisar
      if (e.win.isDestroyed() || !e.win.isVisible()) continue;
      e.dentro = dentro;
      e.win.webContents.send('cursor', { x: p.x - b.x, y: p.y - b.y, borde: dentro && tocaBorde(p, b, e.lado) });
    }
  }
  clearTimeout(reloj);
  vuelta();
}

// Un panel abierto en ese borde tiene prioridad sobre la pieza que vive ahí.
const pausar = (lado, si) => (si ? pausados.add(lado) : pausados.delete(lado));

function cerrar() {
  clearTimeout(reloj);
}

module.exports = { vigilar, pausar, cerrar };
