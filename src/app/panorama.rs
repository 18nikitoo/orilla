//! Windows + Tab de Orilla: todas las ventanas y los escritorios de Windows. Las miniaturas
//! solo viven en memoria: no se guardan en disco ni salen del equipo.
use super::*;
use crate::modelos::catalogo::llano;
use crate::modelos::selector::{FOTO, ordenar};
use crate::servicios::fondo::{self, Muestra};
use crate::servicios::imagenes::Icono;
use crate::servicios::{alt_tab, escritorios, miniaturas, novedades};
use crate::ventanas::panorama::{self as ventana_panorama, Panorama};
use crate::vistas::panorama::{Abierta, Datos};

/// Lo que se le da a una app para cerrarse antes de mostrarla.
const CIERRE: Duration = Duration::from_millis(1200);
const CADA_CIERRE: Duration = Duration::from_millis(150);

pub(super) struct Panoramica {
    pub ventana: Panorama,
    sesion: Option<Sesion>,
    fondo: Option<Muestra>,
}

struct Sesion {
    /// La que estaba en uso.
    frente: isize,
    /// Ya recibió el teclado: si lo pierde, se cierra.
    tuvo: bool,
    /// Al pasar por otro escritorio lo pierde un momento.
    ocupada: bool,
    /// La ventana que se está cerrando, hasta cuándo se espera y cuándo se mira.
    cierre: Option<(isize, Instant, Instant)>,
}

impl Panoramica {
    pub fn nueva(ventana: HWND) -> Panoramica {
        Panoramica { ventana: Panorama::nuevo(ventana), sesion: None, fondo: None }
    }
}

impl App {
    pub(super) fn en_panorama(&self) -> bool {
        self.panorama.sesion.is_some()
    }

    fn pantalla_de_diseno(&self) -> (f32, f32) {
        let m = &self.monitor;
        ((m.zona.right - m.zona.left) as f32 / m.escala, (m.zona.bottom - m.zona.top) as f32 / m.escala)
    }

    /// Tiene listo el fondo de pantalla, para aparecer al instante. true: ya lo está.
    pub(super) fn preparar_panorama(&mut self) -> bool {
        let clave = fondo::clave(self.pantalla_de_diseno());
        if clave.as_ref() == self.panorama.fondo.as_ref().map(|f| &f.clave) {
            return true;
        }
        self.panorama.fondo = None;
        if let Some(c) = clave {
            fondo::leer(c, &self.centro.buzon);
        }
        false
    }
    pub(super) fn llego_fondo(&mut self, m: Muestra) {
        self.panorama.fondo = Some(m);
        self.poner_telon();
    }
    fn poner_telon(&mut self) {
        if self.panorama.ventana.visible() {
            self.panorama.ventana.poner_fondo(self.panorama.fondo.as_ref(), &self.dibujante, &self.ajustes, &self.monitor);
        }
    }

    /// Cambió la configuración o la pantalla.
    pub(super) fn rehacer_panorama(&mut self) {
        if !self.ajustes.config.panorama || !self.centro.son_mios() {
            return self.cerrar_panorama();
        }
        self.preparar_panorama();
        if self.panorama.ventana.visible() {
            self.panorama.ventana.rehacer(&self.dibujante, &self.monitor);
            self.poner_telon();
        }
    }

    /// Windows + Tab: abre, o cierra si ya estaba.
    pub(super) fn tecla_panorama(&mut self) {
        alt_tab::contestar_windows();
        alt_tab::neutra();
        if self.en_panorama() { self.salir_de_panorama() } else { self.abrir_panorama() }
    }

    fn abrir_panorama(&mut self) {
        self.revisar();
        let frente = ventanas::al_frente().0 as isize;
        let datos = self.leer_panorama(frente);
        self.preparar_panorama();
        self.panorama.sesion = Some(Sesion { frente, tuvo: false, ocupada: false, cierre: None });
        self.panorama.ventana.abrir(datos, &self.dibujante, &self.monitor);
        self.poner_telon();
        self.pedir_miniaturas();
        self.hacer(); // los íconos que falten
    }

