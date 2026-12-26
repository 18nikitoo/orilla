// Avisa cuándo una ventana pasa por encima de una pieza.
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const CALMA = 60; // ms: junta los cambios que llegan seguidos
const NO_CUENTAN = [Meta.WindowType.DESKTOP, Meta.WindowType.DOCK, Meta.WindowType.TOOLTIP, Meta.WindowType.NOTIFICATION, Meta.WindowType.DND];

export class Tapadas {
  constructor(piezas) {
    this._piezas = piezas;
    this._ventanas = new Set();
    global.display.connectObject(
      'window-created', (_d, w) => { this._seguir(w); this.revisar(); },
      'restacked', () => this.revisar(),
      'in-fullscreen-changed', () => this.revisar(),
      'grab-op-end', () => this.revisar(), this);
    global.workspace_manager.connectObject('active-workspace-changed', () => this.revisar(), this);
    global.window_manager.connectObject(...['minimize', 'unminimize', 'map', 'destroy'].flatMap(s => [s, () => this.revisar()]), this);
    Main.overview.connectObject('showing', () => this.revisar(), 'hidden', () => this.revisar(), this);
    for (const a of global.get_window_actors()) this._seguir(a.meta_window);
    this.revisar();
  }

  destruir() {
    if (this._reloj) GLib.source_remove(this._reloj);
    this._reloj = 0;
    for (const o of [global.display, global.workspace_manager, global.window_manager, Main.overview, ...this._ventanas]) o.disconnectObject(this);
    this._ventanas.clear();
  }

  set siempreVisible(si) {
    this._siempre = si;
    this.revisar();
  }

  _seguir(w) {
    if (this._ventanas.has(w)) return;
    this._ventanas.add(w);
    w.connectObject(
      'position-changed', () => this.revisar(),
      'size-changed', () => this.revisar(),
      'unmanaged', () => { w.disconnectObject(this); this._ventanas.delete(w); this.revisar(); }, this);
  }

  revisar() {
    if (this._reloj) return;
    this._reloj = GLib.timeout_add(GLib.PRIORITY_DEFAULT, CALMA, () => {
      this._reloj = 0;
      this._mirar();
      return GLib.SOURCE_REMOVE;
    });
  }

  _mirar() {
    const monitor = Main.layoutManager.primaryMonitor;
    if (!monitor) return;
    const aqui = global.workspace_manager.get_active_workspace();
    const vista = Main.overview.visible;
    const marcos = vista ? [] : [...this._ventanas]
      .filter(w => !w.minimized && !NO_CUENTAN.includes(w.get_window_type()) && w.showing_on_its_workspace() && w.located_on_workspace(aqui))
      .map(w => w.get_frame_rect());
    for (const p of this._piezas) {
      const {x, y, ancho, alto} = p.zona;
      const [x1, y1] = [monitor.x + x, monitor.y + y];
      const tapa = marcos.some(r => r.x < x1 + ancho && r.x + r.width > x1 && r.y < y1 + alto && r.y + r.height > y1);
      // En la vista general arriba al centro va el buscador de Ubuntu.
      p.tapar(vista ? !!p.cedeALaVista : tapa && !this._siempre);
    }
  }
}
