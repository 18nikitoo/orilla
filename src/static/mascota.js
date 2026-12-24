// Mascota de Orilla: figurita pixel (16×16) dibujada con SVG.
// Estados: quieto · trabajando · listo · permiso · durmiendo · paseando (ver mascota.css).
//   const m = Mascota.crear('quieto');  contenedor.append(m);
//   Mascota.fijar(m, 'trabajando');
(() => {
  const NS = 'http://www.w3.org/2000/svg';
  const ESTADOS = ['quieto', 'trabajando', 'listo', 'permiso', 'durmiendo', 'paseando'];

  // [clase del grupo, [[clase del píxel, [x, y, ancho, alto]], ...]]
  const PARTES = [
    ['m-piernas m-piernas-a', [['m-cuerpo', [4, 12, 1, 2]], ['m-cuerpo', [9, 12, 1, 2]]]],
    ['m-piernas m-piernas-b', [['m-cuerpo', [6, 12, 1, 2]], ['m-cuerpo', [11, 12, 1, 2]]]],
    ['m-arriba', null], // grupo que respira: todo lo de abajo va dentro
    ['m-brazo m-brazo-izq', [['m-cuerpo', [1, 7, 2, 2]]]],
    ['m-brazo m-brazo-der', [['m-cuerpo', [13, 7, 2, 2]]]],
    ['m-torso', [['m-cuerpo', [4, 4, 8, 1]], ['m-cuerpo', [3, 5, 10, 7]]]],
    ['m-mejillas', [['m-mejilla', [4, 9, 1, 1]], ['m-mejilla', [11, 9, 1, 1]]]],
    ['m-ojos m-ojos-abiertos', [['m-ojo', [5, 6, 1, 2]], ['m-ojo', [10, 6, 1, 2]]]],
    ['m-ojos m-ojos-cerrados', [['m-ojo', [4, 7, 2, 1]], ['m-ojo', [10, 7, 2, 1]]]],
    ['m-ojos m-ojos-felices', [
      ['m-ojo', [4, 7, 1, 1]], ['m-ojo', [5, 6, 1, 1]], ['m-ojo', [6, 7, 1, 1]],
      ['m-ojo', [9, 7, 1, 1]], ['m-ojo', [10, 6, 1, 1]], ['m-ojo', [11, 7, 1, 1]]
    ]],
    ['m-tallo', [['m-verde', [7, 2, 1, 2]], ['m-verde', [8, 2, 1, 1]]]],
    ['m-flor', [
      ['m-petalo', [7, -1, 1, 1]], ['m-petalo', [6, 0, 1, 1]], ['m-petalo', [8, 0, 1, 1]], ['m-petalo', [7, 1, 1, 1]],
      ['m-centro', [7, 0, 1, 1]]
    ]],
    ['m-fin', null],
    ['m-globo', [['m-alerta', [15, -2, 1, 3]], ['m-alerta', [15, 2, 1, 1]]]],
    ['m-zetas', [['m-zeta', [13, -2, 4, 1]], ['m-zeta', [15, -1, 1, 1]], ['m-zeta', [14, 0, 1, 1]], ['m-zeta', [13, 1, 4, 1]]]]
  ];

  function rect(clase, [x, y, w, h]) {
    const r = document.createElementNS(NS, 'rect');
    r.setAttribute('class', clase);
    r.setAttribute('x', x);
    r.setAttribute('y', y);
    r.setAttribute('width', w);
    r.setAttribute('height', h);
    return r;
  }

  function crear(estado = 'quieto') {
    const svg = document.createElementNS(NS, 'svg');
    svg.setAttribute('viewBox', '-1 -4 18 19');
    svg.setAttribute('class', 'mascota');
    svg.setAttribute('shape-rendering', 'crispEdges');
    svg.setAttribute('aria-hidden', 'true');
    let destino = svg;
    for (const [clase, pixeles] of PARTES) {
      if (clase === 'm-arriba') {
        destino = document.createElementNS(NS, 'g');
        destino.setAttribute('class', clase);
        svg.append(destino);
        continue;
      }
      if (clase === 'm-fin') {
        destino = svg;
        continue;
      }
      const g = document.createElementNS(NS, 'g');
      g.setAttribute('class', clase);
      for (const [c, r] of pixeles) g.append(rect(c, r));
      destino.append(g);
    }
    fijar(svg, estado);
    return svg;
  }

  function fijar(svg, estado) {
    if (svg) svg.dataset.estado = ESTADOS.includes(estado) ? estado : 'quieto';
  }

  window.Mascota = { crear, fijar, ESTADOS };
})();
