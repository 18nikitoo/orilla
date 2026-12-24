// Números dichos en palabras: "treinta y cinco" <-> 35, hasta 199.
const HASTA_29 = ['cero', 'uno', 'dos', 'tres', 'cuatro', 'cinco', 'seis', 'siete', 'ocho', 'nueve', 'diez', 'once', 'doce', 'trece', 'catorce', 'quince', 'dieciséis', 'diecisiete', 'dieciocho', 'diecinueve', 'veinte', 'veintiuno', 'veintidós', 'veintitrés', 'veinticuatro', 'veinticinco', 'veintiséis', 'veintisiete', 'veintiocho', 'veintinueve'];
const DECENAS = { 3: 'treinta', 4: 'cuarenta', 5: 'cincuenta', 6: 'sesenta', 7: 'setenta', 8: 'ochenta', 9: 'noventa' };

function enPalabras(n) {
  if (n < 30) return HASTA_29[n];
  if (n < 100) return DECENAS[Math.floor(n / 10)] + (n % 10 ? ` y ${HASTA_29[n % 10]}` : '');
  return n === 100 ? 'cien' : `ciento ${enPalabras(n - 100)}`;
}

const sinTildes = (t) => t.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
const VALOR = new Map(Array.from({ length: 200 }, (_, n) => [sinTildes(enPalabras(n)), n]));
VALOR.set('un', 1).set('una', 1);
// Las más largas primero: "treinta y cinco" antes que "treinta".
const PALABRAS = [...VALOR.keys()].sort((a, b) => b.length - a.length).join('|');
// Con tilde o sin ella, para buscar en el texto original.
const PATRON = PALABRAS.replace(/(dieci|veinti)(s)(e)(is)|(veinti)(d)(o)(s)|(veinti)(tr)(e)(s)/g, (...m) => {
  const [ini, antes, vocal, fin] = m.slice(1, 13).filter(Boolean);
  return `${ini}${antes}[${vocal}${{ e: 'é', o: 'ó' }[vocal]}]${fin}`;
});
const valor = (t) => (/^\d+$/.test(t) ? Number(t) : VALOR.get(sinTildes(t)));

// Todos los números en cifras (para órdenes: "volumen al cincuenta").
const aCifras = (t) => t.replace(new RegExp(`(?<![\\p{L}\\d])(?:${PATRON})(?![\\p{L}\\d])`, 'giu'), (p) => valor(p));

// Solo donde se dice una fecha u hora, para no cambiar el resto de la tarea:
// "comprar dos panes a las seis y diez" -> "comprar dos panes a las 6:10"
const N = `\\d{1,2}|${PATRON}`;
const HORA = new RegExp(`(?<!\\p{L})(las?) (${N})(?: (y|menos) (media|cuarto|${N})| (${N}))?(?![\\p{L}\\d:])`, 'giu');
const FECHA = new RegExp(`(?<!\\p{L})(el) (${N})(?= de (?:enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|setiembre|octubre|noviembre|diciembre))`, 'giu');
function fechasEnCifras(texto) {
  return texto
    .replace(HORA, (todo, la, hora, une, resto, pegado, lugar) => {
      const h = valor(hora);
      const min = pegado ? valor(pegado) : resto ? { media: 30, cuarto: 15 }[resto.toLowerCase()] ?? valor(resto) : 0;
      // "la una idea" o "las dos cosas" no son una hora: se exige "a", "para" o "desde" antes.
      if (h > 23 || min > 59 || !/(?:^|\s)(?:a|para|desde)\s+$/i.test(texto.slice(0, lugar))) return todo;
      const total = une?.toLowerCase() === 'menos' ? ((h + 24) * 60 - min) % 1440 : h * 60 + min;
      return `${la} ${Math.floor(total / 60)}${total % 60 ? `:${String(total % 60).padStart(2, '0')}` : ''}`;
    })
    .replace(FECHA, (_t, el, n) => `${el} ${valor(n)}`);
}

module.exports = { enPalabras, aCifras, fechasEnCifras };
