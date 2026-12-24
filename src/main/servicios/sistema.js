// Control real de volumen y brillo de Windows (nativo/Sistema.cs).
// Agrupa los cambios del deslizador: solo se envía el último valor.
const ayudante = require('./ayudante');

const enviar = ayudante.canal('sistema');
const cambios = ayudante.canal('cambios');

const PREFIJO = { volumen: 'vol', brillo: 'bri' };

const pendiente = {};
const enVuelo = {};

async function obtener(tipo) {
  const r = await enviar(`${PREFIJO[tipo]}-get`);
  return r.ok ? { valor: r.valor, silencio: !!r.silencio } : null;
}

function fijar(tipo, valor) {
  pendiente[tipo] = Math.round(valor);
  if (enVuelo[tipo]) return;
  enVuelo[tipo] = true;
  (async () => {
    while (pendiente[tipo] != null) {
      const v = pendiente[tipo];
      pendiente[tipo] = null;
      await enviar(`${PREFIJO[tipo]}-set ${v}`);
    }
    enVuelo[tipo] = false;
  })();
}

async function alternarSilencio() {
  const r = await enviar('vol-mute');
  return r.ok ? r.silencio : null;
}

// Empieza a contar los cambios hechos con las teclas u otra app (ver nativo/Cambios.cs).
// ocultarAviso: esconder el de Windows, porque Orilla muestra el suyo.
const oirCambios = (ocultarAviso) => cambios(`vigilar ${ocultarAviso ? 1 : 0}`);

// --- Ventanas abiertas (ver nativo/Ventanas.cs) ---
async function ventanas() {
  const r = await enviar('ventanas');
  return r.ok ? r.ventanas : [];
}
// Id de la ventana activa, o null.
async function alFrente() {
  const r = await enviar('v-frente');
  return r.ok && r.h !== '0' ? r.h : null;
}
// accion: 'traer' | 'minimizar' | 'cerrar'
async function ventana(accion, h) {
  if (!/^\d+$/.test(h)) return false;
  const r = await enviar(`v-${accion} ${h}`);
  return !!r.hecho;
}
async function icono(appId) {
  if (/[\r\n]/.test(appId)) return null;
  const r = await enviar(`icono ${appId}`);
  return r.png ? `data:image/png;base64,${r.png}` : null;
}

// Apps que corren de fondo, con ícono junto al reloj de Windows.
async function deFondo() {
  const r = await enviar('fondo');
  return r.ok ? r.apps : [];
}

// --- Por dónde suena: [{ id, nombre, actual }] ---
async function salidas() {
  const r = await enviar('salidas');
  return r.ok ? r.salidas : [];
}
async function elegirSalida(id) {
  // Solo una de las que hay: el id viene de una vista.
  if ((await salidas()).some((s) => s.id === id)) await enviar(`salida ${id}`);
  return salidas();
}

// Avisa cuando algo entra o sale de pantalla completa, o tapa la zona de una pieza.
// zonas(): { nombre: rectángulo en píxeles }. alCambiar({ nombre: { completa, tapada } })
let vigila = null;
let ultima = {};
function vigilarPantalla(zonas, alCambiar) {
  let antes = '';
  let ocupado = false;
  clearInterval(vigila);
  vigila = setInterval(async () => {
    if (ocupado) return;
    ocupado = true;
    const z = Object.entries(zonas());
    const r = await enviar(['pantalla', process.pid, ...z.flatMap(([, b]) => [b.x, b.y, b.width, b.height])].join(' '));
    ocupado = false;
    if (!r.ok) return;
    ultima = Object.fromEntries(z.map(([nombre], i) => [nombre, { completa: r.completa, tapada: r.tapadas[i] }]));
    const ahora = JSON.stringify(ultima);
    if (ahora !== antes) alCambiar(ultima);
    antes = ahora;
  }, 700);
}
const pantalla = (nombre) => ultima[nombre] ?? { completa: false, tapada: true };

const cerrar = () => clearInterval(vigila);

module.exports = { obtener, fijar, alternarSilencio, oirCambios, vigilarPantalla, pantalla, salidas, elegirSalida, ventanas, ventana, alFrente, icono, deFondo, cerrar };
