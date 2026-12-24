// Cuánto queda del plan de Claude. Lo responde Claude Code (`/usage`), sin gastar uso.
// Cada lectura abre un proceso unos segundos, así que se lee poco: después de que
// Claude trabaja, cuando se renueva, al mirar el detalle y, si no pasa nada, cada tanto.
const claudeCli = require('./claude-cli');
const config = require('./config');
const modelo = require('../modelos/limite');

const MINUTO = 60e3;
const TRAS_ACTIVIDAD = 3 * MINUTO;
const SIN_NOVEDAD = 20 * MINUTO;
const AL_MIRAR = MINUTO;

let avisar = () => {};
let ultimo = null; // { sesion, semana, leido }
let intento = 0; // cuándo se probó por última vez
let reloj = null;
let leyendo = null;
let abierto = false;
let gasta = false; // esta versión de Claude Code no lo da gratis: no se insiste

const activo = () => abierto && !gasta && config.cargar().limiteBarra && config.cargar().piezas.barra;

function estado() {
  if (!ultimo || !activo()) return null;
  const { sesion, semana, leido } = ultimo;
  const con = (cual, d) => d && { ...d, seAcaba: modelo.seAcaba(cual, d, leido) };
  return { sesion: con('sesion', sesion), semana: con('semana', semana), leido };
}

function programar() {
  clearTimeout(reloj);
  if (!activo()) return;
  const ahora = Date.now();
  let cuando = intento + SIN_NOVEDAD;
  for (const d of [ultimo?.sesion, ultimo?.semana]) {
    if (d?.renueva > ahora) cuando = Math.min(cuando, d.renueva + MINUTO / 2);
  }
  reloj = setTimeout(leer, Math.max(5000, cuando - ahora));
}

function leer() {
  if (!activo()) return Promise.resolve(null);
  leyendo ??= (async () => {
    intento = Date.now();
    const r = await claudeCli.consumo().catch(() => ({ ok: false }));
    const datos = r.ok ? modelo.leer(r.texto) : null;
    gasta = r.motivo === 'gasta';
    if (datos) ultimo = { ...datos, leido: Date.now() };
    // Sin cuenta o con otro formato no hay qué mostrar. Un tropiezo de red no borra lo último.
    else if (r.ok || r.motivo === 'sesion' || r.motivo === 'instalar' || gasta) ultimo = null;
  })().finally(() => {
    leyendo = null;
    avisar(estado());
    programar();
  });
  return leyendo;
}

// Claude trabajó: el número cambió.
let pendiente = null;
function actividad() {
  if (!activo() || pendiente) return;
  pendiente = setTimeout(() => {
    pendiente = null;
    leer();
  }, Math.max(4000, intento + TRAS_ACTIVIDAD - Date.now()));
}

async function mirar() {
  if (Date.now() - intento > AL_MIRAR || leyendo) await leer();
  return estado();
}

// Cambió la configuración: se prende o se apaga.
let antes = false;
function revisar() {
  const ahora = activo();
  if (ahora === antes) return;
  antes = ahora;
  if (ahora && Date.now() - intento > TRAS_ACTIVIDAD) leer();
  else {
    avisar(estado());
    programar();
  }
}

function iniciar(alCambiar) {
  avisar = alCambiar;
  abierto = true;
  revisar();
}
function cerrar() {
  abierto = false;
  clearTimeout(reloj);
  clearTimeout(pendiente);
  claudeCli.cancelarConsumo();
}

module.exports = { iniciar, estado, mirar, actividad, revisar, cerrar };
