// Pestaña Notas: lista y editor que guarda solo.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const lista = $('#notas-lista');
  const area = $('#editor-texto');
  let notas = [];
  let abierta = null; // { id } de la nota en el editor; id null mientras no se guarda
  let cola = Promise.resolve(); // un guardado a la vez: el primero crea la nota

  const lineas = (texto) => texto.split('\n').map((l) => l.trim()).filter(Boolean);

  function fila(n) {
    const [titulo = 'Nota vacía', resto = ''] = lineas(n.texto); // texto de la persona: siempre plano
    const b = document.createElement('button');
    b.className = 'nota-fila';
    const partes = [['b', titulo], ['small', window.Cuando.dias(n.editada) === 0 ? window.Cuando.hora(n.editada) : window.Cuando.dia(n.editada)], ['span', resto]];
    for (const [etiqueta, texto] of partes) {
      if (!texto) continue;
      const el = document.createElement(etiqueta);
      el.textContent = texto;
      b.append(el);
    }
    b.addEventListener('click', () => abrir(n));
    return b;
  }

  function pintar() {
    lista.replaceChildren(...[...notas].sort((a, b) => b.editada - a.editada).map(fila));
    if (!notas.length) {
      const vacio = document.createElement('div');
      vacio.className = 'vacio';
      const t = document.createElement('b');
      const p = document.createElement('p');
      t.textContent = 'Sin notas';
      p.textContent = 'Guarda ideas, textos o lo que quieras recordar. Quedan solo en tu equipo.';
      vacio.append(t, p);
      lista.append(vacio);
    }
    lista.hidden = $('#nota-nueva').hidden = !!abierta;
    $('#editor').hidden = !abierta;
  }

  function abrir(n) {
    abierta = { id: n?.id ?? null };
    area.value = n?.texto ?? '';
    pintar();
    area.scrollTop = 0;
    area.focus();
    area.setSelectionRange(area.value.length, area.value.length);
  }

  area.addEventListener('input', () => {
    const nota = abierta;
    const texto = area.value;
    cola = cola.then(async () => { nota.id = (await window.orilla?.tareas.guardarNota(nota.id, texto)) ?? nota.id; }).catch(() => {});
  });

  // Vuelve a la lista. Una nota que quedó en blanco no se conserva.
  async function volver() {
    const nota = abierta;
    const vacia = !area.value.trim();
    abierta = null;
    pintar();
    $('#nota-nueva').focus();
    await cola;
    if (vacia && nota?.id) window.orilla?.tareas.quitar('notas', nota.id);
  }
  $('#nota-nueva').addEventListener('click', () => abrir(null));
  $('#editor-volver').addEventListener('click', volver);
  $('#editor-quitar').addEventListener('click', async () => {
    const nota = abierta;
    abierta = null;
    pintar();
    await cola;
    if (!nota.id) return;
    window.orilla?.tareas.quitar('notas', nota.id);
    window.Pendientes.ofrecerDeshacer('Nota eliminada');
  });

  window.Notas = {
    fijar(n) {
      notas = n;
      pintar();
    },
    editando: () => !!abierta,
    volver,
    enfocar: () => (abierta ? area : $('#nota-nueva')).focus()
  };
})();
