// Páginas de la isla: se cambian con las flechas, los puntos, la rueda del mouse
// (o deslizando en el touchpad) y las flechas del teclado.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const body = document.body;
  const interior = $('.panel-interior');
  const puntos = $('#puntos');
  const ORDEN = ['claude', 'controles', 'musica', 'calendario'];
  const NOMBRES = { claude: 'Claude', controles: 'Controles', musica: 'Música', calendario: 'Calendario' };
  const MADRE = { proyectos: 'claude', fondo: 'controles' }; // subpáginas: cuentan como la página de la que salen

  const guardada = localStorage.getItem('pagina');
  let recordada = ORDEN.includes(guardada) ? guardada : ORDEN[0];
  let animacion = null;
  let pendiente = false; // llegó un aviso de Claude que aún no se ve

  const actual = () => body.dataset.pagina;
  const abierto = () => body.classList.contains('abierto');
  const sinMovimiento = matchMedia('(prefers-reduced-motion: reduce)');

  // sentido: 1 entra desde la derecha, -1 desde la izquierda, 0 sin deslizar.
  function ir(pagina, { sentido = 0, rapido = false } = {}) {
    animacion?.cancel();
    const antes = interior.offsetHeight;
    body.dataset.pagina = pagina;
    body.classList.toggle('rapido', rapido);
    const madre = MADRE[pagina] ?? pagina;
    for (const p of puntos.children) p.setAttribute('aria-current', String(p.dataset.ir === madre));
    if (madre === 'claude') pendiente = false;
    window.dispatchEvent(new CustomEvent('pagina', { detail: pagina }));

    if (!abierto() || !sentido || sinMovimiento.matches) return;
    const op = { duration: 260, easing: 'cubic-bezier(.2, .8, .2, 1)' };
    animacion = interior.animate([{ height: `${antes}px` }, { height: `${interior.offsetHeight}px` }], op);
    animacion.finished.then(() => window.Raton.revisar(), () => {});
    $(`[data-pag="${pagina}"]`).animate([{ transform: `translateX(${sentido * 40}px)`, opacity: 0 }, { transform: 'none', opacity: 1 }], op);
  }

  // Cambio hecho por la persona: se recuerda para la próxima vez.
  function elegir(pagina, sentido) {
    if (pagina === actual()) return;
    window.orilla?.sonar('pagina');
    recordada = pagina;
    localStorage.setItem('pagina', pagina);
    ir(pagina, { sentido });
  }
  function mover(sentido) {
    const i = ORDEN.indexOf(MADRE[actual()] ?? actual());
    elegir(ORDEN[(i + sentido + ORDEN.length) % ORDEN.length], sentido);
  }

  for (const p of ORDEN) {
    const b = document.createElement('button');
    b.className = 'punto-pagina';
    b.dataset.ir = p;
    b.title = NOMBRES[p];
    b.setAttribute('aria-label', NOMBRES[p]);
    b.addEventListener('click', () => elegir(p, Math.sign(ORDEN.indexOf(p) - ORDEN.indexOf(MADRE[actual()] ?? actual())) || -1));
    puntos.append(b);
  }
  $('#pag-antes').addEventListener('click', () => mover(-1));
  $('#pag-despues').addEventListener('click', () => mover(1));

  // Rueda o touchpad: una página por gesto, aunque el gesto mande muchos eventos.
  let ultimoGesto = 0;
  let gastado = false;
  $('#isla').addEventListener('wheel', (e) => {
    if (!abierto() || e.ctrlKey) return;
    for (let el = e.target; el && el !== interior; el = el.parentElement) {
      if (el.scrollHeight > el.clientHeight + 1 && /auto|scroll/.test(getComputedStyle(el).overflowY)) return; // esa lista se desliza
    }
    const ahora = Date.now();
    if (ahora - ultimoGesto > 180) gastado = false;
    ultimoGesto = ahora;
    const d = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    if (gastado || Math.abs(d) < 4) return;
    gastado = true;
    mover(Math.sign(d));
  }, { passive: true });

  document.addEventListener('keydown', (e) => {
    if (!abierto() || e.altKey || e.ctrlKey || e.target.matches('input')) return;
    if (e.key === 'ArrowRight') mover(1);
    else if (e.key === 'ArrowLeft') mover(-1);
  });

  window.orilla?.alAvisos((_r, nuevo) => {
    if (nuevo && !(abierto() && actual() === 'claude')) pendiente = true;
  });

  window.__paginas = {
    ir,
    actual,
    // La que corresponde al abrir con el botón: lo nuevo de Claude o la última usada.
    alAbrir: () => ir(pendiente ? 'claude' : recordada)
  };
  ir(recordada);
})();
