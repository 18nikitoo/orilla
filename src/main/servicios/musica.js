// Lo que suena en cualquier app (Spotify, Chrome…), por los controles multimedia
// de Windows. No se conecta a ninguna cuenta ni a internet.
const { nativeImage } = require('electron');
const path = require('path');
const apps = require('./apps');

const enviar = require('./ayudante').canal('musica');
const ACCIONES = ['pausa', 'siguiente', 'anterior'];
const TAMANO = 160; // px de la carátula

let arte = { clave: '', img: null };

// La lista de apps tarda la primera vez: mientras tanto sirve el nombre del programa.
let instaladas = null;
function nombreApp(id) {
  if (!instaladas) {
    instaladas = [];
    apps.todas().then((l) => (instaladas = l.length ? l : null));
  }
  const a = instaladas.find((x) => x.appId === id);
  return a?.nombre ?? path.basename(id).replace(/\.exe$/i, '').split('!')[0];
}

function guardarCaratula(clave, base64) {
  if (clave !== arte.clave) arte = { clave, img: null };
  if (!base64) return;
  const img = nativeImage.createFromBuffer(Buffer.from(base64, 'base64'));
  if (img.isEmpty()) return;
  const { width, height } = img.getSize();
  arte.img = img.resize(width < height ? { width: TAMANO } : { height: TAMANO }).toDataURL();
}

function preparar(r) {
  if (!r.ok || !r.hay) return { hay: false };
  guardarCaratula(r.clave, r.caratula);
  const { ok, clave, caratula, app, ...datos } = r;
  return { ...datos, app: nombreApp(app), caratula: arte.img };
}

// { hay: false } o { hay, titulo, artista, app, suena, pos, dur, puede, caratula }
const leer = async () => preparar(await enviar('leer'));

async function hacer(accion, valor) {
  if (accion === 'ir') {
    if (!Number.isFinite(valor) || valor < 0) return leer();
    return preparar(await enviar(`ir ${Math.round(valor)}`));
  }
  return ACCIONES.includes(accion) ? preparar(await enviar(accion)) : leer();
}

module.exports = { leer, hacer };
