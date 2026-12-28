//! La ventana de Configuración. Existe solo mientras está abierta.
//! Aquí está cómo se ve y se mueve; qué hace cada clic está en ajustes_toques.rs.
use super::ajustes_toques::Accion;
use super::pieza::{Monitor, lupa};
use crate::modelos::ajustes::{Cambia, EnAjustes, Seccion};
use crate::modelos::curva::{Paso, salida};
use crate::modelos::isla::{Cuadro, Lista, Toca};
use crate::modelos::medidas::Caja;
use crate::servicios::ajustes::Ajustes;
use crate::servicios::pantalla::{Imagen, Lector, Lectura};
use crate::vistas::ajustes::{self, ALTO, ANCHO, Datos, RADIO};
use crate::vistas::ajustes_paginas::postura;
use crate::vistas::mascota::Postura;
use crate::vistas::lienzo::{Dibujante, Lienzo};
use crate::vistas::paleta::Paleta;
use crate::vistas::pluma::{Pluma, letra_en};
use crate::vistas::vidrio::{self, Corte, Pildora};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::*;

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}
const RAPIDO: Duration = ms(160);
const LENTO: Duration = ms(1100);
const SEGUIDO: Duration = ms(500);
const CURSOR: u128 = 530;
const SUAVE: Duration = ms(33); // la mascota no necesita más cuadros
const SALTA: Duration = ms(3200);
const PERILLA: Duration = ms(200);

pub struct VentanaAjustes {
    pub ventana: HWND,
    pub datos: Datos,
    pub acciones: Vec<Accion>,
    pub sobre: Option<Toca>,
    pub apretado: Option<Toca>,
    /// A dónde se llegó con la tecla Tab.
    pub enfocado: Option<Toca>,
    pub sucio: bool,
    pub zonas: Vec<(Caja, Toca)>,
    pub todas: Vec<(Caja, Toca)>,
    pub listas: Vec<(Caja, Lista, f32)>,
    pub cuadros: Vec<(Caja, Cuadro, f32)>,
    pub tecleo: Instant,
    /// Falta llevar el cursor a esa posición.
    pub mide_en: Option<(Cuadro, f32, bool)>,
    /// Esquina de arriba, en píxeles.
    pub lugar: (i32, i32),
    /// Se está moviendo: dónde se agarró, desde la esquina.
    pub lleva: Option<(i32, i32)>,
    pub salto: Option<Instant>,
    perillas: Vec<(Cambia, Paso)>,
    escala: f32,
    nacio: Instant,
    /// Cómo quedó dibujada la mascota.
    postura: Option<Postura>,
    lienzo: Option<Lienzo>,
    imagen: Option<Imagen>,
    /// El vidrio ya con la forma de la ventana.
    vidrio: Option<Vec<u32>>,
    huella: Option<u64>,
    leer: Instant,
    espera: Duration,
    fallos: u32,
    /// Lecturas distintas una tras otra.
    seguidas: u32,
    en_pantalla: bool,
}

/// No crece con el tamaño elegido para las piezas.
fn escala(a: &Ajustes, m: &Monitor) -> f32 {
    m.escala / a.config.escala
}

impl VentanaAjustes {
    pub fn nueva(ventana: HWND, seccion: Seccion, a: &Ajustes, m: &Monitor) -> VentanaAjustes {
        let ahora = Instant::now();
        let mut v = VentanaAjustes {
            ventana, datos: Datos { seccion, ..Datos::nuevos() }, acciones: vec![], sobre: None, apretado: None, enfocado: None, sucio: true, zonas: vec![], todas: vec![], listas: vec![], cuadros: vec![],
            tecleo: ahora, mide_en: None, lugar: (0, 0), lleva: None, salto: None, perillas: vec![], escala: escala(a, m), nacio: ahora, postura: None, lienzo: None, imagen: None, vidrio: None, huella: None,
            leer: ahora, espera: RAPIDO, fallos: 0, seguidas: 0, en_pantalla: false,
        };
        v.centrar(m);
        v
    }

    fn medidas(&self) -> (usize, usize) {
        ((ANCHO * self.escala).round() as usize, (ALTO * self.escala).round() as usize)
    }
    fn centrar(&mut self, m: &Monitor) {
        let (w, h) = self.medidas();
        let t = if m.trabajo.right > m.trabajo.left { m.trabajo } else { m.zona };
        self.lugar = ((t.left + t.right - w as i32) / 2, (t.top + t.bottom - h as i32) / 2);
    }

    /// Cambió la configuración o la pantalla.
    pub fn rehacer(&mut self, a: &Ajustes, m: &Monitor) {
        let e = escala(a, m);
        if e != self.escala {
            self.escala = e;
            self.lienzo = None;
            self.centrar(m);
        }
        let (w, h) = self.medidas();
        let z = m.zona;
        // La pantalla se achicó: que no quede afuera.
        if self.lleva.is_none() && (self.lugar.0 > z.right - 60 || self.lugar.1 > z.bottom - 60 || self.lugar.0 + (w as i32) < z.left + 60 || self.lugar.1 + (h as i32) < z.top + 60) {
            self.centrar(m);
        }
        (self.vidrio, self.huella) = (None, None);
        self.leer = Instant::now();
        self.espera = RAPIDO;
        self.sucio = true;
    }

