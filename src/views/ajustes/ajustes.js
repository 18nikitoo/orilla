// Configuración de Orilla: cada cambio se guarda y se aplica al momento.
const $ = (sel) => document.querySelector(sel);
const $$ = (sel) => [...document.querySelectorAll(sel)];
const body = document.body;
const TITULOS = { apariencia: 'Apariencia', piezas: 'Piezas', paginas: 'Páginas', sonidos: 'Sonidos', claude: 'Claude', atajos: 'Atajos', acerca: 'Acerca de' };

// --- Navegación entre secciones ---
function irA(seccion) {
  if (!Object.hasOwn(TITULOS, seccion)) return;
  for (const t of $$('.tab')) t.setAttribute('aria-selected', String(t.dataset.seccion === seccion));
  for (const s of $$('.seccion')) s.hidden = s.dataset.seccion !== seccion;
  $('#titulo').textContent = TITULOS[seccion];
}
for (const t of $$('.tab')) t.addEventListener('click', () => irA(t.dataset.seccion));
irA(location.hash.slice(1)); // el panel de Claude abre directo su sección
window.orilla?.alIrAjustes(irA);

// --- Pintar el estado actual ---
function pintar(c) {
  if (!c) return;
  body.classList.toggle('oscuro', c.temaEfectivo === 'oscuro');
  body.classList.toggle('claro', c.temaEfectivo === 'claro');
  for (const grupo of $$('[data-clave]')) {
    for (const b of grupo.querySelectorAll('[data-valor]')) {
      b.setAttribute('aria-checked', String(b.dataset.valor === c[grupo.dataset.clave]));
    }
  }
  for (const i of $$('[data-pieza]')) i.checked = !!c.piezas[i.dataset.pieza];
  $('#ocultar-barra').checked = !!c.ocultarBarraWindows;

  $('#vidrio').checked = !!c.vidrio;
  $('#limite-barra').checked = !!c.limiteBarra;
  $('#avisar-actualizaciones').checked = !!c.avisarActualizaciones;
  $('#hora-viaja').checked = !!c.horaViaja;
  $('#fondo-boton').textContent = c.fondoOrilla ? 'Volver al mío' : 'Usar este';
  $('#fondo-boton').dataset.poner = c.fondoOrilla ? '' : 'si';
  $('#fondo-texto').textContent = c.fondoOrilla ? 'De noche con el tema oscuro, de día con el claro.' : 'De noche con el tema oscuro, de día con el claro. Guardamos tu fondo actual.';
  $('#mostrar-trabajando').checked = !!c.mostrarTrabajando;
  // Sesión web de claude.ai dentro de Orilla (aparte de la de Claude Code).
  $('#claude-desconectar').hidden = !c.claudeConectado;
}

const fijar = (parcial) => window.orilla?.fijarConfig(parcial).then(pintar);

// --- Controles ---
for (const grupo of $$('[data-clave]')) {
  grupo.addEventListener('click', (e) => {
    const b = e.target.closest('[data-valor]');
    if (!b) return;
    // Al elegir un sonido se escucha cómo queda.
    const muestra = { sonidos: 'pregunta', sonidoEstilo: 'hecha', sonidoVolumen: 'hecha' }[grupo.dataset.clave];
    fijar({ [grupo.dataset.clave]: b.dataset.valor })?.then(() => muestra && window.orilla.sonar(muestra));
  });
}
for (const i of $$('[data-pieza]')) {
  i.addEventListener('change', () => fijar({ piezas: { [i.dataset.pieza]: i.checked } }));
}
$('#limite-barra').addEventListener('change', (e) => fijar({ limiteBarra: e.target.checked }));
$('#hora-viaja').addEventListener('change', (e) => fijar({ horaViaja: e.target.checked }));
$('#avisar-actualizaciones').addEventListener('change', (e) => fijar({ avisarActualizaciones: e.target.checked }));
$('#vidrio').addEventListener('change', (e) => fijar({ vidrio: e.target.checked }));
$('#fondo-boton').addEventListener('click', async (e) => {
  const b = e.currentTarget;
  b.disabled = true;
  const r = await window.orilla?.fijarFondo(!!b.dataset.poner);
  $('#fondo-error').hidden = r?.ok !== false;
  b.disabled = false;
});
$('#ocultar-barra').addEventListener('change', (e) => fijar({ ocultarBarraWindows: e.target.checked }));
// Solo la versión instalada puede abrirse con Windows.
const pintarArranque = (a) => {
  $('#fila-arranque').hidden = !a?.disponible;
  $('#arranque').checked = !!a?.activo;
};
window.orilla?.arranque().then(pintarArranque);
$('#arranque').addEventListener('change', async (e) => pintarArranque(await window.orilla.fijarArranque(e.target.checked)));
$('#ajustes-windows').addEventListener('click', () => window.orilla?.abrirAjustesWindows());
$('#claude-conectar').addEventListener('click', () => window.orilla?.conectarClaude());
$('#claude-desconectar').addEventListener('click', () => window.orilla?.desconectarClaude());
$('#cerrar').addEventListener('click', () => window.orilla?.cerrarVentana());
$('#salir').addEventListener('click', () => window.orilla?.salir());
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') window.orilla?.cerrarVentana();
});

