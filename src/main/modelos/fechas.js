// Entiende fechas escritas en español dentro de una tarea:
// "Grabar el video mañana a las 18:00" -> { texto: 'Grabar el video', fecha, conHora: true }
const DIAS = ['domingo', 'lunes', 'martes', 'miercoles', 'jueves', 'viernes', 'sabado'];
const MESES = ['enero', 'febrero', 'marzo', 'abril', 'mayo', 'junio', 'julio', 'agosto', 'septiembre', 'octubre', 'noviembre', 'diciembre'];
const NUMEROS = { un: 1, una: 1, dos: 2, tres: 3, cuatro: 4, cinco: 5, seis: 6, siete: 7, ocho: 8, nueve: 9, diez: 10, quince: 15, veinte: 20, treinta: 30 };
const N = `\\d{1,3}|${Object.keys(NUMEROS).join('|')}`;
const numero = (t) => NUMEROS[t] ?? Number(t);

// Sin tildes y en minúsculas, conservando el largo para poder recortar el original.
const CON = 'áéíóúüñ';
const SIN = 'aeiouun';
const plano = (t) => [...t.toLowerCase()].map((c) => SIN[CON.indexOf(c)] ?? c).join('');

const dia = (base, mas = 0) => new Date(base.getFullYear(), base.getMonth(), base.getDate() + mas);
function fechaDe(ahora, d, mes, anio) {
  let a = anio ?? ahora.getFullYear();
  let m = mes ?? ahora.getMonth();
  if (a < 100) a += 2000;
  let f = new Date(a, m, d);
  if (f.getDate() !== d || f.getMonth() !== m) return null; // 31/02
  // Ya pasó y no se dijo el año (o el mes): es la próxima.
  if (f < dia(ahora) && anio == null) {
    f = mes == null ? new Date(a, m + 1, d) : new Date(a + 1, m, d);
    if (f.getDate() !== d) return null;
  }
  return f;
}

// Cada regla devuelve { dia }, { momento } o null si no era una fecha.
const REGLAS_DIA = [
  [new RegExp(`\\b(?:dentro de|en) (${N}) (minutos?|min|horas?|dias?|semanas?|mes|meses)\\b`), (m, ahora) => {
    const n = numero(m[1]);
    if (/^min/.test(m[2])) return { momento: new Date(ahora.getTime() + n * 60e3) };
    if (/^hora/.test(m[2])) return { momento: new Date(ahora.getTime() + n * 36e5) };
    if (/^mes/.test(m[2])) return { dia: new Date(ahora.getFullYear(), ahora.getMonth() + n, ahora.getDate()) };
    return { dia: dia(ahora, n * (/^sem/.test(m[2]) ? 7 : 1)) };
  }],
  [/\b(?:dentro de|en) media hora\b/, (_m, ahora) => ({ momento: new Date(ahora.getTime() + 30 * 60e3) })],
  [/\bpasado manana\b/, (_m, ahora) => ({ dia: dia(ahora, 2) })],
  // "mañana", pero no "en la mañana".
  [/(?<!\b(?:la|esta|cada|toda la) )\bmanana\b/, (_m, ahora) => ({ dia: dia(ahora, 1) })],
  [/\bhoy\b/, (_m, ahora) => ({ dia: dia(ahora) })],
  [/\besta (manana|tarde|noche)\b/, (m, ahora) => ({ dia: dia(ahora), parte: m[1] })],
  [new RegExp(`\\b(?:el |este |el proximo |proximo )?(\\d{1,2}) de (${MESES.join('|')}|setiembre)(?: (?:de|del) (\\d{4}))?\\b`), (m, ahora) => {
    const f = fechaDe(ahora, Number(m[1]), m[2] === 'setiembre' ? 8 : MESES.indexOf(m[2]), m[3] && Number(m[3]));
    return f && { dia: f };
  }],
  // 28/12 solo si va con "el", con año, o al final: "1/2 kilo" no es una fecha.
  [/\b(el )?(\d{1,2})[/-](\d{1,2})(?:[/-](\d{4}|\d{2}))?\b(?:(?=(\s*(?:$|[,.;]|a las? )))|)/, (m, ahora) => {
    if (!m[1] && !m[4] && m[5] === undefined) return null;
    const f = m[3] >= 1 && m[3] <= 12 ? fechaDe(ahora, Number(m[2]), m[3] - 1, m[4] && Number(m[4])) : null;
    return f && { dia: f };
  }],
  // "todos los lunes" se repite: todavía no se entiende, así que se deja como texto.
  [new RegExp(`(?<!\\b(?:los|cada) )\\b(?:el |este |proximo |el proximo )?(${DIAS.join('|')})(?: que viene)?\\b`), (m, ahora) => {
    const faltan = (DIAS.indexOf(m[1]) - ahora.getDay() + 7) % 7 || 7;
    return { dia: dia(ahora, faltan) };
  }],
  [/\bel (\d{1,2})(?=\s*(?:$|[,.;]|a las? |de este mes))(?: de este mes)?/, (m, ahora) => {
    const f = fechaDe(ahora, Number(m[1]));
    return f && { dia: f };
  }]
];

const PARTE = { manana: 'am', madrugada: 'am', tarde: 'pm', noche: 'pm' };
const HORA_DE = { manana: 9, tarde: 15, noche: 21 }; // "mañana en la tarde"
// Palabras que pueden seguir a "a las 3". Otro plural ("a las 3 pruebas") no es una hora.
const SIGUEN = ['los', 'las', 'nos', 'es', 'sus', 'mis', 'antes', 'despues', 'lunes', 'martes', 'miercoles', 'jueves', 'viernes', 'horas', 'hrs', 'hs', 'menos'];

