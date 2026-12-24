// Receptor de avisos de Claude Code.
// Los hooks de Claude Code ejecutan orilla-aviso.exe, que manda cada evento aquí
// por HTTP local (solo 127.0.0.1, con una clave que solo conocen Orilla y el hook).
const { app } = require('electron');
const crypto = require('crypto');
const fs = require('fs');
const http = require('http');
const path = require('path');
const chats = require('./chats');
const conversaciones = require('./conversaciones');

const MAX = 30;
const MAX_CUERPO = 4 * 1024 * 1024; // el último mensaje de Claude viene entero
const RUTAS = ['/evento', '/decidir', '/esperar'];
const dir = () => app.getPath('userData');
let servidor = null;
let clave = null;
let avisos = [];
const terminadas = []; // cuándo terminó cada tarea (para el temporizador)
const trabajando = new Map(); // session_id -> { proyecto, desde }
let notificar = () => {};

// Los chats sin carpeta trabajan en una inventada por la app: su nombre no dice nada.
const proyecto = (cwd) => (cwd && !/^scratch-\d{4}-/.test(path.basename(cwd)) ? path.basename(cwd) : 'Claude Code');
const corto = (t, n = 120) => {
  const s = String(t ?? '').replace(/\s+/g, ' ').trim();
  return s.length > n ? `${s.slice(0, n - 1)}…` : s;
};