    /// Cambia los datos, y mueve los interruptores que hayan cambiado.
    pub fn cambiar(&mut self, f: impl FnOnce(&mut Datos)) {
        use Cambia::*;
        let todos = |d: &Datos| -> Vec<(Cambia, bool)> {
            [Vidrio, PiezaIsla, PiezaVolumen, PiezaBrillo, PiezaBarra, HoraViaja, Arranque, SinBarraWindows, Selector, Panorama, MenuEscritorio, Avisos, Responder, Trabajando, Limite, Versiones].into_iter()
                .chain((0..d.paginas.len()).map(Pagina)).map(|c| (c, d.prendido(c))).collect()
        };
        let antes = todos(&self.datos);
        f(&mut self.datos);
        let luego = todos(&self.datos);
        if antes.len() == luego.len() && self.en_pantalla {
            for ((c, a), (_, b)) in antes.into_iter().zip(luego) {
                if a != b {
                    let i = self.perillas.iter().position(|p| p.0 == c).unwrap_or_else(|| {
                        self.perillas.push((c, Paso::quieto(a as u8 as f32)));
                        self.perillas.len() - 1
                    });
                    self.perillas[i].1.ir(b as u8 as f32, PERILLA, salida);
                }
            }
        }
        self.sucio = true;
    }

    // --- Mouse ---

    /// Un punto de la ventana en píxeles, en px de diseño.
    pub fn adentro(&self, x: i32, y: i32) -> (f32, f32) {
        (x as f32 / self.escala, y as f32 / self.escala)
    }
    pub fn que_hay(&self, x: f32, y: f32) -> Option<Toca> {
        self.zonas.iter().rev().find(|(c, _)| c.tiene(x, y)).map(|z| z.1)
    }

    pub fn mirar(&mut self, p: POINT, encima: bool) {
        let (x, y) = self.adentro(p.x - self.lugar.0, p.y - self.lugar.1);
        let sobre = if self.lleva.is_some() || !encima { None } else if self.apretado.is_some() { self.apretado } else { self.que_hay(x, y) };
        if sobre != self.sobre {
            self.sobre = sobre;
            self.sucio = true;
        }
        if self.salto.is_some_and(|t| t.elapsed() >= SALTA) {
            self.salto = None;
            self.sucio = true;
        }
        if self.datos.foco.is_some() {
            let cursor = self.tecleo.elapsed().as_millis() / CURSOR % 2 == 0;
            if cursor != self.datos.cursor {
                self.datos.cursor = cursor;
                self.sucio = true;
            }
        }
    }

    // --- Dibujar ---

    /// None: quieta. Si no, cuánto falta para el próximo cuadro.
    pub fn falta(&self) -> Option<Duration> {
        if self.sucio || !self.perillas.is_empty() {
            return Some(Duration::ZERO);
        }
        // Todo se dibuja de nuevo: solo si la mascota se movió.
        (self.datos.seccion == Seccion::Acerca).then(|| if self.postura == Some(postura(self.salto.is_some(), self.tiempo())) { SUAVE } else { Duration::ZERO })
    }

    /// Desde que se abrió, o desde que salta.
    fn tiempo(&self) -> u128 {
        self.salto.unwrap_or(self.nacio).elapsed().as_millis()
    }

    pub fn cuadro(&mut self, d: &Dibujante, a: &Ajustes) {
        self.pintar(d, a);
        self.mostrar();
    }

    pub fn mostrar(&mut self) {
        let Some(l) = &self.lienzo else { return };
        l.mostrar(self.ventana, self.lugar.0, self.lugar.1, 0, l.ancho as i32);
        if !self.en_pantalla {
            self.en_pantalla = true;
            unsafe {
                let _ = ShowWindow(self.ventana, SW_SHOWNOACTIVATE);
            }
            self.acciones.push(Accion::Enfocar);
        }
    }

