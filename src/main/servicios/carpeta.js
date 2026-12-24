// Dónde guarda Orilla sus datos: ~/.orilla. No va en AppData porque Windows puede
// darle a cada app una copia privada de esa carpeta, y los avisos necesitan que
// Claude Code encuentre el script desde cualquier terminal.
const { app } = require('electron');
const fs = require('fs');
const os = require('os');
const path = require('path');

const NUEVA = path.join(os.homedir(), '.orilla');
// Cuando la app se llamaba Bloom.
const VIEJA = path.join(app.getPath('appData'), 'bloom-escritorio');
// config.json va al final: si está en la carpeta nueva, la mudanza ya terminó.
const COSAS = ['Local State', 'Preferences', 'Local Storage', 'Partitions', 'config.json'];
const ESPERA = 4000; // ms para que el proceso anterior suelte los archivos

const dormir = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);

function mover(de, a, limite) {
  for (;;) {
    try {
      return fs.renameSync(de, a);
    } catch (e) {
      if (e.code === 'EXDEV') {
        fs.cpSync(de, a, { recursive: true });
        return fs.rmSync(de, { recursive: true, force: true });
      }
      if (Date.now() > limite) throw e;
      dormir(100);
    }
  }
}

// Se lleva los ajustes y la sesión de la carpeta vieja a la nueva, una sola vez.
// Todo o nada: si algo sigue ocupado, devuelve false y queda como estaba.
function mudar(vieja, nueva) {
  if (!fs.existsSync(path.join(vieja, 'config.json')) || fs.existsSync(path.join(nueva, 'config.json'))) return true;
  fs.mkdirSync(nueva, { recursive: true });
  const limite = Date.now() + ESPERA;
  const listas = [];
  try {
    for (const cosa of COSAS) {
      const [de, a] = [path.join(vieja, cosa), path.join(nueva, cosa)];
      if (!fs.existsSync(de)) continue;
      fs.rmSync(a, { recursive: true, force: true });
      mover(de, a, limite);
      listas.push([a, de]);
    }
  } catch (e) {
    console.warn('[orilla] mudanza para la próxima vez:', e.message);
    for (const [a, de] of listas.reverse()) fs.renameSync(a, de);
    return false;
  }
  // Los avisos activados con el nombre viejo siguen llamando a este script.
  const hook = path.join(vieja, 'bloom-hook.js');
  if (fs.existsSync(hook)) fs.writeFileSync(hook, `try { require(${JSON.stringify(path.join(nueva, 'orilla-hook.js'))}); } catch {}\n`);
  return true;
}

// Antes que nada: el resto de la app pregunta por esta carpeta.
function preparar() {
  if (app.commandLine.hasSwitch('user-data-dir')) return; // pruebas
  const carpeta = mudar(VIEJA, NUEVA) ? NUEVA : VIEJA;
  fs.mkdirSync(carpeta, { recursive: true });
  app.setPath('userData', carpeta);
}

module.exports = { preparar, mudar };
