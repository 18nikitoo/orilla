// Calendario del mes, con la semana desde el lunes.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const dias = $('#cal-dias');
  let mes = null; // primer día del mes a la vista

  const primero = (f) => new Date(f.getFullYear(), f.getMonth(), 1);

  function pintar() {
    const hoy = new Date();
    const nombre = mes.toLocaleDateString('es-CL', { month: 'long', year: 'numeric' }).replace(' de ', ' ');
    $('#cal-mes').textContent = nombre[0].toUpperCase() + nombre.slice(1);
    const huecos = (mes.getDay() + 6) % 7;
    const total = new Date(mes.getFullYear(), mes.getMonth() + 1, 0).getDate();
    const celdas = [];
    // Siempre seis semanas: cambiar de mes no mueve el panel.
    for (let i = 0; i < 42; i++) {
      const n = i - huecos + 1;
      const s = document.createElement('span');
      if (n >= 1 && n <= total) {
        s.textContent = n;
        if (i % 7 > 4) s.className = 'finde';
        if (n === hoy.getDate() && mes.getTime() === primero(hoy).getTime()) {
          s.className = 'hoy';
          s.setAttribute('aria-current', 'date');
        }
      }
      celdas.push(s);
    }
    dias.replaceChildren(...celdas);
  }

  const mover = (n) => {
    mes = new Date(mes.getFullYear(), mes.getMonth() + n, 1);
    pintar();
  };
  const volverAHoy = () => {
    mes = primero(new Date());
    pintar();
  };
  $('#cal-antes').addEventListener('click', () => mover(-1));
  $('#cal-despues').addEventListener('click', () => mover(1));
  $('#cal-grande').addEventListener('click', () => {
    window.__isla.cerrar();
    window.orilla?.abrirCalendario();
  });
  $('#cal-mes').addEventListener('click', volverAHoy);
  // Al llegar a la página se parte siempre en hoy (también tras medianoche).
  window.addEventListener('pagina', (e) => e.detail === 'calendario' && volverAHoy());
  window.addEventListener('isla-visible', volverAHoy);
  volverAHoy();
})();
