// Control lateral: volumen (borde izquierdo) o brillo (borde derecho).
const $ = (sel) => document.querySelector(sel);
const params = new URLSearchParams(location.search);
const lado = params.get('lado') === 'der' ? 'der' : 'izq';
const tipo = params.get('tipo') === 'brillo' ? 'brillo' : 'volumen';
const esVolumen = tipo === 'volumen';

const body = document.body;
const panel = $('#panel');
const pista = $('#pista');
const icono = $('#icono');
const NOMBRE = esVolumen ? 'Volumen' : 'Brillo';

body.classList.add(lado);
panel.setAttribute('aria-label', NOMBRE);
pista.setAttribute('aria-label', NOMBRE);
document.title = NOMBRE;
if (!esVolumen) {
  // En brillo el ícono es decorativo, no un botón.
  icono.removeAttribute('aria-label');
  icono.setAttribute('aria-hidden', 'true');
  icono.setAttribute('tabindex', '-1');
  icono.disabled = true;
}

const estado = { visible: false, valor: 50, silencio: false, arrastrando: false };

// --- Pintar ---
function pintar() {
  body.classList.toggle('visible', estado.visible || estado.arrastrando);
  body.classList.toggle('arrastrando', estado.arrastrando);
  body.classList.toggle('silencio', esVolumen && estado.silencio);
  $('#pct').textContent = esVolumen && estado.silencio ? 'Mudo' : `${estado.valor}%`;
  $('#relleno').style.height = `${estado.valor}%`;
  pista.setAttribute('aria-valuenow', String(estado.valor));
  pista.setAttribute('aria-valuetext', esVolumen && estado.silencio ? 'Silenciado' : `${estado.valor}%`);

  let id = 'brillo';
  if (esVolumen) id = estado.silencio || estado.valor === 0 ? 'vol-mudo' : estado.valor < 50 ? 'vol-bajo' : 'vol-alto';
  for (const svg of icono.querySelectorAll('svg')) svg.classList.toggle('activo', svg.dataset.icono === id);
  if (esVolumen) icono.setAttribute('aria-label', estado.silencio ? 'Activar sonido' : 'Silenciar');
}

// --- Leer y escribir el valor real del sistema ---
async function sincronizar() {
  const r = await window.orilla?.obtener(tipo);
  if (!r || estado.arrastrando) return;
  estado.valor = r.valor;
  estado.silencio = r.silencio;
  pintar();
}

function cambiar(valor) {
  const v = Math.max(0, Math.min(100, Math.round(valor)));
  if (v === estado.valor && !estado.silencio) return;
  estado.valor = v;
  if (v > 0) estado.silencio = false;
  window.orilla?.fijar(tipo, v);
  window.orilla?.sonar('nivel', v);
  pintar();
}

// --- Mostrar / ocultar desde el borde ---
function mostrar() {
  if (!estado.visible) sincronizar();
  estado.visible = true;
  pintar();
}
function ocultar() {
  if (estado.arrastrando) return;
  estado.visible = false;
  pintar();
}

// --- Cambió con las teclas: aparece sola un momento ---
const UN_RATO = 1800;
let ocultarLuego = null;
window.orilla?.alNivel(({ valor, silencio }) => {
  if (estado.arrastrando) return;
  Object.assign(estado, { visible: true, valor, silencio });
  pintar();
  clearTimeout(ocultarLuego);
  ocultarLuego = setTimeout(() => {
    if (!window.Raton.cerca()) ocultar(); // con el mouse encima, se va al alejarlo
  }, UN_RATO);
});

window.Raton.iniciar({
  marco: $('.marco'),
  panel,
  visible: () => estado.visible || estado.arrastrando,
  mostrar,
  ocultar,
  retener: () => estado.arrastrando // no soltar el mouse a mitad del arrastre
});

window.Vidrio.iniciar({ host: $('.marco'), forma: lado, visible: () => body.classList.contains('visible'), zona: window.Vidrio.toda });

// --- Arrastrar en la pista ---
function valorDesdeY(clientY) {
  const r = pista.getBoundingClientRect();
  return ((r.bottom - clientY) / r.height) * 100;
}
pista.addEventListener('pointerdown', (e) => {
  pista.setPointerCapture(e.pointerId);
  estado.arrastrando = true;
  cambiar(valorDesdeY(e.clientY));
});
pista.addEventListener('pointermove', (e) => {
  if (estado.arrastrando) cambiar(valorDesdeY(e.clientY));
});
function soltar() {
  if (!estado.arrastrando) return;
  estado.arrastrando = false;
  pintar();
  window.Raton.revisar();
  if (!window.Raton.cerca()) ocultar();
}
pista.addEventListener('pointerup', soltar);
pista.addEventListener('pointercancel', soltar);

// --- Rueda del mouse y teclado ---
panel.addEventListener('wheel', (e) => {
  e.preventDefault();
  cambiar(estado.valor + (e.deltaY < 0 ? 4 : -4));
}, { passive: false });

pista.addEventListener('keydown', (e) => {
  const pasos = { ArrowUp: 5, ArrowRight: 5, ArrowDown: -5, ArrowLeft: -5, PageUp: 10, PageDown: -10 };
  if (e.key in pasos) cambiar(estado.valor + pasos[e.key]);
  else if (e.key === 'Home') cambiar(0);
  else if (e.key === 'End') cambiar(100);
  else return;
  e.preventDefault();
});

// --- Silenciar (solo volumen) ---
if (esVolumen) {
  icono.addEventListener('click', async () => {
    const silencio = await window.orilla?.alternarSilencio();
    if (silencio == null) return;
    estado.silencio = silencio;
    pintar();
  });
}

// --- Tema compartido con el resto del escritorio ---
function fijarTema(tema) {
  body.classList.toggle('oscuro', tema === 'oscuro');
  body.classList.toggle('claro', tema === 'claro');
}
window.orilla?.temaSistema().then(fijarTema);
window.orilla?.alCambiarTema(fijarTema);

// --- Arranque: se asoma 3 s para que se note dónde vive ---
pintar();
mostrar();
setTimeout(() => {
  if (!window.Raton.cerca()) ocultar();
}, 3000);

// --- Solo para `npm run captura` ---
window.__estados = ['oscuro', 'claro'];
window.__fijarEstado = (e) => {
  fijarTema(e);
  estado.visible = true;
  pintar();
};
