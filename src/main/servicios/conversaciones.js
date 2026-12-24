// Los chats de Claude Code que están abiertos: qué hace cada uno, qué te pide y qué le
// quieres decir. Claude Code deja un pedido HTTP esperando (ver nativo/aviso/Aviso.cs) y
// aquí se contesta cuando la persona decide.
const crypto = require('crypto');
const config = require('./config');
const historial = require('./chats');
const { describir, responder } = require('../modelos/solicitudes');

const MAX_MENSAJE = 8000;
const VENCE = 2 * 36e5; // un mensaje en espera no se entrega horas después
const chats = new Map(); // sesion -> { sesion, origen, chat, titulo, estado, detalle, fecha }
const esperas = new Map(); // sesion -> respuesta HTTP que espera un mensaje
let pedidos = []; // { publico, herramienta, datos, ruta, res }
let avisarCambio = () => {};

let activo = false; // "Responder desde Orilla" encendido en Configuración
const iniciar = (alCambiar) => { avisarCambio = alCambiar; };
function activar(si) {
  activo = si;
  cambio();
}
const guardados = () => (config.cargar().porEnviar ?? []).filter((m) => Date.now() - m.fecha < VENCE);
const enCola = (sesion) => guardados().filter((m) => m.sesion === sesion);

function estado() {
  if (!activo) return { chats: [], pedidos: [] };
  const lista = [...chats.values()].sort((a, b) => b.fecha - a.fecha).slice(0, 12);
  return {
    chats: lista.map((c) => ({ ...c, puede: esperas.has(c.sesion) || c.responde, enCola: enCola(c.sesion).length })),
    pedidos: pedidos.map((p) => p.publico)
  };
}
const cambio = () => avisarCambio(estado());

function anotar(sesion, datos) {
  const antes = chats.get(sesion) ?? { sesion, estado: 'listo', detalle: '', responde: false };
  // Lo que se guarda es corto: con el tiempo no se acumulan chats viejos.
  for (const [s, c] of chats) if (Date.now() - c.fecha > 24 * 36e5 && !esperas.has(s)) chats.delete(s);
  chats.set(sesion, { ...antes, ...datos, fecha: Date.now() });
}

function terminar(res, codigo, cuerpo = '') {
  if (!res.writableEnded && !res.destroyed) res.writeHead(codigo, { 'content-type': 'text/plain; charset=utf-8' }).end(cuerpo);
}
function soltarEspera(sesion) {
  const res = esperas.get(sesion);
  esperas.delete(sesion);
  if (res) terminar(res, 204);
}

// Lo que pasa en cada chat (lo cuenta servicios/avisos.js).
function evento(tipo, sesion, datos) {
  if (['UserPromptSubmit', 'Stop', 'SessionEnd'].includes(tipo)) retirar((p) => p.publico.sesion === sesion);
  if (tipo === 'UserPromptSubmit') {
    soltarEspera(sesion); // escribió en Claude: el próximo final trae otra espera
    anotar(sesion, { ...datos, estado: 'trabajando' });
  } else if (tipo === 'Stop') {
    // Si recién se le entregó un mensaje, este final es el anterior.
    if (Date.now() - (chats.get(sesion)?.entregado ?? 0) > 1500) anotar(sesion, { ...datos, estado: 'listo' });
  } else if (tipo === 'SessionEnd') {
    soltarEspera(sesion);
    chats.delete(sesion);
  } else return;
  cambio();
}

// --- Permisos y preguntas ---
// Claude Code no avisa cuando se responde en la app: se nota en el historial del chat.
let revision = null;
function revisar() {
  clearInterval(revision);
  revision = !pedidos.length ? null : setInterval(() => {
    if (retirar((p) => historial.resuelta(p.ruta, p.herramienta, p.datos))) cambio();
  }, 1500);
}
function retirar(cuales) {
  const fuera = pedidos.filter(cuales);
  for (const p of fuera) {
    quitarPedido(p);
    terminar(p.res, 204); // sin decisión
  }
  return fuera.length > 0;
}
// Claude Code avisa cuando lleva unos segundos sin respuesta: ahí es seguro que sigue pendiente.
function insistir(sesion) {
  for (const p of pedidos) if (p.publico.sesion === sesion) p.publico.sigue = true;
  cambio();
}