// --- Avisos de Claude Code (hooks) ---
const hooksSwitch = $('#hooks-avisos');
const hooksConfirmar = $('#hooks-confirmar');
function mostrarErrorHooks(texto) {
  $('#hooks-error').textContent = texto || '';
  $('#hooks-error').hidden = !texto;
}
async function pintarHooks() {
  const h = await window.orilla?.hooksEstado();
  if (!h) return;
  hooksSwitch.checked = h.instalado;
  $('#hooks-doble').hidden = !h.instalado;
  $('#fila-responder').hidden = !h.instalado; // se apoya en los avisos
  $('#responder').checked = h.responde;
  if (!h.instalado) $('#responder-confirmar').hidden = true;
  $('#responder-vista').textContent = JSON.stringify({ hooks: h.entradasResponder }, null, 2);
  $('#hooks-texto').textContent = h.instalado
    ? 'Conectado: Orilla recibe los avisos de Claude Code'
    : 'Cuando termine, pida permiso o espere tu respuesta';
  $('#hooks-archivo').textContent = h.archivo;
  $('#hooks-vista').textContent = JSON.stringify({ hooks: h.entradas }, null, 2);
}
async function fijarHooks(activar) {
  const r = await window.orilla?.fijarHooks(activar);
  mostrarErrorHooks(r && !r.ok ? `No se pudo cambiar la configuración de Claude Code: ${r.error}` : '');
  hooksConfirmar.hidden = true;
  pintarHooks();
}
hooksSwitch.addEventListener('change', () => {
  mostrarErrorHooks('');
  if (hooksSwitch.checked) {
    // Primero se muestra qué se va a agregar; se activa solo al confirmar.
    hooksSwitch.checked = false;
    hooksConfirmar.hidden = false;
  } else {
    fijarHooks(false);
  }
});
async function fijarResponder(activar) {
  const r = await window.orilla?.fijarResponder(activar);
  mostrarErrorHooks(r && !r.ok ? `No se pudo cambiar la configuración de Claude Code: ${r.error}` : '');
  $('#responder-confirmar').hidden = true;
  pintarHooks();
}
$('#responder').addEventListener('change', (e) => {
  mostrarErrorHooks('');
  if (!e.target.checked) return fijarResponder(false);
  e.target.checked = false; // igual que los avisos: primero se muestra qué se agrega
  $('#responder-confirmar').hidden = false;
});
$('#responder-activar').addEventListener('click', () => fijarResponder(true));
$('#responder-cancelar').addEventListener('click', () => ($('#responder-confirmar').hidden = true));
$('#hooks-activar').addEventListener('click', () => fijarHooks(true));
$('#hooks-cancelar').addEventListener('click', () => (hooksConfirmar.hidden = true));
pintarHooks();

// --- Cuenta de Claude (sesión oficial de Claude Code) ---
let sesionIniciada = false;
async function pintarSesion() {
  const r = await window.orilla?.sesion();
  if (!r) return;
  sesionIniciada = r.iniciada;
  const chip = $('#claude-chip');
  const boton = $('#sesion-iniciar');
  chip.textContent = r.iniciada ? 'Conectada' : r.instalado ? 'Sin conectar' : 'Falta Claude Code';
  chip.classList.toggle('activo', r.iniciada);
  boton.hidden = r.iniciada;
  boton.disabled = !r.instalado;
  boton.textContent = 'Iniciar sesión';
  $('#claude-texto').textContent = r.iniciada
    ? 'Ya puedes preguntarle a Claude desde el menú superior. Usa tu plan de Claude, sin clave de API.'
    : r.instalado
      ? 'Inicia sesión con tu cuenta en la página oficial de Claude, sin clave de API. Orilla nunca ve tu contraseña.'
      : 'Para conectar tu cuenta necesitas tener Claude Code instalado en este equipo.';
}
$('#sesion-iniciar').addEventListener('click', async () => {
  if (await window.orilla?.iniciarSesion()) {
    $('#sesion-iniciar').textContent = 'Abrir otra vez';
    $('#claude-chip').textContent = 'Esperando…';
    $('#claude-texto').textContent = 'Termina de iniciar sesión en tu navegador. Esta ventana se actualiza sola.';
  }
});
$('#mostrar-trabajando').addEventListener('change', (e) => fijar({ mostrarTrabajando: e.target.checked }));
pintarSesion();
window.orilla?.alConfig(() => {
  if (!sesionIniciada) pintarSesion();
});

// Mascota en "Acerca de": al tocarla salta un rato.
const mascota = window.Mascota?.crear('quieto');
if (mascota) {
  $('#mascota-acerca').append(mascota);
  let vuelta = null;
  $('#mascota-acerca').addEventListener('click', () => {
    window.Mascota.fijar(mascota, 'listo');
    clearTimeout(vuelta);
    vuelta = setTimeout(() => window.Mascota.fijar(mascota, 'quieto'), 3200);
  });
}

window.Vidrio.iniciar({ host: $('#ventana'), forma: 'ventana', visible: () => document.visibilityState === 'visible', zona: window.Vidrio.toda });
window.orilla?.config().then(pintar);
window.orilla?.alConfig(pintar);

// --- Solo para `npm run captura` ---
window.__estados = ['apariencia', 'piezas', 'claude', 'claude-confirmar', 'atajos', 'acerca', 'apariencia-claro'];
window.__fijarEstado = (e) => {
  const [seccion, tema] = e.split('-');
  irA(seccion);
  hooksConfirmar.hidden = tema !== 'confirmar';
  body.classList.toggle('oscuro', tema !== 'claro');
  body.classList.toggle('claro', tema === 'claro');
};
