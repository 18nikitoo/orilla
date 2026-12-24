// El chat de donde viene cada aviso de Claude Code: su título y cómo volver a él.
const { shell } = require('electron');
const fs = require('fs');
const dock = require('./dock');

const FINAL = 256 * 1024; // el título se repite a lo largo de la conversación: basta el final
const TITULO = /"type":"(?:custom|ai)-title","(?:customTitle|aiTitle)":("(?:[^"\\]|\\.)*")/g;
const ID = /^local_[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i;

// ruta: la transcripción que Claude Code informa en cada evento.
function titulo(ruta) {
  if (typeof ruta !== 'string' || !ruta.endsWith('.jsonl')) return '';
  let archivo;
  try {
    archivo = fs.openSync(ruta, 'r');
    const { size } = fs.fstatSync(archivo);
    const datos = Buffer.alloc(Math.min(size, FINAL));
    fs.readSync(archivo, datos, 0, datos.length, size - datos.length);
    const ultimo = [...datos.toString('utf8').matchAll(TITULO)].pop();
    return ultimo ? JSON.parse(ultimo[1]) : '';
  } catch {
    return '';
  } finally {
    if (archivo !== undefined) fs.closeSync(archivo);
  }
}

// Abre el chat del aviso. La app de escritorio de Claude acepta un enlace a cada chat;
// en las demás se trae la ventana. false si no se sabe de dónde vino.
async function abrir(aviso) {
  if (!aviso) return false;
  if (aviso.origen !== 'claude-desktop' || !ID.test(aviso.chat ?? '')) return dock.traerOrigen(aviso.origen);
  await shell.openExternal(`claude://claude.ai/epitaxy/${aviso.chat}`);
  // Claude pasa sola al frente. Si no lo hizo, se trae su ventana.
  for (let i = 0; i < 10; i++) {
    await new Promise((r) => setTimeout(r, 150));
    if (await dock.origenAlFrente(aviso.origen)) return true;
  }
  return dock.traerOrigen(aviso.origen);
}

module.exports = { titulo, abrir };
