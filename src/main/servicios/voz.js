// Voz: escucha una frase (nativo/Voz.cs), la entiende (modelos/voz.js) y hace lo
// que pide. El micrófono solo se abre cuando la persona lo pide.
const apps = require('./apps');
const ayudante = require('./ayudante');
const config = require('./config');
const dock = require('./dock');
const musica = require('./musica');
const paginas = require('./paginas');
const sistema = require('./sistema');
const tareas = require('./tareas');
const temporizador = require('./temporizador');
const { fechasEnCifras } = require('../modelos/numeros');
const voz = require('../modelos/voz');

const enviar = ayudante.canal('voz');
const SEGURO = 0.45; // con menos confianza se pregunta antes de actuar
const PASO = 10; // cuánto sube o baja el volumen y el brillo
const MAX_APPS = 250;

let turno = 0;
let escuchando = null; // { turno, avanzar, resolver }

const base64 = (t) => Buffer.from(t, 'utf8').toString('base64');

// Lo que se puede abrir: páginas guardadas y apps del menú Inicio.
async function abribles() {
  const suyas = paginas.todas().map(({ id, nombre }) => ({ id, nombre }));
  const inicio = (await apps.todas()).slice(0, MAX_APPS).map((a) => dock.porAppId(a.appId, a.nombre));
  return [...suyas, ...inicio.map(({ id, nombre, corto }) => ({ id, nombre, corto }))];
}

// Lo que cuenta el ayudante mientras escucha.
function recibir(c) {
  if (!escuchando || c.turno !== String(escuchando.turno)) return;
  if (c.paso === 'fin') {
    escuchando.resolver(c);
    escuchando = null;
  } else escuchando.avanzar(c.paso === 'nivel' ? { nivel: c.nivel } : { texto: c.texto });
}

// Una frase. avanzar({ nivel } | { texto }) mientras se habla.
// Devuelve { texto, confianza, regla }, { falta: 'idioma' | 'microfono' | 'ayudante' } o { cancelado }.
async function oir(vocabulario, avanzar) {
  cancelar();
  const mio = ++turno;
  const resultado = new Promise((resolver) => { escuchando = { turno: mio, avanzar, resolver }; });
  const r = await enviar(`escuchar ${mio} ${vocabulario ? base64(vocabulario) : '-'}`);
  if ((!r.ok || r.falta) && escuchando?.turno === mio) {
    escuchando.resolver({ falta: r.falta ?? 'ayudante' });
    escuchando = null;
  }
  return resultado;
}
const terminar = () => escuchando && enviar('terminar');
function cancelar() {
  if (!escuchando) return;
  escuchando.resolver({ cancelado: true });
  escuchando = null;
  enviar('cancelar');
}

// Solo escribir lo que se dice, sin entenderlo como una orden.
async function dictar(avanzar) {
  const r = await oir('', avanzar);
  return r.texto === undefined ? r : { texto: r.texto };
}

// Escucha y entiende: { orden }, { vacio }, { falta } o { cancelado }.
async function escuchar(avanzar) {
  const lista = await abribles();
  const r = await oir(voz.vocabulario(lista), avanzar);
  if (r.texto === undefined) return r;
  if (!r.texto) return { vacio: true };
  const texto = r.texto.replace(/\bvídeo/g, 'video').replace(/\bVídeo/g, 'Video');
  const orden = voz.interpretar(texto, lista);
  const dudosa = r.confianza < SEGURO && !['tarea', 'claude', 'nada'].includes(orden.accion);
  if (dudosa) return { orden: { accion: 'duda', texto, quizas: orden.accion === 'app' ? orden.app : undefined } };
  return { orden: { ...orden, segura: r.confianza >= SEGURO } };
}

// Un texto corregido a mano.
const entender = async (texto) => ({ ...voz.interpretar(String(texto ?? '').slice(0, 2000), await abribles()), segura: true });

