// Temporizador de concentración. El tiempo lo lleva el proceso principal
// (servicios/temporizador.js); aquí solo se muestra y se manda.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const body = document.body;
  let t = { estado: 'quieto', duracion: 25 * 60e3, fin: 0, resta: 0 };

  const queda = () => (t.estado === 'corriendo' ? Math.max(0, t.fin - Date.now()) : t.estado === 'pausado' ? t.resta : t.duracion);
  function texto(ms) {
    const s = Math.ceil(ms / 1000);
    return `${String(Math.floor(s / 60)).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`;
  }

  function pintar() {
    const activo = t.estado !== 'quieto';
    body.classList.toggle('con-tiempo', activo);
    body.classList.toggle('tiempo-pausado', t.estado === 'pausado');
    $('#tiempo-cuenta').textContent = texto(queda());
    $('#tiempo-fin').textContent = t.estado === 'corriendo'
      ? `termina a las ${new Date(t.fin).toLocaleTimeString('es-CL', { hour: '2-digit', minute: '2-digit', hour12: false })}`
      : t.estado === 'pausado' ? 'en pausa' : 'Concéntrate un rato';
    $('#tiempo-boton').textContent = { quieto: 'Empezar', corriendo: 'Pausar', pausado: 'Seguir' }[t.estado];
    $('#tiempo-reiniciar').hidden = !activo;
    for (const b of document.querySelectorAll('[data-minutos]')) {
      b.disabled = activo;
      b.setAttribute('aria-pressed', String(Number(b.dataset.minutos) * 60e3 === t.duracion));
    }
    window.__isla.actualizarReloj();
  }

  const mandar = async (accion, minutos) => {
    const r = await window.orilla?.temporizador.hacer(accion, minutos);
    if (r) t = r;
    pintar();
  };
  $('#tiempo-boton').addEventListener('click', () => mandar({ quieto: 'empezar', corriendo: 'pausar', pausado: 'seguir' }[t.estado]));
  $('#tiempo-reiniciar').addEventListener('click', () => mandar('reiniciar'));
  for (const b of document.querySelectorAll('[data-minutos]')) b.addEventListener('click', () => mandar('elegir', Number(b.dataset.minutos)));

  // Dos notas suaves.
  function campana() {
    const audio = new AudioContext();
    [[659, 0], [880, .18]].forEach(([nota, cuando]) => {
      const o = audio.createOscillator();
      const g = audio.createGain();
      const i = audio.currentTime + cuando;
      o.frequency.value = nota;
      g.gain.setValueAtTime(0, i);
      g.gain.linearRampToValueAtTime(.12, i + .02);
      g.gain.exponentialRampToValueAtTime(.001, i + .9);
      o.connect(g).connect(audio.destination);
      o.start(i);
      o.stop(i + 1);
    });
    setTimeout(() => audio.close(), 1500);
  }

  function alTerminar({ minutos, tareas }) {
    const claude = tareas ? ` Mientras tanto, Claude terminó ${tareas === 1 ? 'una tarea' : `${tareas} tareas`}.` : '';
    campana();
    if (body.classList.contains('abierto')) window.__paginas.ir('calendario', { sentido: 1 });
    else window.__claude.toast({ tipo: 'tiempo', detalle: `Pasaron ${minutos} minutos.${claude}`, pagina: tareas ? 'claude' : 'calendario' }, 10000);
  }

  window.orilla?.alTemporizador((estado, termino) => {
    t = estado;
    pintar();
    if (termino) alTerminar(termino);
  });
  window.orilla?.temporizador.estado().then((r) => {
    if (r) t = r;
    pintar();
  });
  setInterval(() => t.estado === 'corriendo' && body.classList.contains('visible') && pintar(), 500);

  // Para la píldora: la cuenta mientras hay tiempo corriendo, o null.
  window.__temporizador = { campana, restante: () => (t.estado === 'quieto' ? null : texto(queda())) };
  pintar();
})();
