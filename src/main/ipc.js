// Canales IPC entre las vistas y el proceso principal.
const { app, ipcMain, BrowserWindow, nativeTheme, shell } = require('electron');
const os = require('os');
const sistema = require('./servicios/sistema');
const apps = require('./servicios/apps');
const dock = require('./servicios/dock');
const paginas = require('./servicios/paginas');
const config = require('./servicios/config');
const radios = require('./servicios/radios');
const energia = require('./servicios/energia');
const claude = require('./servicios/claude');
const claudeCli = require('./servicios/claude-cli');
const limite = require('./servicios/limite');
const avisos = require('./servicios/avisos');
const chats = require('./servicios/chats');
const conversaciones = require('./servicios/conversaciones');
const hooksClaude = require('./servicios/hooks-claude');
const arranque = require('./servicios/arranque');
const fondo = require('./servicios/fondo');
const atajos = require('./servicios/atajos');
const foco = require('./servicios/foco');
const portapapeles = require('./servicios/portapapeles');
const proyectos = require('./servicios/proyectos');
const musica = require('./servicios/musica');
const vidrio = require('./servicios/vidrio');
const temporizador = require('./servicios/temporizador');
const notificaciones = require('./servicios/notificaciones');
const tareas = require('./servicios/tareas');
const voz = require('./servicios/voz');
const { abrirAjustes } = require('./ventanas/ajustes');
const SONIDOS = require('./modelos/sonidos');
const costado = require('./ventanas/costado');
const isla = require('./ventanas/isla');

// Páginas de la Configuración de Windows que abren las vistas.
const AJUSTES_WINDOWS = { wifi: 'network-wifi', bt: 'bluetooth', notificaciones: 'privacy-notifications', microfono: 'privacy-microphone', voz: 'speech' };