    /// Lo que hay ahora mismo.
    fn leer_panorama(&mut self, frente: isize) -> Datos {
        let e = escritorios::leer();
        let ventanas = de_prueba(ordenar(ventanas::lista(true), &alt_tab::recientes()));
        let ventanas = ventanas.iter().map(|v| {
            let (mut t, nombre) = self.tarjeta_de(v);
            t.foto = self.alt_tab.selector.foto_de(v.id);
            let lugar = ventanas::lugar(v.id, v.minimizada);
            Abierta { busca: llano(&format!("{} {nombre}", t.titulo)), t, minimizada: v.minimizada, zona: lugar.map(|l| l.0), forma: lugar.map_or(0.0, |l| l.1), escritorio: e.donde(v.id) }
        }).collect();
        escritorios::soltar();
        Datos { escritorios: e.nombres, actual: e.actual, ventanas, frente, ..Default::default() }
    }

    fn pedir_miniaturas(&mut self) {
        let v = &self.panorama.ventana;
        let abiertas: Vec<isize> = v.datos.ventanas.iter().filter(|v| !v.minimizada).map(|v| v.t.id).collect();
        let alto = (v.alto_fotos() * self.monitor.escala).ceil() as usize;
        miniaturas::pedir(abiertas, (1, alto.max(1)), &self.centro.buzon);
    }

    /// Queda también una chica, para mostrar algo al instante la próxima vez.
    pub(super) fn miniatura_de_panorama(&mut self, id: isize, i: &Icono) {
        if !self.panorama.ventana.visible() {
            return;
        }
        if let Some(f) = self.dibujante.foto(i) {
            self.panorama.ventana.poner_foto(id, f, i.ancho as f32, i.alto as f32);
        }
        let e = self.monitor.escala;
        let chica = miniaturas::reducida(i, ((FOTO.0 * e).ceil() as usize, (FOTO.1 * e).ceil() as usize));
        if let Some(f) = self.dibujante.foto(&chica) {
            self.alt_tab.selector.guardar_foto(id, f, chica.ancho as f32, chica.alto as f32);
        }
    }

    fn actualizar_panorama(&mut self) {
        let Some(frente) = self.panorama.sesion.as_ref().map(|s| s.frente) else { return };
        let datos = self.leer_panorama(frente);
        self.panorama.ventana.actualizar(datos);
        self.pedir_miniaturas();
        self.hacer();
    }

    fn cerrar_panorama(&mut self) {
        if self.panorama.sesion.take().is_some() {
            miniaturas::olvidar();
            self.panorama.ventana.cerrar();
            self.barra.con_panorama(false);
        }
    }

    /// Cerrar sin elegir: el teclado vuelve a donde estaba.
    fn salir_de_panorama(&mut self) {
        let frente = self.panorama.sesion.as_ref().map_or(0, |s| s.frente);
        self.cerrar_panorama();
        if frente != 0 && ventanas::al_frente() == self.panorama.ventana.ventana {
            ventanas::traer(frente);
        }
    }

    fn elegir_en_panorama(&mut self, id: isize) {
        self.cerrar_panorama();
        ventanas::traer(id); // si está en otro escritorio, Windows cambia solo
    }

    /// Hace lo que se pidió con el mouse o el teclado.
    fn hacer_panorama(&mut self) {
        use ventana_panorama::Accion;
        for accion in std::mem::take(&mut self.panorama.ventana.acciones) {
            let Some(s) = self.panorama.sesion.as_mut().filter(|s| !s.ocupada) else { return };
            match accion {
                Accion::Salir => self.salir_de_panorama(),
                Accion::Elegir(id) => self.elegir_en_panorama(id),
                Accion::Cerrar(id) => {
                    let ahora = Instant::now();
                    s.cierre = Some((id, ahora + CIERRE, ahora + CADA_CIERRE));
                    ventanas::cerrar(id);
                }
                Accion::Ir(i) if i == self.panorama.ventana.datos.actual => self.salir_de_panorama(),
                Accion::Ir(i) => {
                    self.cerrar_panorama();
                    novedades::aparte(move || {
                        if escritorios::ir(i) {
                            std::thread::sleep(Duration::from_millis(250)); // lo que tarda Windows en elegir
                            ventanas::enfocar_primera();
                        }
                    });
                }
                Accion::Nuevo => {
                    self.cerrar_panorama();
                    novedades::aparte(|| { escritorios::crear(); });
                }
                Accion::Quitar(i) => {
                    s.ocupada = true;
                    let buzon = self.centro.buzon.clone();
                    novedades::aparte(move || {
                        escritorios::quitar(i);
                        buzon.mandar(novedades::Novedad::Escritorios);
                    });
                }
            }
        }
    }

