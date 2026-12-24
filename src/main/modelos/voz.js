// Lo que se le puede decir a Orilla y qué significa. Aquí solo se entiende; las
// acciones están en servicios/voz.js.
const { enPalabras, aCifras } = require('./numeros');

// 'acción:valor' -> formas de decirlo.
const FRASES = {
  'panel:calendario': ['abre el calendario', 'muéstrame el calendario', 'ver el calendario', 'qué tengo para hoy', 'qué tengo hoy', 'mi agenda'],
  'panel:pendientes': ['abre mis pendientes', 'abre los pendientes', 'muéstrame mis pendientes', 'ver mis pendientes', 'mis tareas', 'abre mis tareas', 'mis notas', 'abre mis notas'],
  'panel:notificaciones': ['abre las notificaciones', 'muéstrame las notificaciones', 'ver las notificaciones', 'mis notificaciones'],
  'panel:ajustes': ['abre la configuración', 'configuración de Orilla', 'abre los ajustes'],
  'panel:proyectos': ['abre mis proyectos', 'mis proyectos', 'abre un proyecto'],
  'panel:musica': ['abre la música', 'qué está sonando', 'qué canción es'],
  'panel:claude': ['abre las preguntas', 'quiero preguntarle a Claude'],
  'volumen:mas': ['sube el volumen', 'súbele el volumen', 'súbele', 'más fuerte'],
  'volumen:menos': ['baja el volumen', 'bájale el volumen', 'bájale', 'más despacio', 'más bajo'],
  'silencio:si': ['silencio', 'quita el sonido', 'sin sonido', 'silencia el sonido'],
  'silencio:no': ['pon el sonido', 'activa el sonido', 'con sonido'],
  'brillo:mas': ['sube el brillo', 'súbele el brillo', 'más brillo'],
  'brillo:menos': ['baja el brillo', 'bájale el brillo', 'menos brillo'],
  'musica:pausa': ['pausa', 'pausa la música', 'para la música', 'detén la música'],
  'musica:sigue': ['sigue la música', 'pon la música', 'pon música', 'reproduce la música', 'dale play'],
  'musica:siguiente': ['siguiente canción', 'la siguiente canción', 'pon la siguiente', 'cambia la canción', 'otra canción'],
  'musica:anterior': ['canción anterior', 'la canción anterior', 'pon la anterior'],
  'tema:oscuro': ['modo oscuro', 'pon el modo oscuro', 'activa el modo oscuro'],
  'tema:claro': ['modo claro', 'pon el modo claro', 'activa el modo claro'],
  'tiempo:parar': ['para el temporizador', 'quita el temporizador', 'cancela el temporizador', 'detén el temporizador'],
  'nada:': ['cancela', 'cancelar', 'olvídalo', 'nada']
};
const PREFIJOS = {
  tarea: ['anota', 'anótame', 'anota que', 'apunta', 'apúntame', 'recuérdame', 'recuérdame que', 'recuerda', 'agenda', 'agéndame', 'nueva tarea', 'agrega una tarea', 'agrega la tarea'],
  claude: ['pregúntale a Claude', 'pregúntale a Claude que', 'pregunta a Claude', 'dile a Claude', 'dile a Claude que', 'pídele a Claude', 'pídele a Claude que', 'oye Claude', 'Claude']
};
const VERBOS = ['abre', 'abrir', 'ábreme', 'abre el', 'abre la', 've a', 'muéstrame', 'quiero abrir'];

// Cómo suenan en español nombres que se escriben en otro idioma.
const SUENA = {
  spotify: ['espotifai', 'espotifi'], chrome: ['crom', 'croum'], whatsapp: ['guatsap', 'uatsap', 'guasap'], youtube: ['yutub', 'iutub'],
  discord: ['discor', 'díscord'], code: ['coud', 'cod'], claude: ['clod', 'claud'], steam: ['estim'], netflix: ['nétflix'], word: ['guord'],
  excel: ['éxel'], powerpoint: ['pauer point'], outlook: ['autluc'], teams: ['tims'], zoom: ['zum'], edge: ['ech', 'edch'], gmail: ['yimeil', 'jimeil'],
  github: ['guitjab', 'gitjab'], google: ['gugol'], notion: ['noushon', 'notion'], studio: ['estudio'], obsidian: ['obsidian'], telegram: ['télegram'],
  paint: ['peint'], docker: ['dóquer'], chatgpt: ['chat ge pe te', 'chat yi pi ti'], instagram: ['ínstagram'], facebook: ['feisbuc'], twitch: ['tuich'],
  tiktok: ['tic toc'], figma: ['figma'], copilot: ['copáilot'], xbox: ['équis box'], drive: ['draif'], linkedin: ['linkedin', 'linquedin']
};

const limpiar = (t) => t.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/[^\p{L}\d]+/gu, ' ').trim();

// Formas de decir el nombre de una app: "Google Chrome" -> chrome, crom, google chrome…
function decir({ nombre, corto }) {
  const base = (t) => t.replace(/\([^)]*\)/g, ' ').replace(/[^\p{L}\d .]+/gu, ' ').replace(/\s+/g, ' ').trim();
  const formas = new Set([nombre, corto, nombre.replace(/^(?:Microsoft|Google|Windows) (?=\S)/, ''), nombre.replace(/ (?:Desktop|Workplace|Launcher|Studio Code)$/i, '')].filter(Boolean).map(base));
  for (const f of [...formas]) {
    for (const [palabra, sonidos] of Object.entries(SUENA)) {
      const re = new RegExp(`(?<![\\p{L}])${palabra}(?![\\p{L}])`, 'iu');
      if (re.test(f)) for (const s of sonidos) formas.add(f.replace(re, s));
    }
  }
  return [...formas].filter((f) => f.length > 1);
}

