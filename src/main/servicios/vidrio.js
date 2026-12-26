// Efecto vidrio: lo que hay detrás de una ventana de Orilla, sin las piezas de Orilla.
// La imagen solo va a la vista que la pidió: no se guarda ni sale del equipo.
const { screen } = require('electron');
const enviar = require('./ayudante').canal('vidrio');

const superpuestas = new Map(); // pieza de Orilla -> ¿puede verse en el vidrio de otra?

function registrar(win, seVe = false) {
  superpuestas.set(win, seVe);
  win.once('closed', () => superpuestas.delete(win));
}

const manejador = (win) => win.getNativeWindowHandle().readBigUInt64LE().toString();

// zona: { x, y, w, h } dentro de la ventana. { igual } o { jpg, claro, oscuro }, o null si no se pudo.
async function foto(win, zona, forzar) {
  const n = ['x', 'y', 'w', 'h'].map((k) => Number(zona?.[k]));
  if (n.some((v) => !Number.isFinite(v))) return null;
  const b = win.getBounds();
  const rect = { x: Math.round(b.x + n[0]), y: Math.round(b.y + n[1]), width: Math.round(Math.min(n[2], b.width)), height: Math.round(Math.min(n[3], b.height)) };
  if (rect.width < 1 || rect.height < 1) return null;
  const px = screen.dipToScreenRect(win, rect);
  const fuera = [...new Set([...superpuestas.keys()].filter((w) => !superpuestas.get(w)).concat(win))].filter((w) => !w.isDestroyed()).map(manejador);
  const r = await enviar(`foto v${win.id} ${px.x} ${px.y} ${px.width} ${px.height} ${forzar ? 1 : 0} ${fuera.join(',')}`);
  if (!r.ok) return null;
  return r.igual ? { igual: true } : { jpg: Buffer.from(r.jpg, 'base64'), claro: r.claro, oscuro: r.oscuro };
}

// Ids de las piezas de Orilla, para no ofrecerlas como ventanas.
const piezas = () => [...superpuestas.keys()].filter((w) => !w.isDestroyed()).map(manejador);

module.exports = { foto, registrar, piezas, manejador };
