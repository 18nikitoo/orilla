//! La hora de camino entre la isla y la barra: una píldora suelta que cambia de forma.
use super::pieza::Monitor;
use crate::modelos::curva::cubica;
use crate::modelos::medidas::Caja;
use crate::servicios::ajustes::Ajustes;
use crate::vistas::barra::Hora;
use crate::vistas::isla::CHICA_W;
use crate::vistas::lienzo::{Dibujante, Lienzo};
use crate::vistas::paleta::Paleta;
use crate::vistas::viajero::{ALTO, Vuelo, dibujar};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::*;

const BAJA: Duration = Duration::from_millis(680);
const SUBE: Duration = Duration::from_millis(640);

/// En qué momento, dónde, el radio de arriba y el de abajo, y cómo sigue hasta el próximo.
struct Cuadro(f32, Caja, f32, f32, [f32; 4]);

pub struct Viajero {
    pub ventana: HWND,
    viaje: Option<(bool, Instant, [Cuadro; 4])>,
    lienzo: Option<Lienzo>,
    a_la_vista: bool,
}

fn camino(baja: bool, barra: Caja) -> [Cuadro; 4] {
    const NADA: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
    const VA_Y_VIENE: [f32; 4] = [0.42, 0.0, 0.58, 1.0];
    let isla = Caja { x: -CHICA_W / 2.0, y: 0.0, w: CHICA_W, h: 36.0 };
    let suelta = |y| Caja { x: -78.0, y, w: 156.0, h: 42.0 };
    let pasada = Caja { y: barra.y + 5.0, ..barra };
    // Se despega, cae cada vez más rápido y se acomoda al llegar. Al subir, al revés.
    if baja {
        [Cuadro(0.0, isla, 0.0, 18.0, [0.3, 0.0, 0.6, 1.0]), Cuadro(0.22, suelta(24.0), 21.0, 21.0, [0.5, 0.0, 0.8, 0.55]), Cuadro(0.8, pasada, 21.0, 21.0, [0.0, 0.0, 0.58, 1.0]), Cuadro(1.0, barra, 21.0, 21.0, NADA)]
    } else {
        [Cuadro(0.0, barra, 21.0, 21.0, VA_Y_VIENE), Cuadro(0.15, pasada, 21.0, 21.0, [0.3, 0.1, 0.3, 1.0]), Cuadro(0.8, suelta(16.0), 21.0, 21.0, VA_Y_VIENE), Cuadro(1.0, isla, 0.0, 18.0, NADA)]
    }
}

/// Dónde va en ese momento: caja, radio de arriba y de abajo.
fn donde(c: &[Cuadro; 4], t: f32) -> (Caja, f32, f32) {
    let i = (0..3).rfind(|i| t >= c[*i].0).unwrap_or(0);
    let (a, b) = (&c[i], &c[i + 1]);
    let k = cubica(a.4, (t - a.0) / (b.0 - a.0));
    let v = |x: f32, y: f32| x + (y - x) * k;
    (Caja { x: v(a.1.x, b.1.x), y: v(a.1.y, b.1.y), w: v(a.1.w, b.1.w), h: v(a.1.h, b.1.h) }, v(a.2, b.2), v(a.3, b.3))
}

impl Viajero {
    pub fn nuevo(ventana: HWND) -> Viajero {
        Viajero { ventana, viaje: None, lienzo: None, a_la_vista: false }
    }
    pub fn anda(&self) -> bool {
        self.viaje.is_some()
    }
    /// barra: su lugar abajo, en px de diseño desde el centro de arriba de la pantalla.
    pub fn partir(&mut self, baja: bool, barra: Caja) {
        self.viaje = Some((baja, Instant::now(), camino(baja, barra)));
    }
    pub fn esconder(&mut self) {
        self.viaje = None;
        self.lienzo = None;
        if std::mem::take(&mut self.a_la_vista) {
            let _ = unsafe { ShowWindow(self.ventana, SW_HIDE) };
        }
    }

    /// false: ya llegó.
    pub fn cuadro(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor, hora: &Hora) -> bool {
        let Some((baja, desde, c)) = &self.viaje else { return false };
        let t = desde.elapsed().as_secs_f32() / if *baja { BAJA } else { SUBE }.as_secs_f32();
        if t >= 1.0 {
            return false;
        }
        let e = m.escala;
        let (caja, arriba, abajo) = donde(c, t);
        let ancho = c.iter().map(|c| c.1.w).fold(CHICA_W, f32::max);
        let (w, h) = (((ancho * e).ceil() as usize + 5) & !1, (ALTO * e).ceil() as usize + 4);
        if !self.lienzo.as_ref().is_some_and(|l| (l.ancho, l.alto) == (w, h)) {
            self.lienzo = Lienzo::nuevo(w, h).ok();
        }
        let Some(l) = &mut self.lienzo else { return false };
        // La ventana va en píxeles enteros; lo que sobra se corre adentro.
        let (x, y) = ((m.zona.left + m.zona.right) as f32 / 2.0 + caja.x * e, m.zona.top as f32 + caja.y * e);
        let (px, py) = (x.floor(), y.floor());
        let vuelo = Vuelo { caja: Caja { x: (x - px) / e, y: (y - py) / e, ..caja }, arriba, abajo, t, baja: *baja, hora };
        let paleta = Paleta::nueva(a.oscuro, false, a.config.acento);
        if d.pintar(l, e, |d| dibujar(d, &paleta, a.oscuro, &vuelo)).is_err() {
            return false;
        }
        l.mostrar(self.ventana, px as i32, py as i32, 0, w as i32);
        if !std::mem::replace(&mut self.a_la_vista, true) {
            unsafe {
                let _ = ShowWindow(self.ventana, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(self.ventana, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
        true
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn sale_de_una_y_llega_a_la_otra() {
        let barra = Caja { x: 200.0, y: 640.0, w: 120.0, h: 42.0 };
        for baja in [true, false] {
            let c = camino(baja, barra);
            let (sale, llega) = (donde(&c, 0.0), donde(&c, 0.9999));
            let (de, a) = if baja { (0.0, 640.0) } else { (640.0, 0.0) };
            assert!((sale.0.y - de).abs() < 0.1 && (llega.0.y - a).abs() < 0.5, "{baja}");
            // Nunca salta de un cuadro a otro.
            let ys: Vec<f32> = (0..200).map(|i| donde(&c, i as f32 / 200.0).0.y).collect();
            assert!(ys.windows(2).all(|p| (p[1] - p[0]).abs() < 40.0));
        }
    }
}
