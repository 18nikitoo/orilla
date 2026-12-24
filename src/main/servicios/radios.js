// Wi-Fi y Bluetooth reales. Tienen su propio canal porque prender una radio
// tarda, y no debe trabar el volumen ni el brillo.
const enviar = require('./ayudante').canal('radios');

const TIPOS = ['wifi', 'bt'];

const limpiar = (r) => (r.ok ? { wifi: r.wifi, bt: r.bt } : null);

// { wifi: { hay, encendida, nombre }, bt: { hay, encendida, nombre } } o null
const leer = async () => limpiar(await enviar('leer'));

async function fijar(tipo, encender) {
  if (!TIPOS.includes(tipo)) return null;
  return limpiar(await enviar(`${tipo} ${encender ? 'si' : 'no'}`));
}

module.exports = { leer, fijar };
