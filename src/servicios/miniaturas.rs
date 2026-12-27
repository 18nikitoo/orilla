//! Miniaturas de las ventanas abiertas, para Alt + Tab y Windows + Tab. Solo viven en memoria: no se guardan
//! en disco ni salen del equipo.
use super::imagenes::{Icono, Placa};
use super::novedades::{Buzon, Novedad};
use super::ventanas::manejador;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsHungAppWindow, IsIconic};
use crate::vistas::lienzo::Lienzo;

const HILOS: usize = 3;
const COMPLETA: PRINT_WINDOW_FLAGS = PRINT_WINDOW_FLAGS(2); // con lo que dibuja la tarjeta gráfica

static TANDA: AtomicU32 = AtomicU32::new(0);
static EN_CURSO: Mutex<Vec<isize>> = Mutex::new(Vec::new()); // una app trabada no se vuelve a pedir

/// Las que faltan ya no interesan.
pub fn olvidar() {
    TANDA.fetch_add(1, Ordering::AcqRel);
}

/// Llegan de a una. medida: lo que tienen que cubrir, en píxeles.
pub fn pedir(ventanas: Vec<isize>, medida: (usize, usize), buzon: &Buzon) {
    let mia = TANDA.fetch_add(1, Ordering::AcqRel) + 1;
    let hilos = HILOS.min(ventanas.len());
    let faltan = Arc::new(Mutex::new(ventanas.into_iter()));
    for _ in 0..hilos {
        let (faltan, buzon) = (faltan.clone(), buzon.clone());
        super::novedades::aparte(move || {
            while mia == TANDA.load(Ordering::Acquire) {
                let Some(h) = faltan.lock().ok().and_then(|mut f| f.next()) else { return };
                if !EN_CURSO.lock().is_ok_and(|mut e| { let libre = !e.contains(&h); if libre { e.push(h) } libre }) {
                    continue;
                }
                let foto = sacar(h, medida);
                if let Ok(mut e) = EN_CURSO.lock() {
                    e.retain(|x| *x != h);
                }
                if let Some(f) = foto {
                    buzon.mandar(Novedad::Miniatura(h, f));
                }
            }
        });
    }
}

/// None si no se deja leer: queda el ícono.
fn sacar(id: isize, (ancho, alto): (usize, usize)) -> Option<Icono> {
    let h = manejador(id);
    unsafe {
        let mut r = RECT::default();
        if IsIconic(h).as_bool() || IsHungAppWindow(h).as_bool() || GetWindowRect(h, &mut r).is_err() {
            return None;
        }
        let (w, a) = (r.right - r.left, r.bottom - r.top);
        if !(1..=16000).contains(&w) || !(1..=16000).contains(&a) {
            return None;
        }
        // Sin el borde invisible que Windows deja alrededor.
        let mut v = RECT::default();
        let mut ve = [0.0, 0.0, w as f32, a as f32];
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut v as *mut RECT as _, size_of::<RECT>() as u32).is_ok() {
            ve = [(v.left - r.left).max(0) as f32, (v.top - r.top).max(0) as f32, (v.right - r.left).min(w) as f32, (v.bottom - r.top).min(a) as f32];
        }
        // Las apps antiguas se dibujan chicas y Windows las agranda: acá llegan sin agrandar.
        let (mut dx, mut dy) = (0, 0);
        let suya = GetDpiForWindow(h);
        if GetDpiForMonitor(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), MDT_EFFECTIVE_DPI, &mut dx, &mut dy).is_ok() && suya != dx && dx > 0 {
            let f = suya as f32 / dx as f32;
            ve = [(ve[0] * f).ceil(), (ve[1] * f).ceil(), (ve[2] * f).floor(), (ve[3] * f).floor()];
        }
        let (vw, va) = (ve[2] - ve[0], ve[3] - ve[1]);
        if vw < 1.0 || va < 1.0 {
            return None;
        }
        let mut completa = Lienzo::nuevo(w as usize, a as usize).ok()?;
        PrintWindow(h, completa.dc(), COMPLETA).as_bool().then_some(())?;
        let escala = (ancho as f32 / vw).max(alto as f32 / va).min(1.0);
        let (nw, na) = (((vw * escala) as usize).max(1), ((va * escala) as usize).max(1));
        let puntos = achicar(completa.pixeles(), w as usize, ve, nw, na);
        // Todo negro: la app no se deja leer.
        puntos.iter().any(|p| p & 0xF8F8F8 != 0).then_some(Icono { ancho: nw as u32, alto: na as u32, puntos, placa: Placa::No })
    }
}

