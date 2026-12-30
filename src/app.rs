//! Une las piezas con el sistema: qué pasa con cada mensaje de Windows.
mod agentes;
mod ajustes;
mod alt_tab;
mod chats;
mod escritorio;
mod franjas;
mod hora;
mod isla;
mod paneles;
mod panorama;
mod perfiles;

use crate::modelos::catalogo::{self, Ficha};
use crate::modelos::config::Modo;
use crate::modelos::dock::{self, Toque};
use crate::modelos::isla::Toca;
use crate::modelos::medidas::{LIENZO_W, Lado, partes, valor_en};
use crate::modelos::paneles::Vista;
use crate::servicios::ajustes::Ajustes;
use crate::servicios::aplicaciones::{self, Aplicaciones, Leido};
use crate::servicios::audio::Audio;
use crate::servicios::aviso_windows::AvisoWindows;
use crate::servicios::brillo::{self, Brillo};
use crate::servicios::equipo;
use crate::servicios::limite::Limites;
use crate::servicios::ventanas;
use crate::servicios::energia;
use crate::servicios::pantalla::Lector;
use crate::servicios::sonidos::{Sonido, Sonidos};
use crate::modelos::plano::Parte;
use crate::ventanas::barra::{Barra, zona_barra, zona_isla};
use crate::ventanas::barra_toques::Accion;
use crate::vistas::barra::Hora;
use crate::ventanas::control::{ABRIR, BRILLO, Control, ENCHUFE, LEIDO, LIMITE, MEDIDAS, NOMBRE, NOVEDAD, SALIDA, VOLUMEN};
use crate::ventanas::escritorio::Menu;
use crate::ventanas::isla::Isla;
use crate::ventanas::isla_toques::Gesto;
use crate::ventanas::pieza::{Monitor, Pieza};
use crate::vistas::borde::Tipo;
use crate::vistas::lienzo::Dibujante;
use ajustes::Configuracion;
use alt_tab::AltTab;
use hora::Viaje;
use isla::Centro;
use paneles::Paneles;
use panorama::Panoramica;
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant, SystemTime};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint, ScreenToClient};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, ReleaseCapture, SetCapture, VIRTUAL_KEY, VK_CONTROL, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

const CADA_MS: u32 = 25;
const EN_REPOSO_MS: u32 = 80;
const SALUDO: Duration = Duration::from_secs(3); // al abrir se asoman, para que se note dónde viven
const UN_RATO: Duration = Duration::from_millis(1800); // al cambiar con las teclas
const LEJOS: POINT = POINT { x: i32::MIN / 2, y: i32::MIN / 2 };
const PASO_RUEDA: i32 = 4;
const CADA_VENTANAS: Duration = Duration::from_secs(2);
const CADA_PANTALLA: Duration = Duration::from_millis(400);
const CADA_LIMITE: Duration = Duration::from_secs(15);

pub use ajustes::{desinstalar, devolver_windows};

/// Con qué se abre al reiniciar: espera a que la anterior se cierre.
pub const OTRA_VEZ: &str = "--otra-vez";

pub struct App {
    piezas: Vec<Pieza>,
    barra: Barra,
    isla: Isla,
    centro: Centro,
    paneles: Paneles,
    viaje: Viaje,
    alt_tab: AltTab,
    panorama: Panoramica,
    escritorio: Menu,
    /// Qué ventana se usaba al abrirlo.
    antes_del_menu: HWND,
    conf: Configuracion,
    gesto: Gesto,
    apps: Aplicaciones,
    limites: Limites,
    al_frente: HWND,
    mirar_ventanas: Instant,
    mirar_pantalla: Instant,
    mirar_limite: Instant,
    paginas: Option<SystemTime>,
    dibujante: Dibujante,
    ajustes: Ajustes,
    monitor: Monitor,
    lector: Option<Lector>,
    audio: Option<Audio>,
    brillo: Brillo,
    sonidos: Sonidos,
    aviso: AvisoWindows,
    control: Control,
    mouse: POINT,
    quieto: u32,
    reposo: bool,
    enchufado: u8,
    cambio_enchufe: Option<Instant>,
    brillo_propio: Option<Instant>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static EXPLORADOR: Cell<u32> = const { Cell::new(0) }; // mensaje: se abrió la barra de Windows
}

/// Windows puede llamar mientras se atiende otra cosa: en ese caso devuelve None.
fn con_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

