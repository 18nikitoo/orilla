// Fechas de las tareas en palabras: "hoy", "mañana, 18:00", "lunes", "28 dic".
(() => {
  const DIA = 864e5;
  const inicio = (f) => new Date(f).setHours(0, 0, 0, 0);
  const dias = (f) => Math.round((inicio(f) - inicio(Date.now())) / DIA);
  const hora = (f) => new Date(f).toLocaleTimeString('es-CL', { hour: '2-digit', minute: '2-digit', hour12: false });

  function dia(f) {
    const n = dias(f);
    if (n === 0) return 'hoy';
    if (n === 1) return 'mañana';
    if (n === -1) return 'ayer';
    const d = new Date(f);
    if (n > 1 && n < 7) return d.toLocaleDateString('es-CL', { weekday: 'long' });
    const corta = { day: 'numeric', month: 'short', ...(d.getFullYear() !== new Date().getFullYear() && { year: 'numeric' }) };
    return d.toLocaleDateString('es-CL', corta).replace(/\./g, '').replace(/-/g, ' ');
  }

  // "Te aviso mañana a las 18:00" o "Queda para el lunes".
  function frase({ fecha, conHora }) {
    if (fecha == null) return '';
    const n = dias(fecha);
    const d = dia(fecha);
    const conEl = Math.abs(n) > 1 ? `el ${d}` : d;
    return conHora ? `Te aviso ${conEl} a las ${hora(fecha)}` : `Queda para ${conEl}`;
  }

  window.Cuando = { dias, hora, dia, frase, completa: (t) => (t.fecha == null ? '' : dia(t.fecha) + (t.conHora ? `, ${hora(t.fecha)}` : '')) };
})();
