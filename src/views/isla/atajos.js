// Atajos de teclado en la isla: abren el panel solo con lo que se pidió.
// También maneja el texto copiado que acompaña a la pregunta.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const body = document.body;
  const input = $('#claude-input');
  let texto = ''; // texto copiado: se envía solo si el usuario pregunta algo

  function fijarTexto(r) {
    texto = r?.texto ?? '';
    $('#contexto').hidden = !texto;
    $('#contexto-acciones').hidden = !texto;
    if (!texto) return;
    const n = r.total.toLocaleString('es-CL');
    $('#contexto-titulo').textContent = r.total > texto.length
      ? `Texto copiado · solo los primeros ${texto.length.toLocaleString('es-CL')} de ${n} caracteres`
      : `Texto copiado · ${n} ${r.total === 1 ? 'carácter' : 'caracteres'}`;
    $('#contexto-vista').textContent = texto.slice(0, 300); // siempre texto plano
  }
  $('#contexto-quitar').addEventListener('click', () => {
    fijarTexto(null);
    input.focus();
  });
  for (const b of document.querySelectorAll('#contexto-acciones [data-pide]')) {
    b.addEventListener('click', () => {
      window.__claude.preguntar(b.dataset.pide);
      input.focus();
    });
  }

  const MOTIVOS = {
    vacio: 'No hay texto copiado. Copia algo con Ctrl+C y vuelve a intentarlo.',
    privado: 'Lo copiado está marcado como privado (por ejemplo, una contraseña), así que Orilla no lo lee.'
  };

  const ABRIR = {
    preguntar() {
      window.__isla.abrirPanel('claude', { rapido: true });
      window.__claude.avisar('');
      window.__chats.escribirA(null);
      fijarTexto(null);
      input.focus();
    },
    copiado(r) {
      window.__isla.abrirPanel('claude', { rapido: true });
      window.__chats.escribirA(null);
      // Texto distinto: es otro tema, no sigue la conversación anterior.
      if (r.texto !== texto) window.__claude.cerrarCharla();
      fijarTexto(r);
      window.__claude.avisar(r.texto ? '' : MOTIVOS[r.motivo] ?? MOTIVOS.vacio);
      input.focus();
    },
    proyecto() {
      window.__isla.abrirPanel('proyectos');
      window.__proyectos.abrir();
    },
    // Tocando la hora en la barra de abajo
    calendario() {
      window.__isla.abrirPanel('calendario');
    }
  };

  let ultima = null;
  window.orilla?.alAtajo((accion, datos) => {
    if (!Object.hasOwn(ABRIR, accion)) return;
    // El mismo atajo otra vez cierra, salvo que ahora haya otro texto copiado.
    const otroTexto = accion === 'copiado' && datos?.texto && datos.texto !== texto;
    if (body.classList.contains('abierto') && ultima === accion && !otroTexto) return window.__isla.volver();
    ABRIR[accion](datos);
    ultima = accion; // después: cambiar de página la borra
  });
  window.addEventListener('pagina', () => (ultima = null)); // cambió de página a mano

  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && body.classList.contains('abierto')) window.__isla.volver();
  });

  // Muestra el atajo en el cuadro, para que se aprenda solo.
  let teclas = null;
  function pintarPista(c) {
    if (c) teclas = c.atajos?.preguntar;
    if (window.__chats?.destino()) return;
    const t = teclas;
    input.placeholder = t ? `Pregúntale a Claude… (${t.split('+').join(' + ')})` : 'Pregúntale a Claude…';
  }
  window.orilla?.config().then(pintarPista);
  window.orilla?.alConfig(pintarPista);

  window.__contexto = { pista: () => pintarPista(), texto: () => texto, quitar: () => fijarTexto(null), ejemplo: ABRIR };
})();