const NUMERICAS = [
  [/^(?:(?:pon|sube|baja|deja)(?:me)? )?(?:el )?(volumen|brillo) (?:al?|en|hasta) (?:el )?(\d{1,3})(?: por ciento)?$/, (m) => (m[2] <= 100 ? { accion: m[1], valor: Number(m[2]) } : null)],
  [/^(?:(?:pon|con|inicia|empieza|activa)(?:me)? )?(?:1 |el )?(?:temporizador|cronometro) (?:de|por|a) (\d{1,3}) (minuto|hora)s?$/, (m) => ({ accion: 'tiempo', valor: m[1] * (m[2] === 'hora' ? 60 : 1) })],
  [/^avisame en (\d{1,3}) (minuto|hora)s?$/, (m) => ({ accion: 'tiempo', valor: m[1] * (m[2] === 'hora' ? 60 : 1) })]
];

const MINUTOS = [1, 2, 3, 5, 10, 15, 20, 25, 30, 40, 45, 50, 60, 90];
const PORCIENTOS = Array.from({ length: 21 }, (_, i) => i * 5);
const plural = (n) => (n === 1 ? 'un minuto' : `${enPalabras(n)} minutos`);

// Lo que el oído debe esperar, una línea por forma: "tipo<tab>texto".
// apps: [{ id, nombre, corto? }]
function vocabulario(apps) {
  const lineas = [
    ...Object.values(FRASES).flat().map((f) => ['frase', f]),
    ...PORCIENTOS.flatMap((n) => ['volumen', 'brillo'].flatMap((q) => [`${q} al ${enPalabras(n)}`, `pon el ${q} al ${enPalabras(n)}`, `pon el ${q} en ${enPalabras(n)}`])).map((f) => ['frase', f]),
    ...MINUTOS.flatMap((n) => [`temporizador de ${plural(n)}`, `pon un temporizador de ${plural(n)}`]).map((f) => ['frase', f]),
    ...Object.values(PREFIJOS).flat().map((f) => ['prefijo', f]),
    ...VERBOS.map((f) => ['verbo', f]),
    ...apps.flatMap(decir).map((f) => ['app', f])
  ];
  return [...new Set(lineas.map((l) => l.join('\t')))].join('\n');
}

const EXACTAS = new Map(Object.entries(FRASES).flatMap(([k, v]) => v.map((f) => [limpiar(f), k])));
const porLargo = (lista) => lista.map((f) => limpiar(f).split(' ')).sort((a, b) => b.length - a.length);
const INICIOS = Object.entries(PREFIJOS).map(([accion, v]) => [accion, porLargo(v)]);
const VERBOS_L = porLargo(VERBOS);

// Cuántas letras cambian entre dos palabras.
function distancia(a, b) {
  let fila = Array.from({ length: b.length + 1 }, (_, i) => i);
  for (let i = 1; i <= a.length; i++) {
    const nueva = [i];
    for (let j = 1; j <= b.length; j++) nueva[j] = Math.min(fila[j] + 1, nueva[j - 1] + 1, fila[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
    fila = nueva;
  }
  return fila[b.length];
}
// La app que más se parece a lo dicho; null si ninguna se parece bastante.
function buscarApp(dicho, apps) {
  const d = limpiar(dicho).replace(/ /g, '');
  if (d.length < 2) return null;
  let mejor = null;
  for (const app of apps) {
    for (const forma of decir(app)) {
      const f = limpiar(forma).replace(/ /g, '');
      const lejos = f === d ? 0 : distancia(d, f) / Math.max(d.length, f.length);
      if (lejos === 0) return app;
      if (d.length >= 4 && lejos <= 0.25 && (!mejor || lejos < mejor.lejos)) mejor = { app, lejos };
    }
  }
  return mejor?.app ?? null;
}

// Lo que sigue tras las primeras n palabras, tal como se dijo.
const despues = (texto, n) => texto.trim().split(/\s+/).slice(n).join(' ').replace(/^[\s,.:;]+/, '');
const mayuscula = (t) => t.charAt(0).toUpperCase() + t.slice(1);
const empieza = (palabras, inicio) => inicio.every((p, i) => palabras[i] === p);

// { accion, valor?, texto?, app? }. Sin sentido claro: { accion: 'duda', texto }.
function interpretar(texto, apps = []) {
  const dicho = String(texto ?? '').replace(/\s+/g, ' ').trim();
  // "Claude" casi nunca se oye bien escrito.
  const llano = limpiar(dicho).replace(/^((?:(?:preguntale|pregunta|dile|pidele) a|oye) )?(?:cloude?|clod|claud|clot|clau)\b/, '$1claude');
  const exacta = EXACTAS.get(llano);
  if (exacta) {
    const [accion, valor] = exacta.split(':');
    return { accion, valor };
  }
  const cifras = limpiar(aCifras(dicho));
  for (const [re, leer] of NUMERICAS) {
    const m = re.exec(cifras);
    const r = m && leer(m);
    if (r) return r;
  }
  const palabras = llano.split(' ');
  for (const [accion, inicios] of INICIOS) {
    const inicio = inicios.find((i) => empieza(palabras, i));
    const resto = inicio && despues(dicho, inicio.length);
    if (resto) return { accion, texto: mayuscula(resto) };
  }
  for (const v of VERBOS_L) {
    if (!empieza(palabras, v) || palabras.length === v.length) continue;
    const app = buscarApp(palabras.slice(v.length).join(' '), apps);
    if (app) return { accion: 'app', app };
  }
  return { accion: 'duda', texto: mayuscula(dicho) };
}

module.exports = { vocabulario, interpretar };
