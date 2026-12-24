// Lógica de la vista del menú superior.
const $ = (sel) => document.querySelector(sel);
const body = document.body;
const isla = $('#isla');

// asomada: nada la tapa y se queda a la vista, chica (ver Modo de la isla).
// sostenida: se está anotando algo o hay un recordatorio (ver tareas.js).
const estado = { visible: false, abierto: false, asomada: false, sostenida: false, modo: 'oculta', pantalla: { completa: false, tapada: true } };

function pintar() {
  const estaba = aLaVista();
  body.classList.toggle('visible', estado.visible || estado.abierto || estado.asomada || estado.sostenida);
  body.classList.toggle('abierto', estado.abierto);
  $('#asa').setAttribute('aria-expanded', String(estado.abierto));
  if (!estaba && aLaVista()) window.dispatchEvent(new Event('isla-visible')); // música y calendario se ponen al día
}
const aLaVista = () => body.classList.contains('visible');

// Vuelve a la ventana donde estaba el usuario (Escape o el mismo atajo).
function volver() {
  cerrarTodo();
  window.orilla?.devolverFoco();
}

function mostrar() {
  estado.visible = true;
  pintar();
}
function ocultar() {
  if (estado.abierto) return;
  estado.visible = false;
  pintar();
}
function cerrarTodo() {
  if (estado.abierto) window.orilla?.sonar('cerrar');
  estado.abierto = false;
  estado.visible = false;
  pintar();
  window.Raton.revisar();
}

// --- Mouse: aparece al tocar el borde, se va al alejarse ---
// Abierta también se sube sola, salvo en "Siempre visible" (ahí se cierra tocando
// afuera) o si se está usando.
let apretado = false; // arrastrando algo, aunque el mouse se salga
let ultimoToque = null; // dónde estaba el mouse en el último clic o cambio de página

function enUso() {
  const campo = document.activeElement;
  const escribiendo = document.hasFocus() && campo?.matches('input[type="text"]') && campo.value !== '';
  const leyendo = body.dataset.pagina === 'claude' && body.classList.contains('con-respuesta');
  // Si el panel se achicó con el mouse quieto, no es que se haya alejado.
  const p = window.Raton.posicion();
  const quieto = p && ultimoToque && Math.hypot(p.x - ultimoToque.x, p.y - ultimoToque.y) < 24;
  return apretado || escribiendo || leyendo || quieto;
}
function alejarse() {
  if (!estado.abierto) return ocultar();
  if (estado.modo === 'fija') return;
  if (enUso()) return false; // se vuelve a intentar en un momento
  volver();
}
window.Raton.iniciar({
  marco: $('.marco'),
  panel: isla,
  visible: aLaVista,
  mostrar,
  ocultar: alejarse,
  retener: () => apretado,
  pausa: () => (estado.abierto ? 700 : 300)
});

const anotarToque = () => { ultimoToque = window.Raton.posicion(); };
window.addEventListener('pagina', anotarToque);
isla.addEventListener('pointerdown', () => {
  apretado = true;
  anotarToque();
});
function soltar() {
  if (!apretado) return;
  apretado = false;
  window.Raton.revisar();
}
for (const e of ['pointerup', 'pointercancel', 'blur']) window.addEventListener(e, soltar);
window.addEventListener('pointermove', (e) => e.buttons === 0 && soltar());

window.Vidrio.iniciar({
  host: $('.marco'),
  forma: 'arriba',
  visible: aLaVista,
  // Asomada basta una franja; abierta, o mientras se abre o se cierra, toda la ventana.
  zona() {
    if (estado.abierto || isla.offsetHeight > 48) return window.Vidrio.toda();
    const zoom = Number(getComputedStyle(document.documentElement).zoom) || 1;
    const w = Math.ceil(300 * zoom);
    return { x: Math.round((innerWidth - w) / 2), y: 0, w, h: Math.ceil(48 * zoom) };
  }
});
window.orilla?.alSalir(cerrarTodo);

function abrir() {
  if (!estado.abierto) window.orilla?.sonar('abrir');
  estado.abierto = true;
  estado.visible = true;
  window.__paginas.alAbrir();
  window.orilla?.enfocar();
  pintar();
  window.dispatchEvent(new Event('isla-abierta'));
}
$('#asa').addEventListener('click', abrir);
$('#mini-caratula').addEventListener('click', () => abrirPanel('musica'));

// --- Asomada: según el modo y lo que haya en la pantalla ---
function revisarAsomada() {
  const { completa, tapada } = estado.pantalla;
  const asoma = estado.modo !== 'oculta' && !completa && (estado.modo === 'fija' || !tapada);
  pasarHora(asoma, completa);
  estado.asomada = asoma && !llegando;
  pintar();
}