    fn pintar(&mut self, d: &Dibujante, a: &Ajustes) {
        let (e, (w, h)) = (self.escala, self.medidas());
        self.sucio = false;
        self.datos.ms = self.tiempo();
        self.datos.salta = self.salto.is_some();
        self.postura = Some(postura(self.datos.salta, self.datos.ms));
        self.datos.mueve = self.perillas.iter().map(|p| (p.0, p.1.valor(salida))).collect();
        self.perillas.retain(|p| p.1.anda());
        if let Some((c, x, elige)) = self.mide_en.take() {
            self.llevar_cursor(d, c, x, elige);
        }
        let paleta = Paleta::nueva(a.ambiente(), self.imagen.is_some(), a.acento());
        if !self.lienzo.as_ref().is_some_and(|l| (l.ancho, l.alto) == (w, h)) {
            self.vidrio = None;
            self.lienzo = Lienzo::nuevo(w, h).ok();
        }
        if self.vidrio.is_none()
            && let Some(img) = &self.imagen
        {
            let zona = (w as f32 / e, h as f32 / e);
            let detras = vidrio::detras_en(img, zona, &Corte { x: 0.0, y: 0.0, ancla: (zona.0 / 2.0, zona.1 / 2.0) }, w, h, e, a.ambiente());
            let mut v = vec![0; w * h];
            Pildora { x: 0.0, y: 0.0, w: w as f32, h: h as f32, radio: RADIO * e, escala: e, oscuro: a.oscuro }.pintar(&detras, &mut v, w);
            self.vidrio = Some(v);
        }
        let Some(mut lienzo) = self.lienzo.take() else { return };
        match &self.vidrio {
            Some(v) => lienzo.pixeles().copy_from_slice(v),
            None => lienzo.pixeles().fill(0),
        }
        let mut anotado = None;
        let _ = d.pintar_encima(&mut lienzo, e, |d| {
            if self.vidrio.is_none() {
                let c = Caja { x: 0.0, y: 0.0, w: ANCHO, h: ALTO };
                d.redondeado(&c, RADIO, crate::vistas::borde::panel(a.ambiente()));
                d.canto(&c, RADIO, 1.0, &[(0.0, paleta.borde), (1.0, paleta.borde)]);
            }
            let mut p = Pluma::nueva(d, paleta, self.sobre, e);
            p.enfocado = self.enfocado;
            ajustes::dibujar(&mut p, &self.datos);
            anotado = Some((p.zonas, p.listas, p.cuadros, p.todas));
        });
        self.lienzo = Some(lienzo);
        if let Some(a) = anotado {
            (self.zonas, self.listas, self.cuadros, self.todas) = a;
        }
        // Al cambiar algo, la sección pudo quedar más corta.
        if let Some(l) = self.listas.iter().find(|l| l.1 == Lista::Ajustes)
            && self.datos.baja > l.2
        {
            self.datos.baja = l.2;
        }
    }

    fn llevar_cursor(&mut self, d: &Dibujante, cual: Cuadro, x: f32, elige: bool) {
        let Some((c, _, corre)) = self.cuadros.iter().find(|c| c.1 == cual) else { return };
        let campo = self.datos.campos.get_mut(&cual).expect("está");
        let i = letra_en(d, cual, campo, x - c.x + corre);
        campo.ir(i, elige);
    }

    // --- Vidrio ---

    pub fn refrescar(&mut self, a: &Ajustes, m: &Monitor, lector: &mut Option<Lector>, fuera: &mut [HWND]) {
        if Instant::now() < self.leer {
            return;
        }
        let (w, h) = self.medidas();
        // De a 3 píxeles por punto, y sin salirse de la pantalla.
        let (w, h) = (w as i32 / 3 * 3, h as i32 / 3 * 3);
        let z = m.zona;
        let (x, y) = (self.lugar.0.min(z.right - w).max(z.left), self.lugar.1.min(z.bottom - h).max(z.top));
        let cabe = w <= z.right - z.left && h <= z.bottom - z.top;
        let lectura = match lupa(m, lector) {
            Some(l) if a.config.vidrio && cabe => l.leer_mosaico(x, y, w, h, fuera, &mut self.huella),
            _ => Lectura::Nada,
        };
        match lectura {
            Lectura::Nueva(img) => {
                self.imagen = Some(img);
                self.vidrio = None;
                self.fallos = 0;
                // Es una ventana grande: si atrás no para de moverse (un video), basta con menos.
                self.seguidas += 1;
                self.espera = if self.seguidas > 3 { SEGUIDO } else { RAPIDO };
                self.sucio = true;
            }
            Lectura::Igual => {
                self.seguidas = 0;
                self.espera = self.espera.mul_f32(1.5).min(LENTO);
            }
            Lectura::Nada => {
                self.fallos += 1;
                self.espera = LENTO * 2;
                self.huella = None;
                if (self.fallos >= 3 || !a.config.vidrio) && self.imagen.is_some() {
                    (self.imagen, self.vidrio) = (None, None);
                    self.sucio = true;
                }
            }
        }
        self.leer = Instant::now() + self.espera;
    }

    /// Se movió: lo de atrás es otra cosa.
    pub fn mover(&mut self, x: i32, y: i32) {
        self.lugar = (x, y);
        self.leer = self.leer.min(Instant::now() + ms(60));
        (self.espera, self.seguidas) = (RAPIDO, 0);
        self.mostrar();
    }

    #[cfg(feature = "pruebas")]
    pub fn foto(&mut self, d: &Dibujante, a: &Ajustes, img: Option<Imagen>) -> (usize, Vec<u32>) {
        self.imagen = img;
        self.vidrio = None;
        self.pintar(d, a);
        let l = self.lienzo.as_mut().unwrap();
        (l.ancho, l.pixeles().to_vec())
    }
}

impl Drop for VentanaAjustes {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.ventana) };
    }
}

/// ¿Está en la parte que se desliza?
pub fn en_la_seccion(t: &Toca) -> bool {
    !matches!(t, Toca::Ajuste(EnAjustes::Ir(_) | EnAjustes::Salir | EnAjustes::Cerrar))
}
