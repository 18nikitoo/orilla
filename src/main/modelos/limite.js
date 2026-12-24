// Entiende la respuesta de `/usage` de Claude Code. El texto no es un formato
// estable: lo que no se reconoce se ignora y Orilla simplemente no muestra el límite.
const HORA = 3600e3;
const DURA = { sesion: 5 * HORA, semana: 7 * 24 * HORA };
const MESES = ['jan', 'feb', 'mar', 'apr', 'may', 'jun', 'jul', 'aug', 'sep', 'oct', 'nov', 'dec'];

// Cuánto se adelanta una zona horaria a UTC en ese momento, en ms.
function desfase(zona, ms) {
  const p = Object.fromEntries(new Intl.DateTimeFormat('en-US', {
    timeZone: zona, hourCycle: 'h23', year: 'numeric', month: 'numeric', day: 'numeric', hour: 'numeric', minute: 'numeric', second: 'numeric'
  }).formatToParts(ms).map((x) => [x.type, Number(x.value)]));
  return Date.UTC(p.year, p.month - 1, p.day, p.hour, p.minute, p.second) - Math.floor(ms / 1000) * 1000;
}
function enZona(zona, ...partes) {
  const utc = Date.UTC(...partes);
  const cerca = utc - desfase(zona, utc);
  return utc - desfase(zona, cerca);
}

// "Dec 24, 5:30am (America/Santiago)", "Dec 27 at 3pm" o "5:30am" -> ms
function fecha(texto, ahora) {
  const m = /^(?:([a-z]{3})[a-z]*\.? (\d{1,2}),? (?:at )?)?(\d{1,2})(?::(\d{2}))? ?([ap])m(?: \(([\w/+-]+)\))?/i.exec(texto.trim());
  if (!m) return null;
  const mes = m[1] ? MESES.indexOf(m[1].toLowerCase()) : null;
  if (mes === -1) return null;
  const hora = (Number(m[3]) % 12) + (m[5].toLowerCase() === 'p' ? 12 : 0);
  const minuto = Number(m[4] ?? 0);
  let zona = m[6] ?? Intl.DateTimeFormat().resolvedOptions().timeZone;
  try { desfase(zona, ahora); } catch { return null; }
  const hoy = new Date(ahora + desfase(zona, ahora));
  if (mes === null) {
    const t = enZona(zona, hoy.getUTCFullYear(), hoy.getUTCMonth(), hoy.getUTCDate(), hora, minuto);
    return t > ahora ? t : enZona(zona, hoy.getUTCFullYear(), hoy.getUTCMonth(), hoy.getUTCDate() + 1, hora, minuto);
  }
  // No trae el año: el más cercano a hoy.
  return [-1, 0, 1]
    .map((d) => enZona(zona, hoy.getUTCFullYear() + d, mes, Number(m[2]), hora, minuto))
    .reduce((a, b) => (Math.abs(b - ahora) < Math.abs(a - ahora) ? b : a));
}

// Devuelve { sesion, semana }, cada uno { usado, renueva } o null. null si no hay nada.
function leer(texto, ahora = Date.now()) {
  const r = { sesion: null, semana: null };
  for (const linea of String(texto).split('\n')) {
    const m = /^\s*Current (session|week)(?: \(([^)]*)\))?:\s*(\d+(?:\.\d+)?)% used(?:.*?resets (.+))?/i.exec(linea);
    if (!m) continue;
    if (m[2] && !/all models/i.test(m[2])) continue; // límites de un solo modelo
    const cual = m[1].toLowerCase() === 'session' ? 'sesion' : 'semana';
    r[cual] ??= { usado: Math.min(100, Math.round(Number(m[3]))), renueva: m[4] ? fecha(m[4], ahora) : null };
  }
  return r.sesion || r.semana ? r : null;
}

// Si sigue gastando igual que hasta ahora, cuándo se acaba. null: alcanza o es
// muy pronto para saberlo.
function seAcaba(cual, dato, ahora = Date.now()) {
  if (!dato?.renueva || dato.usado < 5 || dato.usado >= 100) return null;
  const pasado = ahora - (dato.renueva - DURA[cual]);
  if (pasado < DURA[cual] * 0.08 || ahora >= dato.renueva) return null;
  const fin = ahora + ((100 - dato.usado) * pasado) / dato.usado;
  return fin < dato.renueva ? Math.round(fin) : null;
}

module.exports = { leer, fecha, seAcaba };
