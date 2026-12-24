// Panel de notificaciones de Windows, pegado al borde derecho.
const $ = (sel) => document.querySelector(sel);
const body = document.body;
const lista = $('#lista');
const desplegados = new Set(); // apps con todas sus notificaciones a la vista
const X = '<svg width="14" height="14" viewBox="0 0 18 18" aria-hidden="true"><path d="M4 4l10 10M14 4 4 14" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>';
let datos = { permiso: true, grupos: [] };
let cerrando = false;

// Los textos vienen de otras apps: siempre como texto plano.
function crear(etiqueta, clase, texto) {
  const el = document.createElement(etiqueta);
  if (clase) el.className = clase;
  if (texto != null) el.textContent = texto;
  return el;
}

function cuando(fecha) {
  const d = new Date(fecha);
  const dias = Math.round((new Date().setHours(0, 0, 0, 0) - new Date(fecha).setHours(0, 0, 0, 0)) / 864e5);
  if (dias === 0) return d.toLocaleTimeString('es-CL', { hour: '2-digit', minute: '2-digit', hour12: false });
  if (dias === 1) return 'ayer';
  return d.toLocaleDateString('es-CL', dias < 7 ? { weekday: 'long' } : { day: 'numeric', month: 'short' });
}

async function quitar(avisos) {
  const ids = new Set(avisos.map((a) => a.id));
  for (const g of datos.grupos) g.avisos = g.avisos.filter((a) => !ids.has(a.id));
  datos.grupos = datos.grupos.filter((g) => g.avisos.length);
  pintar();
  await window.orilla?.notificaciones.quitar([...ids]);
}

function tarjeta(g, a) {
  const t = crear('article', 'aviso');
  const abrir = crear('button', 'aviso-abrir');
  abrir.append(crear('span', 'aviso-hora', cuando(a.fecha)), crear('b', '', a.titulo || g.nombre));
  if (a.texto) abrir.append(crear('span', 'aviso-texto', a.texto));
  abrir.title = `Abrir ${g.nombre}`;
  abrir.addEventListener('click', () => {
    if (g.id) window.orilla?.dock.tocar(g.id, { minimizar: false });
    quitar([a]);
    cerrar();
  });
  const x = crear('button', 'redondo chico');
  x.setAttribute('aria-label', 'Descartar');
  x.innerHTML = X;
  x.addEventListener('click', () => {
    window.orilla?.sonar('borrar');
    quitar([a]);
  });
  t.append(abrir, x);
  return t;
}

const iconos = new Map();
function grupo(g) {
  const s = crear('section', 'grupo');
  const cab = crear('div', 'grupo-app');
  const icono = crear('span', 'grupo-icono', g.nombre[0]);
  if (g.id) {
    if (!iconos.has(g.id)) iconos.set(g.id, window.orilla.dock.icono(g.id));
    iconos.get(g.id).then((src) => {
      if (!src) return;
      const img = new Image();
      img.alt = '';
      img.src = src;
      icono.replaceChildren(img);
    });
  }
  const x = crear('button', 'enlace', 'Borrar');
  x.setAttribute('aria-label', `Borrar las de ${g.nombre}`);
  x.addEventListener('click', () => {
    window.orilla?.sonar('borrar');
    quitar(g.avisos);
  });
  cab.append(icono, crear('h2', '', g.nombre), x);
  s.append(cab);
  const todas = desplegados.has(g.app);
  for (const a of todas ? g.avisos : g.avisos.slice(0, 1)) s.append(tarjeta(g, a));
  if (g.avisos.length > 1) {
    const mas = crear('button', 'enlace mas', todas ? 'Ver menos' : `Ver ${g.avisos.length - 1} más`);
    mas.addEventListener('click', () => {
      if (todas) desplegados.delete(g.app);
      else desplegados.add(g.app);
      pintar();
    });
    s.append(mas);
  }
  return s;
}

function pintar() {
  const hay = datos.grupos.length > 0;
  const arriba = lista.scrollTop;
  lista.replaceChildren(...datos.grupos.map(grupo));
  lista.scrollTop = arriba;
  lista.hidden = !hay;
  $('#limpiar').hidden = !hay;
  $('#nada').hidden = hay;
  $('#permiso').hidden = datos.permiso;
  $('#nada-titulo').textContent = datos.permiso ? 'Nada nuevo' : 'Falta tu permiso';
  $('#nada-texto').textContent = datos.permiso
    ? 'Cuando una app te avise algo, aparece aquí.'
    : 'Windows no deja que Orilla vea tus notificaciones. Puedes activarlo en Privacidad, Notificaciones.';
}

let leidas = '';
async function leer() {
  const r = await window.orilla?.notificaciones.leer();
  const ahora = JSON.stringify(r);
  if (!r || ahora === leidas) return;
  leidas = ahora;
  datos = r;
  pintar();
}

// Sale deslizándose y recién ahí se cierra la ventana.
function cerrar() {
  if (cerrando) return;
  cerrando = true;
  window.orilla?.sonar('cerrar');
  body.classList.remove('visible');
  setTimeout(() => window.orilla?.cerrarVentana(), 300);
}

$('#limpiar').addEventListener('click', () => {
  window.orilla?.sonar('borrar');
  datos.grupos = [];
  pintar();
  window.orilla?.notificaciones.limpiar();
});
$('#permiso').addEventListener('click', () => {
  window.orilla?.abrirAjustesWindows('notificaciones');
  cerrar();
});
// Con el teclado se vuelve a la ventana donde estaba la persona.
function volver() {
  window.orilla?.devolverFoco();
  cerrar();
}
document.addEventListener('keydown', (e) => e.key === 'Escape' && volver());
window.orilla?.alAtajo(volver);
window.orilla?.alSalir(cerrar);

function fijarTema(tema) {
  body.classList.toggle('oscuro', tema === 'oscuro');
  body.classList.toggle('claro', tema === 'claro');
}
window.orilla?.temaSistema().then(fijarTema);
window.orilla?.alCambiarTema(fijarTema);

const mascota = window.Mascota?.crear('durmiendo');
if (mascota) $('#mascota').append(mascota);

// La altura de la ventana, sin el tamaño (zoom) elegido.
function medir() {
  const zoom = Number(getComputedStyle(document.documentElement).zoom) || 1;
  document.documentElement.style.setProperty('--alto', `${innerHeight / zoom}px`);
}
window.orilla?.config().then(medir);
window.orilla?.alConfig(medir);
medir();

window.Vidrio.iniciar({ host: $('.marco'), forma: 'der', visible: () => body.classList.contains('visible'), zona: window.Vidrio.toda });
leer().finally(() => {
  window.orilla?.sonar('abrir');
  requestAnimationFrame(() => body.classList.add('visible'));
});
setInterval(leer, 3000);
