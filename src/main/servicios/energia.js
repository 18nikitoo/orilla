// Bloquear, suspender, reiniciar y apagar el equipo.
const { execFile } = require('child_process');
const path = require('path');
const { afuera } = require('./rutas');

const SISTEMA = path.join(process.env.SystemRoot || 'C:\\Windows', 'System32');
const SUSPENDER = afuera(path.join(__dirname, 'ps', 'suspender.ps1'));

// Sin /f: si hay un documento sin guardar, Windows avisa en vez de cerrarlo.
const ACCIONES = {
  bloquear: ['rundll32.exe', ['user32.dll,LockWorkStation']],
  suspender: ['WindowsPowerShell\\v1.0\\powershell.exe', ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', SUSPENDER]],
  reiniciar: ['shutdown.exe', ['/r', '/t', '0']],
  apagar: ['shutdown.exe', ['/s', '/t', '0']]
};

function hacer(accion) {
  if (!Object.hasOwn(ACCIONES, accion)) return Promise.resolve(false);
  const [programa, args] = ACCIONES[accion];
  return new Promise((listo) => {
    execFile(path.join(SISTEMA, programa), args, { windowsHide: true }, (err) => {
      if (err) console.warn('[orilla] energía:', accion, err.message);
      listo(!err);
    });
  });
}

module.exports = { hacer };
