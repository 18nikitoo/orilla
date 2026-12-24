// Habla con el programa auxiliar de Orilla (nativo/), que queda abierto y atiende
// una orden por línea. Cada canal responde en su orden sin trabar a los demás.
const nativo = require('./nativo');

const MAX_CAIDAS = 3; // del vidrio: es lo único capaz de botar el programa

let proc = null; // listo para recibir órdenes
let abriendo = false;
let cerrado = false;
let caidasVidrio = 0;
let ultimo = 0;
const esperando = new Map(); // id -> { canal, orden, resolver }
let alCambio = () => {}; // lo que el programa cuenta sin que se le pregunte
let alListo = () => {}; // cada vez que abre, también si se cayó

const escribir = (id, { canal, orden }) => proc.stdin.write(`${id} ${canal} ${orden}\n`);

function recibir(linea) {
  let r;
  try { r = JSON.parse(linea); } catch { return console.warn('[orilla] ayudante:', linea); }
  const { id, ...respuesta } = r;
  if (id === 'cambio') return alCambio(respuesta);
  const e = esperando.get(id);
  if (!e) return;
  esperando.delete(id);
  if (!r.ok) console.warn(`[orilla] ${e.canal}:`, r.error);
  e.resolver(respuesta);
}

function fallarTodo(error) {
  if ([...esperando.values()].some((e) => e.canal === 'vidrio')) caidasVidrio++;
  for (const e of esperando.values()) e.resolver({ ok: false, error });
  esperando.clear();
}

async function abrir() {
  if (proc || abriendo || cerrado) return;
  abriendo = true;
  const { programa, args, respaldo } = await nativo.comando();
  if (cerrado) return;
  const p = nativo.abrir(programa, args, { windowsHide: true });
  let resto = '';
  let terminado = false;
  p.on('error', (e) => terminar(e.message));
  p.on('exit', (codigo) => terminar(`código ${codigo}`));
  if (!p.stdin) return; // no se pudo abrir
  p.stdin.on('error', () => {}); // se cerró mientras se le escribía: lo resuelve `terminar`
  p.stdout.setEncoding('utf8');
  p.stdout.on('data', (datos) => {
    const lineas = (resto + datos).split('\n');
    resto = lineas.pop();
    for (const linea of lineas) {
      if (proc) {
        recibir(linea);
        continue;
      }
      // La primera línea avisa que está listo: van las órdenes que esperaban.
      proc = p;
      abriendo = false;
      for (const [id, e] of esperando) escribir(id, e);
      alListo();
    }
  });
  p.stderr.on('data', (d) => console.warn('[orilla] ayudante stderr:', String(d).trim()));
  function terminar(motivo) {
    if (terminado) return;
    terminado = true;
    const alcanzo = proc === p;
    proc = null;
    abriendo = false;
    if (cerrado) return;
    if (alcanzo || respaldo) return fallarTodo(`ayudante cerrado (${motivo})`);
    nativo.usarRespaldo(motivo);
    abrir();
  }
}

function enviar(canal, orden) {
  if (cerrado || (canal === 'vidrio' && caidasVidrio >= MAX_CAIDAS)) return Promise.resolve({ ok: false, error: 'apagado' });
  return new Promise((resolver) => {
    const id = String(++ultimo);
    const e = { canal, orden, resolver };
    esperando.set(id, e);
    if (proc) escribir(id, e);
    else abrir();
  });
}

function cerrar() {
  cerrado = true;
  proc?.kill();
  for (const e of esperando.values()) e.resolver({ ok: false, error: 'apagado' });
  esperando.clear();
}

// canal('radios')('leer') -> respuesta de esa orden: { ok, ... }
const canal = (nombre) => (orden) => enviar(nombre, orden);

function iniciar(opciones = {}) {
  ({ alCambio = alCambio, alListo = alListo } = opciones);
  return abrir();
}

module.exports = { iniciar, canal, cerrar };
