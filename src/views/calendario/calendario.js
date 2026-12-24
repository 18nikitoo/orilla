// Calendario grande, pegado al borde de arriba: datos, abrir y cerrar.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const body = document.body;
  const { Mes, Agenda } = window;
  let cerrando = false;

  // Sube deslizándose y recién ahí se cierra la ventana.
  function cerrar() {
    if (cerrando) return;
    cerrando = true;
    window.orilla?.sonar('cerrar');
    Agenda.guardar(); // lo que se estaba editando no se pierde
    body.classList.remove('visible');
    setTimeout(() => window.orilla?.cerrarVentana(), 300);
  }
  // Con el teclado se vuelve a la ventana donde estaba la persona.
  function volver() {
    window.orilla?.devolverFoco();
    cerrar();
  }
  document.addEventListener('keydown', (e) => e.key === 'Escape' && volver());
  window.orilla?.alAtajo(volver);
  window.orilla?.alSalir(cerrar);

  const pintar = () => {
    Mes.pintar();
    Agenda.pintar();
  };
  const fijar = (e) => {
    if (!e) return;
    Agenda.fijarTareas(e.tareas);
    pintar();
  };
  function fijarLimite(l) {
    const cosas = [['sesion', 'Claude, sesión'], ['semana', 'Claude, semana']]
      .filter(([c]) => l?.[c]?.renueva > Date.now())
      .map(([c, detalle]) => ({ fecha: l[c].renueva, texto: 'Se renueva tu límite', detalle }));
    Agenda.fijarRenovaciones(cosas);
    pintar();
  }
  window.orilla?.alTareas(fijar);
  setInterval(pintar, 60e3); // cambia el día o vence una hora

  function fijarTema(tema) {
    body.classList.toggle('oscuro', tema === 'oscuro');
    body.classList.toggle('claro', tema === 'claro');
  }
  window.orilla?.temaSistema().then(fijarTema);
  window.orilla?.alCambiarTema(fijarTema);

  Mes.iniciar({ alElegir: Agenda.mostrar, cosasDe: Agenda.cosasDe });
  window.Vidrio.iniciar({ host: $('.marco'), forma: 'arriba', visible: () => body.classList.contains('visible'), zona: window.Vidrio.toda });
  window.orilla?.limite().then(fijarLimite);
  window.orilla?.tareas.estado().then(fijar).finally(() => {
    window.orilla?.sonar('abrir');
    requestAnimationFrame(() => body.classList.add('visible'));
    Agenda.enfocar();
  });
})();
