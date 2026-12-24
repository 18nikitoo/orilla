// Panel de pendientes, pegado al borde derecho: pestañas, abrir y cerrar.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const body = document.body;
  const pestanas = [...document.querySelectorAll('[data-pestana]')];
  const PAGINAS = { tareas: window.Tareas, notas: window.Notas };
  let actual = 'tareas';
  let cerrando = false;

  function ir(cual) {
    actual = Object.hasOwn(PAGINAS, cual) ? cual : 'tareas';
    localStorage.setItem('pestana', actual);
    for (const p of pestanas) {
      p.setAttribute('aria-selected', String(p.dataset.pestana === actual));
      p.tabIndex = p.dataset.pestana === actual ? 0 : -1;
      $(`#${p.dataset.pestana}`).hidden = p.dataset.pestana !== actual;
    }
  }
  for (const p of pestanas) {
    p.addEventListener('click', () => {
      window.orilla?.sonar('pagina');
      ir(p.dataset.pestana);
      PAGINAS[actual].enfocar();
    });
    p.addEventListener('keydown', (e) => {
      if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
      ir(actual === 'tareas' ? 'notas' : 'tareas');
      $(`[data-pestana="${actual}"]`).focus();
    });
  }

  // Sale deslizándose y recién ahí se cierra la ventana.
  function cerrar() {
    if (cerrando) return;
    cerrando = true;
    window.orilla?.sonar('cerrar');
    window.Tareas.guardar(); // lo que se estaba editando no se pierde
    body.classList.remove('visible');
    setTimeout(() => window.orilla?.cerrarVentana(), 300);
  }
  // Con el teclado se vuelve a la ventana donde estaba la persona.
  function volver() {
    window.orilla?.devolverFoco();
    cerrar();
  }
  document.addEventListener('keydown', (e) => {
    if (e.key !== 'Escape') return;
    if (actual === 'notas' && window.Notas.editando()) window.Notas.volver();
    else volver();
  });
  window.orilla?.alAtajo(volver);
  window.orilla?.alSalir(cerrar);

  // --- Deshacer ---
  let espera = null;
  window.Pendientes = {
    ofrecerDeshacer(texto) {
      window.orilla?.sonar('borrar');
      this.decir(texto, true);
    },
    decir(texto, conDeshacer = false) {
      $('#deshacer-texto').textContent = texto;
      $('#deshacer-boton').hidden = !conDeshacer;
      $('#deshacer').hidden = false;
      clearTimeout(espera);
      espera = setTimeout(() => ($('#deshacer').hidden = true), 8000);
    }
  };
  $('#deshacer-boton').addEventListener('click', () => {
    window.orilla?.sonar('deshacer');
    window.orilla?.tareas.deshacer();
    $('#deshacer').hidden = true;
    PAGINAS[actual].enfocar();
  });

  // --- Datos ---
  function fijar(e) {
    if (!e) return;
    window.Tareas.fijar(e.tareas);
    window.Notas.fijar(e.notas);
  }
  window.orilla?.alTareas(fijar);
  setInterval(window.Tareas.pintar, 60e3); // cambia el día o vence una hora

  function fijarTema(tema) {
    body.classList.toggle('oscuro', tema === 'oscuro');
    body.classList.toggle('claro', tema === 'claro');
  }
  window.orilla?.temaSistema().then(fijarTema);
  window.orilla?.alCambiarTema(fijarTema);

  // La altura de la ventana, sin el tamaño (zoom) elegido.
  function medir() {
    const zoom = Number(getComputedStyle(document.documentElement).zoom) || 1;
    document.documentElement.style.setProperty('--alto', `${innerHeight / zoom}px`);
  }
  window.orilla?.config().then(medir);
  window.orilla?.alConfig(medir);
  medir();

  ir(localStorage.getItem('pestana'));
  window.Vidrio.iniciar({ host: $('.marco'), forma: 'der', visible: () => body.classList.contains('visible'), zona: window.Vidrio.toda });
  window.orilla?.tareas.estado().then(fijar).finally(() => {
    window.orilla?.sonar('abrir');
    requestAnimationFrame(() => body.classList.add('visible'));
    PAGINAS[actual].enfocar();
  });
})();
