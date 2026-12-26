// Fondo de pantalla de Orilla: de día con el estilo claro y de noche con el oscuro.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

const CARPETA = GLib.build_filenamev([GLib.get_user_data_dir(), 'orilla']);
const CLAVES = ['picture-uri', 'picture-uri-dark'];

export class Fondo {
  constructor(ruta, ajustes) {
    this._ajustes = ajustes;
    this._ruta = ruta;
    this._propios = ['dia', 'noche'].map(n => GLib.filename_to_uri(`${CARPETA}/fondo-${n}.png`, null));
    this._sistema = new Gio.Settings({schema_id: 'org.gnome.desktop.background'});
    ajustes.connectObject('changed::fondo-orilla', () => this._aplicar(), this);
    this._aplicar();
  }

  get _puesto() {
    return CLAVES.every((c, i) => this._sistema.get_string(c) === this._propios[i]);
  }

  // En la carpeta de la persona: así el fondo no desaparece si se desinstala Orilla.
  _copiar() {
    GLib.mkdir_with_parents(CARPETA, 0o755);
    for (const n of ['dia', 'noche']) {
      Gio.File.new_for_path(`${this._ruta}/img/fondo-${n}.png`)
        .copy(Gio.File.new_for_path(`${CARPETA}/fondo-${n}.png`), Gio.FileCopyFlags.OVERWRITE | Gio.FileCopyFlags.TARGET_DEFAULT_PERMS, null, null);
    }
  }

  _aplicar() {
    const quiere = this._ajustes.get_boolean('fondo-orilla');
    if (quiere && !this._puesto) {
      this._copiar();
      this._ajustes.set_strv('fondo-anterior', CLAVES.map(c => this._sistema.get_string(c)));
      CLAVES.forEach((c, i) => this._sistema.set_string(c, this._propios[i]));
    } else if (!quiere) {
      const antes = this._ajustes.get_strv('fondo-anterior');
      // Si la persona ya eligió otro fondo, se respeta.
      if (antes.length === 2 && this._puesto) CLAVES.forEach((c, i) => this._sistema.set_string(c, antes[i]));
      this._ajustes.reset('fondo-anterior');
    }
  }

  destruir() {
    this._ajustes.disconnectObject(this);
  }
}
