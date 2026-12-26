// Barra de abajo: píldora siempre visible, o que sube desde el borde al acercar
// el mouse. Se cambia tocando la mascota (o en Configuración).
const $ = (sel) => document.querySelector(sel);
const body = document.body;
const panel = $('#panel');

const estado = { visible: false, menu: false, modo: 'fija', pantalla: { completa: false, tapada: false }, menuApp: false, detalle: false, arrastrando: false, viaje: false, panorama: false };
let sondeo = null;

function pintar() {
  body.classList.toggle('visible', estado.visible || estado.menu);
  body.classList.toggle('menu', estado.menu);
  $('#inicio').setAttribute('aria-expanded', String(estado.menu));
}

// --- Mostrar / ocultar desde el borde ---
function mostrar() {
  if (!estado.visible) {
    window.__barra.actualizarApps?.(); // ver apps.js
    clearInterval(sondeo);
    sondeo = setInterval(() => window.__barra.actualizarApps?.(), 2000);
  }
  estado.visible = true;
  pintar();
}
function ocultar() {
  if (estado.menu || estado.menuApp || estado.detalle || estado.arrastrando || estado.viaje || seQueda()) return;
  estado.visible = false;
  clearInterval(sondeo);
  pintar();
}

window.Raton.iniciar({
  marco: $('.marco'),
  panel,
  visible: () => estado.visible || estado.menu,
  mostrar,
  ocultar,
  retener: () => estado.arrastrando
});
window.Vidrio.iniciar({
  host: panel,
  forma: 'barra',
  visible: () => body.classList.contains('visible'),
  // Cerrada basta la franja de la píldora; con el menú, hasta donde crece.
  zona() {
    const zoom = Number(getComputedStyle(document.documentElement).zoom) || 1;
    const h = Math.min(innerHeight, Math.ceil((estado.menu ? 720 : 84) * zoom));
    return { x: 0, y: innerHeight - h, w: innerWidth, h };
  }
});
const { cerca } = window.Raton;

// --- Se queda a la vista según el modo y lo que haya en la pantalla ---
function seQueda() {
  if (estado.panorama) return true; // Windows + Tab abierto
  const { completa, tapada } = estado.pantalla;
  return estado.modo !== 'oculta' && !completa && (estado.modo === 'fija' || !tapada);
}
function revisarVisible() {
  if (seQueda()) mostrar();
  else if (!cerca()) ocultar();
}
function aplicarModo(c) {
  if (!c) return;
  estado.modo = c.barraModo;
  pintarMascota();
  revisarVisible();
}

// --- Mascota: pasea con la barra fija y duerme cuando la barra se esconde sola ---
const botonFijar = $('#fijar');
const mascota = window.Mascota?.crear('paseando');
if (mascota) botonFijar.append(mascota);
let salto = null;
function pintarMascota() {
  const despierta = estado.modo !== 'oculta';
  botonFijar.setAttribute('aria-pressed', String(despierta));
  botonFijar.dataset.nombre = despierta ? 'Esconder al salir' : 'Dejar siempre visible';
  if (!salto) window.Mascota?.fijar(mascota, despierta ? 'paseando' : 'durmiendo');
}
botonFijar.addEventListener('click', () => {
  estado.modo = estado.modo === 'oculta' ? 'fija' : 'oculta';
  clearTimeout(salto);
  // Salta una vez para confirmar el toque y luego queda en su nuevo estado.
  salto = setTimeout(() => {
    salto = null;
    pintarMascota();
  }, 1500);
  window.Mascota?.fijar(mascota, 'listo');
  pintarMascota();
  window.orilla?.fijarConfig({ barraModo: estado.modo });
});

window.orilla?.config().then(aplicarModo);
window.orilla?.alConfig(aplicarModo);
const alPantalla = (p) => {
  estado.pantalla = p;
  revisarVisible();
};
window.orilla?.pantalla().then(alPantalla);
window.orilla?.alPantalla(alPantalla);
window.orilla?.panorama.alBarra((abierto) => {
  estado.panorama = abierto;
  revisarVisible();
});

// Compartido con inicio.js (menú de Inicio)
window.__barra = { estado, pintar, mostrar, ocultar };

// --- Tema compartido ---
function fijarTema(tema) {
  body.classList.toggle('oscuro', tema === 'oscuro');
  body.classList.toggle('claro', tema === 'claro');
}
window.orilla?.temaSistema().then(fijarTema);
window.orilla?.alCambiarTema(fijarTema);

// --- Arranque ---
mostrar();
setTimeout(() => {
  if (!cerca()) ocultar();
}, 3000);

// --- Solo para `npm run captura` ---
window.__estados = ['oscuro', 'claro', 'menu-oscuro', 'menu-claro', 'app-oscuro'];
window.__fijarEstado = (e) => {
  fijarTema(e.endsWith('claro') ? 'claro' : 'oscuro');
  estado.visible = true;
  estado.menu = e.startsWith('menu');
  pintar();
  if (e.startsWith('app')) window.__barra.abrirMenuApp(document.querySelector('.btn.app.abierta')?.dataset.id);
  else window.__barra.cerrarMenuApp();
};
