// Windows + Tab: escritorios al costado y las ventanas del que se está mirando.
// Lo que hay abierto llega de main/servicios/panorama.js; aquí se elige.
const $ = (sel) => document.querySelector(sel);
const body = document.body;
const buscar = $('#buscar');

const iconos = new Map(); // app -> promesa con su ícono
const fotos = new Map(); // ventana -> última miniatura, para mostrarla mientras llega la nueva
let datos = null; // lo último que llegó, o null si está cerrado
let mirando = 0; // escritorio que se muestra
let lista = []; // ventanas a la vista, en orden
let filas = []; // sus índices, por fila
let elegida = 0;
let raton = null; // última posición: al aparecer algo bajo el mouse no se elige solo

const seMovio = (m) => raton && (raton.x !== m.screenX || raton.y !== m.screenY);
const zoom = () => Number(getComputedStyle(document.documentElement).zoom) || 1;

function crear(clase, etiqueta = 'span', ...hijos) {
  const e = document.createElement(etiqueta);
  e.className = clase;
  e.append(...hijos);
  return e;
}

function boton(clase, texto, alTocar) {
  const b = crear(clase, 'button', texto);
  b.addEventListener('click', alTocar);
  return b;
}

// --- Íconos y miniaturas ---
function icono(app) {
  if (!app) return Promise.resolve(null);
  if (!iconos.has(app)) {
    iconos.set(app, window.orilla.dock.icono(app).catch(() => null).then((src) => {
      if (!src) iconos.delete(app); // se intenta otra vez la próxima
      return src;
    }));
  }
  return iconos.get(app);
}

function lugarIcono(clase, v) {
  const lugar = crear(`icono ${clase}`);
  lugar.textContent = v.nombre.trim().charAt(0).toUpperCase();
  icono(v.app).then((src) => {
    if (!src) return;
    const img = new Image();
    img.alt = '';
    img.src = src;
    window.IconoWeb.revisar(img);
    lugar.replaceChildren(img);
  });
  return lugar;
}

function ponerFoto(vista, src) {
  const img = vista.querySelector('.foto') ?? crear('foto', 'img');
  img.alt = '';
  img.onload = () => vista.classList.add('con-foto');
  img.src = src;
  if (!img.isConnected) vista.append(img);
}

// La vista de una ventana: su miniatura, o su ícono mientras no haya.
function vista(clase, claseIcono, v) {
  const e = crear(clase, 'span', lugarIcono(claseIcono, v));
  e.dataset.h = v.h;
  if (fotos.has(v.h)) ponerFoto(e, fotos.get(v.h));
  return e;
}

// --- Escritorios ---
function pintarEscritorios() {
  const cont = $('#escritorios');
  cont.replaceChildren(...datos.escritorios.map((nombre, i) => {
    const mini = crear('mini');
    if (datos.fondo) {
      const img = new Image();
      img.alt = '';
      img.src = datos.fondo;
      mini.append(img);
    }
    // Llegan de la más reciente a la más antigua: esa va encima.
    for (const v of datos.ventanas.filter((x) => x.escritorio === i && !x.min && x.zona).reverse()) {
      const e = vista('ventanita', 'chico', v);
      ['left', 'top', 'width', 'height'].forEach((lado, k) => { e.style[lado] = `${v.zona[k] * 100}%`; });
      mini.append(e);
    }
    const ir = crear('ir', 'button', mini, crear('nombre', 'span', nombre));
    ir.addEventListener('click', () => window.orilla.panorama.escritorio(i));
    ir.addEventListener('focus', () => ir.matches(':focus-visible') && mirar(i));
    const e = crear('escritorio', 'div', ir);
    e.classList.toggle('actual', i === datos.actual && datos.escritorios.length > 1);
    e.addEventListener('mousemove', (m) => seMovio(m) && mirar(i));
    if (datos.escritorios.length > 1) {
      const quitar = boton('quitar', 'Quitar', () => window.orilla.panorama.quitar(i));
      quitar.title = 'Sus ventanas pasan al escritorio de al lado';
      e.append(quitar);
    }
    return e;
  }));
}

