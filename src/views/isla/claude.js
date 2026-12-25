// Sección Claude del menú superior: avisos reales de Claude Code (vía hooks)
// y la mascota, que reacciona a lo que esté pasando.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const body = document.body;
  const lista = $('#claude-lista');
  const nota = $('#claude-nota');
  const chip = $('#claude-estado');

  const estado = {
    real: { avisos: [], trabajando: [] }, // lo que manda Orilla
    sesion: false, // cuenta iniciada en Claude Code
    conectado: false, // avisos (hooks) instalados en Claude Code
    ejemplo: false,
    avisosEjemplo: [],
    mostrarTrabajando: true
  };
  // Pregunta rápida en pantalla y las vueltas anteriores de la conversación.
  const charla = { pensando: false, visible: false, nueva: false, historial: [] };
  let notaTimer = null;

  // Mascota en la píldora mientras trabaja.
  const mini = window.Mascota?.crear('trabajando');
  if (mini) $('#mascota-mini').append(mini);

  const ICONOS = {
    listo: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>',
    permiso: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3 4 6v6c0 4.5 3.4 8 8 9 4.6-1 8-4.5 8-9V6z"/><path d="M12 8v5M12 16.5v.5"/></svg>',
    esperando: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12a8 8 0 0 1-11.6 7.1L4 20l1-4.6A8 8 0 1 1 21 12z"/></svg>',
    cerrar: '<svg width="14" height="14" viewBox="0 0 18 18" aria-hidden="true"><path d="M4 4l10 10M14 4 4 14" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>'
  };

  const avisosVisibles = () => (estado.ejemplo ? estado.avisosEjemplo : estado.real.avisos);
  const trabajando = () => estado.ejemplo || estado.real.trabajando.length > 0;

  function hace(fecha) {
    const min = Math.round((Date.now() - fecha) / 60000);
    if (min < 1) return 'ahora';
    if (min < 60) return `hace ${min} min`;
    return `hace ${Math.round(min / 60)} h`;
  }

  function avisar(texto) {
    nota.textContent = texto;
    clearTimeout(notaTimer);
    notaTimer = setTimeout(() => (nota.textContent = ''), 4000);
  }

  function itemAviso(a) {
    const li = document.createElement('li');
    li.className = `aviso ${a.tipo}`;

    const icono = document.createElement('span');
    icono.className = 'aviso-icono';
    icono.innerHTML = ICONOS[a.tipo]; // SVG fijo, no viene de datos externos

    const texto = document.createElement('div');
    texto.className = 'aviso-texto';
    for (const [clase, valor] of [['aviso-titulo', a.titulo], ['aviso-detalle', a.detalle], ['aviso-meta', `${a.proyecto} · ${hace(a.fecha)}`]]) {
      const s = document.createElement('span');
      s.className = clase;
      s.textContent = valor; // texto de Claude Code: siempre como texto plano
      texto.append(s);
    }

    if (!estado.ejemplo) {
      texto.setAttribute('role', 'button');
      texto.tabIndex = 0;
      const ver = async () => (await window.orilla?.verAviso(a.id)) && window.__isla.cerrar();
      texto.addEventListener('click', ver);
      texto.addEventListener('keydown', (e) => e.key === 'Enter' && ver());
    }

    const cerrar = document.createElement('button');
    cerrar.className = 'aviso-cerrar';
    cerrar.setAttribute('aria-label', 'Descartar aviso');
    cerrar.innerHTML = ICONOS.cerrar;
    cerrar.addEventListener('click', () => {
      if (estado.ejemplo) {
        estado.avisosEjemplo = estado.avisosEjemplo.filter((x) => x !== a);
        pintar();
      } else {
        window.orilla?.quitarAviso(a.id);
      }
    });

    li.append(icono, texto, cerrar);
    return li;
  }

  // --- Aviso que baja solo en la isla ---
  const TITULOS = { listo: 'Claude terminó', permiso: 'Claude necesita tu permiso', esperando: 'Claude espera tu respuesta', tiempo: 'Se acabó el tiempo' };
  const MASCOTA = { listo: 'listo', permiso: 'permiso', esperando: 'permiso', tiempo: 'listo' };
  const saltarina = window.Mascota?.crear('listo');
  if (saltarina) $('#toast-mascota').append(saltarina);
  let toastActual = null;
  let toastTimer = null;
  let cola = []; // avisos de otros chats: esperan su turno para no cambiar justo antes del clic

  function mostrarToast(a, ms = 7000) {
    if (toastActual && toastActual.sesion !== a.sesion) {
      cola = [...cola.filter((x) => x.sesion !== a.sesion), a];
      return;
    }
    toastActual = a;
    if (a.tipo !== 'tiempo') window.orilla?.sonar(a.tipo === 'listo' ? 'listo' : 'pregunta'); // el temporizador trae el suyo
    $('#toast-titulo').textContent = TITULOS[a.tipo] ?? a.titulo;
    $('#toast-detalle').textContent = [a.proyecto, a.detalle].filter(Boolean).join(' · '); // texto plano
    window.Mascota?.fijar(saltarina, MASCOTA[a.tipo]);
    $('#toast-responder').hidden = !(a.tipo === 'listo' && window.__chats?.puede(a.sesion));
    body.classList.add('con-toast');
    $('#toast-boton').tabIndex = 0;
    window.__isla.mostrarUnRato(ms);
    clearTimeout(toastTimer);
    toastTimer = setTimeout(retirarToast, ms);
  }
  // Con el mouse encima se queda, para alcanzar a leerlo.
  function retirarToast() {
    if (toastActual && window.Raton.cerca()) {
      toastTimer = setTimeout(retirarToast, 600);
      return;
    }
    cerrarToast();
    if (!siguienteToast()) window.__isla.ocultar();
  }
  // El próximo de la cola que siga pendiente.
  function siguienteToast() {
    if (body.classList.contains('abierto')) cola = []; // el panel ya los muestra todos
    let a;
    do a = cola.shift(); while (a?.id && !estado.real.avisos.some((x) => x.id === a.id));
    if (a) mostrarToast(a);
    return !!a;
  }
  function cerrarToast() {
    clearTimeout(toastTimer);
    toastActual = null;
    body.classList.remove('con-toast');
    $('#toast-boton').tabIndex = -1;
  }
  $('#toast-boton').addEventListener('click', async () => {
    const a = toastActual;
    cerrarToast();
    // Lleva a la app donde corre Claude; si no se sabe cuál, muestra el panel.
    if (a?.id && (await window.orilla?.verAviso(a.id))) {
      if (!siguienteToast()) window.__isla.ocultar();
    } else window.__isla.abrirPanel(a?.pagina ?? 'claude');
  });

  $('#toast-responder').addEventListener('click', () => {
    const a = toastActual;
    cerrarToast();
    window.__isla.abrirPanel('claude');
    window.__chats.escribirA(a?.sesion);
  });
  window.addEventListener('chats', () => {
    if (toastActual?.tipo === 'listo') $('#toast-responder').hidden = !window.__chats.puede(toastActual.sesion);
    pintar();
  });

  function pintar() {
    const avisos = avisosVisibles();
    // Los de un chat que ya está en la lista no se repiten.
    lista.replaceChildren(...avisos.filter((a) => !window.__chats?.tiene(a.sesion)).map(itemAviso));
    const hay = avisos.length > 0;
    $('#claude-vacio').hidden = hay || !!window.__chats?.hay();
    $('#claude-limpiar').hidden = !hay;
    $('#claude-configurar').hidden = estado.sesion && estado.conectado;
    $('#claude-configurar').textContent = estado.sesion ? 'Activar avisos' : 'Conectar en Configuración';
    $('#claude-vacio-texto').textContent = !estado.sesion
      ? 'Conecta tu cuenta de Claude en Configuración para hacerle preguntas desde aquí.'
      : estado.conectado
        ? 'Aquí llegarán los avisos de Claude Code: cuando termine una tarea, necesite tu permiso o espere tu respuesta.'
        : 'Ya puedes preguntarle a Claude. Si activas los avisos, también te contaré cuando Claude Code termine o te necesite.';
    body.classList.toggle('con-avisos', hay || charla.nueva);
    body.classList.toggle('con-respuesta', charla.visible);
    body.classList.toggle('trabajando', estado.mostrarTrabajando && (trabajando() || charla.pensando));
    chip.textContent = estado.ejemplo ? 'Ejemplo' : estado.sesion || estado.conectado ? 'Conectado' : 'Sin conectar';
    chip.classList.toggle('activo', estado.ejemplo || estado.sesion || estado.conectado);
  }

  // Solo para las capturas de `npm run captura`.
  function ejemplo(activar) {
    const ahora = Date.now();
    estado.ejemplo = activar;
    estado.avisosEjemplo = activar
      ? [
          { tipo: 'permiso', titulo: 'Claude necesita tu permiso', detalle: 'Quiere ejecutar npm install', proyecto: 'orilla-escritorio', fecha: ahora - 60e3 },
          { tipo: 'listo', titulo: 'Tarea terminada', detalle: 'Agregó el menú de Inicio a la barra', proyecto: 'orilla-escritorio', fecha: ahora - 12 * 60e3 },
          { tipo: 'esperando', titulo: 'Esperando tu respuesta', detalle: '¿Qué color prefieres para el acento?', proyecto: 'mi-portafolio', fecha: ahora - 65 * 60e3 }
        ]
      : [];
    pintar();
  }

  $('#claude-configurar').addEventListener('click', () => window.orilla?.abrirAjustes('claude'));
  $('#claude-limpiar').addEventListener('click', () => {
    if (estado.ejemplo) ejemplo(false);
    else window.orilla?.limpiarAvisos();
  });
  $('#claude-pregunta').addEventListener('submit', (e) => {
    e.preventDefault();
    const texto = $('#claude-input').value.trim();
    if (!texto) return;
    if (window.__chats.destino()) window.__chats.enviar(texto);
    else preguntar(texto);
  });

  // --- Preguntas rápidas ---
  const textoRespuesta = $('#respuesta-texto');
  function pintarCharla({ pregunta, texto, motivo }) {
    $('#claude-respuesta').hidden = !charla.visible;
    if (pregunta != null) $('#respuesta-pregunta').textContent = pregunta;
    if (texto != null) textoRespuesta.textContent = texto; // siempre texto plano
    $('#respuesta-detener').hidden = !charla.pensando;
    $('#respuesta-sesion').hidden = motivo !== 'sesion';
    $('#respuesta-copiar').hidden = charla.pensando || !!motivo;
    pintar();
  }

  async function preguntar(pregunta) {
    const turno = (charla.turno = {});
    charla.pensando = true;
    charla.visible = true;
    charla.nueva = false;
    $('#claude-input').value = '';
    pintarCharla({ pregunta, texto: 'Pensando…' });
    const r = await window.orilla?.preguntar(pregunta, charla.historial, window.__contexto?.texto());
    if (turno !== charla.turno) return; // ya hay otra pregunta o se cerró
    charla.pensando = false;
    if (r?.ok) charla.historial = [...charla.historial, { pregunta, respuesta: r.texto }].slice(-3);
    // Si no se llegó a la respuesta, la pregunta vuelve al cuadro para no reescribirla.
    else if (r?.motivo !== 'cancelada') $('#claude-input').value ||= pregunta;
    // Con el panel cerrado, la píldora baja para avisar que ya respondió.
    if (r?.ok && !body.classList.contains('abierto')) {
      charla.nueva = true;
      mostrarToast({ tipo: 'listo', proyecto: '', detalle: r.texto });
    }
    const texto = r?.motivo === 'cancelada' ? r.texto || 'Pregunta detenida.' : r?.texto;
    pintarCharla({ texto: texto || 'Claude no respondió. Inténtalo de nuevo.', motivo: r?.ok ? undefined : r?.motivo ?? 'error' });
  }

  window.orilla?.alResponder((texto) => {
    if (!charla.pensando) return;
    const abajo = textoRespuesta.scrollHeight - textoRespuesta.scrollTop - textoRespuesta.clientHeight < 24;
    textoRespuesta.textContent = texto;
    if (abajo) textoRespuesta.scrollTop = textoRespuesta.scrollHeight;
  });
  $('#respuesta-detener').addEventListener('click', () => window.orilla?.cancelarPregunta());
  $('#respuesta-sesion').addEventListener('click', () => {
    // Ahí se ve en qué va y, si hace falta, se pega el código.
    window.orilla?.abrirAjustes('claude');
    window.orilla?.iniciarSesion();
  });
  $('#respuesta-copiar').addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(textoRespuesta.textContent);
      avisar('Respuesta copiada.');
    } catch {
      avisar('No se pudo copiar. Selecciona el texto y usa Ctrl+C.');
    }
  });
  function cerrarCharla() {
    if (charla.pensando) window.orilla?.cancelarPregunta();
    Object.assign(charla, { turno: null, pensando: false, visible: false, nueva: false, historial: [] });
    pintarCharla({ texto: '' });
  }
  $('#respuesta-cerrar').addEventListener('click', () => {
    cerrarCharla();
    window.__contexto?.quitar();
  });
  // Al abrir el panel, la respuesta nueva ya se vio.
  window.addEventListener('isla-abierta', () => {
    if (!charla.nueva) return;
    charla.nueva = false;
    pintar();
  });

  // --- Datos reales ---
  async function revisarConexion() {
    const h = await window.orilla?.hooksEstado();
    estado.conectado = !!h?.instalado;
    pintar();
    if (estado.sesion) return;
    estado.sesion = !!(await window.orilla?.sesion())?.iniciada;
    pintar();
  }
  window.orilla?.avisos().then((r) => {
    if (r) estado.real = r;
    pintar();
  });
  window.orilla?.alAvisos((r, nuevo) => {
    estado.real = r;
    if (nuevo || r.trabajando.length) estado.ejemplo = false;
    pintar();
    // Ya se respondió en Claude: el aviso no hace falta.
    if (toastActual?.id && !r.avisos.some((x) => x.id === toastActual.id)) {
      cerrarToast();
      if (!siguienteToast() && !nuevo) window.__isla.ocultar();
    }
    if (nuevo && !body.classList.contains('abierto')) mostrarToast(r.avisos[0]);
  });
  const aplicarConfig = (c) => {
    if (c) estado.mostrarTrabajando = c.mostrarTrabajando;
    revisarConexion();
  };
  window.orilla?.config().then(aplicarConfig);
  window.orilla?.alConfig(aplicarConfig);

  // Refresca los "hace N min".
  setInterval(pintar, 30000);

  pintar();
  window.__claude = {
    ejemplo,
    toast: mostrarToast,
    preguntar,
    cerrarCharla,
    avisar,
    toastEjemplo: (si) => (si ? mostrarToast({ tipo: 'listo', proyecto: 'mi-proyecto', detalle: 'Agregué el formulario de contacto y pasaron todas las pruebas.' }) : cerrarToast()),
    charla: (visible) => {
      Object.assign(charla, { visible, pensando: false });
      pintarCharla({ pregunta: '¿Qué es un hook en Claude Code?', texto: 'Es un comando que Claude Code ejecuta solo cuando pasa algo: al terminar una tarea, al pedir permiso o al recibir un mensaje tuyo.\n\nOrilla los usa para saber cuándo mostrarte un aviso.' });
    }
  };
})();
