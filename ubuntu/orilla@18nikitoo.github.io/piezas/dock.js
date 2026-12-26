// Dock pegado al costado izquierdo: Orilla, tus apps y los escritorios.
import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Mtk from 'gi://Mtk';
import Shell from 'gi://Shell';
import St from 'gi://St';
import * as AppFavorites from 'resource:///org/gnome/shell/ui/appFavorites.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';
import {AppMenu} from 'resource:///org/gnome/shell/ui/appMenu.js';
import {Papelera} from './papelera.js';
import {Pieza} from './pieza.js';

const TAMANOS = [64, 56, 48, 44, 40, 36, 32, 28, 24];
const AIRE = 18; // alrededor de cada ícono, con su punto
const FIJO = 120; // curvas, separadores, bordes y el escritorio activo
const ESCRITORIO = 14; // cada uno de los demás
const PROPIOS = 2; // botones que no son apps: Orilla y la papelera
const ETIQUETA = 350; // ms antes de mostrar el nombre
const CENTRO = Clutter.ActorAlign.CENTER;

export class Dock {
  constructor(ruta, ajustes, {alCambiar}) {
    this._ajustes = ajustes;
    this._botones = new Map(); // id -> {app, boton, punto, menu}
    this._menus = new PopupMenu.PopupMenuManager(Main.panel);
    this._etiqueta = new St.Label({style_class: 'orilla-etiqueta', visible: false});
    Main.uiGroup.add_child(this._etiqueta);

    this._inicio = this._crearBoton('Mostrar aplicaciones', new St.Icon({gicon: Gio.icon_new_for_string(`${ruta}/img/orilla.svg`)}));
    this._inicio.boton.connect('clicked', () => (Main.overview.visible ? Main.overview.hide() : Main.overview.showApps()));
    this._papelera = new Papelera();
    this._basura = this._crearBoton('Papelera', this._papelera.icono);
    this._basura.boton.connect('clicked', () => { Main.overview.hide(); this._papelera.abrir(); });
    this._apps = new St.BoxLayout({orientation: Clutter.Orientation.VERTICAL, style_class: 'orilla-dock-apps'});
    this._escritorios = new St.BoxLayout({orientation: Clutter.Orientation.VERTICAL, style_class: 'orilla-escritorios', x_align: CENTRO, accessible_name: 'Escritorios'});
    // Con muchísimas apps, ya en el tamaño menor, la lista se desliza con la rueda.
    this._carril = new St.ScrollView({hscrollbar_policy: St.PolicyType.NEVER, vscrollbar_policy: St.PolicyType.EXTERNAL, child: this._apps});
    const caja = new St.BoxLayout({orientation: Clutter.Orientation.VERTICAL, style_class: 'orilla-dock'});
    [this._inicio.boton, this._linea(), this._carril, this._linea(), this._basura.boton, this._escritorios].forEach(a => caja.add_child(a));
    caja.connect('scroll-event', (_a, e) => Main.wm.handleWorkspaceScroll(e));
    this.pieza = new Pieza('izquierda', caja, {alVerse: () => { this._geometria(); alCambiar(); }});

    AppFavorites.getAppFavorites().connectObject('changed', () => this._pedir(), this);
    Shell.AppSystem.get_default().connectObject('app-state-changed', () => this._pedir(), 'installed-changed', () => this._pedir(), this);
    Shell.WindowTracker.get_default().connectObject('notify::focus-app', () => this._marcar(), this);
    global.workspace_manager.connectObject(...['notify::n-workspaces', 'active-workspace-changed'].flatMap(s => [s, () => this._verEscritorios()]), this);
    ajustes.connectObject('changed::tamano-iconos', () => this._pedir(), this);
    this._verEscritorios();
  }

  destruir() {
    if (this._pendiente) GLib.source_remove(this._pendiente);
    this._quitarEtiqueta();
    for (const o of [AppFavorites.getAppFavorites(), Shell.AppSystem.get_default(), Shell.WindowTracker.get_default(), global.workspace_manager, this._ajustes]) o.disconnectObject(this);
    for (const b of this._botones.values()) b.menu?.destroy();
    this._botones.clear();
    this._papelera.destruir();
    this.pieza.destruir();
    this._etiqueta.destroy();
  }