$('#nuevo').addEventListener('click', () => window.orilla.panorama.nuevo());

function mirar(i) {
  if (!datos || i === mirando) return;
  mirando = i;
  buscar.value = '';
  pintarVentanas();
}

// --- Ventanas ---
const simple = (t) => t.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

function aLaVista() {
  const palabras = simple(buscar.value).split(/\s+/).filter(Boolean);
  if (!palabras.length) return datos.ventanas.filter((v) => v.escritorio === mirando);
  // Se busca en todos los escritorios.
  return datos.ventanas.filter((v) => palabras.every((p) => simple(`${v.titulo} ${v.nombre}`).includes(p)));
}

function espacio() {
  const z = $('#zona');
  const e = getComputedStyle(z);
  return { w: z.clientWidth - parseFloat(e.paddingLeft) * 2, h: z.clientHeight - parseFloat(e.paddingTop) * 2 };
}

function tarjeta(v, i, ancho, alto) {
  const imagen = vista('vista', 'grande', v);
  imagen.style.height = `${alto}px`;
  const abrir = crear('abrir', 'button', imagen, crear('pie', 'span', lugarIcono('', v), crear('titulo', 'span', v.titulo)));
  abrir.tabIndex = -1;
  abrir.setAttribute('role', 'option');
  abrir.addEventListener('click', () => window.orilla.panorama.elegir(v.h));
  const cerrar = boton('quitar', 'Cerrar', () => window.orilla.panorama.cerrar(v.h));
  cerrar.tabIndex = -1;
  const e = crear('ventana', 'div', abrir, cerrar);
  e.style.width = `${ancho}px`;
  e.addEventListener('mousemove', (m) => seMovio(m) && i !== elegida && marcar(i));
  // Botón del medio: cerrar, como en las pestañas del navegador.
  e.addEventListener('auxclick', (m) => m.button === 1 && window.orilla.panorama.cerrar(v.h));
  return e;
}

function marcar(i) {
  elegida = i;
  document.querySelectorAll('.ventana').forEach((e, k) => {
    e.classList.toggle('elegida', k === i);
    e.firstChild.setAttribute('aria-selected', String(k === i));
    if (k === i) e.scrollIntoView({ block: 'nearest' });
  });
}

function pintarVentanas(conservar) {
  const buscando = !!buscar.value.trim();
  body.classList.toggle('buscando', !!buscar.value);
  document.querySelectorAll('.escritorio').forEach((e, i) => e.classList.toggle('elegido', i === mirando && !buscando));
  lista = aLaVista();
  const a = window.acomodar(lista.map((v) => v.forma), espacio());
  filas = a.filas;
  $('#ventanas').replaceChildren(...filas.map((f) => crear('fila', 'div', ...f.map((i) => tarjeta(lista[i], i, a.anchos[i], a.alto)))));
  $('#vacio').hidden = !!lista.length;
  $('#vacio').textContent = buscando ? 'Ninguna ventana se llama así' : 'No hay ventanas en este escritorio';
  // Parte en la anterior a la que está en uso, igual que Alt + Tab.
  const antes = conservar ? lista.findIndex((v) => v.h === conservar) : -1;
  marcar(antes >= 0 ? antes : Math.min(lista.length - 1, !buscando && lista[0]?.h === datos.frente ? 1 : 0));
}

// El alto más grande con que se verá alguna, en cualquier escritorio.
function pedirFotos() {
  const altos = datos.escritorios.map((_n, i) => window.acomodar(datos.ventanas.filter((v) => v.escritorio === i).map((v) => v.forma), espacio()).alto);
  window.orilla.panorama.fotos(Math.max(...altos) * zoom() * devicePixelRatio);
}

