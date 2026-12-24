// Íconos de páginas web: muchos son un dibujo transparente de un solo tono, que se
// pierde sobre un fondo parecido. Se marcan para ponerles una placa detrás.
window.IconoWeb = {
  revisar(img) {
    const mirar = () => {
      const n = 32;
      const lienzo = new OffscreenCanvas(n, n).getContext('2d', { willReadFrequently: true });
      lienzo.drawImage(img, 0, 0, n, n);
      const { data } = lienzo.getImageData(0, 0, n, n);
      let claros = 0;
      let oscuros = 0;
      let vacios = 0;
      for (let i = 0; i < data.length; i += 4) {
        const luz = 0.3 * data[i] + 0.59 * data[i + 1] + 0.11 * data[i + 2];
        if (data[i + 3] < 128) vacios++;
        else if (luz < 75) oscuros++;
        else if (luz > 215) claros++;
      }
      const dibujo = n * n - vacios;
      if (vacios < n * n * 0.1 || !dibujo) return; // ya trae su fondo
      img.classList.toggle('tono-oscuro', oscuros / dibujo > 0.85);
      img.classList.toggle('tono-claro', claros / dibujo > 0.85);
    };
    if (img.complete && img.naturalWidth) mirar();
    else img.addEventListener('load', mirar, { once: true });
  }
};
