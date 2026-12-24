// El mes, con la semana desde el lunes y un punto por cada cosa del día.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const cont = $('#dias');
  const PUNTOS = 4;
  let mes = null; // primer día del mes a la vista
  let elegido = null; // ms, inicio del día
  let alElegir = () => {};
  let cosasDe = () => []; // [{ tipo: 'tarea' | 'claude', hecha }]

  const inicio = (f) => new Date(f).setHours(0, 0, 0, 0);
  const primero = (f) => new Date(new Date(f).getFullYear(), new Date(f).getMonth(), 1);
  const mas = (f, n) => {
    const d = new Date(f);
    return new Date(d.getFullYear(), d.getMonth(), d.getDate() + n).getTime();
  };

  function celda(f, hoy) {
    const b = document.createElement('button');
    b.className = 'dia';
    b.dataset.dia = f;
    b.append(String(new Date(f).getDate()));
    b.classList.toggle('hoy', f === hoy);
    b.classList.toggle('pasado', f < hoy);
    b.setAttribute('aria-pressed', String(f === elegido));
    if (f === hoy) b.setAttribute('aria-current', 'date');
    b.tabIndex = -1;
    const cosas = cosasDe(f);
    if (cosas.length) {
      const puntos = document.createElement('span');
      puntos.className = 'puntos';
      for (const c of cosas.slice(0, PUNTOS)) {
        const i = document.createElement('i');
        i.className = c.hecha ? 'hecha' : c.tipo;
        puntos.append(i);
      }
      if (cosas.length > PUNTOS) puntos.append(`+${cosas.length - PUNTOS}`);
      b.append(puntos);
    }
    const n = cosas.filter((c) => c.tipo === 'tarea' && !c.hecha).length;
    const nombre = new Date(f).toLocaleDateString('es-CL', { weekday: 'long', day: 'numeric', month: 'long' });
    b.setAttribute('aria-label', nombre + (n ? `, ${n === 1 ? '1 tarea' : `${n} tareas`}` : ''));
    return b;
  }

  function pintar() {
    const hoy = inicio(Date.now());
    const nombre = mes.toLocaleDateString('es-CL', { month: 'long', year: 'numeric' }).replace(' de ', ' ');
    $('#mes-nombre').textContent = nombre[0].toUpperCase() + nombre.slice(1);
    $('#ir-hoy').hidden = elegido === hoy && +mes === +primero(hoy);
    const conFoco = cont.contains(document.activeElement);
    const huecos = (mes.getDay() + 6) % 7;
    const total = new Date(mes.getFullYear(), mes.getMonth() + 1, 0).getDate();
    // Cuatro, cinco o seis semanas en el mismo alto: cambiar de mes no mueve el panel.
    cont.replaceChildren(...Array.from({ length: Math.ceil((huecos + total) / 7) * 7 }, (_, i) => {
      const n = i - huecos + 1;
      return n >= 1 && n <= total ? celda(new Date(mes.getFullYear(), mes.getMonth(), n).getTime(), hoy) : document.createElement('span');
    }));
    // Con el teclado se entra por un solo día y se sigue con las flechas.
    const entrada = cont.querySelector('[aria-pressed="true"]') ?? cont.querySelector('.hoy') ?? cont.querySelector('.dia');
    entrada.tabIndex = 0;
    if (conFoco) entrada.focus();
  }

  function elegir(f, { sonar = true } = {}) {
    elegido = inicio(f);
    mes = primero(elegido);
    pintar();
    if (sonar) window.orilla?.sonar('toque');
    alElegir(elegido);
  }
  function mover(n) {
    mes = new Date(mes.getFullYear(), mes.getMonth() + n, 1);
    window.orilla?.sonar('pagina');
    pintar();
  }

  $('#mes-antes').addEventListener('click', () => mover(-1));
  $('#mes-despues').addEventListener('click', () => mover(1));
  $('#ir-hoy').addEventListener('click', () => elegir(Date.now()));
  cont.addEventListener('click', (e) => {
    const b = e.target.closest('.dia');
    if (b) elegir(Number(b.dataset.dia));
  });
  const PASOS = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };
  cont.addEventListener('keydown', (e) => {
    const f = Number(e.target.dataset?.dia);
    if (!f) return;
    if (PASOS[e.key]) elegir(mas(f, PASOS[e.key]));
    else if (e.key === 'PageUp') mover(-1);
    else if (e.key === 'PageDown') mover(1);
    else return;
    e.preventDefault();
  });

  window.Mes = {
    iniciar(op) {
      alElegir = op.alElegir;
      cosasDe = op.cosasDe;
      elegir(Date.now(), { sonar: false });
    },
    pintar,
    elegir,
    inicio
  };
})();
