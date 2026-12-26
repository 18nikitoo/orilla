// Ventana de Configuración de Orilla (Extensiones, Orilla).
import Adw from 'gi://Adw';
import Gio from 'gi://Gio';
import Gtk from 'gi://Gtk';
import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';
import {encender, encendidos} from './servicios/ganchos.js';

const ATAJOS = {preguntar: 'Preguntarle a Claude', 'abrir-claude-code': 'Abrir Claude Code'};

export default class Preferencias extends ExtensionPreferences {
  fillPreferencesWindow(ventana) {
    const ajustes = this.getSettings();
    const pagina = new Adw.PreferencesPage({title: 'Orilla', icon_name: 'preferences-desktop-appearance-symbolic'});
    ventana.add(pagina);

    const grupo = (title, description = '') => {
      const g = new Adw.PreferencesGroup({title, description});
      pagina.add(g);
      return g;
    };
    const interruptor = (g, clave, title, subtitle) => {
      const fila = new Adw.SwitchRow({title, subtitle});
      ajustes.bind(clave, fila, 'active', Gio.SettingsBindFlags.DEFAULT);
      g.add(fila);
    };

    const piezas = grupo('Escritorio');
    interruptor(piezas, 'siempre-visible', 'Siempre a la vista', 'Las ventanas dejan libre el lugar de la isla y del dock');
    const tamano = Adw.SpinRow.new_with_range(24, 64, 4);
    tamano.set({title: 'Tamaño de los íconos', subtitle: 'Si no caben todos, el dock los achica'});
    ajustes.bind('tamano-iconos', tamano, 'value', Gio.SettingsBindFlags.DEFAULT);
    piezas.add(tamano);
    interruptor(piezas, 'fondo-orilla', 'Fondo de Orilla', 'De día o de noche según el estilo de Ubuntu. Al apagarlo vuelve el tuyo');

    const claude = grupo('Claude');
    const avisos = new Adw.SwitchRow({title: 'Avisos de Claude Code', subtitle: 'Cuando termina, te espera o pide permiso. Agrega una línea a la configuración de Claude Code', active: encendidos()});
    avisos.connect('notify::active', () => {
      if (avisos.active === encendidos()) return;
      try {
        encender(avisos.active, this.path);
      } catch (e) {
        avisos.active = encendidos();
        ventana.add_toast(new Adw.Toast({title: `No se pudo cambiar: ${e.message}`}));
      }
    });
    claude.add(avisos);

    const atajos = grupo('Atajos', 'Escribe la combinación, por ejemplo <Super>c');
    for (const [clave, title] of Object.entries(ATAJOS)) {
      const fila = new Adw.EntryRow({title, text: ajustes.get_strv(clave).join(' '), show_apply_button: true});
      fila.connect('apply', () => {
        const nuevos = fila.text.split(/\s+/).filter(Boolean);
        if (nuevos.every(a => Gtk.accelerator_parse(a)[0])) ajustes.set_strv(clave, nuevos);
        else ventana.add_toast(new Adw.Toast({title: 'Esa combinación no se entiende'}));
      });
      atajos.add(fila);
    }
  }
}