// --- Acciones: cada una devuelve lo que se le cuenta a la persona ---
async function nivel(tipo, valor, mostrarNivel) {
  const antes = await sistema.obtener(tipo);
  if (!antes) return { error: tipo === 'brillo' ? 'Esta pantalla no deja cambiar el brillo' : 'No hay salida de audio' };
  const pedido = valor === 'mas' ? antes.valor + PASO : valor === 'menos' ? antes.valor - PASO : valor;
  const nuevo = Math.max(0, Math.min(100, pedido));
  sistema.fijar(tipo, nuevo);
  mostrarNivel({ tipo, valor: nuevo, silencio: false });
  return { titulo: `${tipo === 'brillo' ? 'Brillo' : 'Volumen'} al ${nuevo}%` };
}

const ACCIONES = {
  volumen: ({ valor }, { mostrarNivel }) => nivel('volumen', valor, mostrarNivel),
  brillo: ({ valor }, { mostrarNivel }) => nivel('brillo', valor, mostrarNivel),
  async silencio({ valor }, { mostrarNivel }) {
    const v = await sistema.obtener('volumen');
    if (!v) return { error: 'No hay salida de audio' };
    const quiere = valor === 'si';
    if (v.silencio !== quiere) await sistema.alternarSilencio();
    mostrarNivel({ tipo: 'volumen', valor: v.valor, silencio: quiere });
    return { titulo: quiere ? 'En silencio' : 'Con sonido' };
  },
  async musica({ valor }) {
    const antes = await musica.leer();
    if (!antes.hay) return { error: 'No hay música abierta', detalle: 'Abre Spotify u otra app y vuelve a pedirlo.' };
    if (valor === 'siguiente' || valor === 'anterior') await musica.hacer(valor);
    else if (antes.suena === (valor === 'pausa')) await musica.hacer('pausa'); // la misma tecla pausa y sigue
    return { titulo: { siguiente: 'Siguiente canción', anterior: 'Canción anterior', pausa: 'Música en pausa', sigue: 'Sigue la música' }[valor] };
  },
  tema({ valor }, { aplicarConfig }) {
    config.fijar({ tema: valor });
    aplicarConfig();
    return { titulo: valor === 'oscuro' ? 'Modo oscuro' : 'Modo claro' };
  },
  tiempo({ valor }, { alTemporizador }) {
    temporizador.hacer('reiniciar');
    if (valor !== 'parar') {
      temporizador.hacer('elegir', valor);
      if (temporizador.estado().duracion !== valor * 60e3) return { error: `El temporizador llega hasta ${temporizador.MAXIMO} minutos` };
      temporizador.hacer('empezar');
    }
    alTemporizador(temporizador.estado());
    return { titulo: valor === 'parar' ? 'Temporizador detenido' : `Temporizador de ${valor === 1 ? 'un minuto' : `${valor} minutos`}` };
  },
  tarea({ texto }) {
    const tarea = tareas.agregar(fechasEnCifras(texto));
    return tarea ? { titulo: tarea.texto, tarea } : { error: 'No se pudo guardar' };
  },
  async app({ app }) {
    const hizo = await dock.tocar(app.id, { minimizar: false });
    return hizo ? { titulo: `Abriendo ${app.nombre}`, afuera: true } : { error: `No se pudo abrir ${app.nombre}` };
  },
  panel({ valor }, { abrirPanel }) {
    if (abrirPanel(valor)) return { afuera: true };
    return { pagina: valor }; // está en la propia isla
  }
};

async function hacer(orden, ayuda) {
  if (!Object.hasOwn(ACCIONES, orden.accion)) return {};
  try {
    return await ACCIONES[orden.accion](orden, ayuda);
  } catch (e) {
    console.warn('[orilla] voz:', e.message);
    return { error: 'No se pudo hacer' };
  }
}

module.exports = { escuchar, entender, dictar, terminar, cancelar, recibir, hacer };
