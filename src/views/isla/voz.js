// Voz en la isla: se aprieta el atajo, se habla y al callar se hace lo pedido.
// Estados: null | 'oyendo' | 'pensando' | 'hecho' | 'duda' | 'aviso' | 'dictando'
(() => {
  const $ = (sel) => document.querySelector(sel);
  const body = document.body;
  const titulo = $('#voz-titulo');
  const detalle = $('#voz-detalle');
  const accion = $('#voz-accion');
  const campo = $('#voz-texto');
  const barras = [...document.querySelectorAll('#voz-onda i')];
  const EJEMPLOS = ['«anota comprar pan mañana a las seis»', '«abre Spotify»', '«pregúntale a Claude qué es una API»', '«qué tengo para hoy»', '«pon un temporizador de quince minutos»', '«volumen al cincuenta»', '«siguiente canción»'];
  let paso = null;
  let reloj = null;
  let turno = 0;
  let ejemplo = 0;
  let propuesto = ''; // lo que se entendió, antes de corregirlo

  function fijar(nuevo, { t = '', d = '', boton = '', alTocar = null } = {}) {
    clearTimeout(reloj);
    paso = nuevo;
    titulo.textContent = t; // siempre texto plano
    detalle.textContent = d;
    accion.hidden = !boton;
    accion.textContent = boton;
    accion.onclick = alTocar;
    $('#voz').dataset.paso = nuevo ?? '';
    $('#voz-duda').hidden = $('#voz-botones').hidden = nuevo !== 'duda';
    if (nuevo !== 'oyendo') onda(0);
  }
  function abrir() {
    if (body.classList.contains('abierto')) window.__isla.cerrar();
    body.classList.add('con-voz');
    $('#voz').inert = false;
    window.__isla.sostener('voz', true);
  }
  function cerrar({ foco = false } = {}) {
    if (!body.classList.contains('con-voz')) return;
    turno++;
    clearTimeout(reloj);
    if (paso === 'oyendo') window.orilla?.voz.cancelar();
    paso = null;
    body.classList.remove('con-voz');
    $('#voz').inert = true;
    window.__isla.sostener('voz', false);
    if (foco) window.orilla?.devolverFoco();
  }
  // Se despide sola; con el mouse encima, espera.
  function despedir(ms) {
    reloj = setTimeout(() => (window.Raton.cerca() ? despedir(800) : cerrar()), ms);
  }

  // La onda sigue la voz: las barras del medio se mueven más.
  const PESO = [0.45, 0.8, 1, 0.8, 0.45];
  function onda(nivel) {
    const v = Math.min(1, nivel / 60);
    barras.forEach((b, i) => { b.style.transform = `scaleY(${(0.22 + v * PESO[i] * 0.78 * (0.75 + Math.random() * 0.25)).toFixed(2)})`; });
  }

  // --- Escuchar ---
  async function escuchar() {
    abrir();
    const mio = ++turno;
    window.orilla?.sonar('abrir');
    fijar('oyendo', { t: 'Te escucho…', d: `Di ${EJEMPLOS[ejemplo++ % EJEMPLOS.length]}`, boton: 'Cancelar', alTocar: () => cerrar({ foco: true }) });
    const r = (await window.orilla?.voz.escuchar()) ?? { falta: 'ayudante' };
    if (mio !== turno || r.cancelado) return;
    if (r.falta) return faltar(r.falta);
    if (r.vacio) return avisar('No te escuché', 'Vuelve a apretar el atajo y habla cerca del micrófono.');
    await cumplir(r.orden, mio);
  }

  async function cumplir(orden, mio) {
    if (orden.accion === 'nada') return cerrar({ foco: true });
    if (orden.accion === 'duda') return dudar(orden);
    if (orden.accion === 'claude') return aClaude(orden.texto, orden.segura);
    fijar('pensando', { t: 'Un momento…' });
    const r = (await window.orilla?.voz.hacer(orden)) ?? {};
    if (mio !== turno) return;
    if (r.error) return avisar(r.error, r.detalle);
    if (r.pagina) {
      cerrar();
      window.__isla.abrirPanel(r.pagina);
      if (r.pagina === 'proyectos') window.__proyectos.abrir();
      return;
    }
    if (r.afuera && !r.titulo) return cerrar();
    window.orilla?.sonar(r.tarea ? 'anotado' : 'hecha');
    if (r.tarea) {
      fijar('hecho', { t: r.titulo, d: ['Anotado', window.Cuando.completa(r.tarea)].filter(Boolean).join(' · '), boton: 'Deshacer', alTocar: () => deshacer(r.tarea) });
    } else fijar('hecho', { t: r.titulo });
    if (!r.afuera) window.orilla?.devolverFoco();
    despedir(r.tarea ? 4500 : 1500);
  }
  async function deshacer(tarea) {
    await window.orilla?.tareas.quitar('tareas', tarea.id);
    window.orilla?.sonar('deshacer');
    fijar('hecho', { t: 'No se anotó' });
    despedir(1200);
  }

  // La pregunta parte sola; si no se oyó bien, queda en el cuadro para revisarla.
  function aClaude(texto, segura) {
    cerrar();
    window.__isla.abrirPanel('claude', { rapido: true });
    window.__chats.escribirA(null);
    window.__contexto.quitar();
    if (segura) return window.__claude.preguntar(texto);
    const cuadro = $('#claude-input');
    cuadro.value = texto;
    cuadro.focus();
    window.__claude.avisar('Revisa si te entendí bien y presiona Enter.');
  }

  // --- No quedó claro: la persona elige ---
  function dudar({ texto, quizas }) {
    fijar('duda', { t: '¿Qué hago con esto?', d: 'Puedes corregirlo antes de elegir.', boton: 'Repetir', alTocar: escuchar });
    window.orilla?.sonar('pregunta');
    campo.value = propuesto = texto;
    const abrirla = $('#voz-abrir');
    abrirla.hidden = !quizas;
    $('#voz-a-claude').className = quizas ? 'boton-suave' : 'boton-fuerte';
    abrirla.textContent = quizas ? `Abrir ${quizas.nombre}` : '';
    abrirla.onclick = () => cumplir({ accion: 'app', app: quizas }, turno);
    window.orilla?.enfocar();
    campo.focus();
  }
  const conTexto = (fn) => () => campo.value.trim() && fn(campo.value.trim());
  $('#voz-a-claude').addEventListener('click', conTexto((t) => aClaude(t, true)));
  $('#voz-anotar').addEventListener('click', conTexto((texto) => cumplir({ accion: 'tarea', texto }, turno)));
  // Enter: si se corrigió, se entiende de nuevo; si no, el botón principal.
  $('#voz-duda').addEventListener('submit', async (e) => {
    e.preventDefault();
    const texto = campo.value.trim();
    const mio = turno;
    if (!texto) return;
    if (texto === propuesto) return $('#voz-botones .boton-fuerte:not([hidden])').click();
    const orden = await window.orilla?.voz.entender(texto);
    if (mio !== turno) return;
    if (!orden || orden.accion === 'duda') aClaude(texto, true);
    else cumplir(orden, mio);
  });

  // --- Avisos ---
  function avisar(t, d = '', boton, alTocar) {
    fijar('aviso', { t, d, boton: boton ?? 'Repetir', alTocar: alTocar ?? escuchar });
    despedir(6000);
  }
  function faltar(que) {
    const irA = (cual) => () => {
      cerrar();
      window.orilla?.abrirAjustesWindows(cual);
    };
    if (que === 'microfono') avisar('No se pudo usar el micrófono', 'Revisa que esté conectado y permitido en Windows.', 'Revisar', irA('microfono'));
    else if (que === 'idioma') avisar('Falta la voz en español', 'Agrega el reconocimiento de voz en español en Windows.', 'Agregar', irA('voz'));
    else avisar('No se pudo escuchar', 'Inténtalo de nuevo en un momento.');
  }

  // --- Dictar en el cuadro de Claude ---
  const mic = $('#claude-dictar');
  const cuadro = $('#claude-input');
  let dictando = null; // lo que ya estaba escrito
  const unir = (a, b) => [a.trimEnd(), b].filter(Boolean).join(' ');
  function finDictado() {
    dictando = null;
    mic.setAttribute('aria-pressed', 'false');
    mic.style.removeProperty('--nivel');
  }
  mic.addEventListener('click', async () => {
    if (dictando !== null) return window.orilla?.voz.terminar();
    dictando = cuadro.value;
    const antes = dictando;
    mic.setAttribute('aria-pressed', 'true');
    window.__claude.avisar('Te escucho…');
    cuadro.focus();
    const r = (await window.orilla?.voz.dictar()) ?? { falta: 'ayudante' };
    if (r.cancelado) return cuadro.value === antes ? undefined : (cuadro.value = antes);
    finDictado();
    if (r.falta) {
      cuadro.value = antes;
      return window.__claude.avisar(r.falta === 'microfono' ? 'No se pudo usar el micrófono. Revísalo en Windows.' : r.falta === 'idioma' ? 'Falta el reconocimiento de voz en español en Windows.' : 'No se pudo escuchar. Inténtalo de nuevo.');
    }
    cuadro.value = unir(antes, r.texto);
    window.__claude.avisar(r.texto ? '' : 'No te escuché. Inténtalo de nuevo.');
    cuadro.focus();
  });
  const cortarDictado = () => {
    if (dictando === null) return;
    finDictado();
    window.orilla?.voz.cancelar();
  };

  window.orilla?.alVoz(({ nivel, texto }) => {
    if (dictando !== null) {
      if (texto) cuadro.value = unir(dictando, texto);
      if (nivel !== undefined) mic.style.setProperty('--nivel', Math.min(1, nivel / 60).toFixed(2));
      return;
    }
    if (paso !== 'oyendo') return;
    if (nivel !== undefined) onda(nivel);
    if (!texto) return;
    titulo.textContent = texto;
    detalle.textContent = 'Cuando te calles, lo hago.';
  });

  window.orilla?.alAtajo((cual) => {
    if (cual !== 'voz') return cerrar();
    cortarDictado();
    if (paso === 'oyendo') window.orilla?.voz.terminar(); // ya terminé de hablar
    else if (paso !== 'pensando') escuchar();
  });
  document.addEventListener('keydown', (e) => e.key === 'Escape' && body.classList.contains('con-voz') && cerrar({ foco: true }));
  window.orilla?.alSalir(() => {
    cortarDictado();
    if (['oyendo', 'duda'].includes(paso)) cerrar();
  });
  window.addEventListener('isla-abierta', () => cerrar());
  onda(0);
})();
