// Alt + Tab: muestra las ventanas abiertas y cuál está elegida. Quién decide es
// main/servicios/selector.js; aquí solo se pinta y se avisa si se toca una.
const $ = (sel) => document.querySelector(sel);
const body = document.body;
const PROPORCION = 168 / 102; // de la miniatura (ver selector.css)

const iconos = new Map(); // app -> promesa con su ícono
const fotos = new Map(); // ventana -> última miniatura, para mostrarla mientras llega la nueva
let tarjetas = new Map(); // ventana -> su tarjeta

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

function ponerIcono(lugar, v) {
  lugar.textContent = v.nombre.trim().charAt(0).toUpperCase();
  icono(v.app).then((src) => {
    if (!src) return;
    const img = new Image();
    img.alt = '';
    img.src = src;
    window.IconoWeb.revisar(img);
    lugar.replaceChildren(img);
  });
}

function crear(clase, etiqueta = 'span') {
  const e = document.createElement(etiqueta);
  e.className = clase;
  return e;
}

function ponerFoto(h, src) {
  const vista = tarjetas.get(h)?.querySelector('.vista');
  if (!vista) return;
  const img = vista.querySelector('.foto') ?? crear('foto', 'img');
  img.alt = '';
  img.onload = () => {
    // Casi de la misma forma: llena la tarjeta. Muy distinta: se ve entera.
    const p = img.naturalWidth / img.naturalHeight / PROPORCION;
    img.classList.toggle('entera', p < 0.75 || p > 1.35);
    vista.classList.add('con-foto');
  };
  img.src = src;
  if (!img.isConnected) vista.append(img);
}

function tarjeta(v) {
  const t = crear('tarjeta', 'button');
  t.tabIndex = -1;
  t.setAttribute('role', 'option');
  const vista = crear('vista');
  const grande = crear('icono grande');
  const pie = crear('pie');
  const chico = crear('icono');
  const titulo = crear('titulo');
  titulo.textContent = v.titulo;
  ponerIcono(grande, v);
  ponerIcono(chico, v);
  vista.append(grande);
  pie.append(chico, titulo);
  t.append(vista, pie);
  t.addEventListener('click', () => window.orilla.selector.elegir(v.h));
  return t;
}

function marcar(indice) {
  [...tarjetas.values()].forEach((t, i) => {
    t.setAttribute('aria-selected', String(i === indice));
    if (i === indice) t.scrollIntoView({ block: 'nearest' });
  });
}

function mostrar({ ventanas, indice, columnas }) {
  for (const h of fotos.keys()) if (!ventanas.some((v) => v.h === h)) fotos.delete(h);
  tarjetas = new Map(ventanas.map((v) => [v.h, tarjeta(v)]));
  $('#ventanas').style.setProperty('--columnas', columnas);
  $('#ventanas').replaceChildren(...tarjetas.values());
  $('#cuantas').textContent = ventanas.length === 1 ? '1 ventana' : `${ventanas.length} ventanas`;
  $('#hora').textContent = new Date().toLocaleTimeString('es-CL', { hour: '2-digit', minute: '2-digit', hour12: false });
  for (const [h, src] of fotos) ponerFoto(h, src);
  marcar(indice);
  // Aparece con la forma de la isla y desde ahí crece.
  body.classList.add('visible');
  requestAnimationFrame(() => requestAnimationFrame(() => body.classList.add('abierto')));
}

window.orilla?.selector.alCambiar((datos) => {
  if (datos) mostrar(datos);
  else body.classList.remove('visible', 'abierto');
});
window.orilla?.selector.alElegir(marcar);
window.orilla?.selector.alFoto(({ h, jpg }) => {
  const src = `data:image/jpeg;base64,${jpg}`;
  fotos.set(h, src);
  ponerFoto(h, src);
});

function fijarTema(tema) {
  body.classList.toggle('oscuro', tema === 'oscuro');
  body.classList.toggle('claro', tema === 'claro');
}
window.orilla?.temaSistema().then(fijarTema);
window.orilla?.alCambiarTema(fijarTema);

window.Vidrio.iniciar({ host: $('#isla'), forma: 'arriba', visible: () => body.classList.contains('visible'), zona: window.Vidrio.toda });
