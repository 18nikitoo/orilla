//! Alt + Tab: ocupa el lugar de la isla y se abre hacia los lados. Nunca toma el teclado.
//! Cerrado no guarda nada más que las últimas miniaturas.
use super::pieza::Monitor;
use crate::modelos::config::Color;
use crate::modelos::curva::{Paso, salida};
use crate::modelos::medidas::Caja;
use crate::modelos::selector::{lugar, medidas, rejilla, saltar};
use crate::servicios::ajustes::Ajustes;
use crate::servicios::pantalla::{Imagen, copiar};
use crate::vistas::borde::panel;
use crate::vistas::isla::CHICA_W;
use crate::vistas::lienzo::{Dibujante, Foto, Lienzo};
use crate::vistas::paleta::Paleta;
use crate::vistas::pluma::Pluma;
use crate::vistas::selector::{Datos, Tarjeta, dibujar};
use crate::vistas::vidrio::{self, Borde, Colgante, Detras};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::*;

const ABRE: Duration = Duration::from_millis(220);
const CIERRA: Duration = Duration::from_millis(160);
const CHICA_H: f32 = 36.0;
const UNION: f32 = 18.0;

pub struct Selector {
    pub ventana: HWND,
    pub datos: Datos,
    pub sucio: bool,
    pub sobre: Option<usize>,
    /// Última miniatura de cada ventana, para mostrarla mientras llega la nueva.
    fotos: HashMap<isize, (Foto, f32, f32)>,
    filas: usize,
    visible: bool,
    en_pantalla: bool,
    abre: Paso, // 0 como la isla chica, 1 abierto
    cambio: Instant,
    lienzo: Option<Lienzo>,
    imagen: Option<(Imagen, f32, f32)>,
    detras: Option<Detras>,
    /// El vidrio ya abierto del todo: no cambia mientras no cambie lo de atrás.
    vidrio: Option<Vec<u32>>,
}

fn ancho_pantalla(m: &Monitor) -> f32 {
    (m.zona.right - m.zona.left) as f32 / m.escala
}

impl Selector {
    pub fn nuevo(ventana: HWND) -> Selector {
        Selector {
            ventana, datos: Datos::default(), sucio: false, sobre: None, fotos: HashMap::new(), filas: 1, visible: false, en_pantalla: false, abre: Paso::quieto(0.0), cambio: Instant::now(),
            lienzo: None, imagen: None, detras: None, vidrio: None,
        }
    }

    pub fn visible(&self) -> bool {
        self.visible
    }

    /// Aparece con la forma de la isla y desde ahí crece.
    pub fn abrir(&mut self, tarjetas: Vec<Tarjeta>, indice: usize, hora: String, m: &Monitor) {
        self.fotos.retain(|h, _| tarjetas.iter().any(|t| t.id == *h));
        let (columnas, filas) = rejilla(tarjetas.len(), ancho_pantalla(m));
        self.filas = filas;
        self.datos = Datos { tarjetas, indice, columnas, salta: saltar(0, indice, columnas, filas), hora };
        for t in &mut self.datos.tarjetas {
            t.foto = self.fotos.get(&t.id).cloned();
        }
        self.soltar_dibujo();
        self.visible = true;
        self.cambio = Instant::now();
        self.abre = Paso::quieto(0.0);
        self.abre.ir(1.0, ABRE, salida);
        self.sucio = true;
    }

    pub fn cerrar(&mut self) {
        if self.visible {
            self.visible = false;
            self.cambio = Instant::now();
            self.abre.ir(0.0, CIERRA, salida);
        }
    }

    pub fn elegir(&mut self, indice: usize) {
        self.datos.indice = indice;
        self.datos.salta = saltar(self.datos.salta, indice, self.datos.columnas, self.filas);
        self.sucio = true;
    }

    pub fn poner_foto(&mut self, id: isize, f: Foto, w: f32, h: f32) {
        if let Some(t) = self.datos.tarjetas.iter_mut().find(|t| t.id == id) {
            t.foto = Some((f.clone(), w, h));
            self.fotos.insert(id, (f, w, h));
            self.sucio = true;
        }
    }

    /// Para mostrarla la próxima vez, mientras llega la nueva.
    pub fn guardar_foto(&mut self, id: isize, f: Foto, w: f32, h: f32) {
        self.fotos.insert(id, (f, w, h));
    }
    pub fn foto_de(&self, id: isize) -> Option<(Foto, f32, f32)> {
        self.fotos.get(&id).cloned()
    }

