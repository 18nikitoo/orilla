// Punto de entrada del proceso principal.
const { app, BrowserWindow, screen } = require('electron');
if (app.isPackaged) app.setAppUserModelId('app.orilla.escritorio'); // igual que appId en electron-builder.yml
require('./servicios/carpeta').preparar();
const isla = require('./ventanas/isla');
const bordes = require('./ventanas/bordes');
const barra = require('./ventanas/barra');
const costado = require('./ventanas/costado');
const { registrarIpc } = require('./ipc');
const { capturarEstados } = require('./servicios/captura');
const sistema = require('./servicios/sistema');
const cursor = require('./servicios/cursor');
const config = require('./servicios/config');
const barraWindows = require('./servicios/barra-windows');
const claudeCli = require('./servicios/claude-cli');
const limite = require('./servicios/limite');
const sesion = require('./servicios/sesion');
const avisos = require('./servicios/avisos');
const hooksClaude = require('./servicios/hooks-claude');
const conversaciones = require('./servicios/conversaciones');
const arranque = require('./servicios/arranque');
const actualizacion = require('./servicios/actualizacion');
const fondo = require('./servicios/fondo');
const turno = require('./servicios/turno');
const atajos = require('./servicios/atajos');
const portapapeles = require('./servicios/portapapeles');
const ayudante = require('./servicios/ayudante');
const temporizador = require('./servicios/temporizador');
const tareas = require('./servicios/tareas');
const selector = require('./servicios/selector');
const panorama = require('./servicios/panorama');

const modoCaptura = process.argv.includes('--captura');
// `npm run restaurar-barra`: devuelve la barra de Windows si Orilla se cerró de golpe.
const modoRestaurar = process.argv.includes('--restaurar-barra');
// La abre el desinstalador: deja Windows y Claude Code como estaban.
const modoDesinstalar = process.argv.includes('--desinstalar');

// Cada pieza sabe crearse y calcular su tamaño según la escala elegida.
const PIEZAS = {
  isla: { crear: (e) => isla.crearIsla(e), limites: (e) => isla.limites(e) },
  volumen: { crear: (e) => bordes.crearBorde('izq', 'volumen', e), limites: (e) => bordes.limites('izq', e) },
  brillo: { crear: (e) => bordes.crearBorde('der', 'brillo', e), limites: (e) => bordes.limites('der', e) },
  barra: { crear: (e) => barra.crearBarra(e), limites: (e) => barra.limites(e) }
};
const ventanas = {};

const nombrePieza = (contenido) => Object.keys(ventanas).find((n) => !ventanas[n].isDestroyed() && ventanas[n].webContents === contenido);

function ubicarVentanas() {
  for (const [nombre, pieza] of Object.entries(PIEZAS)) {
    const win = ventanas[nombre];
    if (win && !win.isDestroyed()) win.setBounds(pieza.limites(config.escala()));
  }
}

// Con las teclas de volumen o brillo aparece la pieza de Orilla. El aviso de Windows
// es uno solo para los dos: se esconde si están ambas piezas.
function oirTeclas() {
  const { volumen, brillo } = config.cargar().piezas;
  if (!modoCaptura) sistema.oirCambios(volumen && brillo);
}
function mostrarNivel({ tipo, valor, silencio }) {
  const win = ventanas[tipo];
  if (win && !win.isDestroyed()) win.webContents.send('nivel', { valor, silencio });
}

// Alt + Tab y Windows + Tab.
function aplicarTeclado() {
  selector.aplicar();
  panorama.aplicar();
}

// Aplica tamaño, piezas activas, tema y acento a todo Orilla.
function aplicarConfig() {
  const c = config.cargar();
  const escala = config.escala();
  for (const [nombre, pieza] of Object.entries(PIEZAS)) {
    const win = ventanas[nombre];
    if (!win || win.isDestroyed()) continue;
    win.setBounds(pieza.limites(escala));
    if (c.piezas[nombre] || modoCaptura) {
      if (!win.isVisible()) win.showInactive();
    } else {
      win.hide();
    }
  }
  if (!modoCaptura) barraWindows.aplicar().catch((e) => console.warn('[orilla] barra de Windows:', e));
  oirTeclas();
  if (!modoCaptura) aplicarTeclado();
  limite.revisar();
  if (!modoCaptura) fondo.actualizar().catch((e) => console.warn('[orilla] fondo:', e.message));
  const datos = config.paraVistas();
  for (const win of BrowserWindow.getAllWindows()) win.webContents.send('config', datos);
}

