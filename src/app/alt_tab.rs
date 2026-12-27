//! Alt + Tab de Orilla: qué ventanas se muestran, cuál está elegida y traerla al frente.
use super::*;
use crate::modelos::dock::Ventana;
use crate::modelos::selector::{FOTO, ordenar, otra_fila, sin_app, vuelta};
use crate::modelos::teclas::Paso;
use crate::servicios::imagenes::Icono;
use crate::servicios::{alt_tab, miniaturas};
use crate::ventanas::selector::Selector;
use crate::vistas::selector::Tarjeta;

/// Si Alt se suelta antes, se cambia sin mostrar nada.
const DEMORA: Duration = Duration::from_millis(50);

pub(super) struct AltTab {
    pub selector: Selector,
    sesion: Option<Sesion>,
}

struct Sesion {
    ventanas: Vec<Ventana>,
    indice: usize,
    /// None: ya se ve.
    mostrar: Option<Instant>,
}

impl AltTab {
    pub fn nuevo(ventana: HWND) -> AltTab {
        AltTab { selector: Selector::nuevo(ventana), sesion: None }
    }
}

impl App {
    /// Con la versión anterior abierta, el suyo sigue siendo el que manda.
    pub(super) fn aplicar_alt_tab(&mut self) {
        let si = self.ajustes.config.selector && self.centro.son_mios();
        let c = &self.ajustes.config;
        alt_tab::vigilar(si, c.panorama && self.centro.son_mios(), &self.centro.buzon);
        self.rehacer_panorama();
        self.aplicar_escritorio();
        if !si {
            self.cerrar_alt_tab();
        }
    }

    pub(super) fn en_alt_tab(&self) -> bool {
        self.alt_tab.sesion.is_some()
    }

    fn cerrar_alt_tab(&mut self) {
        if self.alt_tab.sesion.take().is_some() {
            miniaturas::olvidar();
            self.alt_tab.selector.cerrar();
        }
    }

    /// Lo que pidieron las teclas.
    pub(super) fn tecla_alt_tab(&mut self, p: Paso) {
        if let Paso::Abrir(d) = p {
            return self.abrir_alt_tab(d);
        }
        let columnas = self.alt_tab.selector.datos.columnas;
        let Some(s) = &mut self.alt_tab.sesion else { return };
        let (n, i) = (s.ventanas.len(), s.indice);
        match p {
            Paso::Mover(d) => s.indice = vuelta(i as i32 + d, n),
            Paso::Fila(d) if s.mostrar.is_none() => s.indice = otra_fila(i, d, columnas, n),
            Paso::Elegir => return self.elegir_ventana(None),
            Paso::Cancelar => return self.cerrar_alt_tab(),
            _ => {}
        }
        let (i, visible) = (s.indice, s.mostrar.is_none());
        if visible {
            self.alt_tab.selector.elegir(i);
        }
    }

    fn abrir_alt_tab(&mut self, d: i32) {
        self.cerrar_alt_tab();
        alt_tab::contestar();
        alt_tab::neutra();
        let ventanas = panorama::de_prueba(ordenar(ventanas::lista(false), &alt_tab::recientes()));
        if ventanas.is_empty() {
            return alt_tab::terminar();
        }
        // Se parte de la ventana en uso. Si no hay ninguna, la primera ya es otra.
        let base = if ventanas[0].id == ventanas::al_frente().0 as isize || d < 0 { 0 } else { -1 };
        let indice = vuelta(base + d, ventanas.len());
        self.alt_tab.sesion = Some(Sesion { ventanas, indice, mostrar: Some(Instant::now() + DEMORA) });
    }

    /// Cuál: la que se tocó, o la que estaba elegida.
    fn elegir_ventana(&mut self, cual: Option<usize>) {
        let Some(id) = self.alt_tab.sesion.as_ref().and_then(|s| s.ventanas.get(cual.unwrap_or(s.indice))).map(|v| v.id) else { return };
        self.cerrar_alt_tab();
        alt_tab::terminar();
        ventanas::traer(id);
        if alt_tab::alt_abajo() {
            alt_tab::neutra(); // se eligió con el mouse o con Enter, sin soltar Alt
        }
    }

    /// None: nada pendiente. Si no, cuánto falta para mostrarlo o para el próximo cuadro.
    pub(super) fn cuadro_alt_tab(&mut self) -> Option<Duration> {
        if let Some(t) = self.alt_tab.sesion.as_ref().and_then(|s| s.mostrar) {
            let falta = t.saturating_duration_since(Instant::now());
            if !falta.is_zero() {
                return Some(falta);
            }
            self.mostrar_alt_tab();
        }
        if self.alt_tab.selector.falta().is_some() {
            self.alt_tab.selector.cuadro(&self.dibujante, &self.ajustes, &self.monitor);
        }
        self.alt_tab.selector.falta()
    }

