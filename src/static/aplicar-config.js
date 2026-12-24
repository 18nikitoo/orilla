// Se carga en todas las vistas: aplica tamaño (zoom) y color de acento.
// El tema (oscuro/claro) lo maneja cada vista con alCambiarTema.
(() => {
  function aplicar(c) {
    if (!c) return;
    const raiz = document.documentElement;
    if (!document.body.dataset.sinZoom) raiz.style.zoom = String(c.escala);
    raiz.style.setProperty('--acento', c.acento);
    raiz.style.setProperty('--acento-fuerte', c.acentoFuerte);
  }
  window.orilla?.config().then(aplicar);
  window.orilla?.alConfig(aplicar);
})();