function mostrar(nuevos) {
  const seguia = datos;
  const antes = lista[elegida]?.h;
  datos = nuevos;
  for (const h of fotos.keys()) if (!datos.ventanas.some((v) => v.h === h)) fotos.delete(h);
  if (!seguia) {
    buscar.value = '';
    raton = null;
  }
  if (!seguia || seguia.escritorios.length !== datos.escritorios.length) mirando = datos.actual;
  $('#fondo').hidden = !datos.fondo;
  if (datos.fondo && $('#fondo').getAttribute('src') !== datos.fondo) $('#fondo').src = datos.fondo;
  pintarEscritorios();
  pintarVentanas(seguia && antes);
  pedirFotos();
  buscar.focus();
  requestAnimationFrame(() => requestAnimationFrame(() => datos && body.classList.add('visible')));
}

function esconder() {
  datos = null;
  body.classList.remove('visible');
}

// --- Teclado ---
function moverFila(d) {
  const f = filas.findIndex((x) => x.includes(elegida));
  const otra = filas[f + d];
  if (!otra) return;
  // La que queda más cerca hacia arriba o abajo.
  const e = [...document.querySelectorAll('.ventana')];
  const centro = (i) => e[i].offsetLeft + e[i].offsetWidth / 2;
  marcar(otra.reduce((a, b) => (Math.abs(centro(b) - centro(elegida)) < Math.abs(centro(a) - centro(elegida)) ? b : a)));
}

const TECLAS = {
  ArrowRight: () => lista.length && marcar((elegida + 1) % lista.length),
  ArrowLeft: () => lista.length && marcar((elegida - 1 + lista.length) % lista.length),
  ArrowDown: () => moverFila(1),
  ArrowUp: () => moverFila(-1),
  Enter: () => lista[elegida] && window.orilla.panorama.elegir(lista[elegida].h),
  Delete: () => lista[elegida] && window.orilla.panorama.cerrar(lista[elegida].h)
};

document.addEventListener('keydown', (e) => {
  if (!datos) return;
  if (e.key === 'Escape') {
    e.preventDefault();
    if (!buscar.value) return window.orilla.panorama.salir();
    buscar.value = '';
    return pintarVentanas();
  }
  // Con Tab se llega a los escritorios: ahí Enter toca el botón.
  const enBoton = document.activeElement?.tagName === 'BUTTON';
  if (enBoton && ['Enter', ' ', 'Tab'].includes(e.key)) return;
  if (e.key === 'Delete' && buscar.value) return;
  if (e.ctrlKey || e.altKey || e.metaKey) return;
  if (TECLAS[e.key]) {
    e.preventDefault();
    TECLAS[e.key]();
  } else if (e.key.length === 1) buscar.focus();
});
buscar.addEventListener('input', () => datos && pintarVentanas());

// Tocar el fondo cierra. Se recuerda el mouse para no elegir lo que aparece debajo.
document.addEventListener('mousemove', (e) => { raton = { x: e.screenX, y: e.screenY }; });
document.addEventListener('click', (e) => {
  if (!datos) return;
  if (!e.target.closest('button, input, #panel')) window.orilla.panorama.salir();
  else if (!e.target.closest('input')) buscar.focus();
});

window.orilla?.panorama.alCambiar((d) => (d ? mostrar(d) : esconder()));
window.orilla?.panorama.alFoto(({ h, jpg }) => {
  const src = `data:image/jpeg;base64,${jpg}`;
  fotos.set(h, src);
  for (const e of document.querySelectorAll('[data-h]')) if (e.dataset.h === h) ponerFoto(e, src);
});
addEventListener('resize', () => datos && pintarVentanas(lista[elegida]?.h));

function fijarTema(tema) {
  body.classList.toggle('oscuro', tema === 'oscuro');
  body.classList.toggle('claro', tema === 'claro');
}
window.orilla?.temaSistema().then(fijarTema);
window.orilla?.alCambiarTema(fijarTema);
const conVidrio = (c) => body.classList.toggle('con-vidrio', !!c?.vidrio);
window.orilla?.config().then(conVidrio);
window.orilla?.alConfig(conVidrio);
