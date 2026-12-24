// Efecto vidrio: pinta detrás de la pieza lo que hay realmente en la pantalla,
// desenfocado en el centro y desplazado en los bordes, como una lente.
// La imagen llega del proceso principal (servicios/vidrio.js).
(() => {
  const body = document.body;
  const RAPIDO = 160; // ms entre lecturas cuando lo de atrás se mueve
  const LENTO = 1100; // cuando está quieto

  let pieza = null;
  let encendido = false;
  let corriendo = false;
  let despertar = () => {};
  let fallos = 0;
  let forzar = true;

  const lienzo = (clase) => {
    const c = document.createElement('canvas');
    c.className = clase;
    return c;
  };
  const capa = (clase, ...hijos) => {
    const d = document.createElement('div');
    d.className = clase;
    d.append(...hijos);
    return d;
  };
  const lente = lienzo('vidrio-lienzo vidrio-lente');
  const fondo = lienzo('vidrio-lienzo vidrio-fondo');
  const tinte = capa('vidrio-tinte');
  const vidrio = capa('vidrio', capa('vidrio-forma', lente, capa('vidrio-centro', fondo), tinte, capa('vidrio-brillo')));
  vidrio.setAttribute('aria-hidden', 'true');

  const dormir = (ms) => new Promise((ok) => {
    const id = setTimeout(ok, ms);
    despertar = () => {
      clearTimeout(id);
      ok();
    };
  });

  // Tema oscuro: más tinte cuanto más claro es el fondo. Tema claro: al revés.
  let tonos = { claro: 1, oscuro: 0 };
  function ajustarTinte() {
    const a = body.classList.contains('oscuro') ? 0.46 + 0.34 * tonos.claro : 0.82 - 0.36 * tonos.oscuro;
    tinte.style.opacity = a.toFixed(3);
  }

  async function pintar(r, zona) {
    const img = await createImageBitmap(new Blob([r.jpg], { type: 'image/jpeg' }));
    const zoom = Number(getComputedStyle(document.documentElement).zoom) || 1;
    for (const c of [lente, fondo]) {
      if (c.width !== img.width || c.height !== img.height) {
        c.width = img.width;
        c.height = img.height;
      }
      c.style.width = `${zona.w / zoom}px`;
      c.style.height = `${zona.h / zoom}px`;
      c.getContext('2d').drawImage(img, 0, 0);
    }
    img.close();
    tonos = r;
    ajustarTinte();
    body.classList.add('con-vidrio');
  }

  async function ciclo() {
    if (corriendo || !encendido || !pieza) return;
    corriendo = true;
    let espera = RAPIDO;
    while (encendido && pieza.visible()) {
      const zona = pieza.zona();
      const r = await window.orilla.vidrio(zona, forzar).catch(() => null);
      if (r?.jpg) {
        await pintar(r, zona).catch(() => {});
        forzar = false;
        fallos = 0;
        espera = RAPIDO;
      } else if (r?.igual) {
        espera = Math.min(LENTO, espera * 1.5);
      } else {
        // Sin imagen, la pieza vuelve a su fondo de siempre.
        if (++fallos >= 3) body.classList.remove('con-vidrio');
        forzar = true;
        espera = LENTO * 2;
      }
      await dormir(espera);
    }
    corriendo = false;
  }

  function aplicar(c) {
    if (!c) return;
    encendido = !!c.vidrio;
    forzar = true;
    if (!encendido) body.classList.remove('con-vidrio');
    despertar();
    ajustarTinte();
    ciclo();
  }

  window.Vidrio = {
    // host: elemento que recibe el vidrio. forma: ver vidrio.css.
    // zona(): parte de la ventana que se lee, en px. visible(): si hay que leer.
    iniciar({ host, forma, visible, zona }) {
      pieza = { visible, zona };
      vidrio.classList.add(forma);
      host.classList.add('host-vidrio');
      host.prepend(vidrio);
      new MutationObserver(() => {
        ajustarTinte();
        despertar();
        ciclo();
      }).observe(body, { attributes: true, attributeFilter: ['class'] });
      window.orilla?.config().then(aplicar);
      window.orilla?.alConfig(aplicar);
    },
    toda: () => ({ x: 0, y: 0, w: innerWidth, h: innerHeight }),
    despertar: () => despertar()
  };
})();
