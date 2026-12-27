//! El menú de clic derecho del escritorio: cuándo aparece y qué hace cada opción.
use super::*;
use crate::modelos::escritorio::{Estado, Hace};
use crate::servicios::escritorio;
use windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONEAREST;

impl App {
    pub(super) fn aplicar_escritorio(&mut self) {
        let si = self.ajustes.config.menu_escritorio && self.centro.son_mios();
        escritorio::vigilar(si, &self.centro.buzon);
        if !si {
            self.cerrar_escritorio();
        }
    }

    pub(super) fn abrir_escritorio(&mut self, p: POINT, e: Estado) {
        if !self.ajustes.config.menu_escritorio || self.en_panorama() || self.en_alt_tab() {
            return;
        }
        self.revisar();
        // En la pantalla donde se hizo clic, con su propia escala.
        let m = monitor_en(unsafe { MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST) }, self.ajustes.config.escala);
        self.antes_del_menu = ventanas::al_frente();
        self.escritorio.abrir(p, e, m, self.ajustes.config.vidrio);
        self.escritorio.cuadro(&self.dibujante, &self.ajustes);
        escritorio::abierto(Some(self.escritorio.ventana));
        ventanas::enfocar(self.escritorio.ventana); // para usarlo con las flechas
        self.sonidos.tocar(Sonido::Toque, &self.ajustes.config);
        if self.reposo {
            self.reposo = false;
            self.reloj();
        }
    }

    pub(super) fn cerrar_escritorio(&mut self) {
        escritorio::abierto(None);
        self.escritorio.cerrar();
    }

    pub(super) fn latido_escritorio(&mut self, p: POINT) {
        if self.escritorio.visible() {
            if self.en_panorama() || self.en_alt_tab() {
                return self.cerrar_escritorio();
            }
            self.escritorio.mirar(p);
        }
    }

    fn elegir_escritorio(&mut self, que: Hace) {
        let Some(e) = self.escritorio.estado() else { return };
        let p = self.escritorio.punto;
        self.devolver_escritorio();
        if que == Hace::Mas {
            self.escritorio.esconder(); // el de Windows sale en ese mismo lugar
        }
        self.sonidos.tocar(Sonido::Toque, &self.ajustes.config);
        escritorio::hacer(que, e, p);
    }

    /// Cierra y deja el teclado donde estaba.
    fn devolver_escritorio(&mut self) {
        let suyo = ventanas::al_frente() == self.escritorio.ventana;
        self.cerrar_escritorio();
        if suyo {
            ventanas::enfocar(self.antes_del_menu);
        }
    }

    fn en_escritorio(&mut self, m: u32, a: WPARAM) {
        match m {
            WM_MOUSEMOVE => self.escritorio.mirar(self.mouse_ahora()),
            WM_LBUTTONUP | WM_RBUTTONUP => {
                if let Some(h) = self.escritorio.tocar(self.mouse_ahora()) {
                    self.elegir_escritorio(h);
                }
            }
            WM_KEYDOWN => match self.escritorio.tecla(VIRTUAL_KEY(a.0 as u16)) {
                Some(Some(h)) => self.elegir_escritorio(h),
                Some(None) => self.devolver_escritorio(),
                None => {}
            },
            _ => {}
        }
    }
}

pub(super) unsafe extern "system" fn al_escritorio(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE | WM_LBUTTONUP | WM_RBUTTONUP | WM_KEYDOWN => {
            con_app(|app| app.en_escritorio(m, a));
            return LRESULT(0);
        }
        WM_ACTIVATE if a.0 & 0xFFFF == 0 => { con_app(App::cerrar_escritorio); }
        WM_SETCURSOR => {
            let mano = con_app(|app| app.escritorio.mano()).unwrap_or(false);
            unsafe { SetCursor(LoadCursorW(None, if mano { IDC_HAND } else { IDC_ARROW }).ok()) };
            return LRESULT(1);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(h, m, a, b) }
}
