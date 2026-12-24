// Accesos directos a páginas web: entender la dirección y leer de la página su nombre
// y su ícono.
const LOCAL = /^(localhost|127\.|10\.|192\.168\.|\[::1\])/i;

// "youtube.com" → "https://youtube.com/". null si no es una página web.
function direccion(texto) {
  let t = String(texto ?? '').trim();
  if (!t || t.length > 2000 || /\s/.test(t)) return null;
  if (!/^[a-z][a-z\d+.-]*:\/\//i.test(t)) t = `${LOCAL.test(t) ? 'http' : 'https'}://${t}`;
  try {
    const u = new URL(t);
    if (!['http:', 'https:'].includes(u.protocol) || u.username || u.password) return null;
    return u.hostname.includes('.') || LOCAL.test(u.hostname) ? u.href : null;
  } catch {
    return null;
  }
}

const ENTIDADES = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ' };
const texto = (t) => String(t ?? '')
  .replace(/&(?:#(\d{1,7})|#x([\da-f]{1,6})|([a-z]+));/gi, (todo, d, h, n) => {
    if (n) return ENTIDADES[n.toLowerCase()] ?? todo;
    const c = d ? Number(d) : parseInt(h, 16);
    return c > 0 && c <= 0x10ffff ? String.fromCodePoint(c) : '';
  })
  .replace(/[\u0000-\u001f\u007f-\u009f\u200b-\u200f\u202a-\u202e\u2066-\u2069]/g, ' ').replace(/\s+/g, ' ').trim();
const limpiarNombre = (t) => texto(t).slice(0, 40).trim();

const atributos = (etiqueta) => Object.fromEntries([...etiqueta.matchAll(/([a-z:-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))/gi)].map((m) => [m[1].toLowerCase(), m[2] ?? m[3] ?? m[4]]));

// Sin sesión iniciada, estas solo muestran su página de acceso: el nombre va aparte.
const CONOCIDAS = {
  'gmail.com': 'Gmail',
  'mail.google.com': 'Gmail',
  'calendar.google.com': 'Calendario',
  'drive.google.com': 'Drive',
  'docs.google.com': 'Documentos',
  'photos.google.com': 'Fotos',
  'meet.google.com': 'Meet',
  'outlook.live.com': 'Outlook',
  'outlook.office.com': 'Outlook',
  'teams.microsoft.com': 'Teams'
};
const conocida = (url) => CONOCIDAS[new URL(url).hostname.replace(/^www\./, '')];
// Llevó a otro sitio a iniciar sesión: su nombre y su ícono no son los de la página.
const esAcceso = (url, final) => new URL(url).hostname !== new URL(final).hostname && /(^|[./-])(accounts?|login|signin|sso|auth)([./-]|$)/i.test(new URL(final).hostname + new URL(final).pathname);

function porDefecto(url) {
  if (conocida(url)) return conocida(url);
  const { hostname, port } = new URL(url);
  const sitio = hostname.replace(/^www\./, '');
  return port ? `${sitio}:${port}` : sitio[0].toUpperCase() + sitio.slice(1);
}

// { nombre, iconos: [url, del mejor al peor] }
function leer(html, url) {
  const etiquetas = [...html.matchAll(/<(meta|link)\b[^>]*>/gi)].map((m) => ({ tipo: m[1].toLowerCase(), ...atributos(m[0]) }));
  const meta = (n) => limpiarNombre(etiquetas.find((e) => e.tipo === 'meta' && (e.name ?? e.property ?? '').toLowerCase() === n)?.content);
  // El título suele traer más que el nombre: "Inicio | Mi tienda".
  const titulo = limpiarNombre(texto(/<title[^>]*>([^<]*)/i.exec(html)?.[1]).split(/\s+[|·–—-]\s+/)[0]);
  const puntos = (e) => {
    const rel = e.rel.toLowerCase();
    if (rel.includes('mask')) return -1;
    if (rel.includes('apple-touch-icon')) return 180;
    if (/svg/i.test(e.type ?? '') || /\.svg($|\?)/i.test(e.href)) return 128;
    return Math.min(parseInt(e.sizes, 10) || 16, 256);
  };
  const iconos = etiquetas
    .filter((e) => e.tipo === 'link' && e.href && /icon/i.test(e.rel ?? '') && puntos(e) > 0)
    .sort((a, b) => puntos(b) - puntos(a))
    .map((e) => {
      try {
        return new URL(texto(e.href), url).href;
      } catch {
        return '';
      }
    });
  return {
    nombre: meta('application-name') || meta('og:site_name') || titulo || porDefecto(url),
    iconos: [...new Set([...iconos, new URL('/favicon.ico', url).href])].filter((u) => /^https?:/.test(u)).slice(0, 5)
  };
}

// El tipo se reconoce por el contenido, no por lo que diga el sitio.
function tipoImagen(b) {
  const inicio = b.subarray(0, 12).toString('latin1');
  if (inicio.startsWith('\x89PNG')) return 'image/png';
  if (inicio.startsWith('\xff\xd8\xff')) return 'image/jpeg';
  if (inicio.startsWith('GIF8')) return 'image/gif';
  if (inicio.startsWith('RIFF') && inicio.endsWith('WEBP')) return 'image/webp';
  if (inicio.startsWith('\0\0\x01\0')) return 'image/x-icon';
  return /^\s*(<\?xml[^>]*>\s*)?(<!--[\s\S]*?-->\s*)*<svg[\s>]/i.test(b.subarray(0, 1000).toString('utf8')) ? 'image/svg+xml' : null;
}

module.exports = { direccion, conocida, esAcceso, leer, limpiarNombre, porDefecto, tipoImagen };
