// Colores de una carátula para teñir el fondo de Música. Salen siempre lo
// bastante oscuros para que el texto blanco se lea encima.
(() => {
  const LADO = 32;
  const lienzo = document.createElement('canvas');
  lienzo.width = lienzo.height = LADO;
  const ctx = lienzo.getContext('2d', { willReadFrequently: true });

  function aHsl(r, g, b) {
    r /= 255; g /= 255; b /= 255;
    const max = Math.max(r, g, b);
    const min = Math.min(r, g, b);
    const d = max - min;
    const l = (max + min) / 2;
    if (!d) return [0, 0, l];
    const h = max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
    return [h * 60, d / (1 - Math.abs(2 * l - 1)), l];
  }
  function luz(h, s, l) {
    const f = (n) => {
      const k = (n + h / 30) % 12;
      const c = l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(k - 3, 9 - k, 1));
      return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    };
    return 0.2126 * f(0) + 0.7152 * f(8) + 0.0722 * f(4);
  }
  const css = ([h, s, l]) => `hsl(${Math.round(h)} ${Math.round(s * 100)}% ${Math.round(l * 100)}%)`;
  // Baja el color hasta que el blanco encima tenga contraste de 5 a 1 o más.
  function oscurecer([h, s, l], tope = 0.16) {
    while (l > 0.05 && luz(h, s, l) > tope) l -= 0.01;
    return [h, s, l];
  }

  // Devuelve { tono1, tono2, hondo, claro } en CSS.
  function deImagen(img) {
    ctx.clearRect(0, 0, LADO, LADO);
    ctx.drawImage(img, 0, 0, LADO, LADO);
    const px = ctx.getImageData(0, 0, LADO, LADO).data;
    // Doce familias de color; pesan más los colores vivos que los apagados.
    const familias = Array.from({ length: 12 }, () => ({ peso: 0, s: 0, l: 0, x: 0, y: 0 }));
    let gris = 0;
    for (let i = 0; i < px.length; i += 4) {
      const [h, s, l] = aHsl(px[i], px[i + 1], px[i + 2]);
      const peso = s * (1 - Math.abs(2 * l - 1));
      if (peso < 0.12) { gris++; continue; }
      const f = familias[Math.floor(h / 30) % 12];
      f.peso += peso; f.s += s * peso; f.l += l * peso;
      f.x += Math.cos((h * Math.PI) / 180) * peso;
      f.y += Math.sin((h * Math.PI) / 180) * peso;
    }
    const color = (f) => [((Math.atan2(f.y, f.x) * 180) / Math.PI + 360) % 360, Math.min(0.9, f.s / f.peso), Math.max(0.42, f.l / f.peso)];
    const orden = familias.filter((f) => f.peso > 0).sort((a, b) => b.peso - a.peso);
    // Portada en blanco y negro: grises tibios.
    const uno = orden.length && gris < LADO * LADO * 0.985 ? color(orden[0]) : [30, 0.06, 0.42];
    const dos = orden[1] && orden[1].peso > orden[0].peso * 0.12 ? color(orden[1]) : [(uno[0] + 25) % 360, uno[1], uno[2] * 0.8];
    return {
      tono1: css(oscurecer(uno)),
      tono2: css(oscurecer(dos)),
      hondo: css(oscurecer([uno[0], uno[1] * 0.8, 0.2], 0.03)),
      claro: css([uno[0], Math.max(uno[1], 0.1), 0.68])
    };
  }

  const PROPIEDADES = { tono1: '--tono1', tono2: '--tono2', hondo: '--tono-hondo', claro: '--tono-claro' };
  const ORIGINAL = { tono1: '#8F4227', tono2: '#6B3A56', hondo: '#33180F', claro: '#E8A58C' }; // sin carátula: terracota
  window.Tono = {
    deImagen,
    aplicar(el, tonos = ORIGINAL) {
      for (const [k, p] of Object.entries(PROPIEDADES)) el.style.setProperty(p, tonos[k]);
    }
  };
})();
