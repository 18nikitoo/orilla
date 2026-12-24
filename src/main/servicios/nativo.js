// Programa auxiliar de Orilla (nativo/*.cs). Se compila una vez con el compilador
// de C# que trae Windows y queda guardado; solo se rehace si cambia el código.
// Si no se puede compilar o abrir, se usa el mismo código dentro de PowerShell.
const { app } = require('electron');
const { execFile, spawn } = require('child_process');
const crypto = require('crypto');
const { EventEmitter } = require('events');
const fs = require('fs');
const path = require('path');
const { afuera } = require('./rutas');

const FUENTES = afuera(path.join(__dirname, 'nativo'));
const WINDOWS = process.env.SystemRoot || 'C:\\Windows';
const NET = path.join(WINDOWS, 'Microsoft.NET', 'Framework64', 'v4.0.30319');
const METADATOS = path.join(WINDOWS, 'System32', 'WinMetadata');
const REFERENCIAS = [
  ...['System', 'System.Core', 'System.Drawing', 'System.Management', 'System.Runtime', 'System.Runtime.InteropServices.WindowsRuntime'].map((n) => path.join(NET, `${n}.dll`)),
  path.join(NET, 'WPF', 'System.Speech.dll'),
  ...['ApplicationModel', 'Devices', 'Foundation', 'Media', 'Networking', 'Storage', 'UI'].map((n) => path.join(METADATOS, `Windows.${n}.winmd`))
];

let listo = null; // promesa con la ruta del .exe, o null si toca usar el respaldo

// Deja listo userData/nativo/<nombre>-<huella>.exe con los .cs de esa carpeta.
async function compilar(nombre, fuentes, referencias) {
  const archivos = fs.readdirSync(fuentes).filter((f) => f.endsWith('.cs')).sort().map((f) => path.join(fuentes, f));
  const huella = crypto.createHash('sha256').update(referencias.join());
  for (const f of archivos) huella.update(fs.readFileSync(f));
  const carpeta = path.join(app.getPath('userData'), 'nativo');
  const exe = path.join(carpeta, `${nombre}-${huella.digest('hex').slice(0, 12)}.exe`);
  if (fs.existsSync(exe)) return exe;

  fs.mkdirSync(carpeta, { recursive: true });
  const temporal = path.join(carpeta, `nuevo-${nombre}-${process.pid}.exe`);
  const args = ['/nologo', '/target:winexe', '/optimize+', '/codepage:65001', `/out:${temporal}`, ...referencias.map((r) => `/reference:${r}`), ...archivos];
  await new Promise((ok, mal) => {
    execFile(path.join(NET, 'csc.exe'), args, { windowsHide: true }, (e, salida) => (e ? mal(new Error(salida || e.message)) : ok()));
  });
  fs.renameSync(temporal, exe);
  // Versiones anteriores: las que sigan en uso se borran otro día.
  for (const f of fs.readdirSync(carpeta)) {
    if (f.startsWith(`${nombre}-`) && f !== path.basename(exe)) fs.rm(path.join(carpeta, f), () => {});
  }
  return exe;
}

// El programa que Claude Code ejecuta en cada evento (nativo/aviso).
const compilarAviso = () => compilar('orilla-aviso', path.join(FUENTES, 'aviso'), [path.join(NET, 'System.dll')]);

function usarRespaldo(motivo) {
  console.warn('[orilla] ayudante: se usa PowerShell.', motivo);
  listo = Promise.resolve(null);
}

// Cómo abrir el programa con esos argumentos: { programa, args, respaldo }
async function comando(args = []) {
  listo ??= compilar('orilla-ayudante', FUENTES, REFERENCIAS).catch((e) => usarRespaldo(e.message));
  const exe = await listo;
  if (exe) return { programa: exe, args, respaldo: false };
  return {
    programa: path.join(WINDOWS, 'System32', 'WindowsPowerShell', 'v1.0', 'powershell.exe'),
    args: ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', path.join(FUENTES, 'respaldo.ps1'), '-Referencias', REFERENCIAS.join(';'), ...args],
    respaldo: true
  };
}

// Igual que spawn, pero todo error llega por el evento `error`: con un archivo
// dañado o bloqueado, spawn lanza la excepción en el momento.
function abrir(programa, args, opciones) {
  try {
    return spawn(programa, args, opciones);
  } catch (e) {
    const p = new EventEmitter();
    p.unref = () => {};
    process.nextTick(() => p.emit('error', e));
    return p;
  }
}

// Una tarea suelta: termina cuando el programa termina. Con `suelto`, basta con
// que se abra, y sigue corriendo aunque Orilla se cierre.
async function ejecutar(argumentos, { suelto = false } = {}) {
  let { programa, args, respaldo } = await comando(argumentos);
  if (respaldo && suelto) {
    // PowerShell no arranca suelto: lo abre otro PowerShell que termina enseguida.
    const lista = args.map((a) => `'"${a.replace(/'/g, "''")}"'`).join(',');
    args = ['-NoProfile', '-NonInteractive', '-Command', `Start-Process '${programa}' -WindowStyle Hidden -ArgumentList ${lista}`];
    suelto = false;
  }
  return new Promise((resolver) => {
    const p = abrir(programa, args, { windowsHide: true, stdio: 'ignore', detached: suelto });
    p.once('error', (e) => {
      if (respaldo) return resolver(false);
      usarRespaldo(e.message);
      resolver(ejecutar(argumentos, { suelto }));
    });
    p.once(suelto ? 'spawn' : 'exit', (codigo) => resolver(!codigo));
    if (suelto) p.unref();
  });
}

module.exports = { compilarAviso, comando, abrir, ejecutar, usarRespaldo };
