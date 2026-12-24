// Apps de la barra: tocar, menú de clic derecho y ordenar arrastrando.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const dock = window.orilla?.dock;
  const { estado, pintar } = window.__barra;
  const panel = $('#panel');
  const contFijadas = $('#apps');
  const contSueltas = $('#sueltas');
  const menu = $('#menu-app');
  const botones = new Map(); // id -> botón
  let lista = [];
  let arrastre = null;
  let sinClic = false; // el clic que cierra un arrastre no cuenta
  let alCambiarFijadas = () => {};

  // --- Pintar ---
  function crearBoton(id) {
    const btn = document.createElement('button');
    btn.className = 'btn app';
    btn.dataset.id = id;
    const inicial = document.createElement('span');
    inicial.className = 'inicial';
    const punto = document.createElement('span');
    punto.className = 'punto';
    btn.append(inicial, punto);
    dock.icono(id).then((src) => {
      if (!src) return; // sin ícono queda la inicial
      const img = document.createElement('img');
      img.src = src;
      img.alt = '';
      img.draggable = false;
      if (id.startsWith('web:')) window.IconoWeb.revisar(img);
      inicial.replaceWith(img);
    });
    btn.addEventListener('click', () => tocar(id));
    btn.addEventListener('contextmenu', (e) => {
      e.preventDefault();
      abrirMenu(id);
    });
    btn.addEventListener('pointerdown', (e) => empezarArrastre(e, btn));
    botones.set(id, btn);
    return btn;
  }

  function pintarApps() {
    if (arrastre) return;
    const ids = new Set(lista.map((a) => a.id));
    for (const [id, btn] of botones) {
      if (ids.has(id)) continue;
      btn.remove();
      botones.delete(id);
    }
    const lugar = { fijadas: 0, sueltas: 0 };
    for (const a of lista) {
      const btn = botones.get(a.id) ?? crearBoton(a.id);
      const n = a.ventanas.length;
      btn.dataset.nombre = a.nombre;
      btn.setAttribute('aria-label', a.nombre + (n ? ` (${n === 1 ? 'abierta' : `${n} ventanas`})` : ''));
      btn.classList.toggle('abierta', n > 0);
      btn.classList.toggle('varias', n > 1);
      btn.classList.toggle('activa', a.activa);
      const ini = btn.querySelector('.inicial');
      if (ini) ini.textContent = a.nombre[0];
      // Solo se mueve lo que cambió de lugar, para no cortar animaciones.
      const cont = a.fijada ? contFijadas : contSueltas;
      const i = a.fijada ? lugar.fijadas++ : lugar.sueltas++;
      if (cont.children[i] !== btn) cont.insertBefore(btn, cont.children[i] ?? null);
    }
    $('#sep-sueltas').hidden = !lugar.sueltas;
  }

  async function actualizar() {
    if (!dock) return;
    const nueva = await dock.estado();
    if (!nueva || arrastre) return;
    lista = nueva;
    pintarApps();
  }

  async function tocar(id) {
    if (sinClic) return;
    cerrarMenu();
    const hizo = await dock.tocar(id);
    if (hizo === 'abierta') {
      const btn = botones.get(id);
      btn?.classList.add('abriendo');
      setTimeout(() => btn?.classList.remove('abriendo'), 1800);
      setTimeout(actualizar, 1500);
    }
    setTimeout(actualizar, 250);
  }

  // --- Menú de clic derecho ---
  function opcion(texto, alTocar, clase = '') {
    const b = document.createElement('button');
    b.setAttribute('role', 'menuitem');
    b.className = clase;
    b.textContent = texto; // títulos de ventanas: siempre texto plano
    b.addEventListener('click', async () => {
      cerrarMenu();
      await alTocar();
      setTimeout(actualizar, 250);
    });
    return b;
  }
  const linea = () => document.createElement('hr');

  function abrirMenu(id) {
    const a = lista.find((x) => x.id === id);
    const btn = botones.get(id);
    if (!a || !btn || estado.menu) return;
    const n = a.ventanas.length;
    const partes = a.ventanas.slice(0, 8).map((v) => opcion(v.titulo, () => dock.traer(v.h), v.min ? 'ventana min' : 'ventana'));
    if (n) partes.push(linea());
    partes.push(opcion(n ? 'Nueva ventana' : 'Abrir', () => dock.abrir(id)));
    const cambiarFijada = async () => {
      await (a.fijada ? dock.quitar(id) : dock.fijar(id));
      alCambiarFijadas();
    };
    partes.push(opcion(a.fijada ? 'Quitar de la barra' : 'Dejar en la barra', cambiarFijada));
    if (n) partes.push(linea(), opcion(n === 1 ? 'Cerrar ventana' : `Cerrar las ${n} ventanas`, () => dock.cerrar(id)));
    menu.replaceChildren(...partes);
    menu.setAttribute('aria-label', a.nombre);
    menu.hidden = false;
    // Centrado sobre el ícono, sin salirse de la píldora.
    const centro = btn.offsetLeft + btn.offsetWidth / 2;
    const max = Math.max(8, panel.offsetWidth - menu.offsetWidth - 8);
    menu.style.left = `${Math.min(max, Math.max(8, centro - menu.offsetWidth / 2))}px`;
    estado.menuApp = true;
    panel.classList.add('con-menu-app');
    pintar();
  }
  function cerrarMenu() {
    if (!estado.menuApp) return;
    estado.menuApp = false;
    menu.hidden = true;
    panel.classList.remove('con-menu-app');
    pintar();
    window.Raton.revisar();
    if (!window.Raton.cerca()) window.__barra.ocultar();
  }
  window.orilla?.alSalir(cerrarMenu);
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') cerrarMenu();
  });
  document.addEventListener('pointerdown', (e) => {
    if (!menu.contains(e.target)) cerrarMenu();
  });

  // --- Ordenar arrastrando (solo las fijadas) ---
  function empezarArrastre(e, btn) {
    sinClic = false;
    if (e.button !== 0 || btn.parentElement !== contFijadas) return;
    const inicio = e.clientX;
    const mover = (ev) => {
      if (!arrastre) {
        if (Math.abs(ev.clientX - inicio) < 8) return;
        arrastre = btn;
        estado.arrastrando = true;
        btn.setPointerCapture(ev.pointerId);
        btn.classList.add('moviendo');
        panel.classList.add('ordenando');
      }
      const otro = document.elementFromPoint(ev.clientX, e.clientY)?.closest('.btn.app');
      if (!otro || otro === btn || otro.parentElement !== contFijadas) return;
      const despues = btn.compareDocumentPosition(otro) & Node.DOCUMENT_POSITION_FOLLOWING;
      contFijadas.insertBefore(btn, despues ? otro.nextSibling : otro);
    };
    const soltar = async () => {
      window.removeEventListener('pointermove', mover);
      window.removeEventListener('pointerup', soltar);
      window.removeEventListener('pointercancel', soltar);
      if (!arrastre) return;
      sinClic = true;
      setTimeout(() => (sinClic = false), 50);
      btn.classList.remove('moviendo');
      panel.classList.remove('ordenando');
      await dock.ordenar([...contFijadas.children].map((b) => b.dataset.id));
      arrastre = null;
      estado.arrastrando = false;
      alCambiarFijadas();
      await actualizar();
      window.Raton.revisar();
    };
    window.addEventListener('pointermove', mover);
    window.addEventListener('pointerup', soltar);
    window.addEventListener('pointercancel', soltar);
  }

  Object.assign(window.__barra, {
    actualizarApps: actualizar,
    cerrarMenuApp: cerrarMenu,
    abrirMenuApp: abrirMenu,
    fijadas: async () => (await dock?.estado())?.filter((a) => a.fijada) ?? [],
    alCambiarFijadas: (fn) => (alCambiarFijadas = fn)
  });
  actualizar();
})();
