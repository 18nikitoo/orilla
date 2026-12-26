// Papelera del dock: muestra si tiene algo y se abre en Archivos.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import St from 'gi://St';

const PAPELERA = 'trash:///';
const CALMA = 1000; // ms: al vaciarla llegan muchos cambios juntos

export class Papelera {
  constructor() {
    this.icono = new St.Icon({icon_name: 'user-trash'});
    this._dir = Gio.File.new_for_uri(PAPELERA);
    try {
      this._mirador = this._dir.monitor_directory(Gio.FileMonitorFlags.NONE, null);
      this._mirador.connect('changed', () => this._luego());
    } catch (e) {
      console.warn(`[orilla] papelera: ${e.message}`);
    }
    this._mirar();
  }

  destruir() {
    this._cerrada = true;
    if (this._reloj) GLib.source_remove(this._reloj);
    this._reloj = 0;
    this._mirador?.cancel();
  }

  abrir() {
    Gio.AppInfo.launch_default_for_uri_async(PAPELERA, global.create_app_launch_context(0, -1), null, null);
  }

  _luego() {
    if (this._reloj) return;
    this._reloj = GLib.timeout_add(GLib.PRIORITY_LOW, CALMA, () => {
      this._reloj = 0;
      this._mirar();
      return GLib.SOURCE_REMOVE;
    });
  }

  _mirar() {
    this._dir.query_info_async('trash::item-count', Gio.FileQueryInfoFlags.NONE, GLib.PRIORITY_LOW, null, (_d, r) => {
      let cuantos = 0;
      try { cuantos = this._dir.query_info_finish(r).get_attribute_uint32('trash::item-count'); } catch {}
      if (!this._cerrada) this.icono.icon_name = cuantos ? 'user-trash-full' : 'user-trash';
    });
  }
}
