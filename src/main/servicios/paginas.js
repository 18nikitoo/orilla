// Páginas web que la persona guarda como acceso directo (userData/paginas.json).
// Al agregar una se visita una vez, sin su sesión, para tomar el nombre y el ícono.
const { app, net, shell } = require('electron');
const crypto = require('crypto');
const fs = require('fs');
const path = require('path');
const { direccion, conocida, esAcceso, leer, limpiarNombre, porDefecto, tipoImagen } = require('../modelos/paginas');

const MAX = 40;
const ESPERA = 6000;
const MAX_HTML = 600 * 1024;
const MAX_ICONO = 300 * 1024;
const ARCHIVO = () => path.join(app.getPath('userData'), 'paginas.json');
let paginas = null; // [{ id, nombre, url, icono }]

function cargar() {
  if (paginas) return paginas;
  try {
    const leidas = JSON.parse(fs.readFileSync(ARCHIVO(), 'utf8'));
    paginas = leidas.filter((p) => /^web:[\w-]+$/.test(p?.id) && direccion(p.url));
  } catch {
    paginas = [];
  }
  return paginas;
}
function guardar() {
  const nuevo = `${ARCHIVO()}.nuevo`;
  fs.writeFileSync(nuevo, JSON.stringify(cargar()));
  fs.renameSync(nuevo, ARCHIVO());
}

// { datos, completo, pasos }: pasos son las direcciones por las que pasó, hasta la final.
function traer(url, max) {
  return new Promise((ok, mal) => {
    const pasos = [url];
    const partes = [];
    let total = 0;
    const pedido = net.request({ url, credentials: 'omit' });
    const reloj = setTimeout(() => terminar(new Error('sin respuesta')), ESPERA);
    function terminar(error) {
      clearTimeout(reloj);
      if (error) mal(Object.assign(error, { pasos }));
      else ok({ datos: Buffer.concat(partes), completo: total <= max, pasos });
      pedido.abort();
    }
    // Como cualquier navegador: algunos sitios rechazan programas que no conocen.
    pedido.setHeader('user-agent', app.userAgentFallback.replace(/\s(?!Mozilla|AppleWebKit|Chrome|Safari)[\w.-]+\/[\d.]+/g, ''));
    pedido.on('redirect', (_codigo, _metodo, nueva) => pasos.push(nueva));
    pedido.on('error', terminar);
    pedido.on('response', (r) => {
      if (r.statusCode < 200 || r.statusCode > 299) return terminar(new Error(`respuesta ${r.statusCode}`));
      r.on('data', (p) => {
        partes.push(p);
        total += p.length;
        if (total > max) terminar();
      });
      r.on('end', () => terminar());
      r.on('error', terminar);
      r.on('aborted', () => terminar(new Error('cortada')));
    });
    pedido.end();
  });
}

async function averiguar(url) {
  let sitio;
  try {
    const { datos, pasos } = await traer(url, MAX_HTML);
    if (esAcceso(url, pasos.at(-1))) throw Object.assign(new Error('pide iniciar sesión'), { pasos });
    sitio = leer(datos.toString('utf8'), pasos.at(-1));
    sitio.nombre = conocida(url) ?? sitio.nombre;
  } catch (e) {
    const propios = (e.pasos ?? [url]).filter((p) => !esAcceso(url, p));
    sitio = { nombre: porDefecto(url), iconos: [...new Set(propios.map((p) => new URL('/favicon.ico', p).href))].slice(-3) };
  }
  for (const u of sitio.iconos) {
    try {
      const { datos, completo } = await traer(u, MAX_ICONO);
      const tipo = completo && tipoImagen(datos);
      if (tipo) return { nombre: sitio.nombre, icono: `data:${tipo};base64,${datos.toString('base64')}` };
    } catch {}
  }
  return { nombre: sitio.nombre, icono: null };
}

// { ok, id } o { ok: false, texto }
async function agregar(texto) {
  const url = direccion(texto);
  if (!url) return { ok: false, texto: 'Escribe la dirección de una página, por ejemplo youtube.com.' };
  if (cargar().some((p) => p.url === url)) return { ok: false, texto: 'Esa página ya está en tu lista.' };
  if (cargar().length >= MAX) return { ok: false, texto: `Puedes guardar hasta ${MAX} páginas.` };
  const datos = await averiguar(url);
  if (cargar().some((p) => p.url === url)) return { ok: false, texto: 'Esa página ya está en tu lista.' };
  const p = { id: `web:${crypto.randomUUID()}`, url, ...datos };
  paginas = [...cargar(), p];
  guardar();
  return { ok: true, id: p.id };
}
function renombrar(id, nombre) {
  const p = buscar(id);
  const n = limpiarNombre(nombre);
  if (!p || !n) return;
  p.nombre = n;
  guardar();
}
function quitar(id) {
  paginas = cargar().filter((p) => p.id !== id);
  guardar();
}
const buscar = (id) => cargar().find((p) => p.id === id);
const icono = (id) => buscar(id)?.icono ?? null;

// En el navegador predeterminado de la persona.
function abrir(id) {
  const url = direccion(buscar(id)?.url);
  if (url) shell.openExternal(url);
}

module.exports = { todas: cargar, agregar, renombrar, quitar, buscar, icono, abrir };
