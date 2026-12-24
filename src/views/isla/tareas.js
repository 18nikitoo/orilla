// Tareas en la isla: anotar con un atajo, recordatorios y la cuenta del botón.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const body = document.body;
  const campo = $('#captura-texto');
  const pista = $('#captura-pista');
  const EJEMPLO = 'Con una hora, Orilla te avisa';
  const DURA = 45e3; // el recordatorio espera más que un aviso: pide una respuesta
  let capturando = false;
  let guardando = false;
  let actual = null; // recordatorio a la vista
  let cola = [];
  let reloj = null;

  function sostener() {
    window.__isla.sostener(capturando || !!actual);
    if (!capturando && !actual && !body.classList.contains('con-toast')) {
      window.__isla.ocultar();
      setTimeout(() => !body.classList.contains('visible') && window.orilla?.islaLista(), 400);
    }
  }

  // --- Anotar ---
  function abrirCaptura() {
    if (body.classList.contains('abierto')) window.__isla.cerrar();
    window.orilla?.sonar('abrir');
    capturando = true;
    guardando = false;
    body.classList.add('con-captura');
    $('.captura-pie').classList.remove('lista');
    $('#captura').inert = false;
    window.__isla.sostener(true);
    entender();
    campo.focus();
    campo.select();
  }
  function cerrarCaptura() {
    if (!capturando) return;
    if (!guardando) window.orilla?.sonar('cerrar');
    capturando = guardando = false;
    body.classList.remove('con-captura');
    $('#captura').inert = true;
    sostener();
  }
  let turno = 0;
  async function entender() {
    const mio = ++turno;
    const r = campo.value.trim() ? await window.orilla?.tareas.entender(campo.value) : null;
    if (mio === turno) pista.textContent = (r && window.Cuando.frase(r)) || EJEMPLO;
  }
  campo.addEventListener('input', entender);
  $('#captura-forma').addEventListener('submit', async (e) => {
    e.preventDefault();
    if (guardando || !campo.value.trim()) return;
    guardando = true;
    turno++;
    const t = await window.orilla?.tareas.agregar(campo.value);
    if (!t) {
      guardando = false;
      pista.textContent = 'No se pudo guardar. Inténtalo de nuevo.';
      return;
    }
    window.orilla?.sonar('anotado');
    campo.value = '';
    pista.textContent = ['Anotado', window.Cuando.completa(t)].filter(Boolean).join(' · ');
    $('.captura-pie').classList.add('lista');
    window.orilla?.devolverFoco(); // se puede seguir trabajando mientras se despide
    setTimeout(() => guardando && cerrarCaptura(), 1400);
  });
  $('#captura-ver').addEventListener('click', () => {
    cerrarCaptura();
    window.orilla?.tareas.abrir();
  });
  campo.addEventListener('keydown', (e) => {
    if (e.key !== 'Escape') return;
    cerrarCaptura();
    window.orilla?.devolverFoco();
  });
  window.orilla?.alAtajo((accion) => {
    if (accion !== 'anotar') return cerrarCaptura();
    if (!capturando || guardando) return abrirCaptura();
    cerrarCaptura();
    window.orilla?.devolverFoco();
  });
  window.orilla?.alSalir(() => !guardando && cerrarCaptura()); // lo escrito queda para la próxima
  window.addEventListener('isla-abierta', cerrarCaptura);

  // --- Recordatorios ---
  // r: { tarea, tarde, quedan } o { cuantas } para el resumen del día.
  const plural = (n, uno, varios) => (n === 1 ? uno : `${n} ${varios}`);
  function mostrar(r) {
    actual = r;
    const t = r.tarea;
    $('#recordatorio-titulo').textContent = t ? t.texto : `Tienes ${plural(r.cuantas, '1 pendiente', 'pendientes')} para hoy`;
    $('#recordatorio-detalle').textContent = t
      ? [`${r.tarde ? 'Era ' : ''}${window.Cuando.completa(t)}`, r.quedan > 0 && plural(r.quedan, 'queda 1 más para hoy', 'más para hoy').replace(/^(\d)/, 'quedan $1')].filter(Boolean).join(' · ')
      : 'Ábrelos para ver qué toca primero.';
    for (const b of $('#recordatorio').querySelectorAll('[data-hacer]')) b.hidden = ['ver', 'luego'].includes(b.dataset.hacer) === !!t;
    body.classList.add('con-recordatorio');
    $('#recordatorio').inert = false;
    window.__isla.sostener(true);
    window.orilla?.sonar(t ? 'recordatorio' : 'pregunta');
    clearTimeout(reloj);
    reloj = setTimeout(retirar, DURA);
  }
  function siguiente() {
    clearTimeout(reloj);
    actual = null;
    const r = cola.shift();
    if (r) return mostrar(r);
    body.classList.remove('con-recordatorio');
    $('#recordatorio').inert = true;
    sostener();
  }
  // Con el mouse encima se queda.
  function retirar() {
    if (window.Raton.cerca()) reloj = setTimeout(retirar, 1000);
    else siguiente();
  }
  const HACER = {
    hecha: (t) => {
      window.orilla?.sonar('hecha');
      window.orilla?.tareas.marcar(t.id, true);
    },
    diez: (t) => window.orilla?.tareas.cambiar(t.id, { fecha: { minutos: 10 } }),
    manana: (t) => window.orilla?.tareas.cambiar(t.id, { fecha: 'manana' }),
    ver: () => window.orilla?.tareas.abrir(),
    luego: () => {}
  };
  for (const b of $('#recordatorio').querySelectorAll('[data-hacer]')) {
    b.addEventListener('click', () => {
      if (!actual) return;
      HACER[b.dataset.hacer](actual.tarea);
      siguiente();
      if (!body.classList.contains('abierto')) window.orilla?.devolverFoco();
    });
  }
  window.orilla?.alRecordatorio((r) => (actual ? cola.push(r) : mostrar(r)));

  // --- Estado ---
  function fijar(e) {
    if (!e) return;
    $('#cuenta-pendientes').hidden = !e.hoy;
    $('#cuenta-pendientes').textContent = e.hoy > 99 ? '99+' : e.hoy;
    // Resuelta desde el panel: su recordatorio ya no hace falta.
    const vale = (r) => !r.tarea || e.tareas.some((t) => t.id === r.tarea.id && !t.hecha && t.fecha === r.tarea.fecha);
    cola = cola.filter(vale);
    if (actual && !vale(actual)) siguiente();
  }
  window.orilla?.alTareas(fijar);
  window.orilla?.tareas.estado().then(fijar);
})();
