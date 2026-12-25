// Inicio de sesión en Claude Code sin mostrar su consola. El programa oficial abre
// el navegador y espera; Orilla solo muestra en qué va y, si la página da un código
// de un uso, se lo entrega tal cual sin guardarlo.
const { shell } = require('electron');
const { spawn } = require('child_process');
const claudeCli = require('./claude-cli');

const LIMITE = 10 * 60e3;
const ENLACE = /https:\/\/(?:[a-z0-9-]+\.)*(?:claude\.com|claude\.ai|anthropic\.com)\/\S+/;

// fase: 'quieta' | 'esperando' | 'revisando' | 'malo' (el código) | 'consola' | 'error'
let fase = 'quieta';
let actual = null; // { proc, enlace, limite }
let vigila = null;
let avisar = () => {};

const estado = () => ({ fase });
function pasar(nueva) {
  fase = nueva;
  avisar(estado());
}

function soltar() {
  const yo = actual;
  actual = null;
  clearTimeout(yo?.limite);
  clearInterval(vigila);
  return yo;
}

// Alguna versión de Claude Code podría necesitar una consola a la vista.
function conConsola(exe) {
  spawn('cmd.exe', ['/d', '/c', `start "Iniciar sesion en Claude" "${exe}" auth login --claudeai`], {
    env: claudeCli.entorno(),
    windowsVerbatimArguments: true,
    windowsHide: true,
    stdio: 'ignore'
  }).on('error', () => pasar('error'));
  pasar('consola');
  const hasta = Date.now() + LIMITE;
  vigila = setInterval(async () => {
    const { iniciada } = await claudeCli.sesion();
    if (fase !== 'consola' || (!iniciada && Date.now() < hasta)) return;
    soltar();
    pasar('quieta');
  }, 4000);
}

// alCambiar({ fase }): al volver a 'quieta' hay que preguntar de nuevo si hay sesión.
// false: Claude Code no está instalado.
function iniciar(alCambiar) {
  const exe = claudeCli.ejecutable();
  if (!exe) return false;
  avisar = alCambiar;
  if (actual) {
    // Ya hay uno en curso: basta con volver a abrir su página.
    if (actual.enlace) shell.openExternal(actual.enlace);
    return true;
  }
  soltar();
  const proc = spawn(exe, ['auth', 'login', '--claudeai'], { env: claudeCli.entorno(), windowsHide: true });
  const yo = { proc, enlace: null, limite: setTimeout(cancelar, LIMITE) };
  actual = yo;
  let dicho = '';
  proc.stdout.setEncoding('utf8');
  proc.stdout.on('data', (d) => {
    if (yo.enlace) return;
    dicho += d;
    // Entero solo cuando ya vino lo que sigue.
    yo.enlace = ENLACE.exec(dicho.slice(0, dicho.lastIndexOf('\n') + 1))?.[0] ?? null;
  });
  proc.stderr.setEncoding('utf8');
  proc.stderr.on('data', (d) => actual === yo && /invalid code/i.test(d) && pasar('malo'));
  proc.stdin.on('error', () => {});
  let cerrado = false;
  const terminar = async () => {
    if (cerrado) return;
    cerrado = true;
    if (actual !== yo) return;
    soltar();
    const { iniciada } = await claudeCli.sesion();
    if (actual) return; // se empezó otro mientras tanto
    if (iniciada) pasar('quieta');
    else if (!yo.enlace) conConsola(exe);
    else pasar('error');
  };
  proc.on('error', terminar);
  proc.on('close', terminar);
  pasar('esperando');
  return true;
}

function entregarCodigo(codigo) {
  const limpio = String(codigo ?? '').trim();
  if (!actual || !/^\S{1,2000}$/.test(limpio)) return false;
  actual.proc.stdin.write(`${limpio}\n`);
  pasar('revisando');
  return true;
}

function cancelar() {
  soltar()?.proc.kill();
  if (fase !== 'quieta') pasar('quieta');
}

module.exports = { estado, iniciar, entregarCodigo, cancelar };
