// Lo que hay en el día elegido: tareas, renovaciones de Claude y anotar algo nuevo.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const lista = $('#agenda-lista');
  const campo = $('#nueva-texto');
  const CHECK = '<i><svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg></i>';
  const { Cuando } = window;
  let tareas = [];
  let renovaciones = []; // [{ fecha, texto, detalle }]
  let dia = null; // ms, inicio del día elegido
  let editando = null; // { id, valor }

  const inicio = (f) => new Date(f).setHours(0, 0, 0, 0);
  const esHoy = () => dia === inicio(Date.now());
  const orden = (t) => (t.conHora === false ? inicio(t.fecha) + 864e5 - 1 : t.fecha);
  const delDia = (f) => tareas.filter((t) => t.fecha != null && inicio(t.fecha) === f).sort((a, b) => !!a.hecha - !!b.hecha || orden(a) - orden(b));

  // Para los puntos del mes.
  const cosasDe = (f) => [
    ...delDia(f).filter((t) => !t.hecha).map(() => ({ tipo: 'tarea' })),
    ...renovaciones.filter((r) => inicio(r.fecha) === f).map(() => ({ tipo: 'claude' })),
    ...delDia(f).filter((t) => t.hecha).map(() => ({ tipo: 'tarea', hecha: true }))
  ];

  // El texto es de la persona: siempre como texto plano.
  function crear(etiqueta, clase, texto) {
    const el = document.createElement(etiqueta);
    if (clase) el.className = clase;
    if (texto != null) el.textContent = texto;
    return el;
  }

  // --- Editar una tarea ---
  async function guardarEdicion() {
    if (!editando) return;
    const { id, valor } = editando;
    editando = null;
    const t = tareas.find((x) => x.id === id);
    if (t && valor.trim() && valor.trim() !== t.texto) await window.orilla?.tareas.cambiar(id, { texto: valor });
    pintar();
  }
  function edicion(t) {
    const caja = crear('div', 'editar');
    const input = crear('input');
    input.type = 'text';
    input.maxLength = 500;
    input.value = editando.valor;
    input.setAttribute('aria-label', 'Editar tarea');
    input.addEventListener('input', () => (editando.valor = input.value));
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') guardarEdicion();
      if (e.key !== 'Escape') return;
      e.stopPropagation(); // cancela la edición, no cierra el calendario
      editando = null;
      pintar();
    });
    const quitar = crear('button', 'enlace', 'Eliminar');
    quitar.addEventListener('click', () => {
      editando = null;
      window.orilla?.tareas.quitar('tareas', t.id);
      ofrecerDeshacer('Tarea eliminada');
    });
    caja.append(input, quitar);
    return caja;
  }

  // --- Filas ---
  function filaTarea(t) {
    const el = crear('article', `cosa${t.hecha ? ' hecha' : ''}`);
    if (editando?.id === t.id) {
      el.classList.add('editando');
      el.append(edicion(t));
      return el;
    }
    const antes = inicio(t.fecha) < dia; // atrasada: se dice de cuándo era
    const hora = crear('small', 'cosa-hora', antes ? Cuando.dia(t.fecha) : t.conHora ? Cuando.hora(t.fecha) : '');
    hora.classList.toggle('tarde', !t.hecha && (antes || (t.conHora && t.fecha < Date.now())));
    const texto = crear('button', 'cosa-texto', t.texto);
    texto.title = t.hecha ? '' : 'Tócala para editarla o arrástrala a otro día';
    texto.addEventListener('click', async () => {
      if (t.hecha || arrastre?.movio) return;
      await guardarEdicion();
      editando = { id: t.id, valor: t.texto };
      pintar();
      lista.querySelector('.editar input')?.focus();
    });
    const casilla = crear('button', 'casilla');
    casilla.innerHTML = CHECK;
    casilla.setAttribute('role', 'checkbox');
    casilla.setAttribute('aria-checked', String(!!t.hecha));
    casilla.setAttribute('aria-label', t.texto);
    casilla.addEventListener('click', () => {
      window.orilla?.sonar(t.hecha ? 'deshacer' : 'hecha');
      window.orilla?.tareas.marcar(t.id, !t.hecha);
    });
    el.append(hora, crear('i', 'raya tarea'), texto, casilla);
    if (!t.hecha) texto.addEventListener('pointerdown', (e) => empezarArrastre(e, t, el));
    return el;
  }
  function filaClaude(r) {
    const el = crear('article', 'cosa');
    const texto = crear('span', 'cosa-texto', r.texto);
    texto.append(crear('small', '', r.detalle));
    el.append(crear('small', 'cosa-hora', Cuando.hora(r.fecha)), crear('i', 'raya claude'), texto);
    return el;
  }

  function pintar() {
    if (dia == null) return;
    const foco = lista.contains(document.activeElement) ? document.activeElement : null;
    const cursor = foco?.matches('.editar input') ? [foco.selectionStart, foco.selectionEnd] : null;
    const nombre = Math.abs(Cuando.dias(dia)) <= 1 ? Cuando.dia(dia) : new Date(dia).toLocaleDateString('es-CL', { weekday: 'long', day: 'numeric', month: 'long' }).replace(',', '');
    $('#agenda-titulo').textContent = nombre[0].toUpperCase() + nombre.slice(1);

    const deHoy = delDia(dia);
    const atrasadas = esHoy() ? tareas.filter((t) => !t.hecha && t.fecha != null && inicio(t.fecha) < dia).sort((a, b) => a.fecha - b.fecha) : [];
    const filas = [
      ...deHoy.filter((t) => !t.hecha).map((t) => [orden(t), filaTarea(t)]),
      ...renovaciones.filter((r) => inicio(r.fecha) === dia).map((r) => [r.fecha, filaClaude(r)])
    ].sort((a, b) => a[0] - b[0]).map((x) => x[1]);
    const arriba = lista.scrollTop;
    lista.replaceChildren(...atrasadas.map(filaTarea), ...filas, ...deHoy.filter((t) => t.hecha).map(filaTarea));
    if (!lista.children.length) lista.append(crear('p', 'vacio', dia < inicio(Date.now()) ? 'Ese día no tuvo tareas' : 'Nada para este día'));
    lista.scrollTop = arriba;

    const n = atrasadas.length + deHoy.filter((t) => !t.hecha).length;
    $('#agenda-cuantas').textContent = n === 1 ? '1 tarea' : `${n} tareas`;
    $('#agenda-cuantas').hidden = !n;
    const sueltas = tareas.filter((t) => !t.hecha && t.fecha == null).length;
    $('#sin-fecha').textContent = `${sueltas === 1 ? '1 tarea' : `${sueltas} tareas`} sin fecha`;
    $('#sin-fecha').hidden = !sueltas;
    $('#nueva').hidden = dia < inicio(Date.now()); // en un día pasado no hay qué anotar
    campo.setAttribute('aria-label', `Nueva tarea para ${nombre}`);
    if (cursor) {
      const input = lista.querySelector('.editar input');
      input?.focus({ preventScroll: true });
      input?.setSelectionRange(...cursor);
    }
  }

  // --- Arrastrar a otro día ---
  let arrastre = null; // { movio, fantasma, celda }
  function empezarArrastre(e, t, fila) {
    if (e.button !== 0) return;
    const desde = { x: e.clientX, y: e.clientY };
    const zoom = Number(getComputedStyle(document.documentElement).zoom) || 1;
    arrastre = { movio: false, fantasma: null, celda: null };
    const mover = (ev) => {
      if (!arrastre.movio) {
        if (Math.hypot(ev.clientX - desde.x, ev.clientY - desde.y) < 8) return;
        arrastre.movio = true;
        arrastre.fantasma = crear('div', 'fantasma', t.texto);
        document.body.append(arrastre.fantasma);
        document.body.classList.add('moviendo');
        fila.classList.add('sale');
      }
      arrastre.fantasma.style.left = `${ev.clientX / zoom}px`;
      arrastre.fantasma.style.top = `${ev.clientY / zoom}px`;
      const celda = document.elementFromPoint(ev.clientX, ev.clientY)?.closest('.dia') ?? null;
      const sirve = celda && Number(celda.dataset.dia) >= inicio(Date.now()) ? celda : null;
      if (sirve === arrastre.celda) return;
      arrastre.celda?.classList.remove('recibe');
      sirve?.classList.add('recibe');
      arrastre.celda = sirve;
    };
    const soltar = (ev) => {
      for (const [n, f] of [['pointermove', mover], ['pointerup', soltar], ['pointercancel', soltar]]) window.removeEventListener(n, f);
      const { movio, fantasma, celda } = arrastre;
      setTimeout(() => (arrastre = null)); // el clic que cierra un arrastre no edita
      if (!movio) return;
      fantasma.remove();
      document.body.classList.remove('moviendo');
      fila.classList.remove('sale');
      celda?.classList.remove('recibe');
      if (ev.type === 'pointercancel' || !celda || Number(celda.dataset.dia) === inicio(t.fecha)) return;
      window.orilla?.sonar('anotado');
      window.orilla?.tareas.cambiar(t.id, { fecha: { dia: Number(celda.dataset.dia) } });
      decir(`Queda para ${Math.abs(Cuando.dias(Number(celda.dataset.dia))) > 1 ? 'el ' : ''}${Cuando.dia(Number(celda.dataset.dia))}`);
    };
    window.addEventListener('pointermove', mover);
    window.addEventListener('pointerup', soltar);
    window.addEventListener('pointercancel', soltar);
  }

  // --- Avisos cortos ---
  let espera = null;
  function decir(texto, conDeshacer = false) {
    $('#deshacer-texto').textContent = texto;
    $('#deshacer-boton').hidden = !conDeshacer;
    $('#deshacer').hidden = false;
    clearTimeout(espera);
    espera = setTimeout(() => ($('#deshacer').hidden = true), conDeshacer ? 8000 : 3500);
  }
  function ofrecerDeshacer(texto) {
    window.orilla?.sonar('borrar');
    decir(texto, true);
  }
  $('#deshacer-boton').addEventListener('click', () => {
    window.orilla?.sonar('deshacer');
    window.orilla?.tareas.deshacer();
    $('#deshacer').hidden = true;
  });
  $('#sin-fecha').addEventListener('click', () => window.orilla?.tareas.abrir());

  // --- Anotar ---
  let turno = 0;
  async function entender() {
    const mio = ++turno;
    const r = campo.value.trim() ? await window.orilla?.tareas.entender(campo.value, dia) : null;
    if (mio !== turno) return;
    $('#nueva-pista').textContent = r ? Cuando.frase(r) : '';
    $('#nueva-pista').hidden = !$('#nueva-pista').textContent;
  }
  campo.addEventListener('input', entender);
  $('#nueva').addEventListener('submit', async (e) => {
    e.preventDefault();
    const texto = campo.value;
    if (!texto.trim()) return campo.focus();
    campo.value = '';
    entender();
    campo.focus();
    const t = await window.orilla?.tareas.agregar(texto, dia);
    if (!t) return void (campo.value ||= texto);
    window.orilla?.sonar('anotado');
    // Si el texto decía otro día, se muestra ese.
    if (t.fecha != null && inicio(t.fecha) !== dia) window.Mes.elegir(t.fecha, { sonar: false });
  });

  window.Agenda = {
    fijarTareas: (t) => (tareas = t),
    fijarRenovaciones: (r) => (renovaciones = r),
    async mostrar(f) {
      await guardarEdicion();
      dia = f;
      pintar();
      entender();
    },
    pintar,
    cosasDe,
    guardar: guardarEdicion,
    enfocar: () => campo.focus()
  };
})();
