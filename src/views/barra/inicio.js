// Menú de Inicio Orilla: se abre con el ícono de Orilla (o la lupa) y crece desde la barra.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const { estado, pintar, ocultar } = window.__barra;
  const busqueda = $('#busqueda');
  const listaTodas = $('#todas');
  const fijadas = $('#fijadas');
  const btnEnergia = $('#btn-energia');
  const menuEnergia = $('#menu-energia');
  let todas = [];

  // --- Abrir / cerrar ---
  function abrir({ buscar = false } = {}) {
    window.__barra.cerrarMenuApp();
    window.orilla?.sonar('abrir');
    estado.menu = true;
    pintar();
    window.orilla?.enfocar();
    if (buscar) setTimeout(() => busqueda.focus(), 120);
  }
  function cerrar() {
    if (!estado.menu) return;
    window.orilla?.sonar('cerrar');
    estado.menu = false;
    busqueda.value = '';
    filtrar();
    cerrarEnergia();
    pintar();
    window.Raton.revisar();
    if (!window.Raton.cerca()) ocultar();
  }
  $('#inicio').addEventListener('click', () => (estado.menu ? cerrar() : abrir()));
  $('#buscar').addEventListener('click', () => (estado.menu ? busqueda.focus() : abrir({ buscar: true })));
  window.orilla?.alSalir(cerrar);
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') cerrar();
  });

  // --- Fijadas (las mismas de la barra) ---
  async function cargarFijadas() {
    const lista = await window.__barra.fijadas();
    fijadas.replaceChildren(...lista.map((app) => {
      const b = document.createElement('button');
      b.className = 'app-fija';
      b.setAttribute('aria-label', app.nombre);
      const img = document.createElement('img');
      img.alt = '';
      window.orilla?.dock.icono(app.id).then((src) => (src ? (img.src = src) : img.remove()));
      const n = document.createElement('span');
      n.textContent = app.corto;
      b.append(img, n);
      b.addEventListener('click', () => {
        cerrar();
        window.orilla?.dock.tocar(app.id, { minimizar: false });
      });
      return b;
    }));
  }
  window.__barra.alCambiarFijadas(cargarFijadas);

  // --- Todas las apps instaladas ---
  function fila(app) {
    const li = document.createElement('li');
    const b = document.createElement('button');
    b.className = 'fila';
    const letra = document.createElement('span');
    letra.className = 'letra';
    letra.setAttribute('aria-hidden', 'true');
    letra.textContent = app.nombre.trim()[0]?.toUpperCase() ?? '?';
    const nombre = document.createElement('span');
    nombre.className = 'nombre';
    nombre.textContent = app.nombre;
    b.append(letra, nombre);
    b.addEventListener('click', () => {
      window.orilla?.abrirPorId(app.appId);
      cerrar();
    });
    const fijar = document.createElement('button');
    fijar.className = 'fijar-app';
    fijar.textContent = 'Fijar';
    fijar.setAttribute('aria-label', `Dejar ${app.nombre} en la barra`);
    fijar.addEventListener('click', async () => {
      fijar.textContent = (await window.orilla?.dock.fijarDeInicio(app.appId)) ? 'Lista' : 'Ya está';
      setTimeout(() => (fijar.textContent = 'Fijar'), 1500);
      cargarFijadas();
      window.__barra.actualizarApps();
    });
    li.append(b, fijar);
    return li;
  }

  const normalizar = (t) => t.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();

  function filtrar() {
    const q = normalizar(busqueda.value.trim());
    const visibles = q ? todas.filter((a) => normalizar(a.nombre).includes(q)) : todas;
    listaTodas.replaceChildren(...visibles.map(fila));
    $('#seccion-fijadas').hidden = !!q;
    $('#titulo-todas').textContent = q ? 'Resultados' : 'Todas las apps';
    $('#vacio').hidden = visibles.length > 0;
  }
  busqueda.addEventListener('input', filtrar);
  busqueda.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') listaTodas.querySelector('button')?.click();
  });

  // --- Usuario ---
  window.orilla?.usuario().then((nombre) => {
    $('#nombre-usuario').textContent = nombre;
    $('#avatar').textContent = (nombre[0] ?? '?').toUpperCase();
  });

  // --- Energía: reiniciar y apagar piden confirmación ---
  const confirmar = $('#confirmar-energia');
  const PREGUNTAS = { reiniciar: ['¿Reiniciar el equipo?', 'Reiniciar'], apagar: ['¿Apagar el equipo?', 'Apagar'] };
  let porConfirmar = null;

  function cerrarEnergia() {
    porConfirmar = null;
    confirmar.hidden = true;
    menuEnergia.hidden = true;
    btnEnergia.setAttribute('aria-expanded', 'false');
  }
  btnEnergia.addEventListener('click', () => {
    const abrirlo = menuEnergia.hidden && confirmar.hidden;
    cerrarEnergia();
    menuEnergia.hidden = !abrirlo;
    btnEnergia.setAttribute('aria-expanded', String(abrirlo));
  });
  menuEnergia.addEventListener('click', (e) => {
    const accion = e.target.closest('[data-energia]')?.dataset.energia;
    if (!accion) return;
    if (!PREGUNTAS[accion]) return hacer(accion);
    porConfirmar = accion;
    [$('#confirmar-titulo').textContent, $('#confirmar-si').textContent] = PREGUNTAS[accion];
    menuEnergia.hidden = true;
    confirmar.hidden = false;
    $('#confirmar-no').focus(); // Enter por accidente no apaga nada
  });
  function hacer(accion) {
    cerrar();
    window.orilla?.energia(accion);
  }
  $('#confirmar-no').addEventListener('click', cerrarEnergia);
  $('#confirmar-si').addEventListener('click', () => {
    if (porConfirmar) hacer(porConfirmar);
  });

  // --- Carga inicial ---
  cargarFijadas();
  window.orilla?.todasLasApps().then((lista) => {
    todas = lista ?? [];
    filtrar();
  });
})();
