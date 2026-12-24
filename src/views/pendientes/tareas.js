// Pestaña Tareas: agregar, marcar, editar y ordenar por fecha.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const lista = $('#tareas-lista');
  const campo = $('#nueva-texto');
  const CHECK = '<i><svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg></i>';
  const HECHAS = 3; // a la vista sin desplegar
  let tareas = [];
  let editando = null; // { id, valor }
  let todasLasHechas = false;
  let chats = []; // los de Claude Code a los que se les puede escribir
  const fijarChats = (e) => (chats = (e?.chats ?? []).filter((c) => c.puede));
  window.orilla?.chats.estado().then(fijarChats);
  window.orilla?.alChats(fijarChats);

  // El texto es de la persona: siempre como texto plano.
  function crear(etiqueta, clase, texto) {
    const el = document.createElement(etiqueta);
    if (clase) el.className = clase;
    if (texto != null) el.textContent = texto;
    return el;
  }
  function boton(clase, texto, hacer, clave) {
    const b = crear('button', clase, texto);
    if (clave) b.dataset.clave = clave;
    b.addEventListener('click', hacer);
    return b;
  }

  // Las que solo tienen día van después de las que tienen hora.
  const orden = (t) => (t.fecha == null ? Infinity : t.conHora ? t.fecha : new Date(t.fecha).setHours(23, 59, 59));
  function fechaCorta(t) {
    if (t.fecha == null) return '';
    const n = window.Cuando.dias(t.fecha);
    if (n === 0) return t.conHora ? window.Cuando.hora(t.fecha) : '';
    return n < 0 ? window.Cuando.dia(t.fecha) : window.Cuando.completa(t);
  }

  function edicion(t) {
    const caja = crear('div', 'tarea-editar');
    const input = crear('input');
    input.type = 'text';
    input.maxLength = 500;
    input.value = editando.valor;
    input.dataset.clave = 'editar';
    input.setAttribute('aria-label', 'Editar tarea');
    input.addEventListener('input', () => (editando.valor = input.value));
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') terminar();
      if (e.key !== 'Escape') return;
      e.stopPropagation(); // cancela la edición, no cierra el panel
      editando = null;
      pintar();
    });
    const mover = (fecha) => async () => {
      await guardarEdicion();
      window.orilla?.tareas.cambiar(t.id, { fecha });
    };
    const fichas = crear('div', 'fichas');
    fichas.append(boton('', 'Hoy', mover('hoy')), boton('', 'Mañana', mover('manana')));
    if (t.fecha != null) fichas.append(boton('', 'Sin fecha', mover('sin')));
    if (chats.length) {
      fichas.append(boton('', 'A Claude', () => fichas.replaceChildren(...chats.slice(0, 3).map((c) => boton('para-chat', c.titulo, async () => {
        const texto = editando?.valor.trim() || t.texto;
        await guardarEdicion();
        const r = await window.orilla?.chats.escribir(c.sesion, texto);
        const ok = r === 'enviado' || r === 'espera';
        window.orilla?.sonar(ok ? 'anotado' : 'borrar');
        window.Pendientes.decir(ok ? `Enviada a ${c.titulo}` : 'Ese chat ya no está abierto');
        pintar();
      })))));
    }
    fichas.append(boton('aparte', 'Eliminar', () => {
      editando = null;
      window.orilla?.tareas.quitar('tareas', t.id);
      window.Pendientes.ofrecerDeshacer('Tarea eliminada');
    }));
    caja.append(input, fichas);
    return caja;
  }

  async function guardarEdicion() {
    if (!editando) return;
    const { id, valor } = editando;
    editando = null;
    const t = tareas.find((x) => x.id === id);
    if (t && valor.trim() && valor.trim() !== t.texto) await window.orilla?.tareas.cambiar(id, { texto: valor });
  }
  const terminar = () => guardarEdicion().then(pintar);

  function fila(t) {
    const el = crear('article', `tarea${t.hecha ? ' hecha' : ''}`);
    if (editando?.id === t.id) {
      el.classList.add('editando');
      el.append(edicion(t));
      return el;
    }
    const casilla = boton('casilla', '', () => {
      window.orilla?.sonar(t.hecha ? 'deshacer' : 'hecha');
      window.orilla?.tareas.marcar(t.id, !t.hecha);
    }, `casilla-${t.id}`);
    casilla.innerHTML = CHECK;
    casilla.setAttribute('role', 'checkbox');
    casilla.setAttribute('aria-checked', String(!!t.hecha));
    casilla.setAttribute('aria-label', t.texto);
    const texto = boton('tarea-texto', t.texto, async () => {
      if (t.hecha) return;
      await guardarEdicion();
      editando = { id: t.id, valor: t.texto };
      pintar();
      lista.querySelector('.tarea-editar input')?.focus();
    }, `texto-${t.id}`);
    if (!t.hecha) texto.title = 'Editar';
    const fecha = crear('span', 'tarea-fecha', t.hecha ? '' : fechaCorta(t));
    fecha.classList.toggle('tarde', !t.hecha && t.fecha != null && (window.Cuando.dias(t.fecha) < 0 || (t.conHora && t.fecha < Date.now())));
    el.append(casilla, texto, fecha);
    return el;
  }

  function grupo(titulo, filas, accion) {
    if (!filas.length) return [];
    const cab = crear('div', 'titulo-grupo');
    cab.append(crear('h2', '', titulo));
    if (accion) cab.append(accion);
    return [cab, ...filas.map(fila)];
  }

  function pintar() {
    // Al redibujar se conserva dónde estaba el teclado.
    const activo = document.activeElement;
    const clave = lista.contains(activo) ? activo.dataset.clave : null;
    const cursor = clave === 'editar' ? [activo.selectionStart, activo.selectionEnd] : null;
    const arriba = lista.scrollTop;

    const faltan = tareas.filter((t) => !t.hecha).sort((a, b) => orden(a) - orden(b) || a.creada - b.creada);
    const hechas = tareas.filter((t) => t.hecha).sort((a, b) => b.hecha - a.hecha);
    const cuando = (t) => (t.fecha == null ? null : window.Cuando.dias(t.fecha));
    const borrar = boton('enlace', 'Borrar hechas', () => {
      window.orilla?.tareas.quitarHechas();
      window.Pendientes.ofrecerDeshacer(hechas.length === 1 ? '1 tarea borrada' : `${hechas.length} tareas borradas`);
    });
    lista.replaceChildren(
      ...grupo('Hoy', faltan.filter((t) => cuando(t) != null && cuando(t) <= 0)),
      ...grupo('Después', faltan.filter((t) => cuando(t) > 0)),
      ...grupo('Sin fecha', faltan.filter((t) => t.fecha == null)),
      ...grupo('Hechas', todasLasHechas ? hechas : hechas.slice(0, HECHAS), borrar)
    );
    if (hechas.length > HECHAS) {
      lista.append(boton('enlace mas', todasLasHechas ? 'Ver menos' : `Ver ${hechas.length - HECHAS} más`, () => {
        todasLasHechas = !todasLasHechas;
        pintar();
      }));
    }
    if (!tareas.length) {
      const vacio = crear('div', 'vacio');
      vacio.append(crear('b', '', 'Nada pendiente'), crear('p', '', 'Escribe algo arriba. Si pones una hora, Orilla te avisa.'));
      lista.append(vacio);
    }
    $('#cuantas').textContent = faltan.length ? `${faltan.length} por hacer` : '';
    lista.scrollTop = arriba;
    if (!clave) return;
    const el = lista.querySelector(`[data-clave="${CSS.escape(clave)}"]`);
    el?.focus({ preventScroll: true });
    if (cursor && el) el.setSelectionRange(...cursor);
  }

  // --- Agregar ---
  let turno = 0;
  async function entender() {
    localStorage.setItem('borrador', campo.value); // por si se cierra a medias
    const mio = ++turno;
    const r = campo.value.trim() ? await window.orilla?.tareas.entender(campo.value) : null;
    if (mio !== turno) return;
    $('#nueva-pista').textContent = r ? window.Cuando.frase(r) : '';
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
    if (await window.orilla?.tareas.agregar(texto)) window.orilla?.sonar('anotado');
    else campo.value ||= texto;
    lista.scrollTop = 0;
  });
  campo.value = localStorage.getItem('borrador') ?? '';
  entender();

  window.Tareas = {
    fijar(t) {
      tareas = t;
      pintar();
    },
    pintar,
    enfocar: () => campo.focus(),
    guardar: guardarEdicion
  };
})();