if (modoRestaurar || modoDesinstalar) {
  app.whenReady().then(async () => {
    if (modoDesinstalar) {
      try { if (hooksClaude.instalado()) hooksClaude.quitar(); } catch (e) { console.warn('[orilla] hook:', e.message); }
      arranque.fijar(false);
      if (config.cargar().fondoOrilla) await fondo.quitar().catch((e) => console.warn('[orilla] fondo:', e.message));
    }
    await barraWindows.restaurar();
    app.exit(0);
  });
} else if (!modoCaptura && !turno.tomar()) {
  app.quit();
} else {
  // Al volver a abrirla se muestra Configuración: sus piezas ya están en pantalla.
  turno.escuchar(() => app.whenReady().then(() => require('./ventanas/ajustes').abrirAjustes()));
  app.whenReady().then(async () => {
    registrarIpc({
      aplicarConfig,
      nombrePieza,
      enviarA: (nombre, canal, datos) => ventanas[nombre]?.isDestroyed() === false && ventanas[nombre].webContents.send(canal, datos),
      sonar: (nombre, valor) => ventanas.isla?.isDestroyed() === false && ventanas.isla.webContents.send('sonar', nombre, valor)
    });
    ayudante.iniciar({
      alListo: () => {
        oirTeclas();
        if (!modoCaptura) aplicarTeclado();
      },
      alCambio: (c) => (c.tipo === 'selector' ? [selector, panorama].forEach((s) => s.recibir(c)) : mostrarNivel(c))
    });
    // Avisos de Claude Code: se reenvían a todas las vistas.
    avisos.iniciar((estado, nuevo) => {
      for (const win of BrowserWindow.getAllWindows()) win.webContents.send('avisos', estado, nuevo);
      limite.actividad();
    });
    conversaciones.iniciar((estado) => {
      for (const win of BrowserWindow.getAllWindows()) win.webContents.send('chats', estado);
      if (estado.pedidos.length && !modoCaptura) isla.asegurar(ventanas.isla);
    });
    conversaciones.activar(hooksClaude.responde());
    hooksClaude.actualizarPrograma().catch((e) => console.warn('[orilla] avisos:', e.message));
    const escala = config.escala();
    for (const [nombre, pieza] of Object.entries(PIEZAS)) ventanas[nombre] = pieza.crear(escala);
    // Las piezas apagadas se esconden apenas cargan.
    for (const [nombre, win] of Object.entries(ventanas)) {
      win.once('ready-to-show', () => {
        if (!config.cargar().piezas[nombre] && !modoCaptura) win.hide();
      });
    }

    if (modoCaptura) {
      const { abrirAjustes } = require('./ventanas/ajustes');
      await capturarEstados({ ...ventanas, ajustes: abrirAjustes() });
      app.quit();
      return;
    }
    barraWindows.aplicar().catch((e) => console.warn('[orilla] barra de Windows:', e));
    selector.iniciar();
    // Con Windows + Tab abierto, la barra queda encima y a la vista; los bordes esperan.
    panorama.iniciar((abierto) => {
      for (const lado of ['arriba', 'izq', 'der']) cursor.pausar(lado, abierto);
      const { barra: win } = ventanas;
      if (win.isDestroyed()) return;
      if (abierto && win.isVisible()) win.moveTop(); // a una escondida la mostraría
      win.webContents.send('panorama-barra', abierto);
    });
    cursor.vigilar([
      { win: ventanas.isla, lado: 'arriba' },
      { win: ventanas.volumen, lado: 'izq' },
      { win: ventanas.brillo, lado: 'der' },
      { win: ventanas.barra, lado: 'abajo', alcance: () => barra.alcance(config.escala()) }
    ]);
    limite.iniciar((estado) => {
      if (!ventanas.barra.isDestroyed()) ventanas.barra.webContents.send('limite', estado);
    });
    temporizador.iniciar((estado, termino) => {
      if (!ventanas.isla.isDestroyed()) ventanas.isla.webContents.send('temporizador', estado, termino);
    });
    tareas.iniciar({
      alCambiar: (estado) => {
        for (const win of BrowserWindow.getAllWindows()) win.webContents.send('tareas', estado);
      },
      recordar: (tarea, datos) => isla.avisar(ventanas.isla, 'recordatorio', { tarea, ...datos }),
      resumir: (cuantas) => isla.avisar(ventanas.isla, 'recordatorio', { cuantas })
    });
    actualizacion.iniciar((estado, extra) => {
      if (extra?.ofrecer) isla.asegurar(ventanas.isla);
      for (const win of BrowserWindow.getAllWindows()) win.webContents.send('actualizacion', estado, extra);
    });
    atajos.iniciar(async (accion) => {
      if (['notificaciones', 'pendientes', 'calendario'].includes(accion)) return costado.alternar(accion, config.escala());
      const datos = accion === 'copiado' ? await portapapeles.leer().catch(() => ({ texto: '', total: 0, motivo: 'vacio' })) : undefined;
      await isla.invocar(ventanas.isla, accion, datos);
    });
    // Lo que tapa a la isla y a la barra, para el modo inteligente.
    const zonas = () => ({
      isla: screen.dipToScreenRect(null, isla.zona(config.escala())),
      barra: screen.dipToScreenRect(null, barra.zona(config.escala()))
    });
    sistema.vigilarPantalla(zonas, (estados) => {
      for (const [nombre, e] of Object.entries(estados)) {
        if (!ventanas[nombre].isDestroyed()) ventanas[nombre].webContents.send('pantalla', e);
      }
    });
    // Cambió la resolución, la escala o la barra de Windows: todo a su lugar.
    screen.on('display-metrics-changed', ubicarVentanas);
    if (!app.isPackaged) require('./servicios/recarga').activarRecarga();
  });

  // Antes de salir se devuelve la barra de Windows tal como estaba.
  let saliendo = false;
  app.on('before-quit', (e) => {
    if (saliendo || modoCaptura) return;
    e.preventDefault();
    saliendo = true;
    barraWindows.restaurar().catch(() => {}).finally(() => app.quit());
  });
  app.on('will-quit', () => {
    atajos.cerrar();
    cursor.cerrar();
    temporizador.cerrar();
    tareas.cerrar();
    sistema.cerrar();
    ayudante.cerrar();
    claudeCli.cancelar();
    sesion.cancelar();
    limite.cerrar();
    actualizacion.cerrar();
    avisos.cerrar();
  });
  // Sin ventanas normales: la app vive mientras existan sus paneles.
  app.on('window-all-closed', () => app.quit());
}