    /// Ya se quitó el escritorio.
    pub(super) fn cambiaron_escritorios(&mut self) {
        if let Some(s) = &mut self.panorama.sesion {
            (s.ocupada, s.tuvo) = (false, false);
            ventanas::traer(self.panorama.ventana.ventana.0 as isize);
            self.actualizar_panorama();
        }
    }

    pub(super) fn latido_panorama(&mut self, p: POINT) {
        let Some(s) = &mut self.panorama.sesion else { return };
        let frente = ventanas::al_frente();
        if frente == self.panorama.ventana.ventana {
            if !std::mem::replace(&mut s.tuvo, true) {
                self.barra.subir(); // al recibir el teclado, taparía la barra
            }
        } else if s.tuvo && !s.ocupada && !frente.is_invalid() {
            return self.cerrar_panorama(); // se tocó la barra u otra ventana
        }
        if let Some((id, hasta, mirar)) = s.cierre
            && Instant::now() >= mirar
        {
            if !ventanas::existe(id) {
                s.cierre = None;
                self.actualizar_panorama();
            } else if mirar >= hasta {
                return self.elegir_en_panorama(id); // sigue abierta: seguramente pregunta algo
            } else {
                s.cierre = Some((id, hasta, Instant::now() + CADA_CIERRE));
            }
        }
        self.panorama.ventana.mirar(p, &self.monitor);
    }

    /// None: nada pendiente. Si no, cuánto falta para el próximo cuadro.
    pub(super) fn cuadro_panorama(&mut self) -> Option<Duration> {
        let v = &mut self.panorama.ventana;
        if v.falta() == Some(Duration::ZERO) && v.cuadro(&self.dibujante, &self.ajustes, &self.monitor) {
            self.barra.con_panorama(true);
            // Windows no siempre deja que una app se ponga al frente sola: se insiste.
            ventanas::traer(self.panorama.ventana.ventana.0 as isize);
        }
        self.panorama.ventana.falta()
    }

    fn mensaje_de_panorama(&mut self, m: u32, a: WPARAM) {
        self.latido_panorama(self.mouse_ahora());
        let v = &mut self.panorama.ventana;
        let abajo = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
        match m {
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => v.aprieta(),
            WM_LBUTTONUP => v.suelta(),
            WM_MBUTTONUP => v.del_medio(),
            WM_MOUSEWHEEL => v.rueda((a.0 >> 16) as i16 as f32 / WHEEL_DELTA as f32),
            WM_CHAR => {
                if let Some(c) = char::from_u32(a.0 as u32) {
                    v.escribe(c, equipo::pegar, equipo::copiar);
                }
            }
            WM_KEYDOWN => v.tecla(VIRTUAL_KEY(a.0 as u16), abajo(VK_CONTROL), abajo(VK_SHIFT)),
            WM_CLOSE => return self.salir_de_panorama(),
            _ => {}
        }
        self.hacer_panorama();
    }
}

/// En las pruebas solo están las ventanas de prueba, no las de quien usa el equipo.
pub(super) fn de_prueba(ventanas: Vec<crate::modelos::dock::Ventana>) -> Vec<crate::modelos::dock::Ventana> {
    #[cfg(feature = "pruebas")]
    if let Ok(solo) = std::env::var("ORILLA_SOLO") {
        return ventanas.into_iter().filter(|v| v.titulo.starts_with(&solo)).collect();
    }
    ventanas
}

pub(super) unsafe extern "system" fn al_panorama(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_LBUTTONUP | WM_MBUTTONUP | WM_MOUSEMOVE | WM_MOUSEWHEEL | WM_CHAR | WM_KEYDOWN | WM_CLOSE => {
            con_app(|app| app.mensaje_de_panorama(m, a));
            return LRESULT(0);
        }
        WM_SETCURSOR => {
            let cual = con_app(|app| match app.panorama.ventana.sobre {
                None | Some(crate::modelos::panorama::Parte::Panel) => IDC_ARROW,
                Some(crate::modelos::panorama::Parte::Buscar) => IDC_IBEAM,
                _ => IDC_HAND,
            }).unwrap_or(IDC_ARROW);
            unsafe { SetCursor(LoadCursorW(None, cual).ok()) };
            return LRESULT(1);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(h, m, a, b) }
}
