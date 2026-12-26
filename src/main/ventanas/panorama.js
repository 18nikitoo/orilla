// Ventana de Windows + Tab: cubre toda la pantalla principal.
const { screen } = require('electron');
const { crearSuperpuesta } = require('./superpuesta');

const limites = () => screen.getPrimaryDisplay().bounds;

// Queda escondida hasta que se necesita, para aparecer al instante. El vidrio de la
// barra sí la lee, porque queda detrás de ella.
function crear() {
  const win = crearSuperpuesta({ ...limites(), vista: 'panorama', escondida: true, enVidrio: true });
  win.setIgnoreMouseEvents(false);
  return win;
}

module.exports = { crear, limites };
