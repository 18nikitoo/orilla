// Sección Acerca de: versión y actualizaciones.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const boton = $('#actualizar');
  const TEXTOS = {
    buscando: () => 'Buscando…',
    aldia: () => 'Tienes la última versión.',
    disponible: (e) => `Está disponible la ${e.version}.`,
    bajando: (e) => `Bajando la ${e.version}: ${e.avance}%`,
    instalando: () => 'Instalando. Orilla se cierra y vuelve sola en un momento.',
    error: (e) => (e.motivo === 'buscar' ? 'No se pudo buscar. Revisa tu internet.' : 'No se pudo actualizar. Inténtalo de nuevo.')
  };
  let fase = 'quieta';
  function pintar(e) {
    if (!e) return;
    fase = e.fase === 'error' && e.version ? 'disponible' : e.fase;
    $('#version').textContent = `Versión ${e.actual}`;
    $('#actualizacion-ajustes').hidden = !e.disponible;
    $('#actualizacion-estado').textContent = TEXTOS[e.fase]?.(e) ?? '';
    boton.textContent = fase === 'disponible' ? 'Actualizar' : 'Buscar actualizaciones';
    boton.disabled = ['buscando', 'bajando', 'instalando'].includes(e.fase);
  }
  boton.addEventListener('click', () => (fase === 'disponible' ? window.orilla?.actualizacion.instalar() : window.orilla?.actualizacion.buscar()));
  window.orilla?.actualizacion.alCambiar(pintar);
  window.orilla?.actualizacion.estado().then(pintar);
})();