fn hace_poco(cuando: Option<Instant>, ms: u64) -> bool {
    cuando.is_some_and(|c| c.elapsed() < Duration::from_millis(ms))
}

fn monitor(escala: f32) -> Monitor {
    monitor_en(unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) }, escala)
}
fn monitor_en(m: HMONITOR, escala: f32) -> Monitor {
    unsafe {
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(m, &mut info);
        let (mut x, mut y) = (96, 96);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        Monitor { zona: info.rcMonitor, trabajo: info.rcWork, escala: x as f32 / 96.0 * escala }
    }
}

impl App {
    fn nueva(control: Control, ventanas: [HWND; 8]) -> Result<App> {
        let ajustes = Ajustes::nuevos();
        let audio = Audio::nuevo(control).ok();
        let mut piezas = vec![Pieza::nueva(ventanas[0], Lado::Izquierda, Tipo::Volumen)];
        // Un monitor de escritorio no deja cambiar el brillo.
        if brillo::leer().is_some() {
            piezas.push(Pieza::nueva(ventanas[1], Lado::Derecha, Tipo::Brillo));
        }
        let ahora = Instant::now();
        let mut barra = Barra::nueva(ventanas[2]);
        barra.poner_modo(ajustes.config.barra);
        Ok(App {
            piezas,
            barra,
            isla: Isla::nueva(ventanas[3]),
            centro: Centro::nuevo(control, &ajustes),
            paneles: Paneles::nuevos(),
            viaje: Viaje::nuevo(ventanas[4]),
            alt_tab: AltTab::nuevo(ventanas[5]),
            panorama: Panoramica::nueva(ventanas[6]),
            escritorio: Menu::nuevo(ventanas[7]),
            antes_del_menu: HWND::default(),
            conf: Configuracion::nueva(&ajustes),
            gesto: Gesto::default(),
            apps: Aplicaciones::nuevas(control),
            limites: Limites::nuevos(control),
            al_frente: HWND::default(),
            mirar_ventanas: ahora,
            mirar_pantalla: ahora,
            mirar_limite: ahora,
            paginas: None,
            dibujante: Dibujante::nuevo()?,
            monitor: monitor(ajustes.config.escala),
            ajustes,
            lector: None,
            audio,
            brillo: Brillo::nuevo(),
            sonidos: Sonidos::nuevos(),
            aviso: AvisoWindows::vigilar(),
            control,
            mouse: POINT { x: i32::MIN / 2, y: 0 },
            quieto: 0,
            reposo: false,
            enchufado: energia::enchufado(),
            cambio_enchufe: None,
            brillo_propio: None,
        })
    }

    /// La muestra con el valor real de ahora.
    fn mostrar(&mut self, i: usize, un_rato: Option<Duration>) {
        self.revisar();
        self.sincronizar(i);
        self.piezas[i].mostrar(un_rato);
        self.refrescar();
    }

    fn sincronizar(&mut self, i: usize) {
        let p = &mut self.piezas[i];
        if p.arrastrando {
            return;
        }
        let real = match p.tipo {
            Tipo::Volumen => self.audio.as_ref().and_then(Audio::leer),
            Tipo::Brillo => brillo::leer().map(|v| (v, false)),
        };
        if let Some((valor, silencio)) = real {
            p.poner(valor, silencio);
        }
    }

    /// ¿Cambió la configuración o la pantalla?
    fn revisar(&mut self) {
        let otra = self.ajustes.revisar();
        let m = monitor(self.ajustes.config.escala);
        if otra || m != self.monitor {
            self.monitor = m;
            self.rehacer_todo();
        }
    }
    fn rehacer_todo(&mut self) {
        self.piezas.iter_mut().for_each(Pieza::rehacer);
        self.barra.rehacer();
        self.barra.poner_modo(self.ajustes.config.barra);
        self.poner_limite();
        self.aplicar_isla();
        self.paneles.todos.iter_mut().for_each(|p| p.rehacer());
        self.alt_tab.selector.rehacer();
        if let Some(v) = &mut self.conf.ventana {
            v.rehacer(&self.ajustes, &self.monitor);
        }
        self.aplicar_piezas();
        self.aplicar_fondo();
        self.llenar_ajustes();
        self.mirar_ventanas = Instant::now();
    }

