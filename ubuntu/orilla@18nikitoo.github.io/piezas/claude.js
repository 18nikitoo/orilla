// Claude dentro de la isla: el botón de la flor y su panel para preguntar.
import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import Meta from 'gi://Meta';
import Pango from 'gi://Pango';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import {Pregunta, enTerminal, sesion} from '../servicios/claude.js';

const GUIA = 'https://code.claude.com/docs/es/setup';
const CENTRO = Clutter.ActorAlign.CENTER;

function parrafo(texto, clase) {
  const l = new St.Label({text: texto, style_class: clase, x_expand: true});
  l.clutter_text.set({line_wrap: true, line_wrap_mode: Pango.WrapMode.WORD_CHAR, ellipsize: Pango.EllipsizeMode.NONE});
  return l;
}

export const BotonClaude = GObject.registerClass({GTypeName: 'OrillaBotonClaude'}, class BotonClaude extends PanelMenu.Button {
  _init(ruta) {
    super._init(0.5, 'Claude');
    this._historial = [];
    this._pregunta = null;
    this._flor = new St.Icon({gicon: Gio.icon_new_for_string(`${ruta}/img/flor.svg`), style_class: 'orilla-flor', y_align: CENTRO});
    this._flor.set_pivot_point(0.5, 0.5);
    this.add_child(this._flor);

    const caja = new St.BoxLayout({orientation: Clutter.Orientation.VERTICAL, style_class: 'orilla-claude'});
    this.menu.box.add_child(caja);
    this.menu.box.add_style_class_name('orilla-claude-menu');

    const arriba = new St.BoxLayout({style_class: 'orilla-claude-arriba'});
    arriba.add_child(new St.Label({text: 'Claude', style_class: 'orilla-titulo', y_align: CENTRO}));
    this._estado = new St.Label({style_class: 'orilla-estado', y_align: CENTRO, x_expand: true});
    arriba.add_child(this._estado);
    this._nueva = this._boton('Borrar', () => this._limpiar());
    this._nueva.hide();
    arriba.add_child(this._nueva);
    arriba.add_child(this._boton('Abrir Claude Code', () => this.abrirClaudeCode()));
    caja.add_child(arriba);

    this._chat = new St.BoxLayout({orientation: Clutter.Orientation.VERTICAL, style_class: 'orilla-chat', x_expand: true});
    this._lista = new St.ScrollView({style_class: 'orilla-chat-lista', hscrollbar_policy: St.PolicyType.NEVER, vscrollbar_policy: St.PolicyType.AUTOMATIC, overlay_scrollbars: true, child: this._chat, visible: false});
    caja.add_child(this._lista);

    this._campo = new St.Entry({style_class: 'orilla-campo', hint_text: 'Pregúntale a Claude…', can_focus: true, x_expand: true, accessible_name: 'Pregúntale a Claude'});
    this._enviar = new St.Button({style_class: 'orilla-enviar', can_focus: true, y_align: CENTRO, accessible_name: 'Enviar', child: new St.Icon({icon_name: 'go-up-symbolic', icon_size: 18})});
    this._campo.clutter_text.connect('activate', () => this._preguntar());
    this._enviar.connect('clicked', () => (this._pregunta ? this._pregunta.cancelar() : this._preguntar()));
    const abajo = new St.BoxLayout({style_class: 'orilla-pregunta'});
    abajo.add_child(this._campo);
    abajo.add_child(this._enviar);
    caja.add_child(abajo);

    this._aviso = new St.BoxLayout({style_class: 'orilla-falta', visible: false});
    this._avisoTexto = parrafo('', 'orilla-suave');
    this._avisoTexto.y_align = CENTRO;
    this._avisoBoton = this._boton('', () => this._resolver());
    this._avisoBoton.add_style_class_name('orilla-principal');
    this._aviso.add_child(this._avisoTexto);
    this._aviso.add_child(this._avisoBoton);
    caja.add_child(this._aviso);

    this.menu.connect('open-state-changed', (_m, abierto) => {
      if (!abierto) return;
      this._revisar();
      this._enfocar();
    });
  }


  destroy() {
    this._destruido = true;
    this._pregunta?.cancelar();
    super.destroy();
  }

  _boton(texto, alTocar) {
    const b = new St.Button({label: texto, style_class: 'orilla-boton', can_focus: true, y_align: CENTRO});
    b.connect('clicked', alTocar);
    return b;
  }

  preguntar() {
    this.menu.toggle();
  }

  abrirClaudeCode() {
    this.menu.close();
    if (!enTerminal()) this._instalar();
  }

  // --- Cuenta ---
  async _revisar() {
    const {instalado, iniciada} = await sesion();
    if (this._destruido) return;
    this._falta = !instalado ? 'instalar' : !iniciada ? 'sesion' : null;
    this._avisar(this._falta);
  }

  _avisar(falta) {
    this._aviso.visible = !!falta;
    if (!falta) return;
    this._avisoTexto.text = falta === 'instalar' ? 'Para preguntar desde aquí hace falta Claude Code.' : 'Inicia sesión con tu cuenta de Claude. Se abre una terminal.';
    this._avisoBoton.label = falta === 'instalar' ? 'Cómo instalarlo' : 'Conectar';
  }

  _resolver() {
    this.menu.close();
    if (this._falta === 'instalar') this._instalar();
    else enTerminal('auth', 'login');
  }

  _instalar() {
    Gio.AppInfo.launch_default_for_uri(GUIA, global.create_app_launch_context(0, -1));
  }

  // --- Conversación ---
  async _preguntar() {
    const texto = this._campo.get_text().trim();
    if (!texto || this._pregunta) return;
    this._campo.set_text('');
    this._lista.show();
    this._nueva.show();
    this._chat.add_child(parrafo(texto, 'orilla-mia'));
    const respuesta = parrafo('Pensando…', 'orilla-suya');
    this._chat.add_child(respuesta);
    this._alFinal();
    this._trabajar(true);

    const p = this._pregunta = new Pregunta();
    const r = await p.hacer(texto, this._historial, parcial => {
      if (this._destruido) return;
      respuesta.text = parcial;
      this._alFinal();
    });
    if (this._destruido) return;
    this._pregunta = null;
    this._trabajar(false);
    if (!respuesta.get_parent()) return; // se borró la conversación
    respuesta.text = r.motivo === 'cancelada' ? r.texto || 'Detenida.' : r.texto;
    if (r.ok) this._historial.push({pregunta: texto, respuesta: r.texto});
    else if (r.motivo === 'sesion' || r.motivo === 'instalar') this._avisar(this._falta = r.motivo);
    this._alFinal();
    // Si el panel se cerró mientras respondía, la respuesta llega como aviso.
    if (r.ok && !this.menu.isOpen) Main.notify('Claude respondió', r.texto.slice(0, 200));
  }

  _limpiar() {
    this._pregunta?.cancelar();
    this._historial = [];
    this._chat.destroy_all_children();
    this._lista.hide();
    this._nueva.hide();
    this._enfocar();
  }

  // GNOME le da el foco al menú entero justo después de abrirlo: el campo va después.
  _enfocar() {
    this._luego(() => { if (this.menu.isOpen) global.stage.set_key_focus(this._campo.clutter_text); });
  }

  _alFinal() {
    this._luego(() => { this._lista.vadjustment.value = this._lista.vadjustment.upper; });
  }

  _luego(hacer) {
    global.compositor.get_laters().add(Meta.LaterType.BEFORE_REDRAW, () => {
      if (!this._destruido) hacer();
      return GLib.SOURCE_REMOVE;
    });
  }

  _trabajar(si) {
    this._enviar.child.icon_name = si ? 'media-playback-stop-symbolic' : 'go-up-symbolic';
    this._enviar.accessible_name = si ? 'Detener' : 'Enviar';
    this.girar('pregunta', si);
  }

  // La flor gira mientras Claude trabaja, aquí o en Claude Code.
  girar(motivo, si, texto = '') {
    this._giros ??= new Set();
    if (si) this._giros.add(motivo);
    else this._giros.delete(motivo);
    if (motivo !== 'pregunta') this._estado.text = si ? texto : '';
    const activa = this._giros.size > 0;
    if (activa === !!this._girando) return;
    this._girando = activa;
    this._flor.remove_all_transitions();
    this._flor.rotation_angle_z = 0;
    if (activa) this._flor.ease_property('rotation-angle-z', 360, {duration: 6000, mode: Clutter.AnimationMode.LINEAR, repeatCount: -1});
  }
});
