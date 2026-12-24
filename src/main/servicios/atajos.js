// Atajos de teclado que funcionan desde cualquier app.
const { globalShortcut } = require('electron');
const config = require('./config');

const ACCIONES = ['preguntar', 'copiado', 'proyecto', 'notificaciones', 'anotar', 'pendientes', 'calendario', 'voz'];
const TECLA = /^([A-Z0-9]|F([1-9]|1\d|2[0-4])|Space|Up|Down|Left|Right|Home|End|PageUp|PageDown|Insert)$/;
const MODIFICADORES = ['Ctrl', 'Alt', 'Shift', 'Super'];

const activos = new Set();
let alUsar = () => {};
let pausados = false;

function registrar() {
  globalShortcut.unregisterAll();
  activos.clear();
  if (pausados) return;
  for (const id of ACCIONES) {
    const teclas = config.cargar().atajos[id];
    if (!teclas) continue;
    try {
      if (globalShortcut.register(teclas, () => alUsar(id))) activos.add(id);
    } catch {} // combinación que Windows no acepta: queda como inactiva
  }
}

function iniciar(fn) {
  alUsar = fn;
  registrar();
  // Al reiniciar Orilla, el proceso anterior puede tardar en soltarlos.
  setTimeout(() => {
    const faltan = ACCIONES.some((id) => config.cargar().atajos[id] && !activos.has(id));
    if (faltan && !pausados) registrar();
  }, 3000);
}

const estado = () => ACCIONES.map((id) => ({ id, teclas: config.cargar().atajos[id], activo: activos.has(id) }));

// Texto del problema, o null si la combinación sirve.
function problema(id, teclas) {
  const partes = String(teclas).split('+');
  const tecla = partes.pop();
  if (!TECLA.test(tecla) || partes.some((m) => !MODIFICADORES.includes(m)) || new Set(partes).size !== partes.length) return 'Esa tecla no se puede usar en un atajo.';
  const con = (m) => partes.includes(m);
  const alta = /^F(1[3-9]|2\d)$/.test(tecla); // F13 en adelante no la usa nadie
  if (!alta && !con('Ctrl') && !con('Alt') && !con('Super')) return 'Agrega Ctrl, Alt o Windows a la combinación.';
  if (con('Ctrl') && con('Alt')) return 'Ctrl + Alt es lo mismo que AltGr en tu teclado, y dejarías de poder escribir símbolos como @.';
  if (partes.length === 1 && con('Ctrl')) return 'Ctrl con una sola tecla lo usan casi todas las apps (copiar, pegar…). Agrega Mayús o usa Alt.';
  if (con('Alt') && tecla === 'F4') return 'Alt + F4 cierra ventanas en Windows.';
  const c = config.cargar().atajos;
  if (ACCIONES.some((otra) => otra !== id && c[otra] === teclas)) return 'Ya usas esa combinación en otra acción de Orilla.';
  return null;
}

// Cambia un atajo ('' lo quita). { ok } o { ok: false, texto }.
function fijar(id, teclas) {
  if (!ACCIONES.includes(id)) return { ok: false, texto: 'Acción desconocida.' };
  if (teclas !== '') {
    const p = problema(id, teclas);
    if (p) return { ok: false, texto: p };
    let libre = false;
    try {
      // Con los atajos activos, el propio de esta acción no cuenta como ocupado.
      const mia = config.cargar().atajos[id] === teclas && activos.has(id);
      libre = mia || globalShortcut.register(teclas, () => {});
      if (libre && !mia) globalShortcut.unregister(teclas);
    } catch {}
    if (!libre) return { ok: false, texto: 'Otra app o Windows ya usa esa combinación. Prueba con otra.' };
  }
  config.fijarInterno('atajos', { ...config.cargar().atajos, [id]: teclas });
  registrar();
  return { ok: true };
}

function restablecer() {
  config.fijarInterno('atajos', { ...config.PREDETERMINADA.atajos });
  registrar();
}

// Mientras se elige una combinación en Configuración, los atajos no actúan.
function pausar(si) {
  pausados = si;
  registrar();
}

module.exports = { iniciar, estado, fijar, restablecer, pausar, problema, cerrar: () => globalShortcut.unregisterAll() };
