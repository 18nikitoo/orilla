// Chats de Claude Code desde la isla: responder lo que piden y escribirles.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const body = document.body;
  const caja = $('#solicitud');
  const otra = $('#solicitud-otra');
  const input = $('#claude-input');
  const DURA = 45e3; // a la vista sin tocarla; después queda en la lista
  const ARMAR = 700; // ms: que aparezca justo bajo el mouse no cuenta como un clic
  let estado = { chats: [], pedidos: [] };
  let actual = null; // solicitud a la vista
  let respuestas = []; // de una pregunta con varias partes
  let marcadas = new Set();
  let destino = null; // sesión a la que se escribe
  let listaDesde = 0;
  let reloj = null;
  const vistas = new Set(); // ya se mostraron solas
  const aptas = new Set(); // pueden mostrarse solas (con Claude al frente, primero se deja responder ahí)
  let vigia = null;

  // Los textos vienen de Claude Code: siempre como texto plano.
  function crear(etiqueta, clase, texto) {
    const el = document.createElement(etiqueta);
    if (clase) el.className = clase;
    if (texto != null) el.textContent = texto;
    return el;
  }

  // --- Solicitudes ---
  function armar() {
    listaDesde = performance.now() + ARMAR;
    caja.classList.add('armando');
    setTimeout(() => performance.now() >= listaDesde - 5 && caja.classList.remove('armando'), ARMAR);
  }
  const armada = () => performance.now() >= listaDesde;

  function mostrar(p, { solo = false } = {}) {
    if (actual?.id !== p.id) {
      respuestas = [];
      marcadas = new Set();
      otra.value = '';
    }
    actual = p;
    vistas.add(p.id);
    pintarSolicitud();
    armar();
    body.classList.add('con-solicitud');
    caja.inert = false;
    window.__isla.sostener('solicitud', true);
    if (solo) window.orilla?.sonar('pregunta');
    clearTimeout(reloj);
    reloj = setTimeout(plegar, DURA);
    // Si la persona pasa a Claude, va a responder ahí: se guarda.
    clearInterval(vigia);
    let antes = true;
    vigia = setInterval(async () => {
      const ahora = !!(await window.orilla?.chats.alFrente());
      if (ahora && !antes && actual?.id === p.id && !window.Raton.cerca()) guardar();
      antes = ahora;
    }, 2000);
  }
  // La guarda sin responder: sigue en la lista de chats.
  function guardar() {
    clearTimeout(reloj);
    clearInterval(vigia);
    actual = null;
    body.classList.remove('con-solicitud');
    caja.inert = true;
    window.__isla.sostener('solicitud', false);
  }
  function plegar() {
    const escribiendo = document.hasFocus() && document.activeElement === otra && otra.value;
    if (window.Raton.cerca() || escribiendo) reloj = setTimeout(plegar, 1500);
    else guardar();
  }

  function pintarSolicitud() {
    const p = actual;
    const esPregunta = p.tipo === 'pregunta' && p.puede;
    const parte = esPregunta ? p.preguntas[respuestas.length] : null;
    const cuantas = estado.pedidos.length;
    $('#solicitud-titulo').textContent = p.titulo_chat;
    $('#solicitud-detalle').textContent = [p.titulo, p.nota, cuantas > 1 && `hay ${cuantas} esperando`].filter(Boolean).join(' · ');
    $('#solicitud-contenido').hidden = !p.contenido;
    $('#solicitud-contenido').textContent = p.contenido;
    $('#solicitud-contenido').scrollTop = 0;
    $('#solicitud-largo').hidden = p.puede || p.tipo === 'plan';
    $('#solicitud-pregunta').hidden = !parte;
    $('#solicitud-pregunta').textContent = parte ? (p.preguntas.length > 1 ? `${respuestas.length + 1} de ${p.preguntas.length}. ` : '') + parte.pregunta : '';
    $('#solicitud-opciones').hidden = $('#solicitud-otra-forma').hidden = !parte;
    $('#solicitud-opciones').replaceChildren(...(parte?.opciones ?? []).map((o) => {
      const b = crear('button', 'opcion', o.nombre);
      b.setAttribute('role', parte.varias ? 'checkbox' : 'radio');
      b.setAttribute('aria-checked', String(marcadas.has(o.nombre)));
      if (o.detalle) b.append(crear('small', '', o.detalle));
      b.addEventListener('click', () => {
        if (!armada()) return;
        if (!parte.varias) return contestar(o.nombre);
        if (!marcadas.delete(o.nombre)) marcadas.add(o.nombre);
        b.setAttribute('aria-checked', String(marcadas.has(o.nombre)));
      });
      return b;
    }));
    const botones = { permitir: p.tipo === 'permiso' && p.puede, listo: !!parte?.varias, negar: p.tipo === 'permiso', abrir: true };
    for (const b of caja.querySelectorAll('[data-decidir]')) b.hidden = !botones[b.dataset.decidir];
  }

  // Responde una parte de la pregunta y pasa a la siguiente, o envía todo.
  function contestar(texto) {
    respuestas.push(texto);
    marcadas = new Set();
    otra.value = '';
    if (respuestas.length < actual.preguntas.length) {
      pintarSolicitud();
      armar();
    } else decidir({ respuestas });
  }
  async function decidir(decision) {
    const p = actual;
    const ok = await window.orilla?.chats.decidir(p.id, decision);
    if (ok) window.orilla?.sonar(decision.permitir === false ? 'borrar' : 'hecha');
    if (actual?.id !== p.id) return;
    guardar(); // si no se pudo, ya se había respondido en Claude
    siguiente();
  }
  const DECIDIR = {
    permitir: () => decidir({ permitir: true }),
    negar: () => decidir({ permitir: false }),
    listo: () => marcadas.size && contestar([...marcadas].join(', ')),
    abrir: () => {
      window.orilla?.chats.abrir({ id: actual.id });
      guardar();
      window.__isla.cerrar();
    }
  };
  for (const b of caja.querySelectorAll('[data-decidir]')) b.addEventListener('click', () => actual && armada() && DECIDIR[b.dataset.decidir]());
  $('#solicitud-otra-forma').addEventListener('submit', (e) => {
    e.preventDefault();
    if (!actual || !otra.value.trim()) return;
    contestar([...marcadas, otra.value.trim()].join(', '));
  });
  otra.addEventListener('focus', () => window.orilla?.enfocar());
  $('#solicitud-despues').addEventListener('click', guardar);

  // La próxima que todavía no se mostró sola.
  function siguiente() {
    if (actual || body.classList.contains('con-captura')) return;
    const p = estado.pedidos.find((x) => aptas.has(x.id) && !vistas.has(x.id));
    if (p) mostrar(p, { solo: true });
  }
  async function llego(p) {
    if (await window.orilla?.chats.alFrente()) return;
    aptas.add(p.id);
    siguiente();
  }

  // --- Lista ---
  const ESTADOS = { trabajando: 'Trabajando…', pide: 'Espera tu respuesta', listo: 'Listo' };
  function fila(c) {
    const li = crear('li', `chat ${c.estado}${c.sesion === destino ? ' elegido' : ''}`);
    const b = crear('button', 'chat-elegir');
    const detalle = c.enCola ? 'Leerá tu mensaje cuando termine' : c.detalle || ESTADOS[c.estado];
    b.append(crear('i'), crear('b', '', c.titulo), crear('span', '', detalle));
    b.title = c.puede ? 'Escribirle' : 'Abrir en Claude';
    b.addEventListener('click', () => (c.puede ? escribirA(c.sesion === destino ? null : c.sesion) : abrirChat(c)));
    li.append(b);
    const p = estado.pedidos.find((x) => x.sesion === c.sesion);
    const mas = crear('button', 'enlace', p ? 'Responder' : c.enCola ? 'Cancelar' : 'Abrir');
    mas.setAttribute('aria-label', `${mas.textContent}: ${c.titulo}`);
    mas.addEventListener('click', () => (p ? mostrar(p) : c.enCola ? window.orilla?.chats.cancelar(c.sesion) : abrirChat(c)));
    li.append(mas);
    return li;
  }
  async function abrirChat(c) {
    if (await window.orilla?.chats.abrir({ sesion: c.sesion })) window.__isla.cerrar();
  }
  function pintarLista() {
    const lista = $('#chats-lista');
    const arriba = lista.scrollTop;
    lista.replaceChildren(...estado.chats.map(fila));
    lista.scrollTop = arriba;
  }

  // --- Escribir ---
  function escribirA(sesion) {
    const c = estado.chats.find((x) => x.sesion === sesion);
    destino = c?.puede ? sesion : null;
    $('#destino').hidden = !destino;
    $('#destino-nombre').textContent = destino ? c.titulo : '';
    if (destino) input.placeholder = 'Escribe tu mensaje…';
    else window.__contexto?.pista();
    pintarLista();
    if (body.classList.contains('abierto')) input.focus();
  }
  $('#destino-quitar').addEventListener('click', () => escribirA(null));
  async function enviar(texto) {
    const c = estado.chats.find((x) => x.sesion === destino);
    const r = await window.orilla?.chats.escribir(destino, texto);
    if (r !== 'enviado' && r !== 'espera') return window.__claude.avisar('Ese chat ya no está abierto en Claude. Ábrelo y escríbele ahí.');
    window.orilla?.sonar('anotado');
    input.value = '';
    escribirA(null);
    window.__claude.avisar(r === 'enviado' ? `Enviado a ${c.titulo}.` : `${c.titulo} lo leerá cuando termine lo que está haciendo.`);
  }

  // --- Estado ---
  function fijar(e) {
    if (!e) return;
    const nuevos = e.pedidos.filter((p) => !estado.pedidos.some((x) => x.id === p.id));
    // En un pedido, `titulo` es lo que quiere hacer: el nombre del chat va aparte.
    estado = { chats: e.chats, pedidos: e.pedidos.map((p) => ({ ...p, titulo_chat: p.nombre })) };
    if (actual && !estado.pedidos.some((p) => p.id === actual.id)) {
      guardar(); // se respondió en Claude
      siguiente();
    }
    if (destino && !estado.chats.some((c) => c.sesion === destino && c.puede)) escribirA(null);
    pintarLista();
    window.dispatchEvent(new Event('chats'));
    for (const p of estado.pedidos) if (p.sigue) aptas.add(p.id);
    siguiente();
    for (const p of nuevos) llego(estado.pedidos.find((x) => x.id === p.id));
  }
  window.orilla?.alChats(fijar);
  window.orilla?.chats.estado().then(fijar);
  window.addEventListener('isla-abierta', () => actual && guardar());

  window.__chats = {
    destino: () => destino,
    enviar,
    escribirA,
    tiene: (sesion) => estado.chats.some((c) => c.sesion === sesion),
    puede: (sesion) => estado.chats.some((c) => c.sesion === sesion && c.puede),
    hay: () => estado.chats.length > 0
  };
})();