    fn refrescar(&mut self) {
        let mut fuera: Vec<HWND> = self.piezas.iter().map(|p| p.ventana).chain([self.barra.ventana, self.isla.ventana, self.viaje.viajero.ventana, self.alt_tab.selector.ventana, self.escritorio.ventana]).chain(self.paneles.todos.iter().map(|p| p.ventana)).chain(self.conf.ventana.as_ref().map(|v| v.ventana)).collect();
        self.barra.refrescar(&self.ajustes, &self.monitor, &mut fuera);
        self.isla.refrescar(&self.ajustes, &self.monitor, &mut fuera);
        for p in &mut self.piezas {
            p.refrescar(&self.dibujante, &self.ajustes, &self.monitor, &mut self.lector, &mut fuera);
        }
        for p in &mut self.paneles.todos {
            p.refrescar(&self.ajustes, &self.monitor, &mut self.lector, &mut fuera);
        }
        if let Some(v) = &mut self.conf.ventana {
            v.refrescar(&self.ajustes, &self.monitor, &mut self.lector, &mut fuera);
        }
    }

    /// Mira el mouse. Con el mouse quieto un rato, mira menos seguido.
    fn latido(&mut self) {
        let mut p = POINT::default();
        // Pantalla bloqueada. Las pruebas corren en un escritorio que no se ve, sin mouse.
        if unsafe { GetCursorPos(&mut p) }.is_err() && !cfg!(feature = "pruebas") {
            return;
        }
        self.quieto = if p == self.mouse { self.quieto.saturating_add(1) } else { 0 };
        self.mouse = p;
        let tranquilo = self.quieto > 40 && !self.piezas.iter().any(Pieza::a_la_vista) && self.barra.menu.is_none() && !self.isla.abierta && !self.isla.visible && !self.isla.sostenida() && self.paneles.todos.is_empty() && self.conf.ventana.is_none() && !self.en_alt_tab() && !self.en_panorama() && !self.escritorio.visible();
        if tranquilo != self.reposo {
            self.reposo = tranquilo;
            self.reloj();
        }
        for i in 0..self.piezas.len() {
            // Bajo un panel, lo de ese borde espera. Con Windows + Tab abierto, todos.
            let tapada = !self.con_pieza(self.piezas[i].tipo) || self.en_panorama() || self.piezas[i].lado == Lado::Derecha && matches!(self.paneles.vista(), Some(Vista::Notificaciones | Vista::Pendientes | Vista::Agentes));
            if self.piezas[i].mirar(if tapada { LEJOS } else { p }, &self.monitor) {
                self.mostrar(i, None);
            }
        }
        self.latido_hora();
        self.latido_barra(p);
        self.latido_alt_tab(p);
        self.latido_panorama(p);
        self.latido_isla(if self.en_panorama() || self.paneles.vista() == Some(Vista::Calendario) || self.en_alt_tab() { LEJOS } else { p });
        self.latido_paneles(p);
        self.latido_ajustes(p);
        self.latido_escritorio(p);
        self.refrescar();
    }

    // --- Barra ---

    fn latido_barra(&mut self, p: POINT) {
        let ahora = Instant::now();
        let piso = Barra::piso(&self.monitor, &self.ajustes);
        if ahora >= self.mirar_pantalla {
            self.mirar_pantalla = ahora + CADA_PANTALLA;
            self.revisar(); // la configuración pudo cambiar en la otra versión
            let c = &self.ajustes.config;
            let completa = ventanas::completa();
            let tapada = c.barra == Modo::Inteligente && ventanas::tapada(&zona_barra(&self.monitor, piso));
            let arriba = c.isla != Modo::Oculta && !completa && (c.isla == Modo::Fija || !ventanas::tapada(&zona_isla(&self.monitor)));
            let (h, fecha) = equipo::reloj();
            let hora = Hora { hora: h, fecha, bateria: equipo::bateria() };
            if hora != self.isla.datos.hora {
                self.isla.datos.hora = hora.clone();
                self.isla.datos.ahora = equipo::ahora();
                self.isla.sucio = true;
            }
            self.barra.poner_hora(hora);
            self.poner_pantalla(completa, tapada, arriba);
        }
        let frente = ventanas::al_frente();
        if self.barra.a_la_vista() && (frente != self.al_frente || ahora >= self.mirar_ventanas) {
            self.al_frente = frente;
            self.actualizar_apps();
        }
        if ahora >= self.mirar_limite {
            self.mirar_limite = ahora + CADA_LIMITE;
            if self.ajustes.config.limite && self.ajustes.config.piezas.barra && self.centro.presente {
                self.limites.revisar(false);
            }
            if self.barra.flotante.is_some() {
                self.barra.sucio = true; // "se renueva en…" avanza
            }
        }
        self.barra.mirar(p, &self.monitor, piso);
        self.hacer();
    }