  ubicar(monitor) {
    this._alto = monitor.height;
    this._armar();
    this.pieza.ubicar(monitor);
  }

  _linea() {
    return new St.Widget({style_class: 'orilla-linea', x_align: CENTRO});
  }

  _crearBoton(nombre, icono) {
    const punto = new St.Widget({style_class: 'orilla-punto', x_align: CENTRO});
    const dentro = new St.BoxLayout({orientation: Clutter.Orientation.VERTICAL, x_align: CENTRO});
    icono.x_align = CENTRO;
    dentro.add_child(icono);
    dentro.add_child(punto);
    const boton = new St.Button({style_class: 'orilla-app', child: dentro, can_focus: true, track_hover: true, x_align: CENTRO, accessible_name: nombre, button_mask: St.ButtonMask.ONE | St.ButtonMask.TWO});
    boton.connect('notify::hover', () => (boton.hover ? this._nombrar(boton) : this._quitarEtiqueta()));
    return {boton, icono, punto};
  }

  // --- Apps ---
  _pedir() {
    if (this._pendiente) return;
    this._pendiente = GLib.idle_add(GLib.PRIORITY_DEFAULT, () => {
      this._pendiente = 0;
      this._armar();
      return GLib.SOURCE_REMOVE;
    });
  }

  // Las favoritas en su orden y después las que estén abiertas.
  _lista() {
    const favoritas = AppFavorites.getAppFavorites().getFavorites();
    const ids = new Set(favoritas.map(a => a.get_id()));
    return [...favoritas, ...Shell.AppSystem.get_default().get_running().filter(a => !ids.has(a.get_id()))];
  }

  _armar() {
    const lista = this._lista();
    const escala = St.ThemeContext.get_for_stage(global.stage).scale_factor;
    const deseado = this._ajustes.get_int('tamano-iconos');
    const fijo = FIJO + (global.workspace_manager.n_workspaces - 1) * ESCRITORIO;
    const libre = t => (this._alto ?? 768) / escala - fijo - PROPIOS * (t + AIRE);
    const cabe = t => lista.length * (t + AIRE) <= libre(t);
    const tamano = TAMANOS.find(t => t <= deseado && cabe(t)) ?? TAMANOS.at(-1);
    const desliza = !cabe(tamano);
    this._carril.enable_mouse_scrolling = desliza;
    this._carril.set_height(desliza ? Math.floor(libre(tamano) * escala) : -1);
    const cambio = tamano !== this._tamano;
    this._tamano = tamano;
    this._inicio.icono.icon_size = this._basura.icono.icon_size = tamano;

    const vistos = new Set(lista.map(a => a.get_id()));
    for (const [id, b] of this._botones) {
      if (vistos.has(id) && !cambio) continue;
      b.menu?.destroy();
      b.boton.destroy();
      this._botones.delete(id);
    }
    lista.forEach((app, i) => {
      const id = app.get_id();
      if (!this._botones.has(id)) this._botones.set(id, this._botonDe(app));
      const {boton} = this._botones.get(id);
      if (boton.get_parent()) this._apps.set_child_at_index(boton, i);
      else this._apps.insert_child_at_index(boton, i);
    });
    this._marcar();
  }

  _botonDe(app) {
    const b = {app, ...this._crearBoton(app.get_name(), app.create_icon_texture(this._tamano))};
    b.boton.connect('clicked', (_b, cual) => this._tocar(app, cual));
    b.boton.connect('button-press-event', (_b, e) => {
      if (e.get_button() !== Clutter.BUTTON_SECONDARY) return Clutter.EVENT_PROPAGATE;
      this._abrirMenu(b);
      return Clutter.EVENT_STOP;
    });
    b.boton.connect('popup-menu', () => this._abrirMenu(b));
    return b;
  }