    pub fn rehacer(&mut self) {
        (self.lienzo, self.detras, self.vidrio) = (None, None, None);
        self.sucio = true;
    }
    fn soltar_dibujo(&mut self) {
        (self.lienzo, self.imagen, self.detras, self.vidrio) = (None, None, None, None);
    }

    // --- Mouse ---

    /// Qué tarjeta hay en ese punto de la pantalla.
    fn que_hay(&self, p: POINT, m: &Monitor) -> Option<usize> {
        let (w, h) = self.medida(m);
        let (x, y) = ((p.x - (m.zona.left + m.zona.right) / 2) as f32 / m.escala + w / 2.0, (p.y - m.zona.top) as f32 / m.escala);
        let x_ = &self.datos;
        (0..x_.tarjetas.len()).skip(x_.salta * x_.columnas).find(|i| lugar(*i, x_.columnas, x_.salta, w).tiene(x, y)).filter(|_| self.visible && y < h)
    }
    pub fn mirar(&mut self, p: POINT, m: &Monitor) {
        let sobre = self.que_hay(p, m);
        if sobre != self.sobre {
            self.sobre = sobre;
            self.sucio = true;
        }
    }

    // --- Dibujar ---

    /// El panel abierto, en px de diseño.
    fn medida(&self, m: &Monitor) -> (f32, f32) {
        medidas((self.datos.columnas, self.filas), ancho_pantalla(m))
    }

    /// None: quieto. Si no, cuánto falta para el próximo cuadro.
    pub fn falta(&self) -> Option<Duration> {
        (self.en_pantalla && !self.visible || self.visible && (self.sucio || self.anda())).then_some(Duration::ZERO)
    }
    fn anda(&self) -> bool {
        self.abre.anda() || self.cambio.elapsed() < ABRE
    }

    /// La de todo y la de lo que va adentro.
    fn opacidades(&self) -> (f32, f32) {
        let t = self.cambio.elapsed().as_secs_f32();
        if self.visible { (1.0, ((t - 0.05) / 0.16).clamp(0.0, 1.0)) } else { ((1.0 - t / 0.12).max(0.0), (1.0 - t / 0.1).max(0.0)) }
    }

