// Reparte las ventanas en filas, en orden, lo más grandes que se pueda sin deformarlas.
// Todas quedan del mismo alto.
(() => {
  const ENTRE = 28; // entre una y otra
  const PIE = 36; // ícono y título
  const ENTRE_FILAS = 20;
  const MINIMO = 104; // más chicas no se distinguen: ahí se desliza
  const FORMAS = [0.75, 2.4]; // las muy angostas o muy anchas se recortan

  const ancho = (fila, formas) => fila.reduce((s, i) => s + formas[i], 0);

  // En cuántas filas caben si ninguna pasa de ese ancho.
  function repartir(formas, tope) {
    const filas = [[]];
    formas.forEach((f, i) => {
      if (filas.at(-1).length && ancho(filas.at(-1), formas) + f > tope + 1e-6) filas.push([]);
      filas.at(-1).push(i);
    });
    return filas;
  }

  // La repartición más pareja en n filas: la de menor ancho que cabe.
  function parejas(formas, n) {
    let bajo = Math.max(...formas);
    let alto = formas.reduce((a, b) => a + b, 0);
    for (let k = 0; k < 24; k++) {
      const medio = (bajo + alto) / 2;
      if (repartir(formas, medio).length <= n) alto = medio;
      else bajo = medio;
    }
    return repartir(formas, alto);
  }

  // zona: { w, h } en px. Devuelve { filas: [[índice]], alto, anchos }.
  window.acomodar = (originales, zona) => {
    const formas = originales.map((f) => Math.min(FORMAS[1], Math.max(FORMAS[0], f || 16 / 9)));
    let mejor = { filas: [], alto: 0 };
    for (let n = 1; n <= formas.length; n++) {
      const filas = parejas(formas, n);
      const porAncho = Math.min(...filas.map((f) => (zona.w - ENTRE * (f.length - 1)) / ancho(f, formas)));
      const porAlto = (zona.h - ENTRE_FILAS * (filas.length - 1)) / filas.length - PIE;
      const alto = Math.min(porAncho, porAlto, zona.h * 0.55);
      if (alto > mejor.alto + 0.5) mejor = { filas, alto };
    }
    if (formas.length && mejor.alto < MINIMO) {
      const filas = [[]];
      formas.forEach((f, i) => {
        const fila = filas.at(-1);
        if (fila.length && (ancho(fila, formas) + f) * MINIMO + ENTRE * fila.length > zona.w) filas.push([]);
        filas.at(-1).push(i);
      });
      mejor = { filas, alto: MINIMO };
    }
    const alto = Math.floor(mejor.alto);
    return { filas: mejor.filas, alto, anchos: formas.map((f) => Math.floor(f * alto)) };
  };
})();
