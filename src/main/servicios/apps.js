// Apps instaladas: íconos reales, abrirlas y listar las del menú Inicio.
const { app, nativeImage } = require('electron');
const { execFile, spawn } = require('child_process');
const fs = require('fs');
const path = require('path');
const APPS = require('../modelos/apps');

const expandir = (ruta) => ruta.replace(/%([^%]+)%/g, (_m, v) => process.env[v] ?? '');

function ejecutar(cmd, args) {
  return new Promise((resolver) => {
    execFile(cmd, args, { windowsHide: true, maxBuffer: 8 * 1024 * 1024 }, (err, out) => resolver(err ? '' : out));
  });
}

// --- Apps de Microsoft Store: buscar el logo en su manifiesto ---
async function ubicacionesStore() {
  const nombres = APPS.filter((a) => a.tipo === 'store').map((a) => a.paquete);
  if (!nombres.length) return {};
  const out = await ejecutar('powershell.exe', [
    '-NoProfile', '-NonInteractive', '-Command',
    `@(${nombres.map((n) => `'${n}'`).join(',')} | ForEach-Object { Get-AppxPackage -Name $_ }) | Select-Object Name, InstallLocation | ConvertTo-Json -Compress`
  ]);
  try {
    const lista = [].concat(JSON.parse(out));
    return Object.fromEntries(lista.map((p) => [p.Name, p.InstallLocation]));
  } catch {
    return {};
  }
}

function logoStore(dir) {
  try {
    const manifiesto = fs.readFileSync(path.join(dir, 'AppxManifest.xml'), 'utf8');
    const m = manifiesto.match(/Square44x44Logo="([^"]+)"/);
    if (!m) return null;
    const base = path.join(dir, m[1]);
    const carpeta = path.dirname(base);
    const raiz = path.basename(base, path.extname(base)).toLowerCase();
    const archivos = fs.readdirSync(carpeta).filter((f) => f.toLowerCase().startsWith(raiz) && f.endsWith('.png'));
    const prioridad = ['targetsize-48_altform-unplated', 'targetsize-48', 'targetsize-64_altform-unplated', 'targetsize-32_altform-unplated', 'scale-200', 'scale-150', 'scale-100'];
    for (const p of prioridad) {
      const f = archivos.find((a) => a.toLowerCase().includes(`.${p}.`));
      if (f) return path.join(carpeta, f);
    }
    return archivos[0] ? path.join(carpeta, archivos[0]) : null;
  } catch {
    return null;
  }
}

// Íconos de las apps del modelo (modelos/apps.js).
let cache = null;
function iconosModelo() {
  cache ??= leerIconos();
  return cache;
}
async function leerIconos() {
  const store = await ubicacionesStore();
  const pares = await Promise.all(APPS.map(async (a) => {
    let icono = null;
    try {
      if (a.tipo === 'exe') {
        // `icono` (.ico/.png) se usa cuando el .exe trae un ícono genérico.
        const propio = a.icono ? nativeImage.createFromPath(expandir(a.icono)) : null;
        icono = propio && !propio.isEmpty()
          ? propio.resize({ width: 48, height: 48, quality: 'best' }).toDataURL()
          : (await app.getFileIcon(expandir(a.ruta), { size: 'large' })).toDataURL();
      } else if (store[a.paquete]) {
        const logo = logoStore(store[a.paquete]);
        if (logo) icono = nativeImage.createFromPath(logo).toDataURL();
      }
    } catch { /* sin ícono: la vista muestra la inicial */ }
    return [a.id, icono];
  }));
  return new Map(pares);
}
const iconoModelo = async (id) => (await iconosModelo()).get(id) ?? null;

function abrir(id) {
  const a = APPS.find((x) => x.id === id);
  if (!a) return;
  const opciones = { detached: true, stdio: 'ignore', windowsHide: false };
  if (a.tipo === 'store') spawn('explorer.exe', [`shell:AppsFolder\\${a.aumid}`], opciones).unref();
  else spawn(expandir(a.ruta), a.args ?? [], opciones).unref();
}

// --- Todas las apps del menú Inicio de Windows (para el menú de Inicio Orilla) ---
const RUIDO = /uninstall|desinstal|help|ayuda|documentation|documentaci|website|release notes|readme|manual|faq|install additional|sample/i;
let cacheTodas = null;
function todas() {
  cacheTodas ??= leerTodas();
  return cacheTodas;
}
async function leerTodas() {
  const out = await ejecutar('powershell.exe', [
    '-NoProfile', '-NonInteractive', '-Command',
    '[Console]::OutputEncoding = [Text.Encoding]::UTF8; Get-StartApps | Select-Object Name, AppID | ConvertTo-Json -Compress'
  ]);
  try {
    const vistos = new Set();
    return [].concat(JSON.parse(out))
      .filter((a) => a.Name && a.AppID && !RUIDO.test(a.Name))
      .filter((a) => (vistos.has(a.Name) ? false : vistos.add(a.Name)))
      .map((a) => ({ nombre: a.Name, appId: a.AppID }))
      .sort((x, y) => x.nombre.localeCompare(y.nombre, 'es', { sensitivity: 'base' }));
  } catch {
    cacheTodas = null; // se reintenta la próxima vez
    return [];
  }
}

// Abre cualquier app por su AppID, igual que el menú Inicio de Windows.
async function abrirPorId(appId) {
  const lista = await todas();
  if (!lista.some((a) => a.appId === appId)) return; // solo ids conocidos
  spawn('explorer.exe', [`shell:AppsFolder\\${appId}`], { detached: true, stdio: 'ignore' }).unref();
}

module.exports = { iconoModelo, abrir, todas, abrirPorId };
