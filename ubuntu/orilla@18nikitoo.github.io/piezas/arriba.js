// Las dos piezas de arriba: la isla (Claude, hora, calendario y avisos) y el sistema.
// Adentro van los indicadores reales de Ubuntu, así que funciona todo lo que ya funcionaba:
// redes, Bluetooth, sonido, energía, íconos de otras apps y lo que agreguen otras extensiones.
import St from 'gi://St';
import * as BoxPointer from 'resource:///org/gnome/shell/ui/boxpointer.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {Pieza} from './pieza.js';

const CLASE = 'orilla-menu';

// Saca una caja de la barra de Ubuntu y la devuelve al destruir.
function prestar(caja) {
  const {panel} = Main;
  panel.remove_child(caja);
  return () => {
    caja.get_parent()?.remove_child(caja);
    panel.add_child(caja);
  };
}

// Un menú de Ubuntu que se abre dentro de una pieza: sin fondo propio, porque el de la
// pieza crece para rodearlo, y centrado en ella en vez de en su botón.
function alojar(menu, pieza, centrado) {
  const caja = menu._boxPointer;
  menu.actor.add_style_class_name(CLASE);
  caja.add_style_class_name(CLASE);
  if (centrado) {
    caja.setPosition = (_origen, alineacion) => BoxPointer.BoxPointer.prototype.setPosition.call(caja, pieza.contenido, alineacion);
  }
  const verlo = abierto => (abierto ? pieza.recibir(caja) : pieza.soltarHuesped(caja));
  const senal = menu.connect('open-state-changed', (_m, abierto) => verlo(abierto));
  return () => {
    if (menu.isOpen) menu.close(BoxPointer.PopupAnimation.NONE);
    menu.disconnect(senal);
    pieza.soltarHuesped(caja);
    delete caja.setPosition;
    menu.actor.remove_style_class_name(CLASE);
    caja.remove_style_class_name(CLASE);
  };
}

export class Isla {
  constructor(botonClaude, {alCambiar}) {
    this._deshacer = [prestar(Main.panel._centerBox)];
    const caja = new St.BoxLayout({style_class: 'orilla-cabeza orilla-isla'});
    caja.add_child(Main.panel._centerBox);
    this.pieza = new Pieza('arriba', caja, {alVerse: alCambiar});
    this.pieza.cedeALaVista = true;

    const {dateMenu} = Main.panel.statusArea;
    this._deshacer.unshift(alojar(botonClaude.menu, this.pieza, true), alojar(dateMenu.menu, this.pieza, true), this._avisos());
  }

  // Los avisos de Ubuntu salen de arriba al centro: la isla crece para recibirlos.
  _avisos() {
    const bandeja = Main.messageTray;
    const lugar = bandeja._bannerBin;
    lugar.add_style_class_name('orilla-aviso');
    const mirar = () => (bandeja.visible && bandeja._banner ? this.pieza.recibir(lugar) : this.pieza.soltarHuesped(lugar));
    const senal = bandeja.connect('notify::visible', mirar);
    return () => {
      bandeja.disconnect(senal);
      lugar.remove_style_class_name('orilla-aviso');
    };
  }

  destruir() {
    this._deshacer.forEach(f => f());
    this.pieza.destruir();
  }
}

export class Sistema {
  constructor({alCambiar}) {
    this._deshacer = [prestar(Main.panel._rightBox)];
    const caja = new St.BoxLayout({style_class: 'orilla-cabeza orilla-sistema'});
    caja.add_child(Main.panel._rightBox);
    this.pieza = new Pieza('esquina', caja, {alVerse: alCambiar});
    this._deshacer.unshift(alojar(Main.panel.statusArea.quickSettings.menu, this.pieza, false));
  }

  destruir() {
    this._deshacer.forEach(f => f());
    this.pieza.destruir();
  }
}
