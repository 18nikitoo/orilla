// Instalada, la app va dentro de app.asar, que solo entiende Electron. Lo que usan
// otros programas (el compilador de C#, PowerShell) queda afuera, en app.asar.unpacked
// (ver electron-builder.yml).
const afuera = (ruta) => ruta.replace(/app\.asar(?=[\\/])/, 'app.asar.unpacked');

module.exports = { afuera };
