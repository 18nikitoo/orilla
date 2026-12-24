// La hora viaja: vive en el menú superior y, cuando una ventana lo tapa, cae hasta la
// barra. Al quedar libre, vuelve a subir. Quién la tiene lo decide la isla (isla.js).
(() => {
  const $ = (sel) => document.querySelector(sel);
  const { estado, mostrar, ocultar } = window.__barra;
  const body = document.body;
  const reloj = $('#reloj');
  const panel = $('#panel');
  const ISLA = { ancho: 244, alto: 36 }; // píldora chica, ver static/isla.css
  const BAJA = 680;
  const SUBE = 640;
  const SALIDA = 220; // lo que tarda la barra en aparecer
  const A_LA_VISTA = 2200; // si la barra se esconde sola, deja ver dónde quedó
  let viaje = null;
  let vuelta = 0;

  const enEspanol = (f, o) => f.toLocaleDateString('es-CL', o).replace(/\./g, '').replace(',', '');
  function ponerHora() {
    const ahora = new Date();
    $('#reloj-hora').textContent = ahora.toLocaleTimeString('es-CL', { hour: '2-digit', minute: '2-digit', hour12: false });
    $('#reloj-fecha').textContent = enEspanol(ahora, { weekday: 'short', day: 'numeric', month: 'short' });
  }
  ponerHora();
  setInterval(ponerHora, 1000);

  // Dónde queda el reloj cuando la barra termine de subir y de abrirle espacio.
  function medir() {
    const zoom = Number(getComputedStyle(document.documentElement).zoom) || 1;
    const marco = $('.marco');
    const espacio = $('.reloj-caja');
    const [rp, rm, re, rr] = [panel, marco, espacio, reloj].map((n) => n.getBoundingClientRect());
    const ancho = Math.min(1060 * zoom, rp.width - re.width + rr.width); // tope en barra.css
    const derecha = (innerWidth + ancho) / 2 - (rp.right - re.right);
    return {
      x: (derecha - rr.width) / zoom,
      y: marco.offsetTop + (rr.top - rm.top) / zoom,
      w: rr.width / zoom,
      h: rr.height / zoom,
      centro: innerWidth / zoom / 2,
      alto: innerHeight / zoom
    };
  }

  function crearViajero() {
    const v = document.createElement('div');
    v.className = 'viajero';
    v.setAttribute('aria-hidden', 'true');
    const arriba = document.createElement('div');
    arriba.className = 'viajero-arriba';
    const fecha = document.createElement('span');
    fecha.textContent = $('#reloj-fecha').textContent;
    const hora = document.createElement('b');
    hora.textContent = $('#reloj-hora').textContent;
    arriba.append(fecha, hora, reloj.querySelector('.bateria').cloneNode(true));
    const abajo = document.createElement('div');
    abajo.className = 'viajero-abajo';
    abajo.append(...[...reloj.children].map((n) => n.cloneNode(true)));
    for (const n of v.querySelectorAll('[id]')) n.removeAttribute('id');
    v.append(arriba, abajo);
    $('#raiz').append(v);
    return { v, arriba, abajo };
  }

  const caja = (x, y, w, h, r) => ({ left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h}px`, borderRadius: r });
  async function viajar(baja, m) {
    const { v, arriba, abajo } = crearViajero();
    const isla = caja(m.centro - ISLA.ancho / 2, 0, ISLA.ancho, ISLA.alto, '0px 0px 18px 18px');
    const suelta = (y) => caja(m.centro - 78, y, 156, 42, '21px');
    const enBarra = (y) => caja(m.x, m.y + y, m.w, m.h, '21px');
    // Se despega, cae cada vez más rápido y se acomoda al llegar. Al subir, al revés.
    const pasos = () => (baja
      ? [{ ...isla, easing: 'cubic-bezier(.3, 0, .6, 1)' }, { ...suelta(24), offset: 0.22, easing: 'cubic-bezier(.5, 0, .8, .55)' }, { ...enBarra(5), offset: 0.8, easing: 'ease-out' }, enBarra(0)]
      : [{ ...enBarra(0), easing: 'ease-in-out' }, { ...enBarra(5), offset: 0.15, easing: 'cubic-bezier(.3, .1, .3, 1)' }, { ...suelta(16), offset: 0.8, easing: 'ease-in-out' }, isla]);
    const op = { duration: baja ? BAJA : SUBE, fill: 'both' };
    const [se, llega] = baja ? [arriba, abajo] : [abajo, arriba];
    se.animate([{ opacity: 1 }, { opacity: 1, offset: 0.2 }, { opacity: 0, offset: 0.45 }, { opacity: 0 }], op);
    llega.animate([{ opacity: 0 }, { opacity: 0, offset: 0.4 }, { opacity: 1, offset: 0.7 }, { opacity: 1 }], op);
    // Fecha y batería se van antes de que la píldora se achique y las corte.
    const orillas = [{ opacity: 1 }, { opacity: 0, offset: 0.12 }, { opacity: 0 }];
    for (const n of [arriba.firstElementChild, arriba.lastElementChild]) n.animate(orillas, { ...op, direction: baja ? 'normal' : 'reverse' });
    viaje = { v, anim: v.animate(pasos(), op) };
    const { anim } = viaje;
    // Si aparece un ícono en la barra a mitad de camino, corrige el rumbo.
    const mira = new ResizeObserver(() => {
      const n = medir();
      if (!baja || (Math.abs(n.x - m.x) < 0.5 && Math.abs(n.w - m.w) < 0.5)) return;
      m = n;
      anim.effect.setKeyframes(pasos());
    });
    mira.observe(panel);
    await anim.finished.catch(() => {});
    mira.disconnect();
    return v;
  }
  function cortar() {
    viaje?.anim.cancel();
    viaje?.v.remove();
    viaje = null;
  }

  const poner = (si, lista = si) => {
    body.classList.toggle('con-hora', si);
    body.classList.toggle('hora-lista', lista);
    reloj.inert = !lista;
  };
  const sinAnimar = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

  async function fijar({ abajo, animar }) {
    const yo = ++vuelta; // un cambio nuevo a mitad de camino manda
    cortar();
    estado.viaje = false;
    if (!animar || sinAnimar()) {
      poner(abajo);
      window.orilla?.horaLlego();
      return;
    }
    const m = medir();
    const seVeia = body.classList.contains('visible');
    if (abajo) {
      estado.viaje = true; // la barra se queda a recibirla
      mostrar();
      poner(true, false);
      const v = await viajar(true, m);
      if (yo !== vuelta) return;
      body.classList.add('hora-lista');
      reloj.inert = false;
      v.remove();
      viaje = null;
      setTimeout(() => {
        if (yo !== vuelta) return;
        estado.viaje = false;
        if (!window.Raton.cerca()) ocultar();
      }, A_LA_VISTA);
    } else {
      // Con la barra escondida, sale desde el borde de abajo.
      if (!seVeia) m.y = m.alto;
      body.classList.remove('hora-lista');
      reloj.inert = true;
      setTimeout(() => yo === vuelta && body.classList.remove('con-hora'), SALIDA);
      const v = await viajar(false, m);
      if (yo !== vuelta) return;
      window.orilla?.horaLlego();
      setTimeout(() => v.remove(), 60); // la isla ya está en su lugar
      viaje = null;
    }
  }
  reloj.addEventListener('click', () => window.orilla?.abrirCalendario());
  window.orilla?.horaEstado().then((e) => e && fijar({ ...e, animar: false }));
  window.orilla?.alHora(fijar);
})();