function registrarIpc({ aplicarConfig, nombrePieza, sonar, enviarA }) {
  // true: la ventana recibe clics. false: los deja pasar al escritorio.
  ipcMain.on('capturar-raton', (e, capturar) => {
    const win = BrowserWindow.fromWebContents(e.sender);
    if (!win) return;
    win.setIgnoreMouseEvents(!capturar);
  });

  ipcMain.on('enfocar', async (e) => {
    const win = BrowserWindow.fromWebContents(e.sender);
    if (!win) return;
    await foco.recordar(win);
    if (!win.isDestroyed()) win.focus();
  });
  ipcMain.on('devolver-foco', (e) => {
    const win = BrowserWindow.fromWebContents(e.sender);
    if (win) foco.devolver(win);
  });
  ipcMain.on('cerrar-ventana', (e) => BrowserWindow.fromWebContents(e.sender)?.close());

  // Configuración de Orilla (tuerca) y de Windows.
  ipcMain.on('abrir-ajustes', (_e, seccion) => abrirAjustes(typeof seccion === 'string' ? seccion : ''));
  ipcMain.on('abrir-ajustes-windows', (_e, cual) => shell.openExternal(`ms-settings:${Object.hasOwn(AJUSTES_WINDOWS, cual ?? '') ? AJUSTES_WINDOWS[cual] : ''}`));
  ipcMain.handle('config-obtener', () => config.paraVistas());
  ipcMain.handle('config-fijar', (_e, parcial) => {
    config.fijar(parcial);
    aplicarConfig();
    return config.paraVistas();
  });

  ipcMain.on('restablecer', () => {
    config.restablecer();
    aplicarConfig();
  });
  // Vuelve a abrir Orilla desde cero. El guardián de la barra de Windows hace el relevo.
  ipcMain.on('reiniciar', () => {
    app.relaunch();
    app.exit(0);
  });
  ipcMain.handle('limite-estado', () => limite.estado());
  ipcMain.handle('limite-mirar', () => limite.mirar());
  // La hora pasa de la isla a la barra y vuelve.
  let hora = null;
  ipcMain.on('hora-pasar', (_e, abajo, animar) => {
    hora = { abajo };
    enviarA('barra', 'hora', { abajo, animar });
  });
  ipcMain.handle('hora-estado', () => hora);
  ipcMain.on('hora-llego', () => enviarA('isla', 'hora-llego'));
  ipcMain.on('abrir-calendario', () => costado.alternar('calendario', config.escala()));
  ipcMain.handle('pantalla-estado', (e) => sistema.pantalla(nombrePieza(e.sender)));

  // Cuenta de Claude: el usuario inicia sesión él mismo en claude.ai.
  ipcMain.on('claude-conectar', () => claude.abrir(aplicarConfig));
  ipcMain.handle('claude-desconectar', () => claude.desconectar(aplicarConfig));
  ipcMain.handle('claude-code', () => claude.claudeCode());

  // Sesión de Claude Code: el usuario entra con su cuenta en la página oficial.
  ipcMain.handle('sesion-estado', () => claudeCli.sesion());
  let esperandoSesion = null;
  ipcMain.handle('sesion-iniciar', (e) => {
    if (!claudeCli.iniciarSesion()) return false;
    // Configuración deja de estar encima para no tapar el navegador.
    BrowserWindow.fromWebContents(e.sender)?.setAlwaysOnTop(false);
    clearInterval(esperandoSesion);
    const hasta = Date.now() + 5 * 60e3;
    esperandoSesion = setInterval(async () => {
      const s = await claudeCli.sesion();
      if (s.iniciada) aplicarConfig(); // las vistas vuelven a preguntar el estado
      if (s.iniciada || Date.now() > hasta) clearInterval(esperandoSesion);
    }, 4000);
    return true;
  });

  // Preguntas rápidas del panel superior.
  ipcMain.handle('preguntar', (e, texto, historial, copiado) => {
    const t = String(texto ?? '').trim().slice(0, 4000);
    if (!t) return { ok: false, motivo: 'error', texto: 'Escribe una pregunta.' };
    const previas = (Array.isArray(historial) ? historial : []).slice(-3).map((h) => ({
      pregunta: String(h?.pregunta ?? '').slice(0, 4000),
      respuesta: String(h?.respuesta ?? '').slice(0, 4000)
    }));
    return claudeCli.preguntar(t, previas, (parcial) => {
      if (!e.sender.isDestroyed()) e.sender.send('respuesta-parcial', parcial);
    }, String(copiado ?? '').slice(0, portapapeles.MAX));
  });
  ipcMain.on('preguntar-cancelar', () => claudeCli.cancelar());

  // Atajos de teclado.
  ipcMain.handle('atajos-estado', () => atajos.estado());
  ipcMain.handle('atajos-fijar', (_e, id, teclas) => {
    const r = atajos.fijar(String(id), String(teclas ?? ''));
    if (r.ok) aplicarConfig();
    return r;
  });
  ipcMain.handle('atajos-restablecer', () => {
    atajos.restablecer();
    aplicarConfig();
    return atajos.estado();
  });
  const alCerrar = () => atajos.pausar(false); // por si se cierra a medio elegir
  ipcMain.handle('atajos-pausar', (e, si) => {
    e.sender.off('destroyed', alCerrar);
    if (si) e.sender.once('destroyed', alCerrar);
    atajos.pausar(si === true);
    return atajos.estado();
  });

  // Proyectos recientes de Claude Code.
  ipcMain.handle('proyectos-recientes', () => proyectos.recientes());
  ipcMain.handle('proyectos-abrir', (_e, ruta) => proyectos.abrir(ruta));

  // Avisos de Claude Code (hooks).
  ipcMain.handle('avisos-estado', () => avisos.estado());
  ipcMain.handle('aviso-ver', (_e, id) => chats.abrir(avisos.buscar(id)).catch(() => false));
  ipcMain.on('avisos-limpiar', () => avisos.limpiar());
  ipcMain.on('avisos-quitar', (_e, id) => avisos.quitar(id));
  ipcMain.handle('hooks-estado', () => ({
    instalado: hooksClaude.instalado(),
    archivo: hooksClaude.AJUSTES,
    entradas: hooksClaude.entradas(),
    responde: hooksClaude.responde(),
    entradasResponder: hooksClaude.entradasResponder()
  }));
  ipcMain.handle('responder-fijar', async (_e, activar) => {
    try {
      await hooksClaude.instalar(activar === true);
      conversaciones.activar(hooksClaude.responde());
      aplicarConfig();
      return { ok: true };
    } catch (e) {
      return { ok: false, error: e.message };
    }
  });

  // Chats de Claude Code: responder permisos y preguntas, y escribirles.
  ipcMain.handle('chats-estado', () => conversaciones.estado());
  ipcMain.handle('chats-decidir', (_e, id, decision) => conversaciones.decidir(id, decision));
  ipcMain.handle('chats-escribir', (_e, sesion, texto) => conversaciones.escribir(sesion, texto));
  ipcMain.on('chats-cancelar', (_e, sesion) => conversaciones.cancelarMensajes(sesion));
  ipcMain.handle('chats-abrir', (_e, { id, sesion } = {}) => chats.abrir(id ? conversaciones.pedido(id) : conversaciones.chat(sesion)).catch(() => false));
  ipcMain.handle('chats-al-frente', () => dock.origenAlFrente('claude-desktop').catch(() => false));
  ipcMain.handle('hooks-fijar', async (_e, activar) => {
    try {
      if (activar) await hooksClaude.instalar();
      else hooksClaude.quitar();
      conversaciones.activar(hooksClaude.responde());
      aplicarConfig(); // avisa a las vistas que cambió la conexión
      return { ok: true, instalado: hooksClaude.instalado() };
    } catch (e) {
      return { ok: false, error: e.message, instalado: hooksClaude.instalado() };
    }
  });

  // Fondo de pantalla: true pone el de Orilla, false devuelve el del usuario.
  ipcMain.handle('fondo-fijar', async (_e, poner) => {
    try {
      await (poner ? fondo.poner() : fondo.quitar());
      aplicarConfig();
      return { ok: true };
    } catch (e) {
      console.warn('[orilla] fondo:', e.message);
      return { ok: false };
    }
  });

  // Abrir al iniciar Windows y versión.
  ipcMain.handle('arranque-estado', () => ({ ...arranque.estado(), version: app.getVersion() }));
  ipcMain.handle('arranque-fijar', (_e, activo) => arranque.fijar(!!activo));

  ipcMain.on('salir', () => app.quit());

  // Tema: lo cambia el botón Modo o la Configuración, y se avisa a todas.
  ipcMain.handle('tema-sistema', () => config.temaEfectivo());
  ipcMain.on('tema-fijar', (_e, tema) => {
    config.fijar({ tema });
    aplicarConfig();
  });
  nativeTheme.on('updated', () => {
    if (config.cargar().tema === 'sistema') aplicarConfig();
  });

  // Volumen y brillo reales.
  ipcMain.handle('sistema-obtener', (_e, tipo) => sistema.obtener(tipo));
  ipcMain.on('sistema-fijar', (_e, tipo, valor) => sistema.fijar(tipo, valor));
  ipcMain.handle('salidas-leer', () => sistema.salidas());
  ipcMain.handle('salidas-elegir', (_e, id) => sistema.elegirSalida(String(id)));

  // Notificaciones de Windows.
  ipcMain.on('notificaciones-abrir', () => costado.alternar('notificaciones', config.escala()));
  ipcMain.handle('notificaciones-leer', () => notificaciones.leer());
  ipcMain.handle('notificaciones-contar', () => notificaciones.contar());
  ipcMain.handle('notificaciones-quitar', (_e, ids) => notificaciones.quitar(ids));
  ipcMain.handle('notificaciones-limpiar', () => notificaciones.limpiar());

  // Sonidos: los pide cualquier vista y los toca la isla.
  ipcMain.on('sonar', (_e, nombre, valor) => {
    const tipo = Object.hasOwn(SONIDOS, nombre) && SONIDOS[nombre];
    const elegido = config.cargar().sonidos;
    if (tipo && (elegido === 'todos' || (elegido === 'avisos' && tipo === 'aviso'))) sonar(nombre, Math.max(0, Math.min(100, Number(valor) || 0)));
  });

  // Tareas y notas.
  ipcMain.on('pendientes-abrir', () => costado.alternar('pendientes', config.escala()));
  ipcMain.on('isla-lista', (e) => isla.lista(BrowserWindow.fromWebContents(e.sender)));
  ipcMain.handle('tareas-estado', () => tareas.estado());
  ipcMain.handle('tareas-entender', (_e, texto, dia) => tareas.entender(texto, dia));
  ipcMain.handle('tareas-agregar', (_e, texto, dia) => tareas.agregar(texto, dia));
  ipcMain.handle('tareas-cambiar', (_e, id, cambio) => tareas.cambiar(id, cambio ?? {}));
  ipcMain.handle('tareas-marcar', (_e, id, hecha) => tareas.marcar(id, hecha === true));
  ipcMain.handle('tareas-quitar', (_e, lista, id) => tareas.quitar(lista, id));
  ipcMain.handle('tareas-quitar-hechas', () => tareas.quitarHechas());
  ipcMain.handle('tareas-deshacer', () => tareas.deshacer());
  ipcMain.handle('nota-guardar', (_e, id, texto) => tareas.guardarNota(id, texto));

  // Voz: una frase por vez (ver servicios/voz.js).
  const contarA = (e) => (datos) => !e.sender.isDestroyed() && e.sender.send('voz', datos);
  const ayudaVoz = {
    aplicarConfig,
    mostrarNivel: ({ tipo, ...datos }) => enviarA(tipo, 'nivel', datos),
    alTemporizador: (estado) => enviarA('isla', 'temporizador', estado, null),
    // true si se abre en su propia ventana; si no, es una página de la isla.
    abrirPanel(cual) {
      if (cual === 'ajustes') abrirAjustes();
      else if (['calendario', 'pendientes', 'notificaciones'].includes(cual)) costado.alternar(cual, config.escala());
      else return false;
      return true;
    }
  };
  ipcMain.handle('voz-escuchar', (e) => voz.escuchar(contarA(e)));
  ipcMain.handle('voz-dictar', (e) => voz.dictar(contarA(e)));
  ipcMain.handle('voz-entender', (_e, texto) => voz.entender(texto));
  ipcMain.handle('voz-hacer', (_e, orden) => voz.hacer(orden ?? {}, ayudaVoz));
  ipcMain.on('voz-terminar', () => voz.terminar());
  ipcMain.on('voz-cancelar', () => voz.cancelar());

  // Wi-Fi y Bluetooth
  ipcMain.handle('radios-leer', () => radios.leer());
  ipcMain.handle('radios-fijar', (_e, tipo, encender) => radios.fijar(tipo, encender === true));
  ipcMain.handle('sistema-silencio', () => sistema.alternarSilencio());

  // Efecto vidrio: solo mientras esté encendido.
  ipcMain.handle('vidrio', (e, zona, forzar) => {
    const win = BrowserWindow.fromWebContents(e.sender);
    return win && config.cargar().vidrio ? vidrio.foto(win, zona, forzar === true) : null;
  });

  // Música y temporizador.
  ipcMain.handle('musica-leer', () => musica.leer());
  ipcMain.handle('musica-hacer', (_e, accion, valor) => musica.hacer(accion, valor));
  ipcMain.handle('temporizador-estado', () => temporizador.estado());
  ipcMain.handle('temporizador-hacer', (_e, accion, minutos) => temporizador.hacer(accion, minutos));

  // Páginas web guardadas como acceso directo.
  const paginasCambiaron = () => {
    for (const w of BrowserWindow.getAllWindows()) w.webContents.send('paginas');
  };
  ipcMain.handle('paginas-lista', () => paginas.todas().map((p) => ({ ...p, enBarra: dock.estaFijada(p.id) })));
  ipcMain.handle('paginas-agregar', async (_e, texto) => {
    const r = await paginas.agregar(texto).catch(() => ({ ok: false, texto: 'No se pudo guardar. Inténtalo otra vez.' }));
    if (!r.ok) return r;
    const enBarra = dock.fijar(r.id);
    paginasCambiaron();
    return { ok: true, enBarra };
  });
  ipcMain.handle('paginas-en-barra', (_e, id, si) => {
    const ok = si ? dock.fijar(id) : (dock.quitar(id), true);
    paginasCambiaron();
    return ok;
  });
  ipcMain.on('paginas-renombrar', (_e, id, nombre) => {
    paginas.renombrar(id, nombre);
    paginasCambiaron();
  });
  ipcMain.on('paginas-quitar', (_e, id) => {
    dock.quitar(id);
    paginas.quitar(id);
    paginasCambiaron();
  });

  // Apps de la barra (dock) y del menú de Inicio.
  ipcMain.handle('dock-estado', () => dock.estado());
  ipcMain.handle('dock-fondo', () => dock.deFondo());
  ipcMain.handle('dock-icono', (_e, id) => dock.icono(id));
  ipcMain.handle('dock-tocar', (_e, id, op) => dock.tocar(id, { minimizar: op?.minimizar !== false }));
  ipcMain.on('dock-abrir', (_e, id) => dock.abrir(id));
  ipcMain.on('dock-traer', (_e, h) => dock.traer(h));
  ipcMain.handle('dock-cerrar', (_e, id) => dock.cerrar(id));
  ipcMain.handle('dock-fijar', (_e, id) => dock.fijar(id));
  ipcMain.handle('dock-fijar-inicio', (_e, appId) => dock.fijarDeInicio(appId));
  ipcMain.handle('dock-quitar', (_e, id) => {
    dock.quitar(id);
    paginasCambiaron();
  });
  ipcMain.handle('dock-ordenar', (_e, ids) => dock.ordenar(ids));
  ipcMain.handle('apps-todas', () => apps.todas());
  ipcMain.on('apps-abrir-id', (_e, appId) => apps.abrirPorId(appId));
  ipcMain.handle('energia', (_e, accion) => energia.hacer(accion));
  ipcMain.handle('usuario', () => os.userInfo().username);
}

module.exports = { registrarIpc };