// --- La hora pasa a la barra cuando la isla no está, y vuelve (views/barra/reloj.js) ---
let abajo = null;
let llegando = null; // viene subiendo: la isla la espera
function pasarHora(asoma, completa) {
  const { horaViaja, piezas } = estado.config ?? {};
  if (!piezas) return;
  const baja = !!horaViaja && !(asoma && piezas.isla);
  if (baja === abajo) return;
  // Solo se anima si la píldora está quieta arriba, y no al arrancar.
  const quieta = !estado.abierto && !estado.visible && !estado.sostenida;
  const animar = abajo !== null && horaViaja && piezas.isla && piezas.barra && estado.modo === 'inteligente' && !completa && quieta && performance.now() > 4000;
  abajo = baja;
  clearTimeout(llegando);
  llegando = null;
  if (animar) {
    if (baja) deGolpe();
    else llegando = setTimeout(llegoHora, 1500); // por si la barra no contesta
  }
  window.orilla?.pasarHora(baja, animar);
}
// Aparece o desaparece sin deslizarse: el movimiento lo hace la hora.
function deGolpe() {
  body.classList.add('de-golpe');
  setTimeout(() => body.classList.remove('de-golpe'), 80);
}
function llegoHora() {
  if (!llegando) return;
  clearTimeout(llegando);
  llegando = null;
  deGolpe();
  revisarAsomada();
}
window.orilla?.alHoraLlego(llegoHora);
const aplicarModo = (c) => {
  if (!c) return;
  estado.modo = c.islaModo;
  estado.config = c;
  revisarAsomada();
};
window.orilla?.config().then(aplicarModo);
window.orilla?.alConfig(aplicarModo);
const alPantalla = (p) => {
  estado.pantalla = p;
  revisarAsomada();
};
window.orilla?.pantalla().then(alPantalla);
window.orilla?.alPantalla(alPantalla);

// --- Tema ---
function fijarTema(tema) {
  body.classList.toggle('oscuro', tema === 'oscuro');
  body.classList.toggle('claro', tema === 'claro');
}

// --- Reloj ---
function actualizarReloj() {
  const ahora = new Date();
  const reloj = ahora.toLocaleTimeString('es-CL', { hour: '2-digit', minute: '2-digit', hour12: false });
  // Con el temporizador andando, la cuenta va al centro y la hora pasa al lado.
  const cuenta = window.__temporizador?.restante();
  $('#hora').textContent = cuenta ?? reloj;
  $('#fecha').textContent = cuenta ? reloj : ahora
    .toLocaleDateString('es-CL', { weekday: 'short', day: 'numeric', month: 'short' })
    .replace(/\./g, '')
    .replace(',', '');
}
actualizarReloj();
setInterval(actualizarReloj, 1000);

// --- Tema inicial según Windows ---
window.orilla?.temaSistema().then(fijarTema);
window.orilla?.alCambiarTema(fijarTema);

// Muestra la píldora un rato (p. ej. cuando llega un aviso de Claude).
let ocultarLuego = null;
function mostrarUnRato(ms = 5000) {
  mostrar();
  clearTimeout(ocultarLuego);
  ocultarLuego = setTimeout(() => {
    if (!window.Raton.cerca()) ocultar();
  }, ms);
}
// Abre el panel en una página. rapido: solo lo esencial (atajos de teclado).
function abrirPanel(pagina, opciones) {
  if (!estado.abierto) abrir();
  window.__paginas.ir(pagina, opciones);
}
// Cada franja (anotar, recordatorio, solicitud) la sostiene mientras está a la vista.
const motivos = new Set();
function sostener(motivo, si) {
  const antes = estado.sostenida;
  if (si) motivos.add(motivo);
  else motivos.delete(motivo);
  estado.sostenida = motivos.size > 0;
  pintar();
  if (!antes || estado.sostenida || body.classList.contains('con-toast')) return;
  if (!window.Raton.cerca()) ocultar();
  setTimeout(() => !aLaVista() && window.orilla?.islaLista(), 400);
}
window.__isla = { fijarTema, sostener, mostrarUnRato, abrirPanel, ocultar, volver, cerrar: cerrarTodo, actualizarReloj };

// --- Al arrancar se muestra 3 s para que se note dónde vive ---
mostrar();
setTimeout(() => {
  if (!window.Raton.cerca()) ocultar();
}, 3000);

// --- Solo para `npm run captura` ---
window.__estados = ['mini', 'abierto', 'abierto-claro', 'trabajando', 'claude', 'claude-claro', 'claude-respuesta', 'toast', 'toast-claro', 'copiado', 'copiado-claro', 'proyectos', 'proyectos-claro', 'musica', 'musica-claro', 'calendario', 'calendario-claro', 'suena', 'suena-claro', 'fondo', 'fondo-claro'];
window.__fijarEstado = (e) => {
  estado.visible = true;
  estado.abierto = /^(abierto|claude|musica|calendario|fondo)/.test(e);
  window.__claude?.ejemplo(e === 'trabajando' || e.startsWith('claude'));
  window.__claude?.toastEjemplo(e.startsWith('toast'));
  window.__claude?.charla(e === 'claude-respuesta');
  window.__contexto?.quitar();
  window.__paginas.ir(e.startsWith('abierto') ? 'controles' : /^(musica|calendario|fondo)/.exec(e)?.[0] ?? 'claude');
  if (/^(musica|suena)/.test(e)) window.__musica.ejemplo();
  if (e.startsWith('copiado')) window.__contexto?.ejemplo.copiado({ texto: 'TypeError: Cannot read properties of undefined (reading \'map\')\n    at ListaProductos (productos.jsx:24)', total: 95 });
  if (e.startsWith('proyectos')) window.__contexto?.ejemplo.proyecto();
  fijarTema(e.endsWith('claro') ? 'claro' : 'oscuro');
  pintar();
};
