// Desactiva la barra de tareas de Windows mientras Orilla corre y la devuelve al salir.
// Lo hace un guardián (nativo/Barra.cs) que corre como proceso independiente: vigila
// a Orilla y, si se cierra (aunque sea de golpe), devuelve la barra.
const { app } = require('electron');
const fs = require('fs');
const path = require('path');
const config = require('./config');
const nativo = require('./nativo');

const FIN = () => path.join(app.getPath('userData'), 'barra.fin');
let activo = false;

async function ocultar() {
  if (activo) return;
  activo = true;
  fs.rmSync(FIN(), { force: true });
  // Estado de la barra antes de Orilla; si no hay guardado, se asume visible (0).
  if (config.cargar().barraWindowsOriginal == null) config.fijarInterno('barraWindowsOriginal', 0);
  await nativo.ejecutar(['guardian', String(process.pid), String(config.cargar().barraWindowsOriginal), FIN()], { suelto: true });
}

async function restaurar() {
  const original = config.cargar().barraWindowsOriginal;
  if (!activo && original == null) return;
  activo = false;
  // Señal al guardián y, por si no estaba corriendo, restauración directa.
  fs.writeFileSync(FIN(), '');
  await nativo.ejecutar(['restaurar', String(original ?? 0)]);
  config.fijarInterno('barraWindowsOriginal', null);
}

// Aplica lo que diga la configuración.
const aplicar = () => (config.cargar().ocultarBarraWindows ? ocultar() : restaurar());

module.exports = { ocultar, restaurar, aplicar };