    fn poner_limite(&mut self) {
        self.barra.poner_limite(self.limites.ultimo.filter(|_| self.ajustes.config.limite));
    }

    fn fijadas(&mut self) -> Vec<Ficha> {
        let fecha = aplicaciones::fecha_paginas();
        if fecha != self.paginas {
            self.paginas = fecha;
            self.barra.paginas = aplicaciones::paginas();
        }
        catalogo::fijadas(&self.ajustes.config.fijadas, &self.barra.paginas)
    }

    fn actualizar_apps(&mut self) {
        self.mirar_ventanas = Instant::now() + CADA_VENTANAS;
        let fijadas = self.fijadas();
        let nuevas = dock::armar(fijadas, ventanas::lista(false), &self.barra.todas, &self.barra.apps);
        self.barra.poner_apps(nuevas);
    }

    /// Hace lo que pidió la barra.
    fn hacer(&mut self) {
        let pronto = Instant::now() + Duration::from_millis(250);
        for accion in std::mem::take(&mut self.barra.acciones) {
            match accion {
                Accion::Sonar(s) => self.sonidos.tocar(s, &self.ajustes.config),
                Accion::Icono(f) => self.apps.pedir_icono(&f),
                Accion::Actualizar => self.actualizar_apps(),
                Accion::Tocar(f, minimizar) => {
                    self.actualizar_apps();
                    let que = self.barra.apps.iter().find(|a| a.ficha.id == f.id).map_or(Toque::Abrir, dock::al_tocar);
                    match que {
                        Toque::Abrir => {
                            aplicaciones::abrir(&f);
                            self.barra.rebotar(f.id);
                        }
                        Toque::Minimizar(v) if minimizar => ventanas::minimizar(v),
                        Toque::Minimizar(v) | Toque::Traer(v) => ventanas::traer(v),
                    }
                    self.mirar_ventanas = pronto;
                }
                Accion::Abrir(f) => {
                    aplicaciones::abrir(&f);
                    self.mirar_ventanas = pronto;
                }
                Accion::Traer(v) => ventanas::traer(v),
                Accion::Cerrar(v) => {
                    ventanas::cerrar(v);
                    self.mirar_ventanas = pronto;
                }
                Accion::Modo(m) => {
                    self.ajustes.fijar("barraModo", if m == Modo::Oculta { "oculta" } else { "fija" }.into());
                    self.isla.datos.barra = m;
                    self.isla.sucio = true;
                }
                Accion::Calendario => self.alternar_panel(Vista::Calendario),
                Accion::Agentes => self.alternar_panel(Vista::Agentes),
                Accion::Fijadas(l) => {
                    self.ajustes.fijar("fijadas", catalogo::guardar(&l));
                    self.actualizar_apps();
                }
                Accion::Energia(e) => equipo::energia(e),
                Accion::MirarLimite => self.limites.revisar(true),
                Accion::Enfocar => {
                    let antes = ventanas::al_frente();
                    if let Some(m) = self.barra.menu.as_mut().filter(|_| antes != self.barra.ventana) {
                        m.antes = antes.0 as isize;
                    }
                    ventanas::enfocar(self.barra.ventana);
                }
                Accion::Devolver(v) => {
                    if ventanas::al_frente() == self.barra.ventana {
                        ventanas::enfocar(ventanas::manejador(v));
                    }
                }
            }
        }
        // Lo de arriba pudo pedir algo más (un ícono nuevo).
        if !self.barra.acciones.is_empty() {
            self.hacer();
        }
    }

    fn leido(&mut self) {
        while let Some(l) = self.apps.leido() {
            match l {
                Leido::Icono(id, i) => {
                    self.icono_de_panel(&id, i.as_ref());
                    self.icono_de_ajustes(&id, i.as_ref());
                    if !self.icono_de_fondo(&id, i.as_ref()) || self.barra.espera_icono(&id) {
                        self.barra.poner_icono(&self.dibujante, id.clone(), i);
                        self.icono_de_alt_tab(&id);
                    }
                }
                Leido::Inicio(todas) => {
                    self.barra.todas = todas;
                    self.barra.filtrar();
                    self.actualizar_apps();
                }
            }
        }
        self.hacer();
    }