  // Como en el dock de Ubuntu: abre, trae al frente, recorre sus ventanas o la minimiza.
  _tocar(app, cual) {
    this._quitarEtiqueta();
    const control = global.get_pointer()[2] & Clutter.ModifierType.CONTROL_MASK;
    const ventanas = app.get_windows().filter(w => !w.skip_taskbar);
    if (ventanas.length && (cual === Clutter.BUTTON_MIDDLE || control) && app.can_open_new_window()) {
      app.open_new_window(-1);
    } else if (!Main.overview.visible && ventanas.length && Shell.WindowTracker.get_default().focus_app === app) {
      const aqui = ventanas.filter(w => w.located_on_workspace(global.workspace_manager.get_active_workspace()) && !w.minimized);
      if (aqui.length > 1) Main.activateWindow(aqui.at(-1));
      else aqui[0]?.minimize();
    } else {
      app.activate();
    }
    Main.overview.hide();
  }

  _abrirMenu(b) {
    this._quitarEtiqueta();
    if (!b.menu) {
      b.menu = new AppMenu(b.boton, St.Side.LEFT, {favoritesSection: true, showSingleWindows: true});
      b.menu.setApp(b.app);
      b.menu.actor.add_style_class_name('orilla-menu-app');
      Main.uiGroup.add_child(b.menu.actor);
      b.menu.actor.hide();
      this._menus.addMenu(b.menu);
      b.menu.connect('open-state-changed', (_m, abierto) => this.pieza.retener('menu', abierto));
    }
    b.menu.open();
    b.menu.actor.navigate_focus(null, St.DirectionType.TAB_FORWARD, false);
  }

  _marcar() {
    const enfocada = Shell.WindowTracker.get_default().focus_app;
    for (const {app, boton, punto} of this._botones.values()) {
      const abierta = app.get_state() !== Shell.AppState.STOPPED;
      punto.set_style_pseudo_class(abierta ? (app === enfocada ? 'active' : 'checked') : null);
      boton.set_style_pseudo_class(app === enfocada ? 'active' : null);
    }
  }

  // Al minimizar, la ventana viaja hacia su ícono.
  _geometria() {
    for (const {app, boton} of this._botones.values()) {
      const [x, y] = boton.get_transformed_position();
      const [width, height] = boton.get_transformed_size();
      if (!(width > 0) || Number.isNaN(x)) continue;
      const r = new Mtk.Rectangle({x: Math.round(x), y: Math.round(y), width: Math.round(width), height: Math.round(height)});
      app.get_windows().forEach(w => w.set_icon_geometry(r));
    }
  }

  // --- Nombre al pasar el mouse ---
  _nombrar(boton) {
    this._quitarEtiqueta();
    this._relojEtiqueta = GLib.timeout_add(GLib.PRIORITY_DEFAULT, ETIQUETA, () => {
      this._relojEtiqueta = 0;
      this._etiqueta.text = boton.accessible_name;
      const [x, y] = boton.get_transformed_position();
      const [w, h] = boton.get_transformed_size();
      this._etiqueta.show();
      Main.uiGroup.set_child_above_sibling(this._etiqueta, null);
      this._etiqueta.set_position(Math.round(x + w + 14), Math.round(y + (h - this._etiqueta.height) / 2));
      return GLib.SOURCE_REMOVE;
    });
  }

  _quitarEtiqueta() {
    if (this._relojEtiqueta) GLib.source_remove(this._relojEtiqueta);
    this._relojEtiqueta = 0;
    this._etiqueta.hide();
  }

  // --- Escritorios ---
  _verEscritorios() {
    const m = global.workspace_manager;
    this._escritorios.destroy_all_children();
    for (let i = 0; i < m.n_workspaces; i++) {
      const boton = new St.Button({style_class: 'orilla-escritorio', can_focus: true, track_hover: true, x_align: CENTRO, accessible_name: `Escritorio ${i + 1}`, child: new St.Widget({style_class: 'orilla-escritorio-punto', x_align: CENTRO, y_align: CENTRO})});
      if (i === m.get_active_workspace_index()) boton.add_style_pseudo_class('checked');
      boton.connect('clicked', () => m.get_workspace_by_index(i)?.activate(global.get_current_time()));
      this._escritorios.add_child(boton);
    }
    if (this._alto) this._pedir(); // uno más ocupa lugar: quizás cambia el tamaño
  }
}
