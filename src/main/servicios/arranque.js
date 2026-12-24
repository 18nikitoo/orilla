// Abrir Orilla al iniciar Windows. Solo la versión instalada.
const { app } = require('electron');

const disponible = () => app.isPackaged;
const estado = () => ({ disponible: disponible(), activo: disponible() && app.getLoginItemSettings().executableWillLaunchAtLogin });

function fijar(activo) {
  // `enabled` la vuelve a activar si se había apagado desde el Administrador de tareas.
  if (disponible()) app.setLoginItemSettings({ openAtLogin: activo, enabled: activo });
  return estado();
}

module.exports = { estado, fijar };
