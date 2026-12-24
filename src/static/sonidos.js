// Sonidos de Orilla, hechos al momento (sin archivos de audio). Los toca la isla,
// que siempre está abierta: un panel que se cierra no corta su propio sonido.
(() => {
  // Cada golpe: [frecuencia, segundo en que parte, fuerza, hacia dónde va el tono].
  const MELODIAS = {
    toque: () => [[620, 0, .32, 1]],
    pagina: () => [[440, 0, .3, 1]],
    abrir: () => [[392, 0, .5, 1], [587, .055, .5, 1]],
    cerrar: () => [[523, 0, .42, -1], [349, .055, .42, -1]],
    nivel: (v) => [[280 + v * 5, 0, .3, 1]],
    anotado: () => [[523, 0, .6, 1], [784, .08, .6, 1]],
    hecha: () => [[587, 0, .6, 1], [880, .07, .6, 1], [1175, .14, .5, 1]],
    borrar: () => [[392, 0, .5, -1], [262, .07, .5, -1]],
    deshacer: () => [[330, 0, .5, 1], [440, .07, .5, 1]],
    listo: () => [[523, 0, .8, 1], [659, .09, .8, 1], [784, .18, .8, 1], [1047, .3, .7, 1]],
    pregunta: () => [[659, 0, .85, 1], [988, .14, .85, 1]],
    recordatorio: () => [[659, 0, .9, 1], [880, .16, .9, 1], [659, .55, .8, 1], [880, .71, .8, 1]]
  };
  const VOLUMEN = { bajo: .09, medio: .18, alto: .34 };
  const MISMO = 70; // ms: el mismo sonido no se amontona
  const ESPERA = 35; // el toque de un botón cede si la acción tiene su propio sonido

  function onda(c, salida, { f, hasta, en, dura, fuerza, tipo = 'sine', ataque = .004, barrido = dura }) {
    const o = c.createOscillator();
    const g = c.createGain();
    o.type = tipo;
    o.frequency.setValueAtTime(f, en);
    if (hasta) o.frequency.exponentialRampToValueAtTime(hasta, en + barrido);
    g.gain.setValueAtTime(0, en);
    g.gain.linearRampToValueAtTime(fuerza, en + ataque);
    g.gain.exponentialRampToValueAtTime(.0001, en + dura);
    o.connect(g).connect(salida);
    o.start(en);
    o.stop(en + dura + .02);
  }

  const ESTILOS = {
    // Una burbuja es un tono que sube rápido mientras se apaga.
    burbujas(c, salida, f, en, fuerza, sentido) {
      onda(c, salida, { f: f * (sentido > 0 ? .62 : 1.25), hasta: f * (sentido > 0 ? 1.35 : .6), en, dura: .15, fuerza, ataque: .006, barrido: .09 });
      onda(c, salida, { f: f * (sentido > 0 ? 1.2 : 2), hasta: f * (sentido > 0 ? 2.4 : 1.2), en, dura: .05, fuerza: fuerza * .16 });
    },
    // Marimba: golpe seco y cálido.
    madera(c, salida, f, en, fuerza) {
      onda(c, salida, { f, en, dura: .28, fuerza, ataque: .002 });
      onda(c, salida, { f: f * 3.93, en, dura: .07, fuerza: fuerza * .28, ataque: .001 });
      onda(c, salida, { f: f * 9.2, en, dura: .025, fuerza: fuerza * .08, ataque: .001 });
    },
    // Campanita: ataque suave y cola larga.
    cristal(c, salida, f, en, fuerza) {
      onda(c, salida, { f: f * 2, en, dura: .7, fuerza: fuerza * .55, ataque: .008 });
      onda(c, salida, { f: f * 5.4, en, dura: .32, fuerza: fuerza * .14, ataque: .004 });
      onda(c, salida, { f: f * 2.006, en, dura: .55, fuerza: fuerza * .22, ataque: .008 });
    }
  };

  // Programa un sonido en cualquier contexto (también sirve para medirlo sin escucharlo).
  function programar(c, destino, nombre, valor, { estilo, volumen }) {
    const salida = c.createGain();
    salida.gain.value = VOLUMEN[volumen] ?? VOLUMEN.medio;
    salida.connect(destino);
    const golpes = MELODIAS[nombre](valor);
    for (const [f, en, fuerza, sentido] of golpes) (ESTILOS[estilo] ?? ESTILOS.burbujas)(c, salida, f, c.currentTime + .01 + en, fuerza, sentido);
    return golpes.at(-1)[1] + .8;
  }

  let ajustes = { estilo: 'burbujas', volumen: 'medio' };
  let contexto = null;
  let dormir = null;
  let toquePendiente = null;
  const ultimo = new Map();

  async function sonar(nombre, valor) {
    contexto ??= new AudioContext({ latencyHint: 'interactive' });
    if (contexto.state !== 'running') await contexto.resume();
    const dura = programar(contexto, contexto.destination, nombre, valor, ajustes);
    // En silencio se suelta el audio, para no gastar batería.
    clearTimeout(dormir);
    dormir = setTimeout(() => contexto.suspend(), dura * 1000 + 1500);
  }

  function tocar(nombre, valor) {
    if (!Object.hasOwn(MELODIAS, nombre)) return;
    const ahora = performance.now();
    if (ahora - (ultimo.get(nombre) ?? -1e4) < MISMO) return;
    ultimo.set(nombre, ahora);
    clearTimeout(toquePendiente);
    if (nombre === 'toque') toquePendiente = setTimeout(() => sonar(nombre).catch(() => {}), ESPERA);
    else sonar(nombre, valor).catch(() => {}); // sin parlantes no hay nada que hacer
  }

  const aplicar = (c) => c && (ajustes = { estilo: c.sonidoEstilo, volumen: c.sonidoVolumen });
  window.orilla?.config().then(aplicar);
  window.orilla?.alConfig(aplicar);
  window.orilla?.alSonar(tocar);

  window.Sonidos = { tocar, programar, nombres: Object.keys(MELODIAS), estilos: Object.keys(ESTILOS) };
})();
