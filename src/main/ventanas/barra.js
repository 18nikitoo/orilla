// Ventana de la barra de tareas: pegada al borde de abajo, centrada.
const { screen } = require('electron');
const { crearSuperpuesta } = require('./superpuesta');
const config = require('../servicios/config');

// Alto suficiente para el menú de Inicio, que crece desde la barra.
const ANCHO = 1100;
const ALTO = 720;

function limites(escala = 1) {
  const pantalla = screen.getPrimaryDisplay();
  // Si la barra de Windows se ve, la de Orilla queda justo encima de ella.
  const bounds = config.cargar().ocultarBarraWindows ? pantalla.bounds : pantalla.workArea;
  const width = Math.min(bounds.width, Math.round(ANCHO * escala));
  const height = Math.min(bounds.height, Math.round(ALTO * escala));
  return {
    x: Math.round(bounds.x + (bounds.width - width) / 2),
    y: bounds.y + bounds.height - height,
    width,
    height
  };
}

// Lo que ocupa la píldora, más o menos: si una ventana pasa por aquí, la tapa.
function zona(escala = 1) {
  const b = limites(escala);
  const width = Math.min(b.width, Math.round(560 * escala));
  const height = Math.round(66 * escala);
  return { x: Math.round(b.x + (b.width - width) / 2), y: b.y + b.height - height, width, height };
}

const crearBarra = (escala) => crearSuperpuesta({ ...limites(escala), vista: 'barra' });

module.exports = { crearBarra, limites, zona };
