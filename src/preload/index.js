// Puente seguro entre las vistas y el proceso principal.
const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('orilla', {
  capturarRaton: (si) => ipcRenderer.send('capturar-raton', !!si),
  enfocar: () => ipcRenderer.send('enfocar'),
  devolverFoco: () => ipcRenderer.send('devolver-foco'),
  cerrarVentana: () => ipcRenderer.send('cerrar-ventana'),
  alSalir: (fn) => ipcRenderer.on('fuera', () => fn()),

  abrirAjustes: (seccion) => ipcRenderer.send('abrir-ajustes', seccion),
  alIrAjustes: (fn) => ipcRenderer.on('ajustes-ir', (_e, s) => fn(s)),
  abrirAjustesWindows: (cual) => ipcRenderer.send('abrir-ajustes-windows', cual),
  reiniciar: () => ipcRenderer.send('reiniciar'),
  restablecer: () => ipcRenderer.send('restablecer'),
  config: () => ipcRenderer.invoke('config-obtener'),
  fijarConfig: (parcial) => ipcRenderer.invoke('config-fijar', parcial),
  // Volumen o brillo cambiados con las teclas: { valor, silencio }
  alNivel: (fn) => ipcRenderer.on('nivel', (_e, n) => fn(n)),
  alCursor: (fn) => ipcRenderer.on('cursor', (_e, p) => fn(p)),
  // { completa, tapada }: qué hay sobre el lugar de esta pieza.
  pantalla: () => ipcRenderer.invoke('pantalla-estado'),
  limite: () => ipcRenderer.invoke('limite-estado'),
  mirarLimite: () => ipcRenderer.invoke('limite-mirar'),
  alLimite: (fn) => ipcRenderer.on('limite', (_e, l) => fn(l)),
  pasarHora: (abajo, animar) => ipcRenderer.send('hora-pasar', !!abajo, !!animar),
  horaEstado: () => ipcRenderer.invoke('hora-estado'),
  alHora: (fn) => ipcRenderer.on('hora', (_e, h) => fn(h)),
  horaLlego: () => ipcRenderer.send('hora-llego'),
  alHoraLlego: (fn) => ipcRenderer.on('hora-llego', () => fn()),
  abrirCalendario: () => ipcRenderer.send('abrir-calendario'),
  alPantalla: (fn) => ipcRenderer.on('pantalla', (_e, p) => fn(p)),
  alConfig: (fn) => ipcRenderer.on('config', (_e, c) => fn(c)),
  conectarClaude: () => ipcRenderer.send('claude-conectar'),
  desconectarClaude: () => ipcRenderer.invoke('claude-desconectar'),
  claudeCode: () => ipcRenderer.invoke('claude-code'),
  fijarFondo: (poner) => ipcRenderer.invoke('fondo-fijar', !!poner),
  arranque: () => ipcRenderer.invoke('arranque-estado'),
  fijarArranque: (activo) => ipcRenderer.invoke('arranque-fijar', !!activo),
  actualizacion: {
    estado: () => ipcRenderer.invoke('actualizacion-estado'),
    buscar: () => ipcRenderer.invoke('actualizacion-buscar'),
    instalar: () => ipcRenderer.invoke('actualizacion-instalar'),
    alCambiar: (fn) => ipcRenderer.on('actualizacion', (_e, estado, extra) => fn(estado, extra))
  },
  salir: () => ipcRenderer.send('salir'),
  sesion: () => ipcRenderer.invoke('sesion-estado'),
  iniciarSesion: () => ipcRenderer.invoke('sesion-iniciar'),
  progresoSesion: () => ipcRenderer.invoke('sesion-progreso'),
  codigoSesion: (codigo) => ipcRenderer.invoke('sesion-codigo', codigo),
  cancelarSesion: () => ipcRenderer.send('sesion-cancelar'),
  alSesion: (fn) => ipcRenderer.on('sesion', (_e, estado) => fn(estado)),
  preguntar: (texto, historial, copiado) => ipcRenderer.invoke('preguntar', texto, historial, copiado),
  alResponder: (fn) => ipcRenderer.on('respuesta-parcial', (_e, texto) => fn(texto)),
  cancelarPregunta: () => ipcRenderer.send('preguntar-cancelar'),
  avisos: () => ipcRenderer.invoke('avisos-estado'),
  alAvisos: (fn) => ipcRenderer.on('avisos', (_e, estado, nuevo) => fn(estado, nuevo)),
  limpiarAvisos: () => ipcRenderer.send('avisos-limpiar'),
  quitarAviso: (id) => ipcRenderer.send('avisos-quitar', id),
  hooksEstado: () => ipcRenderer.invoke('hooks-estado'),
  fijarHooks: (activar) => ipcRenderer.invoke('hooks-fijar', !!activar),

  alAtajo: (fn) => ipcRenderer.on('atajo', (_e, accion, datos) => fn(accion, datos)),
  atajos: () => ipcRenderer.invoke('atajos-estado'),
  fijarAtajo: (id, teclas) => ipcRenderer.invoke('atajos-fijar', id, teclas),
  restablecerAtajos: () => ipcRenderer.invoke('atajos-restablecer'),
  pausarAtajos: (si) => ipcRenderer.invoke('atajos-pausar', !!si),
  proyectos: () => ipcRenderer.invoke('proyectos-recientes'),
  abrirProyecto: (ruta) => ipcRenderer.invoke('proyectos-abrir', ruta),

  temaSistema: () => ipcRenderer.invoke('tema-sistema'),
  fijarTema: (tema) => ipcRenderer.send('tema-fijar', tema),
  alCambiarTema: (fn) => ipcRenderer.on('config', (_e, c) => fn(c.temaEfectivo)),

  obtener: (tipo) => ipcRenderer.invoke('sistema-obtener', tipo),
  fijar: (tipo, valor) => ipcRenderer.send('sistema-fijar', tipo, valor),
  radios: () => ipcRenderer.invoke('radios-leer'),
  fijarRadio: (tipo, encender) => ipcRenderer.invoke('radios-fijar', tipo, encender),
  alternarSilencio: () => ipcRenderer.invoke('sistema-silencio'),
  salidas: () => ipcRenderer.invoke('salidas-leer'),
  elegirSalida: (id) => ipcRenderer.invoke('salidas-elegir', id),
  notificaciones: {
    abrir: () => ipcRenderer.send('notificaciones-abrir'),
    leer: () => ipcRenderer.invoke('notificaciones-leer'),
    contar: () => ipcRenderer.invoke('notificaciones-contar'),
    quitar: (ids) => ipcRenderer.invoke('notificaciones-quitar', ids),
    limpiar: () => ipcRenderer.invoke('notificaciones-limpiar')
  },

  fijarResponder: (activar) => ipcRenderer.invoke('responder-fijar', !!activar),
  chats: {
    estado: () => ipcRenderer.invoke('chats-estado'),
    decidir: (id, decision) => ipcRenderer.invoke('chats-decidir', id, decision),
    escribir: (sesion, texto) => ipcRenderer.invoke('chats-escribir', sesion, texto),
    cancelar: (sesion) => ipcRenderer.send('chats-cancelar', sesion),
    abrir: (cual) => ipcRenderer.invoke('chats-abrir', cual),
    alFrente: () => ipcRenderer.invoke('chats-al-frente')
  },
  alChats: (fn) => ipcRenderer.on('chats', (_e, estado) => fn(estado)),
  sonar: (nombre, valor) => ipcRenderer.send('sonar', nombre, valor),
  alSonar: (fn) => ipcRenderer.on('sonar', (_e, nombre, valor) => fn(nombre, valor)),
  tareas: {
    abrir: () => ipcRenderer.send('pendientes-abrir'),
    estado: () => ipcRenderer.invoke('tareas-estado'),
    entender: (texto, dia) => ipcRenderer.invoke('tareas-entender', texto, dia),
    agregar: (texto, dia) => ipcRenderer.invoke('tareas-agregar', texto, dia),
    cambiar: (id, cambio) => ipcRenderer.invoke('tareas-cambiar', id, cambio),
    marcar: (id, hecha) => ipcRenderer.invoke('tareas-marcar', id, !!hecha),
    quitar: (lista, id) => ipcRenderer.invoke('tareas-quitar', lista, id),
    quitarHechas: () => ipcRenderer.invoke('tareas-quitar-hechas'),
    deshacer: () => ipcRenderer.invoke('tareas-deshacer'),
    guardarNota: (id, texto) => ipcRenderer.invoke('nota-guardar', id, texto)
  },
  alTareas: (fn) => ipcRenderer.on('tareas', (_e, estado) => fn(estado)),
  alRecordatorio: (fn) => ipcRenderer.on('recordatorio', (_e, r) => fn(r)),
  islaLista: () => ipcRenderer.send('isla-lista'),

  // Alt + Tab: qué mostrar (null al cerrar), cuál está elegida y cada miniatura.
  selector: {
    alCambiar: (fn) => ipcRenderer.on('selector', (_e, datos) => fn(datos)),
    alElegir: (fn) => ipcRenderer.on('selector-indice', (_e, i) => fn(i)),
    alFoto: (fn) => ipcRenderer.on('selector-foto', (_e, f) => fn(f)),
    elegir: (h) => ipcRenderer.send('selector-elegir', h)
  },
  // Windows + Tab: qué mostrar (null al cerrar) y cada miniatura.
  panorama: {
    alCambiar: (fn) => ipcRenderer.on('panorama', (_e, datos) => fn(datos)),
    alFoto: (fn) => ipcRenderer.on('panorama-foto', (_e, f) => fn(f)),
    alBarra: (fn) => ipcRenderer.on('panorama-barra', (_e, abierto) => fn(abierto)),
    fotos: (alto) => ipcRenderer.send('panorama-fotos', alto),
    elegir: (h) => ipcRenderer.send('panorama-elegir', h),
    cerrar: (h) => ipcRenderer.send('panorama-cerrar', h),
    escritorio: (i) => ipcRenderer.send('panorama-escritorio', i),
    nuevo: () => ipcRenderer.send('panorama-nuevo'),
    quitar: (i) => ipcRenderer.send('panorama-quitar', i),
    salir: () => ipcRenderer.send('panorama-salir')
  },
  vidrio: (zona, forzar) => ipcRenderer.invoke('vidrio', zona, !!forzar),
  musica: {
    leer: () => ipcRenderer.invoke('musica-leer'),
    hacer: (accion, valor) => ipcRenderer.invoke('musica-hacer', accion, valor)
  },
  temporizador: {
    estado: () => ipcRenderer.invoke('temporizador-estado'),
    hacer: (accion, minutos) => ipcRenderer.invoke('temporizador-hacer', accion, minutos)
  },
  alTemporizador: (fn) => ipcRenderer.on('temporizador', (_e, estado, termino) => fn(estado, termino)),

  verAviso: (id) => ipcRenderer.invoke('aviso-ver', id),
  dock: {
    estado: () => ipcRenderer.invoke('dock-estado'),
    deFondo: () => ipcRenderer.invoke('dock-fondo'),
    icono: (id) => ipcRenderer.invoke('dock-icono', id),
    tocar: (id, opciones) => ipcRenderer.invoke('dock-tocar', id, opciones),
    abrir: (id) => ipcRenderer.send('dock-abrir', id),
    traer: (h) => ipcRenderer.send('dock-traer', h),
    cerrar: (id) => ipcRenderer.invoke('dock-cerrar', id),
    fijar: (id) => ipcRenderer.invoke('dock-fijar', id),
    fijarDeInicio: (appId) => ipcRenderer.invoke('dock-fijar-inicio', appId),
    quitar: (id) => ipcRenderer.invoke('dock-quitar', id),
    ordenar: (ids) => ipcRenderer.invoke('dock-ordenar', ids)
  },
  paginas: {
    lista: () => ipcRenderer.invoke('paginas-lista'),
    agregar: (texto) => ipcRenderer.invoke('paginas-agregar', texto),
    enBarra: (id, si) => ipcRenderer.invoke('paginas-en-barra', id, !!si),
    renombrar: (id, nombre) => ipcRenderer.send('paginas-renombrar', id, nombre),
    quitar: (id) => ipcRenderer.send('paginas-quitar', id)
  },
  alPaginas: (fn) => ipcRenderer.on('paginas', () => fn()),
  todasLasApps: () => ipcRenderer.invoke('apps-todas'),
  abrirPorId: (appId) => ipcRenderer.send('apps-abrir-id', appId),
  energia: (accion) => ipcRenderer.invoke('energia', accion),
  usuario: () => ipcRenderer.invoke('usuario')
});
