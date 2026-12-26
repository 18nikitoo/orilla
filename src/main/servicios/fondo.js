// Fondo de pantalla de Orilla: de noche con el tema oscuro, de día con el claro.
// Antes de ponerlo se guarda el del usuario (la ruta y una copia de la imagen) para
// devolverlo igual. Si después cambia el fondo por su cuenta, Orilla ya no lo toca.
const { app, nativeImage } = require('electron');
const fs = require('fs');
const path = require('path');
const config = require('./config');
const enviar = require('./ayudante').canal('fondo');

const ORIGEN = path.join(__dirname, '..', '..', 'static', 'fondos');
const RELLENAR = 4;
const EN_USO = path.join(app.getPath('appData'), 'Microsoft', 'Windows', 'Themes', 'TranscodedWallpaper');
const carpeta = () => path.join(app.getPath('userData'), 'fondos');
const b64 = (t) => Buffer.from(t).toString('base64');
const existe = (ruta) => !!ruta && fs.existsSync(ruta);
const esNuestro = (ruta) => path.dirname(ruta).toLowerCase() === carpeta().toLowerCase() && path.basename(ruta).startsWith('orilla-');

let turno = Promise.resolve(); // un cambio a la vez
const enTurno = (fn) => (...args) => (turno = turno.catch(() => {}).then(() => fn(...args)));

async function leer() {
  const r = await enviar('leer');
  if (!r.ok) throw new Error(r.error);
  return r;
}
async function mandar(orden) {
  const r = await enviar(orden);
  if (!r.ok) throw new Error(r.error);
}

// Windows aplica el cambio un momento después de aceptarlo: hasta entonces informa el
// fondo anterior. Sin esperar, el paso siguiente decidiría con datos viejos.
async function confirmar(listo) {
  for (let i = 0; i < 40; i++) {
    if ((await leer()).monitores.every(listo)) return;
    await new Promise((r) => setTimeout(r, 100));
  }
  throw new Error('Windows no confirmó el cambio de fondo');
}
const igual = (a, b) => a.toLowerCase() === b.toLowerCase();

// Windows necesita el archivo en una carpeta normal (instalada, la app va en un .asar).
function imagen() {
  const nombre = config.temaEfectivo() === 'claro' ? 'orilla-dia.png' : 'orilla-noche.png';
  const destino = path.join(carpeta(), nombre);
  const datos = fs.readFileSync(path.join(ORIGEN, nombre));
  fs.mkdirSync(carpeta(), { recursive: true });
  if (!existe(destino) || !fs.readFileSync(destino).equals(datos)) fs.writeFileSync(destino, datos);
  return destino;
}

const poner = enTurno(async () => {
  const { posicion, monitores } = await leer();
  if (!monitores.some((m) => esNuestro(m.ruta))) {
    fs.mkdirSync(carpeta(), { recursive: true });
    const guardados = monitores.map(({ id, ruta }, i) => {
      if (!ruta) return { id, ruta }; // color sólido
      // Si la imagen original ya no está, Windows muestra una copia suya.
      const fuente = [ruta, EN_USO].find(existe);
      if (!fuente) return { id, ruta };
      const copia = path.join(carpeta(), `anterior-${i}${path.extname(fuente) || '.jpg'}`);
      fs.copyFileSync(fuente, copia);
      // La copia de Windows pasa a ser la imagen de Orilla: no sirve como ruta para volver.
      return { id, ruta: igual(ruta, EN_USO) ? '' : ruta, copia };
    });
    config.fijarInterno('fondoAnterior', { posicion, monitores: guardados });
  }
  const nueva = imagen();
  await mandar(`poner ${b64(nueva)}`);
  await mandar(`posicion ${RELLENAR}`);
  await confirmar((m) => igual(m.ruta, nueva));
  config.fijarInterno('fondoOrilla', true);
});

const quitar = enTurno(async () => {
  const anterior = config.cargar().fondoAnterior;
  const { monitores } = await leer();
  // Solo donde sigue el de Orilla.
  const suyos = monitores.filter((m) => esNuestro(m.ruta));
  if (suyos.length) {
    const imagenDe = (a) => [a?.ruta, a?.copia].find(existe);
    const alguna = anterior?.monitores.map(imagenDe).find(Boolean);
    if (!alguna) await mandar('apagar'); // tenía un color sólido
    else {
      for (const m of suyos) {
        const ruta = imagenDe(anterior.monitores.find((x) => x.id === m.id)) ?? alguna;
        await mandar(`poner ${b64(ruta)} ${b64(m.id)}`);
      }
    }
    await mandar(`posicion ${anterior?.posicion ?? RELLENAR}`);
    await confirmar((m) => !esNuestro(m.ruta));
  }
  config.fijarInterno('fondoOrilla', false);
});

// Al cambiar el tema: pasa de noche a día o al revés.
const actualizar = enTurno(async () => {
  if (!config.cargar().fondoOrilla) return;
  const { monitores } = await leer();
  const suyos = monitores.filter((m) => esNuestro(m.ruta));
  if (!suyos.length) return config.fijarInterno('fondoOrilla', false); // el usuario puso otro
  const nueva = imagen();
  const cambiar = suyos.filter((m) => !igual(m.ruta, nueva));
  for (const m of cambiar) await mandar(`poner ${b64(nueva)} ${b64(m.id)}`);
  if (cambiar.length) await confirmar((m) => !cambiar.some((x) => x.id === m.id) || igual(m.ruta, nueva));
});

// El fondo que se ve ahora, chico, para mostrarlo desenfocado. null si es un color.
let ultima = { clave: null, src: null };
async function muestra() {
  try {
    const { ruta } = (await leer()).monitores[0] ?? {};
    const archivo = [ruta, ruta && EN_USO].find(existe);
    if (!archivo) return null;
    const clave = `${archivo} ${fs.statSync(archivo).mtimeMs}`;
    if (clave !== ultima.clave) {
      const img = nativeImage.createFromBuffer(await fs.promises.readFile(archivo));
      const { width, height } = img.getSize();
      const chica = width > height ? img.resize({ width: Math.min(480, width) }) : img.resize({ height: Math.min(480, height || 1) });
      ultima = { clave, src: img.isEmpty() ? null : `data:image/jpeg;base64,${chica.toJPEG(85).toString('base64')}` };
    }
    return ultima.src;
  } catch {
    return null;
  }
}

module.exports = { poner, quitar, actualizar, muestra };
