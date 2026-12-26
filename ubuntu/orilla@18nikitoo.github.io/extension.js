// Orilla para Ubuntu: vive dentro de GNOME Shell. La isla arriba, el dock al costado y el
// sistema a la derecha reemplazan la barra y el dock de Ubuntu mientras está encendida.
import Gio from 'gi://Gio';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import St from 'gi://St';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {Isla, Sistema} from './piezas/arriba.js';
import {BotonClaude} from './piezas/claude.js';
import {Dock} from './piezas/dock.js';
import {Avisos} from './servicios/avisos.js';
import {BarraUbuntu} from './servicios/barra-ubuntu.js';
import {Fondo} from './servicios/fondo.js';
import {Tapadas} from './servicios/tapadas.js';

const ATAJOS = ['preguntar', 'abrir-claude-code'];

export default class Orilla extends Extension {
  // Si algo falla se deshace lo hecho: nadie puede quedar sin barra.
  enable() {
    try {
      this._encender();
    } catch (e) {
      this.disable();
      throw e;
    }
  }

  _encender() {
    this._ajustes = this.getSettings();
    this._barra = new BarraUbuntu();

    this._claude = new BotonClaude(this.path);
    Main.panel.addToStatusArea('orilla-claude', this._claude, 0, 'center');
    const alCambiar = () => this._tapadas?.revisar();
    this._isla = new Isla(this._claude, {alCambiar});
    this._sistema = new Sistema({alCambiar});
    this._dock = new Dock(this.path, this._ajustes, {alCambiar});
    this._tapadas = new Tapadas([this._isla, this._sistema, this._dock].map(p => p.pieza));

    this._reservas = ['arriba', 'izquierda'].map(lado => new St.Widget({name: `orilla-reserva-${lado}`, reactive: false}));
    this._ajustes.connectObject('changed::siempre-visible', () => this._reservar(), this);
    Main.layoutManager.connectObject('monitors-changed', () => this._ubicar(), this);
    St.ThemeContext.get_for_stage(global.stage).connectObject('notify::scale-factor', () => this._ubicar(), this);
    this._ubicar();
    this._reservar();

    this._fondo = new Fondo(this.path, this._ajustes);
    this._avisos = new Avisos({
      icono: Gio.icon_new_for_string(`${this.path}/img/flor.svg`),
      alTrabajar: proyectos => this._claude.girar('code', proyectos.length > 0, proyectos.length > 1 ? `${proyectos.length} tareas en marcha` : `Trabajando en ${proyectos[0]}`),
    });

    const acciones = {preguntar: () => this._claude.preguntar(), 'abrir-claude-code': () => this._claude.abrirClaudeCode()};
    for (const a of ATAJOS) Main.wm.addKeybinding(a, this._ajustes, Meta.KeyBindingFlags.IGNORE_AUTOREPEAT, Shell.ActionMode.NORMAL | Shell.ActionMode.OVERVIEW | Shell.ActionMode.POPUP, acciones[a]);
    this._bienvenida();
  }

  disable() {
    for (const a of ATAJOS) Main.wm.removeKeybinding(a);
    this._ajustes?.disconnectObject(this);
    Main.layoutManager.disconnectObject(this);
    St.ThemeContext.get_for_stage(global.stage).disconnectObject(this);
    // En orden inverso; la barra de Ubuntu vuelve al final, ya con todo adentro.
    this._reservado = false;
    for (const r of this._reservas ?? []) {
      if (r.get_parent()) Main.layoutManager.removeChrome(r);
      r.destroy();
    }
    for (const parte of ['_avisos', '_fondo', '_tapadas', '_dock', '_sistema', '_isla']) {
      this[parte]?.destruir();
      this[parte] = null;
    }
    this._claude?.destroy();
    this._barra?.destruir();
    this._claude = this._barra = this._reservas = this._ajustes = null;
  }

  _ubicar() {
    const monitor = Main.layoutManager.primaryMonitor;
    if (!monitor) return;
    for (const p of [this._isla.pieza, this._sistema.pieza, this._dock]) p.ubicar(monitor);
    this._medirReservas();
    this._tapadas.revisar();
  }

  // Con "siempre visible", las ventanas maximizadas dejan libre el lugar de las piezas.
  _reservar() {
    const si = this._ajustes.get_boolean('siempre-visible');
    this._tapadas.siempreVisible = si;
    if (si === !!this._reservado) return;
    this._reservado = si;
    for (const r of this._reservas) {
      if (si) Main.layoutManager.addChrome(r, {affectsStruts: true, trackFullscreen: true});
      else Main.layoutManager.removeChrome(r);
    }
    this._medirReservas();
  }

  _medirReservas() {
    const {x, y, width, height} = Main.layoutManager.primaryMonitor;
    const [arriba, izquierda] = this._reservas;
    arriba.set({x, y, width, height: this._isla.pieza.zona.alto});
    izquierda.set({x, y, width: this._dock.pieza.zona.ancho, height});
  }

  _bienvenida() {
    if (!this._ajustes.get_boolean('bienvenida')) return;
    this._ajustes.set_boolean('bienvenida', false);
    Main.notify('Orilla está lista', 'Toca la flor o presiona Super + C para preguntarle a Claude. Tus apps están al costado izquierdo.');
  }
}
