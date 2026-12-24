// Texto copiado. Solo se lee cuando el usuario usa el atajo, nunca de fondo.
const { clipboard } = require('electron');

const MAX = 12000;
// Los gestores de contraseñas marcan así lo que copian.
const PRIVADO = ['ExcludeClipboardContentFromMonitorProcessing', 'Clipboard Viewer Ignore'];

// { texto, total } o { texto: '', total: 0, motivo: 'vacio' | 'privado' }
const tiene = (formato) => clipboard.has(`electron application/osclipboard;format="${formato}"`);

async function leer() {
  if ((await Promise.all(PRIVADO.map(tiene))).some(Boolean)) return { texto: '', total: 0, motivo: 'privado' };
  const todo = (await clipboard.readText()).trim();
  if (!todo) return { texto: '', total: 0, motivo: 'vacio' };
  return { texto: todo.slice(0, MAX), total: todo.length };
}

module.exports = { leer, tiene, MAX };