function pedir(d, datos, res) {
  if (!activo) return terminar(res, 204);
  const { sesion } = datos;
  const p = {
    publico: { id: crypto.randomUUID(), ...datos, nombre: datos.titulo, fecha: Date.now(), ...describir(String(d.tool_name ?? ''), d.tool_input ?? {}) },
    herramienta: String(d.tool_name ?? ''),
    datos: d.tool_input ?? {},
    ruta: d.transcript_path,
    res
  };
  pedidos.push(p);
  revisar();
  anotar(sesion, { ...datos, estado: 'pide', detalle: p.publico.titulo });
  // Se respondió en Claude, o se canceló: Claude Code corta la espera.
  res.on('close', () => {
    if (!pedidos.includes(p)) return;
    quitarPedido(p);
    cambio();
  });
  cambio();
}
function quitarPedido(p) {
  pedidos = pedidos.filter((x) => x !== p);
  revisar();
  const { sesion } = p.publico;
  if (chats.get(sesion)?.estado === 'pide' && !pedidos.some((x) => x.publico.sesion === sesion)) anotar(sesion, { estado: 'trabajando', detalle: '' });
}

// decision: { permitir: true | false } o { respuestas: [texto, …] }.
function decidir(id, decision) {
  const p = pedidos.find((x) => x.publico.id === id);
  if (!p) return false;
  const salida = responder(p.herramienta, p.datos, decision);
  if (!salida) return false;
  quitarPedido(p);
  terminar(p.res, 200, salida);
  cambio();
  return true;
}
const pidiendo = (sesion) => pedidos.some((p) => p.publico.sesion === sesion);
const pedido = (id) => pedidos.find((p) => p.publico.id === id)?.publico;

// --- Mensajes ---
function esperar(datos, res) {
  const { sesion } = datos;
  soltarEspera(sesion);
  esperas.set(sesion, res);
  anotar(sesion, { ...datos, estado: 'listo', responde: true });
  res.on('close', () => {
    if (esperas.get(sesion) !== res) return;
    esperas.delete(sesion);
    const c = chats.get(sesion);
    if (c) c.responde = false; // ese chat ya no está abierto en Claude
    cambio();
  });
  entregar(sesion);
  cambio();
}
function entregar(sesion) {
  const res = esperas.get(sesion);
  const cola = enCola(sesion);
  if (!res || !cola.length) return false;
  esperas.delete(sesion);
  config.fijarInterno('porEnviar', guardados().filter((m) => m.sesion !== sesion));
  terminar(res, 200, cola.map((m) => m.texto).join('\n\n'));
  anotar(sesion, { estado: 'trabajando', detalle: '', entregado: Date.now() });
  return true;
}
// 'enviado', 'espera' (se entrega cuando Claude termine) o 'cerrado'.
function escribir(sesion, texto) {
  const t = String(texto ?? '').trim().slice(0, MAX_MENSAJE);
  const c = chats.get(sesion);
  if (!t || !c || !(esperas.has(sesion) || c.responde)) return 'cerrado';
  config.fijarInterno('porEnviar', [...guardados(), { sesion, texto: t, fecha: Date.now() }]);
  const ya = entregar(sesion);
  cambio();
  return ya ? 'enviado' : 'espera';
}
function cancelarMensajes(sesion) {
  config.fijarInterno('porEnviar', guardados().filter((m) => m.sesion !== sesion));
  cambio();
}

function cerrar() {
  for (const p of pedidos) terminar(p.res, 204);
  pedidos = [];
  revisar();
  // Las esperas no se sueltan: al cortarse, vuelven a buscar a Orilla solas.
}

module.exports = { iniciar, activar, estado, evento, pedir, decidir, pidiendo, insistir, pedido, esperar, escribir, cancelarMensajes, chat: (s) => chats.get(s), cerrar };
