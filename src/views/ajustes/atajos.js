// Sección Atajos: cambiar, quitar y restablecer las combinaciones de teclas.
(() => {
  const NOMBRES = {
    preguntar: ['Preguntarle a Claude', 'Abre el cuadro de pregunta desde cualquier app'],
    copiado: ['Preguntar sobre lo copiado', 'Explicar, resumir, corregir o traducir el texto que copiaste'],
    proyecto: ['Abrir Claude Code en un proyecto', 'Elige entre tus proyectos recientes'],
    notificaciones: ['Ver notificaciones', 'Abre el panel de la derecha; otra vez lo cierra'],
    anotar: ['Anotar una tarea', 'Escribes, Enter y listo. Entiende fechas como “mañana a las 18:00”'],
    pendientes: ['Ver tus pendientes', 'Abre el panel de tareas y notas; otra vez lo cierra'],
    calendario: ['Ver el calendario', 'El mes con tus tareas; otra vez lo cierra'],
    voz: ['Hablarle a Orilla', 'Pide algo en voz alta. El micrófono solo se abre al usarlo y tu voz no sale del equipo']
  };
  const NUMPAD_NO = /^Numpad/;
  const ESPECIALES = { Space: 'Space', ArrowUp: 'Up', ArrowDown: 'Down', ArrowLeft: 'Left', ArrowRight: 'Right', Home: 'Home', End: 'End', PageUp: 'PageUp', PageDown: 'PageDown', Insert: 'Insert' };
  const EN_ESPANOL = { Space: 'Espacio', Up: '↑', Down: '↓', Left: '←', Right: '→', Super: 'Windows', Shift: 'Mayús', Home: 'Inicio', End: 'Fin', PageUp: 'Re Pág', PageDown: 'Av Pág', Insert: 'Insert' };

  const cont = document.querySelector('#atajos-lista');
  const error = document.querySelector('#atajos-error');
  let atajos = [];
  let grabando = null; // id de la acción que espera teclas

  const partes = (teclas) => teclas.split('+').map((t) => EN_ESPANOL[t] ?? t);

  function pintar() {
    cont.replaceChildren(...atajos.map((a) => {
      const fila = document.createElement('div');
      fila.className = 'fila';
      const texto = document.createElement('span');
      const titulo = document.createElement('b');
      const detalle = document.createElement('small');
      titulo.textContent = NOMBRES[a.id][0];
      const ocupado = a.teclas && !a.activo && !grabando;
      detalle.textContent = ocupado ? 'Otra app está usando estas teclas. Elige otras.' : NOMBRES[a.id][1];
      detalle.classList.toggle('ocupado', !!ocupado);
      texto.append(titulo, detalle);

      const boton = document.createElement('button');
      boton.className = 'teclas';
      boton.dataset.id = a.id;
      if (grabando === a.id) {
        boton.classList.add('grabando');
        boton.textContent = 'Presiona las teclas…';
      } else if (a.teclas) {
        boton.append(...partes(a.teclas).map((t) => {
          const k = document.createElement('kbd');
          k.textContent = t;
          return k;
        }));
        boton.setAttribute('aria-label', `${NOMBRES[a.id][0]}: ${partes(a.teclas).join(' más ')}. Cambiar`);
      } else {
        boton.textContent = 'Sin atajo';
      }
      boton.addEventListener('click', () => (grabando === a.id ? soltar() : grabar(a.id)));
      fila.append(texto, boton);
      return fila;
    }));
    document.querySelector('#atajos-ayuda').textContent = grabando
      ? 'Escape cancela. Retroceso deja la acción sin atajo.'
      : 'Toca una combinación para cambiarla.';
  }

  const mensaje = (t = '') => {
    error.textContent = t;
    error.hidden = !t;
  };

  async function grabar(id) {
    grabando = id;
    mensaje();
    await window.orilla?.pausarAtajos(true); // para poder presionar los actuales
    pintar();
    cont.querySelector(`[data-id="${id}"]`)?.focus();
  }
  async function soltar() {
    if (!grabando) return;
    const id = grabando;
    grabando = null;
    atajos = (await window.orilla?.pausarAtajos(false)) ?? atajos;
    pintar();
    cont.querySelector(`[data-id="${id}"]`)?.focus();
  }

  function leerTeclas(e) {
    let tecla = null;
    if (/^Key[A-Z]$/.test(e.code)) tecla = e.code.slice(3);
    else if (/^Digit\d$/.test(e.code)) tecla = e.code.slice(5);
    else if (/^F\d{1,2}$/.test(e.code)) tecla = e.code;
    else if (!NUMPAD_NO.test(e.code)) tecla = ESPECIALES[e.code] ?? null;
    if (!tecla) return null; // todavía solo Ctrl, Alt, Mayús…
    return [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.metaKey && 'Super', tecla].filter(Boolean).join('+');
  }

  async function guardar(teclas) {
    const id = grabando;
    const r = await window.orilla?.fijarAtajo(id, teclas);
    if (r?.ok) mensaje();
    else mensaje(r?.texto ?? 'No se pudo cambiar el atajo.');
    if (r?.ok) await soltar();
  }

  // Antes que nadie: Escape aquí cancela, no cierra la ventana.
  window.addEventListener('keydown', (e) => {
    if (!grabando) return;
    if (e.key === 'Tab') return void soltar();
    e.preventDefault();
    e.stopImmediatePropagation();
    if (e.repeat) return;
    if (e.key === 'Escape') return void soltar();
    if (e.key === 'Backspace' && !e.ctrlKey && !e.altKey) return void guardar('');
    const teclas = leerTeclas(e);
    if (teclas) guardar(teclas);
  }, true);
  window.addEventListener('blur', soltar);

  document.querySelector('#atajos-restablecer').addEventListener('click', async () => {
    await soltar();
    mensaje();
    atajos = (await window.orilla?.restablecerAtajos()) ?? atajos;
    pintar();
  });

  async function leer() {
    if (grabando) return;
    atajos = (await window.orilla?.atajos()) ?? Object.keys(NOMBRES).map((id) => ({ id, teclas: '', activo: false }));
    pintar();
  }
  window.orilla?.alConfig(leer);
  leer();
})();
