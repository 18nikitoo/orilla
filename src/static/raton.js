// Comportamiento común de las piezas de los bordes: salen al tocar el borde de la
// pantalla, se van al alejarse y solo reciben clics cuando el mouse está encima.
// La posición llega desde el proceso principal (servicios/cursor.js).
(() => {
  const MARGEN = 18; // salirse por poco no la esconde
  const REINTENTO = 400; // ms para volver a intentar si la pieza estaba en uso
  const SALIDA = 220; // ms que tarda en aparecer (ver .marco en cada css)

  let pieza = null;
  let pos = null;
  let espera = null;
  let entro = false; // el mouse estuvo encima desde que apareció
  let capturado = false;

  const toca = (el, m) => {
    if (!pos) return false;
    const pasos = m ? [-m, 0, m] : [0];
    return pasos.some((dx) => pasos.some((dy) => el.contains(document.elementFromPoint(pos.x + dx, pos.y + dy))));
  };
  const cerca = () => !!pos && (pos.borde || toca(pieza.marco, MARGEN));

  function capturar(si) {
    if (si === capturado) return;
    capturado = si;
    window.orilla?.capturarRaton(si);
  }

  function revisar() {
    if (!pieza || !pos) return;
    if (pos.borde && !pieza.visible()) {
      pieza.mostrar();
      setTimeout(revisar, SALIDA); // por si el mouse queda quieto mientras sale
    }
    // En el borde se tolera el redondeo del último píxel.
    capturar(pieza.retener() || (pieza.visible() && toca(pieza.panel, pos.borde ? 3 : 0)));
    if (cerca()) {
      entro = pieza.visible();
      clearTimeout(espera);
      espera = null;
    } else if (entro && !espera) {
      espera = setTimeout(() => {
        espera = null;
        if (cerca()) return;
        entro = pieza.ocultar() === false; // en uso: se intenta de nuevo
        if (entro) setTimeout(revisar, REINTENTO);
      }, pieza.pausa());
    }
  }

  // Al recargar la vista, la ventana pudo quedar capturando clics.
  window.orilla?.capturarRaton(false);

  window.orilla?.alCursor((p) => {
    pos = p;
    revisar();
  });

  // iniciar({ marco, panel, visible(), mostrar(), ocultar(), retener()?, pausa()? })
  // pausa: ms antes de esconderse. ocultar puede devolver false si aún no se puede.
  window.Raton = {
    iniciar: (p) => { pieza = { retener: () => false, pausa: () => 300, ...p }; },
    revisar,
    cerca,
    posicion: () => pos
  };
})();
