// Tareas y notas de la persona, guardadas solo en su equipo (userData/tareas.json).
// Aquí también vive el reloj de los recordatorios, para que funcionen sin panel abierto.
const { app, powerMonitor } = require('electron');
const fs = require('fs');
const path = require('path');
const crypto = require('crypto');
const fechas = require('../modelos/fechas');

const MAX_TAREA = 500;
const MAX_NOTA = 100000;
const REVISAR = 5000;
const TARDE = 5 * 60e3; // pasado esto, el recordatorio dice a qué hora era
const RESUMEN_DESDE = 6; // hora del día

const ARCHIVO = () => path.join(app.getPath('userData'), 'tareas.json');
let datos = null; // { tareas, notas, resumen }
let quitado = null; // lo último que se eliminó, para poder deshacer
let porGuardar = null;
let faltaRespaldo = false;
let reloj = null;
let avisarCambio = () => {};

const numero = (n) => (Number.isFinite(n) ? n : null);
const limpiarTarea = (t) => t && typeof t.id === 'string' && typeof t.texto === 'string' && {
  id: t.id, texto: t.texto, fecha: numero(t.fecha), conHora: t.conHora === true && numero(t.fecha) != null,
  avisada: t.avisada === true, hecha: numero(t.hecha), creada: numero(t.creada) ?? 0
};
const limpiarNota = (n) => n && typeof n.id === 'string' && typeof n.texto === 'string' && { id: n.id, texto: n.texto, editada: numero(n.editada) ?? 0 };

function cargar() {
  if (datos) return datos;
  let crudo = null;
  try {
    crudo = fs.readFileSync(ARCHIVO(), 'utf8');
    const l = JSON.parse(crudo);
    datos = { tareas: l.tareas.map(limpiarTarea).filter(Boolean), notas: l.notas.map(limpiarNota).filter(Boolean), resumen: String(l.resumen ?? '') };
  } catch (e) {
    // Ilegible u ocupado: antes de escribir encima se aparta una copia.
    if (e.code !== 'ENOENT') {
      console.warn('[orilla] tareas:', e.message);
      faltaRespaldo = crudo !== '';
    }
    datos = { tareas: [], notas: [], resumen: '' };
  }
  return datos;
}

// Se escribe aparte y se cambia de nombre: un corte a medias no daña lo guardado.
function escribir() {
  clearTimeout(porGuardar);
  porGuardar = null;
  const tmp = `${ARCHIVO()}.tmp`;
  try {
    if (faltaRespaldo) fs.copyFileSync(ARCHIVO(), ARCHIVO().replace('.json', `-respaldo-${Date.now()}.json`));
    faltaRespaldo = false;
    fs.writeFileSync(tmp, JSON.stringify(datos, null, 2));
    fs.renameSync(tmp, ARCHIVO());
  } catch (e) {
    console.warn('[orilla] no se guardaron las tareas:', e.message);
    porGuardar = setTimeout(escribir, 2000); // archivo ocupado: se intenta de nuevo
  }
}
const pendienteDeGuardar = () => porGuardar && escribir();
function guardar({ luego = false } = {}) {
  if (!luego) escribir();
  else porGuardar ??= setTimeout(escribir, 300); // escribiendo una nota
  avisarCambio(estado());
}

const finDeHoy = () => new Date().setHours(23, 59, 59, 999);
const paraHoy = () => cargar().tareas.filter((t) => !t.hecha && t.fecha != null && t.fecha <= finDeHoy());
const estado = () => {
  const { tareas, notas } = cargar();
  return { tareas, notas, hoy: paraHoy().length };
};
const buscar = (id) => cargar().tareas.find((t) => t.id === id);

// --- Tareas ---
// dia: a cuál va si el texto no dice ninguno (el elegido en el calendario).
const entender = (texto, dia) => fechas.entender(String(texto ?? '').slice(0, MAX_TAREA), new Date(), numero(dia) == null ? null : new Date(dia));

function agregar(texto, dia) {
  const r = entender(texto, dia);
  if (!r.texto) return null;
  const t = { id: crypto.randomUUID(), ...r, avisada: false, hecha: null, creada: Date.now() };
  cargar().tareas.push(t);
  guardar();
  return t;
}