    fn en_barra(&mut self, m: u32, a: WPARAM, x: i32, y: i32) {
        let e = self.monitor.escala;
        let (x, y) = (x as f32 / e, y as f32 / e);
        match m {
            WM_LBUTTONDOWN => {
                unsafe { SetCapture(self.barra.ventana) };
                self.barra.aprieta(x, y);
            }
            WM_MOUSEMOVE => self.barra.mueve(x),
            WM_LBUTTONUP => {
                self.barra.suelta(x, y);
                // Al soltar llega un aviso de captura perdida: ya no hay nada que cortar.
                let _ = unsafe { ReleaseCapture() };
            }
            WM_RBUTTONUP => self.barra.derecho(x, y),
            WM_CAPTURECHANGED => self.barra.interrumpe(),
            WM_CHAR => {
                if let Some(c) = char::from_u32(a.0 as u32) {
                    self.barra.escribe(c, equipo::pegar);
                }
            }
            WM_ACTIVATE => self.barra.sale(),
            _ => {}
        }
        self.hacer();
        self.refrescar();
    }

    fn reloj(&self) {
        unsafe { SetTimer(Some(self.control.ventana()), 1, if self.reposo { EN_REPOSO_MS } else { CADA_MS }, None) };
    }

    /// Lo cambió la persona, desde la pieza.
    fn cambiar(&mut self, i: usize, valor: i32) {
        let valor = valor.clamp(0, 100);
        let p = &mut self.piezas[i];
        if valor == p.valor && !p.silencio {
            return;
        }
        let silencio = p.silencio && valor == 0;
        p.poner(valor, silencio);
        match p.tipo {
            Tipo::Volumen => {
                if let Some(a) = &self.audio {
                    a.fijar(valor);
                }
            }
            Tipo::Brillo => {
                self.brillo_propio = Some(Instant::now());
                self.brillo.fijar(valor);
            }
        }
        self.sonidos.tocar(Sonido::Nivel(valor), &self.ajustes.config);
    }

    fn silenciar(&mut self, i: usize) {
        let p = &mut self.piezas[i];
        let si = !p.silencio;
        p.poner(p.valor, si);
        if let Some(a) = &self.audio {
            a.silenciar(si);
        }
    }

    // --- Isla ---

