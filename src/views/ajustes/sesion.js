// Cuenta de Claude (sesión oficial de Claude Code, ver servicios/sesion.js).
(() => {
  const $ = (sel) => document.querySelector(sel);
  const boton = $('#sesion-iniciar');
  const campo = $('#sesion-texto');
  const CUENTA = {
    lista: ['Conectada', 'Ya puedes preguntarle a Claude desde el menú superior. Usa tu plan de Claude, sin clave de API.'],
    falta: ['Falta Claude Code', 'Para conectar tu cuenta necesitas tener Claude Code instalado en este equipo.'],
    sin: ['Sin conectar', 'Inicia sesión con tu cuenta en la página oficial de Claude, sin clave de API. Orilla nunca ve tu contraseña.']
  };
  const ESPERA = 'Entra con tu cuenta en el navegador y autoriza a Claude Code. Al terminar, esto cambia solo.';
  const FASES = {
    esperando: ['Esperando…', ESPERA],
    malo: ['Esperando…', ESPERA],
    revisando: ['Revisando…', 'Comprobando el código con Claude.'],
    consola: ['Esperando…', 'Sigue los pasos en la ventana que se abrió. Al terminar, esto cambia solo.'],
    error: ['Sin conectar', 'No se pudo iniciar sesión. Inténtalo de nuevo.']
  };
  let iniciada = false;
  let fase = 'quieta';

  function mostrar([chip, texto]) {
    $('#claude-chip').textContent = chip;
    $('#claude-texto').textContent = texto;
  }
  function pintarFase() {
    const curso = ['esperando', 'malo', 'revisando'].includes(fase);
    boton.textContent = curso ? 'Abrir la página otra vez' : 'Iniciar sesión';
    boton.className = curso ? 'secundario' : 'primario';
    boton.disabled = fase === 'revisando';
    $('#sesion-cancelar').hidden = !curso;
    $('#sesion-ayuda').hidden = !curso;
    $('#sesion-error').hidden = fase !== 'malo';
    if (!curso) {
      campo.value = '';
      $('#sesion-codigo').hidden = true;
      $('#sesion-tengo').hidden = false;
    }
    if (fase === 'malo') campo.select();
    if (FASES[fase]) mostrar(FASES[fase]);
  }
  async function pintarCuenta() {
    const r = await window.orilla?.sesion();
    if (!r || fase !== 'quieta') return;
    iniciada = r.iniciada;
    mostrar(CUENTA[iniciada ? 'lista' : r.instalado ? 'sin' : 'falta']);
    $('#claude-chip').classList.toggle('activo', iniciada);
    boton.hidden = iniciada;
    boton.disabled = !r.instalado;
  }
  function fijar(e) {
    if (!e) return;
    fase = e.fase;
    pintarFase();
    if (fase === 'quieta') pintarCuenta();
  }

  boton.addEventListener('click', () => window.orilla?.iniciarSesion());
  $('#sesion-cancelar').addEventListener('click', () => window.orilla?.cancelarSesion());
  $('#sesion-tengo').addEventListener('click', () => {
    $('#sesion-tengo').hidden = true;
    $('#sesion-codigo').hidden = false;
    campo.focus();
  });
  $('#sesion-codigo').addEventListener('submit', async (e) => {
    e.preventDefault();
    if (campo.value.trim() && !(await window.orilla?.codigoSesion(campo.value))) $('#sesion-error').hidden = false;
  });
  window.orilla?.alSesion(fijar);
  window.orilla?.progresoSesion().then(fijar);
  window.orilla?.alConfig(() => !iniciada && pintarCuenta());
})();