/// La misma, más chica: lo justo para cubrir esa medida.
pub fn reducida(i: &Icono, (ancho, alto): (usize, usize)) -> Icono {
    let (w, h) = (i.ancho as f32, i.alto as f32);
    let escala = (ancho as f32 / w).max(alto as f32 / h).min(1.0);
    let (nw, na) = (((w * escala) as usize).max(1), ((h * escala) as usize).max(1));
    Icono { ancho: nw as u32, alto: na as u32, puntos: achicar(&i.puntos, i.ancho as usize, [0.0, 0.0, w, h], nw, na), placa: Placa::No }
}

/// Cada punto es el promedio de lo que cubre. zona: izquierda, arriba, derecha y abajo.
fn achicar(origen: &[u32], ancho: usize, zona: [f32; 4], w: usize, h: usize) -> Vec<u32> {
    let alto = origen.len() / ancho;
    // Para cada punto: desde qué píxel, y cuánto pesa cada uno.
    let tramos = |desde: f32, hasta: f32, n: usize, tope: usize| -> Vec<(usize, Vec<f32>)> {
        let paso = (hasta - desde) / n as f32;
        (0..n).map(|i| {
            let (a, b) = (desde + i as f32 * paso, desde + (i + 1) as f32 * paso);
            let p = (a as usize).min(tope - 1);
            let u = (b.ceil() as usize).clamp(p + 1, tope);
            (p, (p..u).map(|k| ((k + 1) as f32).min(b) - (k as f32).max(a)).map(|v| v.max(0.0) / paso).collect())
        }).collect()
    };
    let (columnas, filas) = (tramos(zona[0], zona[2], w, ancho), tramos(zona[1], zona[3], h, alto));
    let mut salida = Vec::with_capacity(w * h);
    let mut suma = vec![[0.0f32; 3]; w];
    for (y0, pesos) in &filas {
        suma.fill([0.0; 3]);
        for (fila, peso) in origen[y0 * ancho..].chunks_exact(ancho).zip(pesos) {
            for (s, (x0, px)) in suma.iter_mut().zip(&columnas) {
                for (p, q) in fila[*x0..].iter().zip(px) {
                    let k = peso * q;
                    s[0] += ((p >> 16) & 255) as f32 * k;
                    s[1] += ((p >> 8) & 255) as f32 * k;
                    s[2] += (p & 255) as f32 * k;
                }
            }
        }
        salida.extend(suma.iter().map(|s| s.iter().fold(255u32, |v, c| v << 8 | (c + 0.5).min(255.0) as u32)));
    }
    salida
}

#[cfg(test)]
mod pruebas {
    use super::achicar;

    #[test]
    fn promedia_lo_que_cubre_cada_punto() {
        // 4 x 2: mitad negra y mitad blanca.
        let o = [0u32, 0, 0xFFFFFF, 0xFFFFFF, 0, 0, 0xFFFFFF, 0xFFFFFF];
        assert_eq!(achicar(&o, 4, [0.0, 0.0, 4.0, 2.0], 2, 1), [0xFF000000, 0xFFFFFFFF]);
        assert_eq!(achicar(&o, 4, [1.0, 0.0, 3.0, 2.0], 1, 1), [0xFF808080]);
        assert_eq!(achicar(&o, 4, [0.0, 0.0, 4.0, 2.0], 4, 2).iter().map(|p| p & 0xFFFFFF).collect::<Vec<_>>(), o);
    }
}
