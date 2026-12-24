// Batería real del notebook, en todos los .bateria de la vista.
(() => {
  function pintar(b) {
    const pct = Math.round(b.level * 100);
    for (const el of document.querySelectorAll('.bateria')) {
      el.querySelector('.pct').textContent = `${pct}%`;
      el.querySelector('.carga').setAttribute('width', String(Math.max(2, (19 * pct) / 100)));
      el.classList.toggle('enchufada', b.charging);
      el.classList.toggle('baja', pct <= 20 && !b.charging);
      el.title = b.charging ? 'Enchufado' : 'Con batería';
    }
  }
  navigator.getBattery?.().then((b) => {
    pintar(b);
    b.addEventListener('levelchange', () => pintar(b));
    b.addEventListener('chargingchange', () => pintar(b));
  });
})();