    fn en_isla(&mut self, m: u32, a: WPARAM, x: i32, y: i32) {
        let e = self.monitor.escala;
        let (x, y) = (x as f32 / e, y as f32 / e);
        let abajo = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
        match m {
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                unsafe { SetCapture(self.isla.ventana) };
                self.isla.aprieta(x, y, abajo(VK_SHIFT), m == WM_LBUTTONDBLCLK);
            }
            WM_MOUSEMOVE => self.isla.mueve(x),
            WM_LBUTTONUP => {
                self.isla.suelta(x, y);
                let _ = unsafe { ReleaseCapture() };
            }
            WM_CAPTURECHANGED => self.isla.interrumpe(),
            WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                let muescas = (a.0 >> 16) as i16 as f32 / WHEEL_DELTA as f32;
                self.isla.rueda(if m == WM_MOUSEWHEEL { -muescas } else { muescas }, x, y, &mut self.gesto);
            }
            WM_CHAR => {
                if let Some(c) = char::from_u32(a.0 as u32) {
                    self.isla.escribe(c, equipo::pegar, equipo::copiar);
                }
            }
            WM_KEYDOWN => self.isla.tecla(VIRTUAL_KEY(a.0 as u16), abajo(VK_CONTROL), abajo(VK_SHIFT)),
            _ => {}
        }
        self.hacer_isla();
        self.refrescar();
    }

    /// Lo cambió otro: las teclas, unos audífonos, la Configuración de Windows.
    fn cambio_de_afuera(&mut self, tipo: Tipo, valor: i32, silencio: bool) {
        // El de Windows es uno solo para los dos.
        if self.con_pieza(Tipo::Volumen) && (self.con_pieza(Tipo::Brillo) || self.piezas.len() == 1) {
            self.aviso.hubo_cambio();
        }
        let Some(i) = self.piezas.iter().position(|p| p.tipo == tipo && !p.arrastrando) else { return };
        self.revisar();
        self.piezas[i].poner(valor, silencio);
        if self.con_pieza(tipo) {
            self.piezas[i].mostrar(Some(UN_RATO));
        }
        self.refrescar();
    }

    fn enchufe(&mut self) {
        let ahora = energia::enchufado();
        if ahora != self.enchufado {
            self.enchufado = ahora;
            self.cambio_enchufe = Some(Instant::now());
        }
    }

    fn boton(&mut self, ventana: HWND, mensaje: u32, x: i32, y: i32) {
        let Some(i) = self.piezas.iter().position(|p| p.ventana == ventana) else { return };
        let p = &mut self.piezas[i];
        let (x, y) = p.clic(x, y);
        let partes = partes(p.lado, LIENZO_W);
        match mensaje {
            WM_LBUTTONDOWN if partes.pista.tiene(x, y) => {
                p.arrastrando = true;
                unsafe { SetCapture(ventana) };
                self.cambiar(i, valor_en(&partes.pista, y));
            }
            WM_LBUTTONDOWN if p.tipo == Tipo::Volumen && partes.boton.tiene(x, y) => {
                self.silenciar(i);
                self.sonidos.tocar(Sonido::Toque, &self.ajustes.config);
            }
            WM_MOUSEMOVE if p.arrastrando => self.cambiar(i, valor_en(&partes.pista, y)),
            WM_LBUTTONUP if p.arrastrando => {
                p.soltar();
                let _ = unsafe { ReleaseCapture() };
            }
            _ => {}
        }
    }

    fn puntero(&self, ventana: HWND) -> Option<PCWSTR> {
        if ventana == self.barra.ventana {
            return Some(match self.barra.sobre {
                _ if self.barra.arrastre.as_ref().is_some_and(|a| a.anda) => IDC_SIZEALL,
                None | Some(Parte::Fondo | Parte::Reloj) => IDC_ARROW,
                Some(Parte::Buscador) => IDC_IBEAM,
                _ => IDC_HAND,
            });
        }
        if ventana == self.isla.ventana {
            return Some(match self.isla.sobre {
                Some(Toca::Cuadro(_)) => IDC_IBEAM,
                None => IDC_ARROW,
                _ => IDC_HAND,
            });
        }
        let p = self.piezas.iter().find(|p| p.ventana == ventana)?;
        let mut c = POINT::default();
        unsafe {
            GetCursorPos(&mut c).ok()?;
            let _ = ScreenToClient(ventana, &mut c);
        }
        let (x, y) = p.clic(c.x, c.y);
        let partes = partes(p.lado, LIENZO_W);
        Some(if partes.pista.tiene(x, y) {
            IDC_SIZENS
        } else if p.tipo == Tipo::Volumen && partes.boton.tiene(x, y) {
            IDC_HAND
        } else {
            IDC_ARROW
        })
    }
}

unsafe extern "system" fn al_mensaje(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    let (x, y) = (b.0 as i16 as i32, (b.0 >> 16) as i16 as i32);
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize), // tocarla no le quita el foco a nadie
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEMOVE => {
            con_app(|app| app.boton(h, m, x, y));
            return LRESULT(0);
        }
        WM_CAPTURECHANGED => {
            con_app(|app| app.piezas.iter_mut().for_each(Pieza::soltar));
        }
        WM_MOUSEWHEEL => {
            let sube = ((a.0 >> 16) as i16) > 0;
            con_app(|app| {
                if let Some(i) = app.piezas.iter().position(|p| p.ventana == h) {
                    app.cambiar(i, app.piezas[i].valor + if sube { PASO_RUEDA } else { -PASO_RUEDA });
                }
            });
            return LRESULT(0);
        }
        WM_SETCURSOR => {
            if let Some(cual) = con_app(|app| app.puntero(h)).flatten() {
                unsafe { SetCursor(LoadCursorW(None, cual).ok()) };
                return LRESULT(1);
            }
        }
        _ => {}
    }
    unsafe { DefWindowProcW(h, m, a, b) }
}