// Quita las marcas de Markdown: el aviso muestra texto plano.
const sinFormato = (t) => String(t ?? '').replace(/\[([^\]]+)\]\([^)]*\)/g, '$1').replace(/^#+\s*|\*\*|`/gm, '');

// Convierte un evento de Claude Code en un aviso (o en cambio de estado).
const nombrar = (e) => corto(chats.titulo(e.transcript_path), 60) || proyecto(e.cwd);
const ultimoMensaje = (t) => corto(sinFormato(t)) || 'Claude terminó de responder';
function procesar(e) {
  const sesion = e.session_id || 'sin-sesion';
  const nombre = nombrar(e);
  let nuevo = null;

  switch (e.evento) {
    case 'UserPromptSubmit':
      trabajando.set(sesion, { proyecto: nombre, desde: Date.now() });
      // Si había un aviso pendiente de esa sesión, ya se respondió.
      avisos = avisos.filter((a) => !(a.sesion === sesion && a.tipo !== 'listo'));
      break;
    case 'Stop':
      trabajando.delete(sesion);
      terminadas.push(Date.now());
      if (terminadas.length > 200) terminadas.shift();
      avisos = avisos.filter((a) => a.sesion !== sesion || a.tipo === 'listo');
      nuevo = { tipo: 'listo', titulo: 'Tarea terminada', detalle: ultimoMensaje(e.ultimo) };
      break;
    case 'Notification': {
      // Para Claude Code, una pregunta con opciones o un plan también son permisos.
      const pide = /permission to use (\w+)/.exec(e.mensaje || '')?.[1];
      const consulta = { AskUserQuestion: 'Tiene una pregunta para ti', ExitPlanMode: 'Tiene un plan para que lo revises' }[pide];
      const permiso = !consulta && (e.tipo === 'permission_prompt' || /permis|permission|approv/i.test(e.mensaje || ''));
      const esperando = !!consulta || e.tipo === 'idle_prompt' || /waiting|esperando/i.test(e.mensaje || '');
      if (!permiso && !esperando) break;
      if ((permiso || consulta) && conversaciones.pidiendo(sesion)) return conversaciones.insistir(sesion); // se responde desde la isla
      avisos = avisos.filter((a) => !(a.sesion === sesion && a.tipo === (permiso ? 'permiso' : 'esperando')));
      nuevo = permiso
        ? { tipo: 'permiso', titulo: 'Claude necesita tu permiso', detalle: pide ? `Quiere usar ${pide}` : corto(e.mensaje) || 'Revisa Claude Code' }
        : { tipo: 'esperando', titulo: 'Esperando tu respuesta', detalle: consulta || corto(e.mensaje) || 'Claude espera tu mensaje' };
      if (permiso || consulta) trabajando.delete(sesion);
      break;
    }
    case 'SessionEnd':
      trabajando.delete(sesion);
      break;
    default:
      return;
  }
  if (nuevo) {
    avisos.unshift({ id: crypto.randomUUID(), sesion, origen: corto(e.origen, 40), chat: corto(e.chat, 60), proyecto: nombre, fecha: Date.now(), ...nuevo });
    avisos = avisos.slice(0, MAX);
  }
  notificar(estado(), !!nuevo);
  if (e.origen === 'claude-desktop') conversaciones.evento(e.evento, sesion, { origen: e.origen, chat: corto(e.chat, 60), titulo: nombre, detalle: e.evento === 'Stop' ? ultimoMensaje(e.ultimo) : '' });
}

// Del evento de Claude Code, solo lo que se muestra. Las versiones con script de
// Node.js ya lo mandan resumido (con `evento`).
const resumir = (d, origen, chat) => d.evento ? d : {
  evento: d.hook_event_name,
  session_id: d.session_id,
  cwd: d.cwd,
  transcript_path: d.transcript_path,
  mensaje: d.message?.slice(0, 300),
  tipo: d.notification_type,
  origen,
  chat,
  ultimo: d.last_assistant_message?.slice(0, 300)
};

function estado() {
  return { avisos, trabajando: [...trabajando.values()] };
}

function iniciar(alCambiar) {
  notificar = alCambiar;
  if (servidor) return;
  clave = crypto.randomBytes(24).toString('hex');
  servidor = http.createServer((req, res) => {
    if (req.method !== 'POST' || !RUTAS.includes(req.url) || req.headers['x-orilla-clave'] !== clave) {
      res.writeHead(403).end();
      return;
    }
    let cuerpo = '';
    req.setEncoding('utf8');
    req.on('data', (d) => {
      cuerpo += d;
      if (cuerpo.length > MAX_CUERPO) req.destroy();
    });
    req.on('end', () => {
      const origen = req.headers['x-orilla-origen'];
      const chat = req.headers['x-orilla-chat'];
      if (req.url === '/evento') {
        res.writeHead(204).end();
        try { procesar(resumir(JSON.parse(cuerpo), origen, chat)); } catch {}
        return;
      }
      // Quedan abiertos hasta que la persona responda en la isla.
      try {
        const d = JSON.parse(cuerpo);
        const datos = { sesion: d.session_id || 'sin-sesion', origen: corto(origen, 40), chat: corto(chat, 60), titulo: nombrar(d) };
        if (req.url === '/decidir') conversaciones.pedir(d, datos, res);
        else conversaciones.esperar({ ...datos, detalle: ultimoMensaje(d.last_assistant_message) }, res);
      } catch {
        if (!res.headersSent) res.writeHead(204).end();
      }
    });
  });
  // Puerto libre al azar; el hook lo lee del archivo junto con la clave.
  servidor.listen(0, '127.0.0.1', () => {
    const { port } = servidor.address();
    fs.mkdirSync(dir(), { recursive: true });
    fs.writeFileSync(path.join(dir(), 'avisos.json'), JSON.stringify({ puerto: port, clave }));
  });
}

function cerrar() {
  conversaciones.cerrar();
  servidor?.close();
  servidor?.closeAllConnections();
  servidor = null;
  fs.rmSync(path.join(dir(), 'avisos.json'), { force: true });
}

function limpiar() {
  avisos = [];
  notificar(estado(), false);
}

function quitar(id) {
  avisos = avisos.filter((a) => a.id !== id);
  notificar(estado(), false);
}

const terminadasDesde = (fecha) => terminadas.filter((f) => f >= fecha).length;
const buscar = (id) => avisos.find((a) => a.id === id);

module.exports = { iniciar, cerrar, estado, buscar, terminadasDesde, limpiar, quitar, procesar };
