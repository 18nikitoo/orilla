// Temporizador de concentración. Vive aquí para seguir aunque la vista se
// recargue, y se guarda en disco para seguir aunque Orilla se reinicie.
const config = require('./config');
const avisos = require('./avisos');

const MAXIMO = 180; // minutos
const sirve = (m) => Number.isInteger(m) && m >= 1 && m <= MAXIMO;
const TARDE = 2 * 60e3; // si terminó con Orilla cerrado hace más que esto, ya no se avisa

let t = { estado: 'quieto', duracion: 25 * 60e3, inicio: 0, fin: 0, resta: 0 };
let latido = null;
let notificar = () => {};

const estado = () => ({ ...t });

function guardar() {
  config.fijarInterno('temporizador', t);
  clearInterval(latido);
  // Se compara con la hora real: así sirve también si el equipo estuvo suspendido.
  if (t.estado === 'corriendo') latido = setInterval(revisar, 500);
}

function revisar() {
  if (t.estado !== 'corriendo' || Date.now() < t.fin) return;
  const aTiempo = Date.now() - t.fin < TARDE;
  const termino = { minutos: Math.round(t.duracion / 60e3), tareas: avisos.terminadasDesde(t.inicio) };
  t = { ...t, estado: 'quieto', inicio: 0, fin: 0, resta: 0 };
  guardar();
  notificar(estado(), aTiempo ? termino : null);
}

const ACCIONES = {
  elegir(minutos) {
    if (t.estado === 'quieto' && sirve(minutos)) t.duracion = minutos * 60e3;
  },
  empezar() {
    if (t.estado === 'quieto') t = { ...t, estado: 'corriendo', inicio: Date.now(), fin: Date.now() + t.duracion };
  },
  pausar() {
    if (t.estado === 'corriendo') t = { ...t, estado: 'pausado', resta: Math.max(0, t.fin - Date.now()), fin: 0 };
  },
  seguir() {
    if (t.estado === 'pausado') t = { ...t, estado: 'corriendo', fin: Date.now() + t.resta, resta: 0 };
  },
  reiniciar() {
    t = { ...t, estado: 'quieto', inicio: 0, fin: 0, resta: 0 };
  }
};

function hacer(accion, minutos) {
  if (Object.hasOwn(ACCIONES, accion)) {
    ACCIONES[accion](minutos);
    guardar();
  }
  return estado();
}

// alCambiar(estado, termino): termino es { minutos, tareas } solo al llegar a cero.
function iniciar(alCambiar) {
  notificar = alCambiar;
  const g = config.cargar().temporizador;
  const numeros = g && ['duracion', 'inicio', 'fin', 'resta'].every((k) => Number.isFinite(g[k]));
  if (numeros && ['quieto', 'corriendo', 'pausado'].includes(g.estado) && sirve(g.duracion / 60e3)) t = { ...t, ...g };
  if (t.estado === 'corriendo') latido = setInterval(revisar, 500);
}

module.exports = { MAXIMO, iniciar, estado, hacer, cerrar: () => clearInterval(latido) };