// Cambia el texto (si trae una fecha nueva, también la fecha) o solo la fecha:
// 'hoy', 'manana', 'sin', { dia } para moverla o { minutos } para posponer.
function cambiar(id, { texto, fecha } = {}) {
  const t = buscar(id);
  if (!t) return null;
  if (typeof texto === 'string') {
    const r = entender(texto);
    if (r.texto) t.texto = r.texto;
    if (r.fecha != null) Object.assign(t, { fecha: r.fecha, conHora: r.conHora, avisada: false });
  }
  if (fecha === 'sin') Object.assign(t, { fecha: null, conHora: false, avisada: false });
  if (fecha === 'hoy' || fecha === 'manana' || Number.isFinite(fecha?.dia)) {
    const f = new Date(fecha.dia ?? Date.now());
    f.setDate(f.getDate() + (fecha === 'manana' ? 1 : 0));
    const antes = t.conHora ? new Date(t.fecha) : null; // conserva la hora que tenía
    f.setHours(antes?.getHours() ?? 0, antes?.getMinutes() ?? 0, 0, 0);
    Object.assign(t, { fecha: f.getTime(), avisada: t.conHora && f <= Date.now() });
  }
  if (Number.isFinite(fecha?.minutos)) Object.assign(t, { fecha: Date.now() + Math.max(1, fecha.minutos) * 60e3, conHora: true, avisada: false });
  guardar();
  return t;
}

function marcar(id, hecha) {
  const t = buscar(id);
  if (!t) return;
  t.hecha = hecha ? Date.now() : null;
  guardar();
}

// --- Notas ---
// Con id null crea una. Vacía no se guarda.
function guardarNota(id, texto) {
  const { notas } = cargar();
  const limpio = String(texto ?? '').slice(0, MAX_NOTA);
  let n = notas.find((x) => x.id === id);
  if (!n) {
    if (!limpio.trim()) return null;
    n = { id: crypto.randomUUID(), texto: '', editada: 0 };
    notas.push(n);
  }
  if (n.texto !== limpio) Object.assign(n, { texto: limpio, editada: Date.now() });
  guardar({ luego: true });
  return n.id;
}

// --- Eliminar y deshacer ---
function sacar(lista, cuales) {
  const d = cargar();
  const fuera = d[lista].filter(cuales);
  if (!fuera.length) return 0;
  d[lista] = d[lista].filter((x) => !fuera.includes(x));
  quitado = { lista, fuera };
  guardar();
  return fuera.length;
}
const quitar = (lista, id) => (lista === 'tareas' || lista === 'notas' ? sacar(lista, (x) => x.id === id) : 0);
const quitarHechas = () => sacar('tareas', (t) => t.hecha != null);
function deshacer() {
  if (!quitado) return false;
  const d = cargar();
  d[quitado.lista].push(...quitado.fuera.filter((x) => !d[quitado.lista].some((y) => y.id === x.id)));
  quitado = null;
  guardar();
  return true;
}

// --- Recordatorios ---
const hoyTexto = () => new Date().toLocaleDateString('sv');

// recordar(tarea, { tarde, quedan }) y resumir(cuantas): los muestra la isla.
function revisar({ recordar, resumir }) {
  // Con la sesión bloqueada nadie los vería: esperan.
  if (powerMonitor.getSystemIdleState(60) === 'locked') return;
  const ahora = Date.now();
  const d = cargar();
  const vencidas = d.tareas.filter((t) => !t.hecha && t.conHora && !t.avisada && t.fecha <= ahora);
  if (vencidas.length) {
    for (const t of vencidas) t.avisada = true;
    guardar();
    for (const t of vencidas) recordar(t, { tarde: ahora - t.fecha > TARDE, quedan: paraHoy().length - 1 });
  }
  // Resumen: una vez al día, cuando la persona empieza a usar el equipo.
  if (d.resumen !== hoyTexto() && new Date().getHours() >= RESUMEN_DESDE && powerMonitor.getSystemIdleTime() < 60) {
    d.resumen = hoyTexto();
    escribir();
    const n = paraHoy().length;
    if (n && !vencidas.length) resumir(n);
  }
}

function iniciar({ alCambiar, recordar, resumir }) {
  avisarCambio = alCambiar;
  cargar();
  const mirar = () => revisar({ recordar, resumir });
  reloj = setInterval(mirar, REVISAR);
  process.on('exit', pendienteDeGuardar); // también al reiniciar con app.exit
}

module.exports = { iniciar, estado, agregar, cambiar, marcar, guardarNota, quitar, quitarHechas, deshacer, entender, cerrar: () => { clearInterval(reloj); pendienteDeGuardar(); } };
