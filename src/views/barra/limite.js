// Límite de Claude en la barra: cápsula junto a la mascota y su detalle al tocarla.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const { estado } = window.__barra;
  const caja = $('#limite');
  const boton = $('#limite-boton');
  const detalle = $('#limite-detalle');
  const panel = $('#panel');
  const NOMBRES = { sesion: 'Sesión', semana: 'Semana' };
  let datos = null;

  const hora = (ms) => new Date(ms).toLocaleTimeString('es-CL', { hour: '2-digit', minute: '2-digit', hour12: false });
  const dia = (ms) => new Date(ms).toLocaleDateString('es-CL', { weekday: 'long' });
  const esHoy = (ms) => new Date(ms).toDateString() === new Date().toDateString();

  function renueva(ms) {
    if (!ms) return '';
    const min = Math.ceil((ms - Date.now()) / 60e3);
    if (min <= 0) return 'renovándose';
    if (min < 60) return `se renueva en ${min} min`;
    if (min < 24 * 60) return `se renueva en ${Math.floor(min / 60)} h${min % 60 ? ` ${min % 60} min` : ''}`;
    return `se renueva el ${dia(ms)} ${hora(ms)}`;
  }

  // Una sola frase: lo más urgente primero.
  function nota({ sesion, semana }) {
    if (semana?.usado >= 100) return ['Llegaste al límite de la semana.', true];
    if (sesion?.usado >= 100) return ['Llegaste al límite de la sesión.', true];
    if (sesion?.seAcaba) return [`A este ritmo, la sesión te alcanza hasta las ${hora(sesion.seAcaba)}.`, true];
    if (semana?.seAcaba) return [`A este ritmo, la semana te alcanza hasta ${esHoy(semana.seAcaba) ? `hoy a las ${hora(semana.seAcaba)}` : `el ${dia(semana.seAcaba)}`}.`, true];
    return ['Vas bien: a este ritmo te alcanza.', false];
  }

  function pintarDetalle() {
    if (!datos) return;
    for (const f of detalle.querySelectorAll('.limite-fila')) {
      const d = datos[f.dataset.cual];
      if (d) f.querySelector('small').textContent = renueva(d.renueva);
    }
    const [texto, ojo] = nota(datos);
    $('#limite-nota').textContent = texto;
    $('#limite-nota').classList.toggle('ojo', ojo);
    const min = Math.floor((Date.now() - datos.leido) / 60e3);
    $('#limite-leido').textContent = min < 1 ? 'Recién' : min < 60 ? `Hace ${min} min` : `Hace ${Math.floor(min / 60)} h`;
  }

  function pintar(nuevos) {
    datos = nuevos;
    panel.classList.toggle('con-limite', !!datos);
    boton.disabled = !datos;
    if (!datos) return cerrar();
    for (const el of document.querySelectorAll('[data-cual]')) {
      const d = datos[el.dataset.cual];
      el.hidden = !d;
      if (!d) continue;
      el.querySelector('b').textContent = `${d.usado} %`;
      el.querySelector('.via i').style.width = `${d.usado}%`;
      el.classList.toggle('poco', d.usado >= 80);
      el.classList.toggle('nada', d.usado >= 95);
    }
    const partes = ['sesion', 'semana'].filter((c) => datos[c]).map((c) => `${NOMBRES[c]}: ${datos[c].usado} % usado`);
    boton.setAttribute('aria-label', `Límite de Claude. ${partes.join('. ')}`);
    pintarDetalle();
  }

  // --- Detalle ---
  function abrir() {
    if (!datos || estado.menu || estado.detalle) return;
    estado.detalle = true;
    detalle.hidden = false;
    panel.classList.add('con-detalle');
    boton.setAttribute('aria-expanded', 'true');
    ubicar();
    pintarDetalle();
    window.orilla?.mirarLimite();
    window.Raton.revisar();
  }
  // Centrado sobre la cápsula, sin salirse de la píldora. La sigue si la barra cambia de ancho.
  function ubicar() {
    if (!estado.detalle) return;
    const centro = caja.offsetLeft + caja.offsetWidth / 2;
    const max = Math.max(8, panel.offsetWidth - detalle.offsetWidth - 8);
    detalle.style.left = `${Math.min(max, Math.max(8, centro - detalle.offsetWidth / 2))}px`;
  }
  new ResizeObserver(ubicar).observe(panel);
  function cerrar() {
    if (!estado.detalle) return;
    estado.detalle = false;
    detalle.hidden = true;
    panel.classList.remove('con-detalle');
    boton.setAttribute('aria-expanded', 'false');
    window.Raton.revisar();
    if (!window.Raton.cerca()) window.__barra.ocultar();
  }
  boton.addEventListener('click', () => (estado.detalle ? cerrar() : abrir()));
  window.orilla?.alSalir(cerrar);
  document.addEventListener('keydown', (e) => e.key === 'Escape' && cerrar());
  document.addEventListener('pointerdown', (e) => {
    if (!detalle.contains(e.target) && !caja.contains(e.target)) cerrar();
  });
  setInterval(() => estado.detalle && pintarDetalle(), 15e3);

  // Con muchas apps, la cápsula muestra solo la sesión.
  function acomodar() {
    const zoom = Number(getComputedStyle(document.documentElement).zoom) || 1;
    const apps = document.querySelectorAll('#apps .btn, #sueltas .btn').length;
    // 50 por app, más lo fijo: Inicio, buscar, hora, cápsula entera y mascota.
    panel.classList.toggle('limite-corto', apps * 50 + 560 > Math.min(1060, innerWidth / zoom));
  }
  const mira = new MutationObserver(acomodar);
  for (const s of ['#apps', '#sueltas']) mira.observe($(s), { childList: true });
  window.addEventListener('resize', acomodar);
  acomodar();

  window.orilla?.limite().then(pintar);
  window.orilla?.alLimite(pintar);
})();
