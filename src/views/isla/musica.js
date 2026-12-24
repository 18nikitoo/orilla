// Página de música, y barritas y carátula de la isla chica: lo que suena en cualquier app.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const body = document.body;
  const avance = $('#musica-avance');
  let ahora = { hay: false };
  let arrastrando = false;
  let sonoEn = 0; // última vez que se oyó algo
  const RECIENTE = 60e3; // en pausa, la carátula se queda este rato en la isla chica
  let turno = 0; // descarta respuestas viejas si llegan desordenadas

  function reloj(ms) {
    const s = Math.max(0, Math.floor(ms / 1000));
    const h = Math.floor(s / 3600);
    const m = Math.floor(s / 60) % 60;
    return `${h ? `${h}:${String(m).padStart(2, '0')}` : m}:${String(s % 60).padStart(2, '0')}`;
  }

  function pintarAvance(pos) {
    avance.style.setProperty('--lleno', `${ahora.dur ? (pos / ahora.dur) * 100 : 0}%`);
    avance.setAttribute('aria-valuetext', `${reloj(pos)} de ${reloj(ahora.dur)}`);
    $('#musica-pos').textContent = reloj(pos);
    $('#musica-resta').textContent = `-${reloj(ahora.dur - pos)}`;
  }

  let caratula;
  async function pintarCaratula(src) {
    if (src === caratula) return;
    caratula = src;
    for (const img of [$('#musica-caratula'), $('#mini-caratula img')]) {
      if (src) img.src = src;
      else img.removeAttribute('src');
      img.hidden = !src;
    }
    let tonos;
    if (src) {
      const img = $('#musica-caratula');
      tonos = await img.decode().then(() => window.Tono.deImagen(img), () => undefined);
      if (src !== caratula) return; // ya cambió de canción
    }
    window.Tono.aplicar($('.marco'), tonos);
  }
  window.Tono.aplicar($('.marco'));

  function pintar() {
    const m = ahora;
    if (m.hay && m.suena) sonoEn = Date.now();
    body.classList.toggle('suena', !!(m.hay && m.suena));
    body.classList.toggle('con-musica', m.hay && (body.classList.contains('abierto') || Date.now() - sonoEn < RECIENTE));
    $('#musica-nada').hidden = m.hay;
    $('#musica-algo').hidden = !m.hay;
    if (!m.hay) return;
    // Vienen de otras apps: siempre como texto plano.
    $('#musica-titulo').textContent = m.titulo || 'Sin título';
    $('#musica-artista').textContent = m.artista;
    $('#musica-app').textContent = m.app;
    pintarCaratula(m.caratula);
    $('#musica-pausa').setAttribute('aria-label', m.suena ? 'Pausar' : 'Reproducir');
    $('#musica-pausa').disabled = !m.puede.pausa;
    $('#musica-antes').disabled = !m.puede.anterior;
    $('#musica-despues').disabled = !m.puede.siguiente;
    // Radios y transmisiones en vivo no tienen duración.
    $('#musica-tiempo').hidden = !m.dur;
    avance.disabled = !m.puede.ir;
    avance.max = m.dur;
    if (!arrastrando) {
      avance.value = m.pos;
      pintarAvance(m.pos);
    }
  }

  async function pedir(promesa) {
    const mio = ++turno;
    const r = await promesa;
    if (mio !== turno || !r) return;
    ahora = r;
    pintar();
  }
  const leer = () => pedir(window.orilla?.musica.leer());
  const hacer = (accion, valor) => pedir(window.orilla?.musica.hacer(accion, valor));

  $('#musica-pausa').addEventListener('click', () => {
    ahora.suena = !ahora.suena; // responde al toque; la lectura siguiente confirma
    pintar();
    hacer('pausa');
  });
  $('#musica-antes').addEventListener('click', () => hacer('anterior'));
  $('#musica-despues').addEventListener('click', () => hacer('siguiente'));
  avance.addEventListener('input', () => {
    arrastrando = true;
    pintarAvance(Number(avance.value));
  });
  avance.addEventListener('change', async () => {
    ahora.pos = Number(avance.value);
    await hacer('ir', ahora.pos);
    arrastrando = false;
  });

  // --- Volumen y dónde suena: se abren bajo los botones, uno a la vez ---
  const EXTRAS = { 'musica-sonido': 'musica-volumen', 'musica-salida': 'musica-salidas' };
  function extra(boton) {
    for (const [b, caja] of Object.entries(EXTRAS)) {
      const abrir = b === boton && $(`#${caja}`).hidden;
      $(`#${caja}`).hidden = !abrir;
      $(`#${b}`).setAttribute('aria-expanded', String(abrir));
    }
    window.Raton.revisar();
  }
  function pintarSalidas(lista) {
    $('#musica-salidas').replaceChildren(...(lista ?? []).map((s) => {
      const b = document.createElement('button');
      b.setAttribute('role', 'radio');
      b.setAttribute('aria-checked', String(s.actual));
      b.textContent = b.title = s.nombre;
      b.addEventListener('click', async () => pintarSalidas(await window.orilla.elegirSalida(s.id)));
      return b;
    }));
  }
  $('#musica-sonido').addEventListener('click', () => extra('musica-sonido'));
  $('#musica-salida').addEventListener('click', async () => {
    if ($('#musica-salidas').hidden) pintarSalidas(await window.orilla?.salidas());
    extra('musica-salida');
  });
  window.addEventListener('pagina', () => extra(null));

  // Solo se consulta con la isla a la vista, y más seguido si está abierta.
  let vuelta = 0;
  setInterval(() => {
    if (!body.classList.contains('visible') || arrastrando) return;
    if (body.classList.contains('abierto') || vuelta++ % 2 === 0) leer();
  }, 1000);
  window.addEventListener('isla-visible', leer);
  window.addEventListener('isla-abierta', leer);

  window.__musica = {
    ejemplo: () => {
      turno++;
      ahora = { hay: true, titulo: 'Canción de ejemplo', artista: 'Artista', app: 'Spotify', suena: true, pos: 96e3, dur: 291e3, puede: { pausa: true, anterior: true, siguiente: true, ir: true }, caratula: window.__caratulaEjemplo ?? null };
      pintar();
    }
  };
  pintar();
})();