    pub fn cuadro(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor) {
        if !self.visible && !self.abre.anda() {
            // Ya no se ve: se suelta lo que ocupa memoria.
            let _ = unsafe { ShowWindow(self.ventana, SW_HIDE) };
            self.en_pantalla = false;
            self.soltar_dibujo();
            self.datos.tarjetas.clear();
            return;
        }
        let (todo, adentro) = self.opacidades();
        if !self.pintar(d, a, m, adentro) {
            return;
        }
        let Some(l) = &self.lienzo else { return };
        l.mostrar_con(self.ventana, (m.zona.left + m.zona.right - l.ancho as i32) / 2, m.zona.top, (todo * 255.0) as u8);
        if !self.en_pantalla {
            self.en_pantalla = true;
            unsafe {
                let _ = ShowWindow(self.ventana, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(self.ventana, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }

    fn pintar(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor, adentro: f32) -> bool {
        self.sucio = false;
        let e = m.escala;
        let (tw, th) = self.medida(m);
        let (w, h) = ((((tw + 2.0 * UNION) * e).ceil() as usize + 5) & !1, (th * e).ceil() as usize + 1);
        if !self.lienzo.as_ref().is_some_and(|l| (l.ancho, l.alto) == (w, h)) {
            (self.lienzo, self.vidrio) = (None, None);
            self.lienzo = Lienzo::nuevo(w, h).ok();
        }
        let Some(mut lienzo) = self.lienzo.take() else { return false };
        let k = self.abre.valor(salida);
        let entre = |x: f32, y: f32| x + (y - x) * k;
        let (pw, ph, radio) = (entre(CHICA_W, tw), entre(CHICA_H, th), entre(18.0, 26.0));
        if self.detras.is_none()
            && let Some((img, zw, zh)) = &self.imagen
        {
            self.detras = Some(vidrio::detras(img, (*zw, *zh), w, h, e, a.ambiente(), true));
        }
        if let Some(v) = self.vidrio.as_ref().filter(|_| k == 1.0) {
            lienzo.pixeles().copy_from_slice(v);
        } else {
            lienzo.pixeles().fill(0);
            if let Some(t) = &self.detras {
                let r = |v: f32| (v * e).round();
                Colgante { borde: Borde::Arriba, limpia: true, medio: w as f32 / 2.0, w: r(pw), h: r(ph), radio: radio * e, union: UNION * e, escala: e, oscuro: a.oscuro }.pintar(t, lienzo.pixeles(), w);
                if k == 1.0 {
                    self.vidrio = Some(lienzo.pixeles().to_vec());
                }
            }
        }
        let paleta = Paleta::nueva(a.ambiente(), self.detras.is_some(), a.acento());
        let c = Caja { x: (w as f32 / e - pw) / 2.0, y: 0.0, w: pw, h: ph };
        let hecho = d.pintar_encima(&mut lienzo, e, |d| {
            if self.detras.is_none() {
                fondo_liso(d, &c, radio, panel(a.ambiente()));
            }
            dibujar(&Pluma::nueva(d, paleta, None, e), &self.datos, &c, self.sobre, adentro);
        });
        self.lienzo = Some(lienzo);
        hecho.is_ok()
    }

    // --- Vidrio ---

    /// Lo que hay detrás se copia una sola vez, justo antes de aparecer: dura poco, y leerlo
    /// a cada rato como en las otras piezas demoraría en salir. nuestras: lo que hay detrás de las
    /// piezas de Orilla que están a la vista, con su lugar en la pantalla.
    pub fn mirar_detras(&mut self, m: &Monitor, nuestras: &[(&Imagen, i32, i32)]) {
        let (x, y, w, h) = self.zona(m);
        if let Some(mut img) = copiar(x, y, w, h) {
            for (otra, ox, oy) in nuestras {
                img.poner(otra, ox - x, oy - y);
            }
            self.imagen = Some((img, w as f32 / m.escala, h as f32 / m.escala));
            (self.detras, self.vidrio) = (None, None);
        }
    }

    /// La parte de la pantalla que ocupa: x, y, ancho y alto en píxeles.
    fn zona(&self, m: &Monitor) -> (i32, i32, i32, i32) {
        let z = m.zona;
        let (w, h) = self.medida(m);
        let ancho = (((w + 2.0 * UNION) * m.escala).ceil() as i32).min(z.right - z.left) / 3 * 3;
        let alto = (h * m.escala / 3.0).ceil() as i32 * 3;
        ((z.left + z.right - ancho) / 2, z.top, ancho, alto)
    }

    #[cfg(feature = "pruebas")]
    pub fn cuadro_de_prueba(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor) {
        self.pintar(d, a, m, if self.abre.meta() == 1.0 { 1.0 } else { 0.5 });
    }

    /// Abierto y quieto, dibujado: (ancho, píxeles).
    #[cfg(feature = "pruebas")]
    pub fn foto(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor, avance: f32, pantalla: Option<(&[u8], usize)>) -> (usize, Vec<u32>) {
        self.abre = Paso::quieto(salida(avance));
        let (x, _, w, h) = self.zona(m);
        self.imagen = pantalla.map(|(datos, ancho)| (Imagen::achicada(&datos[x as usize * 4..], w as usize, h as usize, ancho * 4), w as f32 / m.escala, h as f32 / m.escala));
        self.pintar(d, a, m, if avance == 1.0 { 1.0 } else { ((avance * 0.22 - 0.05) / 0.16).clamp(0.0, 1.0) });
        let l = self.lienzo.as_mut().unwrap();
        (l.ancho, l.pixeles().to_vec())
    }
}

/// Sin vidrio: la misma forma, de un solo color.
fn fondo_liso(d: &Dibujante, c: &Caja, q: f32, color: Color) {
    let (l, r, b, u) = (c.x, c.x + c.w, c.h, UNION);
    let q = q.min(b - u);
    d.forma(&format!("M{} 0H{}A{u} {u} 0 0 0 {r} {u}V{}A{q} {q} 0 0 1 {} {b}H{}A{q} {q} 0 0 1 {l} {}V{u}A{u} {u} 0 0 0 {} 0Z", l - u, r + u, b - q, r - q, l + q, b - q, l - u), 0.0, 0.0, color);
}
