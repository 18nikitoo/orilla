// Esconde la barra de arriba y el dock de Ubuntu. Se esconden sin apagarlos: apagar la
// extensión del dock reiniciaría las demás.
import GLib from 'gi://GLib';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const DOCK = 'dashtodockContainer';

export class BarraUbuntu {
  constructor() {
    this._ocultas = new Map();
    this._esconder(Main.layoutManager.panelBox, {affectsStruts: true, trackFullscreen: true});
    const {uiGroup} = Main.layoutManager;
    const revisar = a => a.name === DOCK && this._esconder(a, null);
    uiGroup.get_children().forEach(revisar);
    // El dock se rehace al cambiar su configuración o las pantallas. Se espera a que
    // Ubuntu termine de armarlo: adelantarse lo rompe.
    this._porRevisar = new Set();
    this._nuevos = uiGroup.connect('child-added', (_g, a) => a.name === DOCK && this._luego(() => a.get_parent() === uiGroup && revisar(a)));
    this._devolverDash = this._sinDash();
  }

  _luego(hacer) {
    const id = GLib.idle_add(GLib.PRIORITY_HIGH, () => {
      this._porRevisar.delete(id);
      hacer();
      return GLib.SOURCE_REMOVE;
    });
    this._porRevisar.add(id);
  }

  // La vista general tiene su propio dock: con el de Orilla a la vista, sobra.
  _sinDash() {
    const {dash} = Main.overview;
    dash.hide();
    const senal = dash.connect('show', () => dash.hide());
    return () => { dash.disconnect(senal); dash.show(); };
  }

  // original: cómo estaba puesta en la pantalla; null si el dock decide solo.
  _esconder(actor, original) {
    if (this._ocultas.has(actor)) return;
    const l = Main.layoutManager;
    const fijo = actor._settings?.dockFixed ?? true;
    original ??= {affectsStruts: fijo, trackFullscreen: fijo};
    l.untrackChrome(actor);
    l.trackChrome(actor, {affectsStruts: false, trackFullscreen: false}); // no quita espacio a las ventanas
    actor.hide();
    const senales = [
      actor.connect('show', () => actor.hide()),
      actor.connect('destroy', () => this._ocultas.delete(actor)),
    ];
    this._ocultas.set(actor, {original, senales});
  }

  destruir() {
    const l = Main.layoutManager;
    l.uiGroup.disconnect(this._nuevos);
    this._porRevisar.forEach(id => GLib.source_remove(id));
    this._devolverDash();
    for (const [actor, {original, senales}] of this._ocultas) {
      senales.forEach(s => actor.disconnect(s));
      l.untrackChrome(actor);
      l.trackChrome(actor, original);
      actor.show();
    }
    this._ocultas.clear();
  }
}
