// Una sola Orilla a la vez. Si está abierta la de desarrollo y se abre la instalada
// (o al revés), la que estaba le deja el lugar a la nueva.
const { app } = require('electron');

const ESPERA = 8000;
const dormir = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
let pideOtra = false; // la otra Orilla es de distinto tipo y se está cerrando

// Va antes de que Electron esté listo, así dos Orillas no usan la carpeta a la vez.
function tomar() {
  const yo = { instalada: app.isPackaged };
  if (app.requestSingleInstanceLock(yo)) return true;
  const limite = Date.now() + ESPERA;
  while (Date.now() < limite) {
    dormir(250);
    if (app.requestSingleInstanceLock({ ...yo, reintento: true })) return true;
  }
  return false;
}

// alRepetir: se volvió a abrir la misma Orilla que ya estaba abierta.
function escuchar(alRepetir) {
  app.on('second-instance', (_e, _args, _dir, otra) => {
    if (otra?.reintento || pideOtra) return;
    if (otra && otra.instalada !== app.isPackaged) {
      pideOtra = true;
      return app.quit();
    }
    alRepetir();
  });
}

module.exports = { tomar, escuchar };