const REGLAS_HORA = [
  [/\b(?:a|para|desde) las? (\d{1,2})(?:[:.](\d{2}))?(?: y (media|cuarto))?(?: ?(?:horas|hrs|hs|h)\b)?(?: ?(am|pm|a\.m\.|p\.m\.)(?![a-z])| (?:de|en|por) la (manana|madrugada|tarde|noche)\b)?/, (m, resto) => {
    const sigue = /^\s+([a-z]+)/.exec(resto)?.[1];
    if (!m[2] && !m[3] && !m[4] && !m[5] && sigue && /s$/.test(sigue) && !SIGUEN.includes(sigue)) return null;
    return { h: Number(m[1]), min: m[2] ? Number(m[2]) : { media: 30, cuarto: 15 }[m[3]] ?? 0, parte: m[4]?.replace(/\./g, '') ?? PARTE[m[5]] };
  }],
  [/\b(\d{1,2}):(\d{2})(?: ?(?:horas|hrs|hs|h)\b)?(?: ?(am|pm|a\.m\.|p\.m\.)(?![a-z]))?/, (m) => ({ h: Number(m[1]), min: Number(m[2]), parte: m[3]?.replace(/\./g, ''), exacta: true })],
  [/\b(\d{1,2}) ?(am|pm)\b/, (m) => ({ h: Number(m[1]), min: 0, parte: m[2] })],
  [/\b(?:al |a )mediodia\b/, () => ({ h: 12, min: 0, parte: 'pm' })],
  [/\ba (?:la )?medianoche\b/, () => ({ h: 23, min: 59, exacta: true })],
  [/\b(?:en|por|a) la (manana|tarde|noche)\b/, (m) => ({ h: HORA_DE[m[1]], min: 0, exacta: true, vaga: true })]
];

// A cada regla le llega la hora actual o, si no, lo que sigue después en el texto.
function buscar(texto, reglas, extra) {
  for (const [re, leer] of reglas) {
    const m = re.exec(texto);
    const r = m && leer(m, extra ?? texto.slice(m.index + m[0].length));
    if (r) return { ...r, desde: m.index, hasta: m.index + m[0].length };
  }
  return null;
}

// Hora de 24. Sin "am" o "pm", de 1 a 7 se entiende en la tarde.
function hora24({ h, min, parte, exacta }) {
  if (h > 23 || min > 59) return null;
  if (parte === 'pm' && h < 12) return h + 12;
  if (parte === 'am') return h === 12 ? 0 : h;
  if (!parte && !exacta && h >= 1 && h <= 7) return h + 12;
  return h;
}

// Quita lo entendido y los conectores que quedan sueltos ("para el", "a").
function recortar(original, trozos) {
  let t = original;
  for (const { desde, hasta } of trozos.sort((a, b) => b.desde - a.desde)) {
    const antes = t.slice(0, desde).replace(/(?:\s+(?:para|desde|antes de|antes del|del|el|este))+\s*$/i, ' ');
    t = `${antes} ${t.slice(hasta)}`;
  }
  return t.replace(/\s+/g, ' ').replace(/\s+([,.;:!?])/g, '$1').replace(/^[\s,.;:-]+|[\s,;:-]+$/g, '');
}

// elDia: a qué día va si el texto no dice ninguno (el elegido en el calendario).
function entender(original, ahora = new Date(), elDia = null) {
  const crudo = String(original ?? '').replace(/\s+/g, ' ').trim();
  const nada = { texto: crudo, fecha: null, conHora: false };
  const t = plano(crudo);
  if (t.length !== crudo.length) return nada; // letras que cambian de largo: mejor no recortar
  const d = buscar(t, REGLAS_DIA, ahora);
  // Se tapa el día para que no se lea dos veces.
  const sinDia = d ? t.slice(0, d.desde) + '\u0001'.repeat(d.hasta - d.desde) + t.slice(d.hasta) : t;
  let hora = d?.momento ? null : buscar(sinDia, REGLAS_HORA);
  // "en la tarde" sin día puede ser parte del texto: solo cuenta junto a un día.
  if (hora?.vaga && !d) hora = null;
  let h = hora && hora24(d?.parte && !hora.parte && !hora.exacta ? { ...hora, parte: PARTE[d.parte] } : hora);
  if (h == null) hora = null;
  if (!d && !hora) return elDia ? { ...nada, fecha: +dia(elDia) } : nada;

  let fecha;
  let conHora = true;
  if (d?.momento) {
    fecha = new Date(d.momento);
    fecha.setSeconds(0, 0);
    if (fecha <= ahora) fecha = new Date(fecha.getTime() + 60e3);
  } else {
    fecha = d?.dia ?? dia(elDia ?? ahora);
    if (hora) {
      fecha.setHours(h, hora.min, 0, 0);
      const esHoy = +dia(fecha) === +dia(ahora);
      if (fecha <= ahora && esHoy) {
        // "a las 8" dicho a las 10 de la mañana es a las 20.
        if (!hora.parte && !hora.exacta && h < 12 && new Date(fecha).setHours(h + 12) > ahora) fecha.setHours(h + 12);
        else if (!d) fecha.setDate(fecha.getDate() + 1);
      }
    } else if (d.parte) fecha.setHours(HORA_DE[d.parte], 0, 0, 0);
    else conHora = false;
  }
  const texto = recortar(crudo, [d, hora].filter(Boolean));
  return { texto: texto || crudo, fecha: fecha.getTime(), conHora };
}

module.exports = { entender };
