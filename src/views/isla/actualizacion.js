// Franja "Actualización disponible" en la isla (ver servicios/actualizacion.js).
(() => {
  const $ = (sel) => document.querySelector(sel);
  const DURA = 30e3;
  let abierta = false;
  let reloj = null;

  function abrir() {
    abierta = true;
    document.body.classList.add('con-actualizacion');
    $('#actualizacion').inert = false;
    window.__isla.sostener('actualizacion', true);
  }
  function cerrar() {
    if (!abierta) return;
    clearTimeout(reloj);
    abierta = false;
    document.body.classList.remove('con-actualizacion');
    $('#actualizacion').inert = true;
    window.__isla.sostener('actualizacion', false);
  }
  // Si no se responde, se va sola; con el mouse encima espera.
  function despedir(ms) {
    clearTimeout(reloj);
    reloj = setTimeout(() => (window.Raton.cerca() ? despedir(1000) : cerrar()), ms);
  }

  const TEXTOS = {
    disponible: (e) => ['Actualización disponible', `Orilla ${e.version}. Tienes la ${e.actual}.`],
    bajando: (e) => [`Bajando Orilla ${e.version}`, `${e.avance}%`],
    instalando: () => ['Instalando', 'Orilla se cierra y vuelve sola en un momento.'],
    error: () => ['No se pudo actualizar', 'Revisa tu internet e inténtalo de nuevo.']
  };
  function pintar(e) {
    const t = TEXTOS[e.fase]?.(e);
    if (!t) return cerrar();
    [$('#actualizacion-titulo').textContent, $('#actualizacion-detalle').textContent] = t;
    $('#actualizacion-avance').hidden = e.fase !== 'bajando';
    $('#actualizacion-avance').value = e.avance;
    $('#actualizacion-botones').hidden = !['disponible', 'error'].includes(e.fase);
    $('#actualizacion-si').textContent = e.fase === 'error' ? 'Reintentar' : 'Actualizar';
    if (['bajando', 'instalando'].includes(e.fase)) clearTimeout(reloj);
    else despedir(DURA);
  }

  window.orilla?.actualizacion.alCambiar((e, extra) => {
    if (extra?.ofrecer && !abierta) {
      abrir();
      window.orilla?.sonar('pregunta');
    }
    if (abierta) pintar(e);
  });
  $('#actualizacion-si').addEventListener('click', () => window.orilla?.actualizacion.instalar());
  $('#actualizacion-no').addEventListener('click', () => {
    cerrar();
    window.orilla?.devolverFoco();
  });
})();
