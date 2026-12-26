// Lo común a las piezas: vive sobre las ventanas, se corre hacia su borde cuando una
// ventana la tapa y vuelve al acercar el mouse a ese borde.
import Clutter from 'gi://Clutter';
import GLib from 'gi://GLib';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {Contorno, CURVA} from './contorno.js';

const DESLIZAR = 200; // ms
const ESPERA = 350; // ms que sigue a la vista al irse el mouse
const FRANJA = 2; // px del borde que la llaman

export class Pieza {
  constructor(forma, contenido, {alVerse} = {}) {
    this._forma = forma;
    this._alVerse = alVerse;
    this._tapada = false;
    this._retenida = new Set(); // motivos para seguir a la vista
    this._huesped = null;
    this.contenido = contenido;
    this.contenido.reactive = true;
    this.contenido.track_hover = true;

    // Una capa del tamaño de la pantalla: contorno y contenido se deslizan juntos.
    this.capa = new Clutter.Actor({name: `orilla-${forma}`});
    this._contorno = new Contorno(forma);
    this.capa.add_child(this._contorno);
    this.capa.add_child(contenido);
    this._franja = new St.Widget({reactive: true, visible: false, name: `orilla-franja-${forma}`});

    const {uiGroup, panelBox} = Main.layoutManager;
    Main.layoutManager.addChrome(this.capa, {trackFullscreen: true});
    Main.layoutManager.addChrome(this._franja);
    // Sobre las ventanas y la vista general, pero debajo de los menús y los avisos.
    uiGroup.set_child_above_sibling(this._franja, panelBox);
    uiGroup.set_child_above_sibling(this.capa, panelBox);

    contenido.connectObject(
      'notify::hover', () => this._mirarMouse(),
      'notify::allocation', () => this._acomodar(), this);
    this._franja.connectObject('enter-event', () => { this.retener('mouse', true); this._soltarLuego(); }, this);
  }

  destruir() {
    if (this._reloj) GLib.source_remove(this._reloj);
    if (this._pendiente) GLib.source_remove(this._pendiente);
    this._reloj = this._pendiente = 0;
    this.soltarHuesped();
    this.contenido.disconnectObject(this);
    Main.layoutManager.removeChrome(this.capa);
    Main.layoutManager.removeChrome(this._franja);
    this.capa.destroy();
    this._franja.destroy();
  }

  // --- Lugar ---
  // lugar: dónde va la pieza cerrada. La pone cada una según su tamaño.
  ubicar(monitor) {
    this._monitor = monitor;
    this.capa.set_position(monitor.x, monitor.y);
    this._acomodar();
  }

  _acomodar() {
    if (this._pendiente || !this._monitor) return;
    this._pendiente = GLib.idle_add(GLib.PRIORITY_HIGH, () => {
      this._pendiente = 0;
      this._poner();
      return GLib.SOURCE_REMOVE;
    });
  }

  get zona() {
    const {width: W, height: H} = this._monitor;
    const [, , ancho, alto] = this.contenido.get_preferred_size();
    if (this._forma === 'arriba') return {x: Math.round((W - ancho) / 2), y: 0, ancho, alto};
    if (this._forma === 'esquina') return {x: W - ancho, y: 0, ancho, alto};
    return {x: 0, y: Math.round((H - alto) / 2), ancho, alto};
  }

  _poner() {
    const z = this.zona;
    if (!z.ancho || !z.alto) return;
    this.contenido.set_position(z.x, z.y);
    const f = this._forma === 'izquierda' ? [0, z.y, FRANJA, z.alto] : [z.x, 0, z.ancho, FRANJA];
    this._franja.set_position(this._monitor.x + f[0], this._monitor.y + f[1]);
    this._franja.set_size(f[2], f[3]);
    this._contorno.rodear(this._conHuesped(z), this._visto);
    this._visto = true;
    this._alVerse?.();
  }

  // --- Huésped: un menú o un aviso que se abre desde la pieza ---
  recibir(actor) {
    if (this._huesped === actor) return;
    this.soltarHuesped();
    this._huesped = actor;
    actor.connectObject('notify::allocation', () => this._acomodar(), 'destroy', () => this.soltarHuesped(actor), this);
    this.retener('huesped', true);
    this._acomodar();
  }

  soltarHuesped(actor = this._huesped) {
    if (!actor || actor !== this._huesped) return;
    actor.disconnectObject(this);
    this._huesped = null;
    this.retener('huesped', false);
    if (this._monitor) this._acomodar();
  }

  _conHuesped(z) {
    if (!this._huesped?.mapped) return z;
    const a = this._huesped.get_allocation_box();
    // Sin contar la animación con que aparece: interesa dónde va a quedar.
    const [px, py] = this._huesped.get_parent().get_transformed_position();
    const x1 = px + a.x1 - this._monitor.x, y1 = py + a.y1 - this._monitor.y;
    if (!(a.get_width() > 1)) return z;
    const x = Math.min(z.x, x1), y = Math.min(z.y, y1);
    return {x, y, ancho: Math.max(z.x + z.ancho, x1 + a.get_width()) - x, alto: Math.max(z.y + z.alto, y1 + a.get_height()) - y};
  }

  // --- A la vista o escondida ---
  tapar(si) {
    if (this._tapada === si) return;
    this._tapada = si;
    this._aplicar();
  }

  retener(motivo, si) {
    if (si) this._retenida.add(motivo);
    else this._retenida.delete(motivo);
    this._aplicar();
  }

  _mirarMouse() {
    if (this.contenido.hover) {
      if (this._reloj) GLib.source_remove(this._reloj);
      this._reloj = 0;
      this.retener('mouse', true);
    } else {
      this._soltarLuego();
    }
  }

  _soltarLuego() {
    if (this._reloj) GLib.source_remove(this._reloj);
    this._reloj = GLib.timeout_add(GLib.PRIORITY_DEFAULT, ESPERA, () => {
      // Si la pieza se movió bajo un mouse quieto, "hover" no se entera: se mira dónde está.
      if (this._conMouse()) return GLib.SOURCE_CONTINUE;
      this._reloj = 0;
      this.retener('mouse', false);
      return GLib.SOURCE_REMOVE;
    });
  }

  _conMouse() {
    const [x, y] = global.get_pointer();
    const z = this.zona;
    const [dx, dy] = [x - this._monitor.x - z.x, y - this._monitor.y - z.y];
    return dx >= 0 && dx < z.ancho && dy >= 0 && dy < z.alto;
  }

  get escondida() {
    return this._tapada && !this._retenida.size;
  }

  _aplicar() {
    const si = this.escondida;
    this._franja.visible = this._tapada && !this._monitor?.inFullscreen; // en un juego no molesta
    if (si === this._estaba) return;
    this._estaba = si;
    const {ancho, alto} = this.zona;
    const c = CURVA * St.ThemeContext.get_for_stage(global.stage).scale_factor;
    const afuera = this._forma === 'izquierda' ? {translation_x: -ancho} : {translation_y: -(alto + c)};
    this.capa.remove_all_transitions();
    // Con un huésped la pieza va directo a su lugar: el menú se ubica según ella.
    if (!si && this._retenida.has('huesped')) this.capa.set({translation_x: 0, translation_y: 0, opacity: 255});
    else this.capa.ease({...(si ? {...afuera, opacity: 0} : {translation_x: 0, translation_y: 0, opacity: 255}), duration: DESLIZAR, mode: Clutter.AnimationMode.EASE_OUT_CUBIC});
  }
}