    fn mostrar_alt_tab(&mut self) {
        self.revisar();
        let Some(mut s) = self.alt_tab.sesion.take() else { return };
        s.mostrar = None;
        let tarjetas = s.ventanas.iter().map(|v| self.tarjeta_de(v).0).collect();
        let abiertas: Vec<isize> = s.ventanas.iter().filter(|v| !v.minimizada).map(|v| v.id).collect();
        self.alt_tab.selector.abrir(tarjetas, s.indice, equipo::reloj().0, &self.monitor);
        self.alt_tab.sesion = Some(s);
        let e = self.monitor.escala;
        miniaturas::pedir(abiertas, ((FOTO.0 * e).ceil() as usize, (FOTO.1 * e).ceil() as usize), &self.centro.buzon);
        self.mirar_detras();
        self.hacer(); // los íconos que falten
    }

    /// Con qué se muestra una ventana, y el nombre de su app.
    pub(super) fn tarjeta_de(&mut self, v: &Ventana) -> (Tarjeta, String) {
        let ficha = dock::de_ventana(v, &self.barra.todas);
        let nombre = ficha.as_ref().map_or(v.programa.as_str(), |f| f.nombre.as_str()).to_string();
        let t = Tarjeta {
            id: v.id,
            titulo: sin_app(&v.titulo, &[&v.programa, &nombre]).to_string(),
            inicial: nombre.trim().chars().next().unwrap_or('?'),
            dibujo: ficha.as_ref().and_then(|f| self.barra.icono_de(f)),
            app: ficha.map(|f| f.id).unwrap_or_default(),
            foto: None,
        };
        (t, nombre)
    }

    fn mirar_detras(&mut self) {
        if !self.ajustes.config.vidrio {
            return;
        }
        let m = &self.monitor;
        // Con Windows + Tab abierto, lo que hay detrás es eso.
        let solas = !self.en_panorama();
        let nuestras: Vec<_> = self.paneles.todos.iter().filter_map(|p| p.detras(m)).chain(self.isla.detras(m)).filter(|_| solas).collect();
        self.alt_tab.selector.mirar_detras(m, &nuestras);
    }

    pub(super) fn latido_alt_tab(&mut self, p: POINT) {
        if self.en_alt_tab() && alt_tab::se_perdio() {
            alt_tab::terminar();
            self.cerrar_alt_tab();
        }
        if self.alt_tab.selector.visible() {
            self.alt_tab.selector.mirar(p, &self.monitor);
        }
    }

    pub(super) fn llego_miniatura(&mut self, id: isize, i: &Icono) {
        self.miniatura_de_panorama(id, i);
        if self.alt_tab.selector.visible()
            && let Some(f) = self.dibujante.foto(i)
        {
            self.alt_tab.selector.poner_foto(id, f, i.ancho as f32, i.alto as f32);
        }
    }

    pub(super) fn icono_de_alt_tab(&mut self, id: &str) {
        let Some(dibujo) = self.barra.icono(id) else { return };
        for t in self.alt_tab.selector.datos.tarjetas.iter_mut().filter(|t| t.app == id) {
            t.dibujo = Some(dibujo.clone());
            self.alt_tab.selector.sucio = true;
        }
        for v in self.panorama.ventana.datos.ventanas.iter_mut().filter(|v| v.t.app == id) {
            v.t.dibujo = Some(dibujo.clone());
            self.panorama.ventana.sucio = true;
        }
    }

    fn en_selector(&mut self, m: u32) {
        self.latido_alt_tab(self.mouse_ahora());
        if m == WM_LBUTTONUP && let Some(i) = self.alt_tab.selector.sobre {
            self.elegir_ventana(Some(i));
        }
    }
    pub(super) fn mouse_ahora(&self) -> POINT {
        let mut p = self.mouse;
        let _ = unsafe { GetCursorPos(&mut p) };
        p
    }
}

pub(super) unsafe extern "system" fn al_selector(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONUP | WM_MOUSEMOVE => {
            con_app(|app| app.en_selector(m));
            return LRESULT(0);
        }
        WM_SETCURSOR => {
            let mano = con_app(|app| app.alt_tab.selector.sobre.is_some()).unwrap_or(false);
            unsafe { SetCursor(LoadCursorW(None, if mano { IDC_HAND } else { IDC_ARROW }).ok()) };
            return LRESULT(1);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(h, m, a, b) }
}
