// Página de controles: radios, modos de la barra y la isla, botones redondos,
// volumen y brillo.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const $$ = (sel) => [...document.querySelectorAll(sel)];
  const body = document.body;
  const enPagina = (p) => body.classList.contains('abierto') && body.dataset.pagina === p;
  const tile = (id) => $(`[data-tile="${id}"]`);

  // --- Wi-Fi y Bluetooth: muestran y cambian el estado real de Windows ---
  const cambiando = new Set();

  function pintarRadio(id, r, aviso) {
    const t = tile(id);
    const sinNombre = id === 'wifi' ? 'Sin red' : 'Encendido';
    const detalle = aviso ?? (!r.hay ? 'No disponible' : r.encendida ? r.nombre || sinNombre : 'Apagado');
    t.disabled = !r.hay;
    t.setAttribute('aria-pressed', String(r.encendida));
    t.setAttribute('aria-busy', String(cambiando.has(id)));
    t.querySelector('.detalle').textContent = detalle;
    t.title = detalle; // los nombres largos se cortan
  }
  async function leerRadios() {
    const r = await window.orilla?.radios();
    if (!r) return;
    for (const id of ['wifi', 'bt']) if (!cambiando.has(id)) pintarRadio(id, r[id]);
  }
  async function cambiarRadio(id, encender) {
    if (cambiando.has(id)) return;
    cambiando.add(id);
    pintarRadio(id, { hay: true, encendida: encender }, encender ? 'Encendiendo…' : 'Apagando…');
    const r = await window.orilla?.fijarRadio(id, encender);
    cambiando.delete(id);
    if (r) return pintarRadio(id, r[id]);
    // Falló: vuelve a como estaba y lo dice un momento.
    pintarRadio(id, { hay: true, encendida: !encender }, 'No se pudo');
  }
  for (const id of ['wifi', 'bt']) {
    tile(id).addEventListener('click', () => cambiarRadio(id, tile(id).getAttribute('aria-pressed') !== 'true'));
  }
  for (const b of $$('[data-windows]')) {
    b.addEventListener('click', () => {
      window.orilla?.abrirAjustesWindows(b.dataset.windows);
      window.__isla.cerrar();
    });
  }

  // --- Modo de la barra y de la isla: cada toque pasa al siguiente ---
  const MODOS = ['fija', 'inteligente', 'oculta'];
  const NOMBRES = { fija: 'Siempre visible', inteligente: 'Inteligente', oculta: 'Escondida' };
  const EXPLICA = {
    fija: 'Siempre a la vista, menos con videos o juegos en pantalla completa',
    inteligente: 'Se esconde cuando una ventana la tapa',
    oculta: 'Sale solo al tocar el borde de la pantalla'
  };
  const modos = {};
  function pintarModos(c) {
    if (!c) return;
    for (const id of ['barraModo', 'islaModo']) {
      modos[id] = c[id];
      tile(id).querySelector('.detalle').textContent = NOMBRES[c[id]];
      tile(id).title = EXPLICA[c[id]];
    }
    const teclas = c.atajos?.notificaciones;
    const verPendientes = c.atajos?.pendientes;
    $('#abrir-pendientes').title = verPendientes ? `Pendientes (${verPendientes.replace(/\+/g, ' + ')})` : 'Pendientes';
    $('#abrir-notificaciones').title = teclas ? `Notificaciones (${teclas.replace(/\+/g, ' + ')})` : 'Notificaciones';
  }
  for (const id of ['barraModo', 'islaModo']) {
    tile(id).addEventListener('click', () => {
      const nuevo = MODOS[(MODOS.indexOf(modos[id]) + 1) % MODOS.length];
      window.orilla?.fijarConfig({ [id]: nuevo });
    });
  }
  window.orilla?.config().then(pintarModos);
  window.orilla?.alConfig(pintarModos);

  // --- Botones redondos ---
  $('#modo').addEventListener('click', () => {
    const nuevo = body.classList.contains('oscuro') ? 'claro' : 'oscuro';
    window.__isla.fijarTema(nuevo);
    window.orilla?.fijarTema(nuevo); // avisa a las demás piezas
  });
  $('#abrir-fondo').addEventListener('click', () => window.__paginas.ir('fondo', { sentido: 1 }));
  $('#abrir-notificaciones').addEventListener('click', () => {
    window.__isla.volver(); // al cerrar el panel se vuelve a la app, no a la isla
    window.orilla?.notificaciones.abrir();
  });
  $('#abrir-pendientes').addEventListener('click', () => {
    window.__isla.volver();
    window.orilla?.tareas.abrir();
  });
  $('#ajustes').addEventListener('click', () => {
    window.orilla?.abrirAjustes();
    window.__isla.cerrar();
  });
  function preguntarReinicio(si) {
    $('#reinicio').hidden = !si;
    $('#reiniciar').setAttribute('aria-expanded', String(si));
  }
  $('#reiniciar').addEventListener('click', () => preguntarReinicio($('#reinicio').hidden));
  $('#reiniciar-si').addEventListener('click', () => window.orilla?.reiniciar());
  $('#restablecer').addEventListener('click', () => {
    window.orilla?.restablecer();
    preguntarReinicio(false);
  });

  // --- Volumen y brillo (el de volumen también está en Música) ---
  const pistas = $$('[data-nivel]');
  const tocado = {}; // recién movido a mano: la lectura no lo pisa

  function pintarNivel(tipo, { valor, silencio = false }) {
    for (const p of pistas.filter((x) => x.dataset.nivel === tipo)) {
      p.value = valor;
      p.style.setProperty('--lleno', `${valor}%`);
      p.parentElement.querySelector('.desl-pct').textContent = silencio ? 'Mudo' : `${valor}%`;
    }
    if (tipo === 'volumen') body.classList.toggle('mudo', silencio || valor === 0);
  }
  async function leerNivel(tipo) {
    const r = await window.orilla?.obtener(tipo);
    if (r && Date.now() - (tocado[tipo] ?? 0) > 800) pintarNivel(tipo, r);
  }
  for (const p of pistas) {
    p.addEventListener('input', () => {
      window.orilla?.sonar('nivel', p.value);
      const tipo = p.dataset.nivel;
      tocado[tipo] = Date.now();
      window.orilla?.fijar(tipo, Number(p.value));
      pintarNivel(tipo, { valor: Number(p.value) });
    });
  }
  for (const b of $$('[data-silencio]')) {
    b.addEventListener('click', async () => {
      await window.orilla?.alternarSilencio();
      tocado.volumen = 0;
      leerNivel('volumen');
    });
  }

  // --- Al día solo mientras se ve ---
  async function contar() {
    const n = (await window.orilla?.notificaciones.contar()) ?? 0;
    $('#cuenta-notificaciones').hidden = !n;
    $('#cuenta-notificaciones').textContent = n > 99 ? '99+' : n;
  }
  let vueltas = 0;
  function actualizar() {
    if (enPagina('musica')) return leerNivel('volumen');
    if (!enPagina('controles')) return;
    leerNivel('volumen');
    leerNivel('brillo');
    if (vueltas++ % 3 === 0) {
      leerRadios();
      contar();
    }
  }
  const alVer = () => {
    vueltas = 0;
    preguntarReinicio(false);
    actualizar();
  };
  window.addEventListener('pagina', alVer);
  window.addEventListener('isla-abierta', alVer);
  setInterval(actualizar, 1000);
  leerRadios();
})();