unsafe extern "system" fn al_control(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    let control = Control::nuevo(h);
    match m {
        WM_TIMER => { con_app(App::latido); }
        VOLUMEN => { con_app(|app| app.cambio_de_afuera(Tipo::Volumen, a.0 as i32, b.0 != 0)); }
        SALIDA => { con_app(|app| app.audio.as_mut().map(Audio::conectar)); }
        BRILLO => {
            con_app(|app| {
                app.enchufe();
                // Lo cambió Orilla, o Windows al enchufar o desenchufar.
                let conocido = app.piezas.iter().any(|p| p.tipo == Tipo::Brillo && p.valor == a.0 as i32);
                if !conocido && !hace_poco(app.brillo_propio, 1000) && !hace_poco(app.cambio_enchufe, 3000) {
                    app.cambio_de_afuera(Tipo::Brillo, a.0 as i32, false);
                }
            });
        }
        ENCHUFE => { con_app(App::enchufe); }
        MEDIDAS => { con_app(App::revisar); }
        LEIDO => { con_app(App::leido); }
        NOVEDAD => { con_app(App::novedades); }
        ABRIR => { con_app(App::abrir_de_afuera); }
        WM_HOTKEY => { con_app(|app| app.atajo(a.0)); }
        LIMITE => {
            con_app(|app| {
                app.limites.llego();
                app.poner_limite();
                app.poner_renovaciones();
                app.poner_agentes();
            });
        }
        // Estos llegan en cualquier momento: se atienden a la vuelta.
        WM_POWERBROADCAST if a.0 as u32 == PBT_POWERSETTINGCHANGE => {
            if let Some(v) = energia::brillo_avisado(b) {
                control.avisar(BRILLO, v as usize, 0);
            }
        }
        WM_POWERBROADCAST => control.avisar(ENCHUFE, 0, 0),
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => control.avisar(MEDIDAS, 0, 0),
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ if m != 0 && m == EXPLORADOR.get() => { con_app(|app| app.aviso = AvisoWindows::vigilar()); }
        _ => return unsafe { DefWindowProcW(h, m, a, b) },
    }
    LRESULT(0)
}

unsafe extern "system" fn al_barra(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    let (x, y) = (b.0 as i16 as i32, (b.0 >> 16) as i16 as i32);
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONUP | WM_MOUSEMOVE | WM_CAPTURECHANGED | WM_CHAR => {
            con_app(|app| app.en_barra(m, a, x, y));
            return LRESULT(0);
        }
        WM_ACTIVATE if a.0 & 0xFFFF == 0 => { con_app(|app| app.en_barra(m, a, 0, 0)); }
        WM_MOUSEWHEEL => {
            let sube = ((a.0 >> 16) as i16) > 0;
            let mut p = POINT { x, y };
            let _ = unsafe { ScreenToClient(h, &mut p) };
            con_app(|app| app.barra.rueda(sube, p.x as f32 / app.monitor.escala, p.y as f32 / app.monitor.escala));
            return LRESULT(0);
        }
        WM_SETCURSOR => {
            if let Some(cual) = con_app(|app| app.puntero(h)).flatten() {
                unsafe { SetCursor(LoadCursorW(None, cual).ok()) };
                return LRESULT(1);
            }
        }
        _ => {}
    }
    unsafe { DefWindowProcW(h, m, a, b) }
}

unsafe extern "system" fn al_isla(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    let (x, y) = (b.0 as i16 as i32, (b.0 >> 16) as i16 as i32);
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_LBUTTONUP | WM_MOUSEMOVE | WM_CAPTURECHANGED | WM_CHAR | WM_KEYDOWN => {
            con_app(|app| app.en_isla(m, a, x, y));
            return LRESULT(0);
        }
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            let mut p = POINT { x, y };
            let _ = unsafe { ScreenToClient(h, &mut p) };
            con_app(|app| app.en_isla(m, a, p.x, p.y));
            return LRESULT(0);
        }
        WM_ACTIVATE if a.0 & 0xFFFF == 0 => { con_app(App::salio_de_isla); }
        WM_SETCURSOR => {
            if let Some(cual) = con_app(|app| app.puntero(h)).flatten() {
                unsafe { SetCursor(LoadCursorW(None, cual).ok()) };
                return LRESULT(1);
            }
        }
        _ => {}
    }
    unsafe { DefWindowProcW(h, m, a, b) }
}

/// La hora de camino: nada la toca.
unsafe extern "system" fn al_viajero(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, m, a, b) }
}

