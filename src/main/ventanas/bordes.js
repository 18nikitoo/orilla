// Ventanas laterales: volumen pegado al borde izquierdo y brillo al derecho,
// centradas a media altura de la pantalla.
const { screen } = require('electron');
const { crearSuperpuesta } = require('./superpuesta');

const ANCHO = 130;
const ALTO = 400;

function limites(lado, escala = 1) {
  const { bounds } = screen.getPrimaryDisplay();
  const width = Math.round(ANCHO * escala);
  const height = Math.round(ALTO * escala);
  return {
    x: lado === 'izq' ? bounds.x : bounds.x + bounds.width - width,
    y: Math.round(bounds.y + (bounds.height - height) / 2),
    width,
    height
  };
}

const crearBorde = (lado, tipo, escala) =>
  crearSuperpuesta({ ...limites(lado, escala), vista: 'borde', query: { lado, tipo } });

module.exports = { crearBorde, limites };
