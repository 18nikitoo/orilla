// El chat de donde viene cada aviso de Claude Code: su título y cómo volver a él.
const { shell } = require('electron');
const fs = require('fs');
const { isDeepStrictEqual } = require('util');
const dock = require('./dock');

const FINAL = 256 * 1024; // el título se repite a lo largo de la conversación: basta el final
const TITULO = /"type":"(?:custom|ai)-title","(?:customTitle|aiTitle)":("(?:[^"\\]|\\.)*")/g;
const ID = /^local_[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i;

// El final de la transcripción que Claude Code informa en cada evento.
function final(ruta) {
  if (typeof ruta !== 'string' || !ruta.endsWith('.jsonl')) return '';
  let archivo;
  try {
    archivo = fs.openSync(ruta, 'r');
    const { size } = fs.fstatSync(archivo);
    const datos = Buffer.alloc(Math.min(size, FINAL));
    fs.readSync(archivo, datos, 0, datos.length, size - datos.length);
    return datos.toString('utf8');
  } catch {
    return '';
  } finally {
    if (archivo !== undefined) fs.closeSync(archivo);
  }
}
function titulo(ruta) {
  const ultimo = [...final(ruta).matchAll(TITULO)].pop();
  try {
    return ultimo ? JSON.parse(ultimo[1]) : '';
  } catch {
    return '';
  }
}

// true si esa herramienta ya tiene resultado: se permitió o se negó en Claude.
function resuelta(ruta, herramienta, datos) {
  const partes = final(ruta).split('\n').flatMap((linea) => {
    if (!linea.includes('"tool_')) return [];
    try {
      const { content } = JSON.parse(linea).message;
      return Array.isArray(content) ? content : [];
    } catch {
      return []; // la primera línea puede venir cortada
    }
  });
  const uso = partes.findLast((p) => p.type === 'tool_use' && p.name === herramienta && isDeepStrictEqual(p.input, datos));
  return !!uso && partes.some((p) => p.type === 'tool_result' && p.tool_use_id === uso.id);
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

module.exports = { titulo, resuelta, abrir };