fn ventana(clase: PCWSTR, nombre: PCWSTR, estilo: WINDOW_EX_STYLE, fn_: WNDPROC) -> Result<HWND> {
    unsafe {
        let propia: HINSTANCE = GetModuleHandleW(None)?.into();
        let c = WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: fn_, style: CS_DBLCLKS, hInstance: propia, lpszClassName: clase, ..Default::default() };
        RegisterClassExW(&c); // si ya existía, sirve igual
        CreateWindowExW(estilo, clase, nombre, WS_POPUP, 0, 0, 0, 0, None, None, Some(propia), None)
    }
}

/// Dura lo que dure Orilla abierta.
pub fn correr() -> Result<()> {
    EXPLORADOR.set(unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
    let control = Control::nuevo(ventana(NOMBRE, NOMBRE, WS_EX_TOOLWINDOW, Some(al_control))?);
    let estilo = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
    let piezas = [w!("Volumen"), w!("Brillo")].map(|n| ventana(w!("OrillaPieza"), n, estilo, Some(al_mensaje)));
    let [volumen, brillo] = piezas;
    let barra = ventana(w!("OrillaBarra"), w!("Barra"), estilo, Some(al_barra))?;
    let isla = ventana(w!("OrillaIsla"), w!("Isla"), estilo, Some(al_isla))?;
    let hora = ventana(w!("OrillaHora"), w!("Hora"), estilo | WS_EX_TRANSPARENT, Some(al_viajero))?;
    let selector = ventana(w!("OrillaSelector"), w!("Cambiar de ventana"), estilo, Some(alt_tab::al_selector))?;
    let panorama = ventana(w!("OrillaPanorama"), w!("Ventanas y escritorios"), estilo, Some(panorama::al_panorama))?;
    let menu = ventana(w!("OrillaEscritorio"), w!("Menú del escritorio"), estilo, Some(escritorio::al_escritorio))?;
    let app = App::nueva(control, [volumen?, brillo?, barra, isla, hora, selector, panorama, menu])?;
    app.reloj();
    APP.set(Some(app));
    energia::oir_brillo(control.ventana());

    let mut m = MSG::default();
    loop {
        while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
            if m.message == WM_QUIT {
                con_app(App::despedirse);
                APP.take();
                return Ok(());
            }
            unsafe {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        // Cuánto falta para el próximo cuadro. None: hasta que pase algo.
        let falta = con_app(|app| {
            let mut anima = app.cuadro_viaje();
            if app.barra.se_mueve() {
                app.barra.cuadro(&app.dibujante, &app.ajustes, &app.monitor);
                anima = app.barra.se_mueve();
            }
            for p in &mut app.piezas {
                if p.se_mueve() {
                    p.cuadro(&app.dibujante, &app.ajustes);
                    anima |= p.se_mueve();
                }
            }
            for p in &mut app.paneles.todos {
                if p.falta() == Some(Duration::ZERO) {
                    p.cuadro(&app.dibujante, &app.ajustes, &app.monitor);
                    anima |= p.falta() == Some(Duration::ZERO);
                }
            }
            app.hacer_panel(); // recién a la vista pide el teclado
            if let Some(v) = &mut app.conf.ventana
                && v.falta() == Some(Duration::ZERO)
            {
                v.cuadro(&app.dibujante, &app.ajustes);
                app.hacer_ajustes();
            }
            if app.escritorio.falta().is_some() {
                app.escritorio.cuadro(&app.dibujante, &app.ajustes);
                anima |= app.escritorio.falta().is_some();
            }
            // Tapada no se dibuja: se pone al día al quedar a la vista.
            let mut falta = if app.panorama.ventana.tapa() { None } else { app.isla.falta() };
            if falta == Some(Duration::ZERO) {
                app.isla.cuadro(&app.dibujante, &app.ajustes, &app.monitor);
                falta = app.isla.falta();
            }
            falta = falta.into_iter().chain(app.cuadro_alt_tab()).chain(app.cuadro_panorama()).min();
            let falta = app.paneles.todos.iter().filter_map(|p| p.falta()).chain(app.conf.ventana.as_ref().and_then(|v| v.falta())).chain(falta).min();
            if anima { Some(Duration::ZERO) } else { falta }
        }).flatten();
        unsafe {
            match falta {
                // Hasta el próximo cuadro de la pantalla.
                Some(t) if t.is_zero() => { let _ = DwmFlush(); }
                Some(t) => { MsgWaitForMultipleObjects(None, false, t.as_millis() as u32 + 1, QS_ALLINPUT); }
                None => { let _ = WaitMessage(); }
            }
        }
    }
}
