// Fondo de las piezas: pegado a un borde de la pantalla, con las curvas hacia afuera.
// Crece para envolver lo que se abra desde la pieza (un menú, un aviso).
import Clutter from 'gi://Clutter';
import GObject from 'gi://GObject';
import St from 'gi://St';

export const CURVA = 18; // hacia afuera, contra el borde
const RADIO = 24;
const CRECER = 220; // ms
const {PI} = Math;

// Cada forma se dibuja en un área de w x h que ya incluye las curvas.
const FORMAS = {
  arriba(cr, w, h, c, r) {
    cr.moveTo(0, 0);
    cr.arc(0, c, c, -PI / 2, 0);
    cr.lineTo(c, h - r);
    cr.arcNegative(c + r, h - r, r, PI, PI / 2);
    cr.lineTo(w - c - r, h);
    cr.arcNegative(w - c - r, h - r, r, PI / 2, 0);
    cr.lineTo(w - c, c);
    cr.arc(w, c, c, PI, 1.5 * PI);
  },
  esquina(cr, w, h, c, r) {
    cr.moveTo(0, 0);
    cr.arc(0, c, c, -PI / 2, 0);
    cr.lineTo(c, h - c - r);
    cr.arcNegative(c + r, h - c - r, r, PI, PI / 2);
    cr.lineTo(w - c, h - c);
    cr.arc(w - c, h, c, -PI / 2, 0);
    cr.lineTo(w, 0);
  },
  izquierda(cr, w, h, c, r) {
    cr.moveTo(0, 0);
    cr.arcNegative(c, 0, c, PI, PI / 2);
    cr.lineTo(w - r, c);
    cr.arc(w - r, c + r, r, -PI / 2, 0);
    cr.lineTo(w, h - c - r);
    cr.arc(w - r, h - c - r, r, 0, PI / 2);
    cr.lineTo(c, h - c);
    cr.arcNegative(c, h, c, -PI / 2, -PI);
  },
};

// Cuánto sobresale el área de dibujo respecto de la pieza: [x, y, ancho, alto].
const EXTRA = {
  arriba: c => [-c, 0, 2 * c, 0],
  esquina: c => [-c, 0, c, c],
  izquierda: c => [0, -c, 0, 2 * c],
};

export const Contorno = GObject.registerClass({GTypeName: 'OrillaContorno'}, class Contorno extends St.DrawingArea {
  _init(forma) {
    super._init({style_class: 'orilla-contorno', reactive: false});
    this._forma = forma;
  }

  vfunc_repaint() {
    const cr = this.get_context();
    const [w, h] = this.get_surface_size();
    const escala = St.ThemeContext.get_for_stage(global.stage).scale_factor;
    const c = CURVA * escala;
    // En piezas muy bajas las curvas no pueden pisarse entre sí.
    const r = Math.min(RADIO * escala, Math.max(0, (this._forma === 'izquierda' ? w : h - c) - 1));
    const [hay, color] = this.get_theme_node().lookup_color('-orilla-fondo', false);
    if (hay && w > 0 && h > 0) {
      FORMAS[this._forma](cr, w, h, c, r);
      cr.closePath();
      cr.setSourceColor(color);
      cr.fillPreserve();
      // Un filo apenas visible: separa la pieza de una ventana del mismo tono.
      cr.clipPreserve();
      cr.setLineWidth(2 * escala);
      cr.setSourceColor(this.get_theme_node().lookup_color('-orilla-filo', false)[1] ?? color);
      cr.stroke();
    }
    cr.$dispose();
  }

  // Lleva el fondo a rodear la zona pedida (en píxeles de pantalla, sin las curvas).
  rodear({x, y, ancho, alto}, animar = true) {
    const [dx, dy, dw, dh] = EXTRA[this._forma](CURVA * St.ThemeContext.get_for_stage(global.stage).scale_factor);
    const meta = {x: Math.round(x + dx), y: Math.round(y + dy), width: Math.round(ancho + dw), height: Math.round(alto + dh)};
    const clave = Object.values(meta).join();
    if (clave === this._clave) return;
    this._clave = clave;
    this.remove_all_transitions();
    if (animar && this.mapped) this.ease({...meta, duration: CRECER, mode: Clutter.AnimationMode.EASE_OUT_CUBIC});
    else this.set(meta);
  }
});
