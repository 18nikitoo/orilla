// Versiones nuevas de Orilla. Pregunta a GitHub cuál es la última; si hay una más
// nueva lo avisa, y solo la baja e instala cuando la persona lo pide.
const { app, net } = require('electron');
const { spawn } = require('child_process');
const crypto = require('crypto');
const fs = require('fs');
const path = require('path');
const config = require('./config');
const { masNueva, instaladorDe } = require('../modelos/version');

const REPOSITORIO = '18nikitoo/orilla';
const ULTIMA = `https://api.github.com/repos/${REPOSITORIO}/releases/latest`;
const AL_ABRIR = 60e3;
const CADA = 6 * 36e5;
const CARPETA = () => path.join(app.getPath('userData'), 'actualizacion');

// fase: 'quieta' | 'buscando' | 'aldia' | 'disponible' | 'bajando' | 'instalando' | 'error'
let e = { fase: 'quieta', version: null, avance: 0 };
let nueva = null; // { version, url, huella, tamano }
let avisar = () => {};
let relojes = [];

// La versión de desarrollo no se actualiza: se cambia su código.
const disponible = () => app.isPackaged;
const estado = () => ({ ...e, disponible: disponible(), actual: app.getVersion() });

function fijar(cambio, extra) {
  e = { ...e, ...cambio };
  avisar(estado(), extra);
}

// a mano: la pidió la persona, así que también se cuenta si falló.
async function buscar({ aMano = false } = {}) {
  if (!disponible() || ['buscando', 'bajando', 'instalando'].includes(e.fase)) return estado();
  const antes = e;
  if (aMano) fijar({ fase: 'buscando' });
  try {
    const r = await net.fetch(ULTIMA, { headers: { Accept: 'application/vnd.github+json', 'User-Agent': 'Orilla' }, signal: AbortSignal.timeout(15e3), credentials: 'omit' });
    if (!r.ok) throw new Error(`GitHub respondió ${r.status}`);
    const i = instaladorDe(await r.json(), REPOSITORIO);
    if (i && masNueva(i.version, app.getVersion())) {
      nueva = i;
      fijar({ fase: 'disponible', version: i.version }, { ofrecer: !aMano && tocaOfrecer(i.version) });
    } else {
      nueva = null;
      fijar({ fase: aMano ? 'aldia' : 'quieta', version: null });
    }
  } catch (error) {
    console.warn('[orilla] actualización:', error.message);
    if (aMano) fijar(nueva ? antes : { fase: 'error', motivo: 'buscar' });
  }
  return estado();
}

// Se ofrece una vez al día por versión, y no si se apagó en Configuración.
const hoy = () => new Date().toLocaleDateString('sv');
function tocaOfrecer(version) {
  const c = config.cargar();
  const clave = `${version} ${hoy()}`;
  if (!c.avisarActualizaciones || c.actualizacionOfrecida === clave) return false;
  config.fijarInterno('actualizacionOfrecida', clave);
  return true;
}

const huellaDe = (archivo) => new Promise((ok, mal) => {
  const h = crypto.createHash('sha256');
  fs.createReadStream(archivo).on('data', (d) => h.update(d)).on('error', mal).on('end', () => ok(h.digest('hex')));
});

async function bajar({ url, huella, tamano, version }) {
  fs.rmSync(CARPETA(), { recursive: true, force: true });
  fs.mkdirSync(CARPETA(), { recursive: true });
  const archivo = path.join(CARPETA(), `Orilla-Instalador-${version}.exe`);
  const r = await net.fetch(url, { headers: { 'User-Agent': 'Orilla' }, credentials: 'omit' });
  if (!r.ok) throw new Error(`la descarga respondió ${r.status}`);
  const salida = await fs.promises.open(archivo, 'w');
  let van = 0;
  try {
    for await (const trozo of r.body) {
      van += trozo.length;
      if (van > tamano) throw new Error('la descarga es más grande de lo esperado');
      await salida.writeFile(trozo);
      const avance = Math.floor((van / tamano) * 100);
      if (avance !== e.avance) fijar({ avance });
    }
  } finally {
    await salida.close();
  }
  if (van !== tamano || (await huellaDe(archivo)) !== huella) throw new Error('el archivo no coincide con el publicado');
  return archivo;
}

// Baja, comprueba y abre el instalador, que cierra Orilla, la cambia y la vuelve a abrir.
async function instalar() {
  if (!disponible() || !nueva || ['bajando', 'instalando'].includes(e.fase)) return estado();
  fijar({ fase: 'bajando', avance: 0 });
  try {
    const archivo = await bajar(nueva);
    fijar({ fase: 'instalando' });
    const p = spawn(archivo, ['--updated', '/S', '--force-run'], { detached: true, stdio: 'ignore' });
    await new Promise((ok, mal) => p.once('spawn', ok).once('error', mal));
    p.unref();
    app.quit();
  } catch (error) {
    console.warn('[orilla] actualización:', error.message);
    fs.rmSync(CARPETA(), { recursive: true, force: true });
    fijar({ fase: 'error', motivo: 'instalar' });
  }
  return estado();
}

// alCambiar(estado, { ofrecer }): ofrecer pide mostrarla en la isla.
function iniciar(alCambiar) {
  avisar = alCambiar;
  if (!disponible()) return;
  fs.rm(CARPETA(), { recursive: true, force: true }, () => {}); // el instalador ya usado
  const mirar = () => config.cargar().avisarActualizaciones && buscar();
  relojes = [setTimeout(mirar, AL_ABRIR), setInterval(mirar, CADA)];
}
const cerrar = () => relojes.forEach(clearInterval);

module.exports = { iniciar, estado, buscar, instalar, cerrar };
