// Versiones "1.2.3" y lo que trae una publicación de GitHub.
const partes = (v) => /^v?(\d+)\.(\d+)\.(\d+)$/.exec(String(v))?.slice(1).map(Number);

// ¿Es `a` más nueva que `b`? Lo que no parezca una versión, no.
function masNueva(a, b) {
  const [x, y] = [partes(a), partes(b)];
  if (!x || !y) return false;
  const i = x.findIndex((n, k) => n !== y[k]);
  return i >= 0 && x[i] > y[i];
}

// De la respuesta de GitHub a { version, url, huella, tamano }, o null si le falta algo.
// Solo sirve un instalador de este mismo repositorio y con su huella SHA-256.
function instaladorDe(publicacion, repositorio) {
  const version = partes(publicacion?.tag_name)?.join('.');
  if (!version || publicacion.draft || publicacion.prerelease) return null;
  const a = [].concat(publicacion.assets ?? []).find((x) => x?.name === `Orilla-Instalador-${version}.exe`);
  const huella = /^sha256:([0-9a-f]{64})$/.exec(a?.digest)?.[1];
  const url = `https://github.com/${repositorio}/releases/download/v${version}/Orilla-Instalador-${version}.exe`;
  if (!huella || a.browser_download_url !== url || !(a.size > 0)) return null;
  return { version, url, huella, tamano: a.size };
}

module.exports = { masNueva, instaladorDe };
