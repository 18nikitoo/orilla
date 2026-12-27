//! Lee un trozo de pantalla SIN las ventanas de Orilla, para el efecto vidrio.
//! Usa la ampliación de Windows, que permite excluir ventanas. La imagen se achica
//! al leerla, no se guarda en disco ni sale del equipo.
use std::cell::RefCell;
use windows::Win32::Foundation::{HWND, RECT};
use crate::vistas::lienzo::Lienzo;
use windows::Win32::Graphics::Gdi::{BitBlt, GetDC, HRGN, ReleaseDC, SRCCOPY};
use windows::Win32::UI::Magnification::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, w};

const REDUCCION: usize = 3;

/// Imagen chica en rojo, verde y azul, de 0 a 255.
#[derive(Default, Clone)]
pub struct Imagen {
    pub ancho: usize,
    pub alto: usize,
    pub puntos: Vec<[f32; 3]>,
}

impl Imagen {
    /// datos: filas de píxeles BGRA. Cada punto es el promedio de 3 x 3 píxeles.
    pub fn achicada(datos: &[u8], ancho: usize, alto: usize, paso: usize) -> Imagen {
        let (w, h) = ((ancho / REDUCCION).max(1), (alto / REDUCCION).max(1));
        let mut puntos = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let (mut suma, mut n) = ([0u32; 3], 0u32);
                for fila in datos.chunks_exact(paso).take(alto).skip(y * REDUCCION).take(REDUCCION) {
                    for p in fila[..ancho * 4].as_chunks::<4>().0.iter().skip(x * REDUCCION).take(REDUCCION) {
                        for c in 0..3 {
                            suma[c] += p[2 - c] as u32;
                        }
                        n += 1;
                    }
                }
                puntos.push(suma.map(|s| s as f32 / n.max(1) as f32));
            }
        }
        Imagen { ancho: w, alto: h, puntos }
    }

    /// Pone otra encima. x, y: su lugar, en píxeles de la pantalla.
    pub fn poner(&mut self, otra: &Imagen, x: i32, y: i32) {
        let r = REDUCCION as i32;
        let (x, y) = (x.div_euclid(r), y.div_euclid(r));
        let (desde, hasta) = (x.max(0), (x + otra.ancho as i32).min(self.ancho as i32));
        if desde >= hasta {
            return;
        }
        for j in y.max(0)..(y + otra.alto as i32).min(self.alto as i32) {
            let (a, b) = (j as usize * self.ancho, (j - y) as usize * otra.ancho);
            let origen = &otra.puntos[b + (desde - x) as usize..b + (hasta - x) as usize];
            self.puntos[a + desde as usize..a + hasta as usize].copy_from_slice(origen);
        }
    }

    fn huella(&self) -> u64 {
        self.puntos.iter().flatten().fold(14695981039346656037, |h, v| (h ^ v.to_bits() as u64).wrapping_mul(1099511628211))
    }

    /// Tonos del 10 % más oscuro y del 10 % más claro, de 0 a 1.
    pub fn tonos(&self) -> (f32, f32) {
        let mut cuenta = [0usize; 256];
        for [r, g, b] in &self.puntos {
            cuenta[((b * 29.0 + g * 150.0 + r * 77.0) / 256.0) as usize & 255] += 1;
        }
        let corte = |parte: f32| {
            let mut suma = 0;
            cuenta.iter().position(|n| { suma += n; suma as f32 >= self.puntos.len() as f32 * parte }).unwrap_or(255) as f32 / 255.0
        };
        (corte(0.1), corte(0.9))
    }
}

/// Una copia de esa parte de la pantalla, con todo lo que haya encima, ya achicada.
pub fn copiar(x: i32, y: i32, ancho: i32, alto: i32) -> Option<Imagen> {
    let mut l = Lienzo::nuevo(ancho as usize, alto as usize).ok()?;
    unsafe {
        let pantalla = GetDC(None);
        let hecho = BitBlt(l.dc(), 0, 0, ancho, alto, Some(pantalla), x, y, SRCCOPY);
        ReleaseDC(None, pantalla);
        hecho.ok()?;
    }
    let puntos = l.pixeles();
    let datos = unsafe { std::slice::from_raw_parts(puntos.as_ptr() as *const u8, puntos.len() * 4) };
    Some(Imagen::achicada(datos, ancho as usize, alto as usize, ancho as usize * 4))
}

thread_local! {
    static LEIDA: RefCell<Option<Imagen>> = const { RefCell::new(None) };
    static LUPA: bool = unsafe { MagInitialize() }.as_bool(); // una vez, para todos los lectores
}

unsafe extern "system" fn recibir(_: HWND, datos: *mut core::ffi::c_void, c: MAGIMAGEHEADER, _: *mut core::ffi::c_void, _: MAGIMAGEHEADER, _: RECT, _: RECT, _: HRGN) -> BOOL {
    let (ancho, alto, paso) = (c.width as usize, c.height as usize, c.stride as usize);
    if !datos.is_null() && ancho > 0 && paso >= ancho * 4 && c.cbSize >= paso * alto {
        let bytes = unsafe { std::slice::from_raw_parts(datos as *const u8, paso * alto) };
        LEIDA.set(Some(Imagen::achicada(bytes, ancho, alto, paso)));
    }
    true.into()
}

pub enum Lectura {
    Nueva(Imagen),
    Igual,
    Nada,
}

/// Una lupa del tamaño exacto de lo que se lee. Nunca se redimensiona, porque hace
/// caer el programa: si cambia el tamaño de las piezas se crea otra.
pub struct Lector {
    madre: HWND,
    lupa: HWND,
    ancho: i32,
    alto: i32,
}

impl Lector {
    pub fn nuevo(ancho: i32, alto: i32) -> Option<Lector> {
        unsafe {
            if !LUPA.with(|l| *l) {
                return None;
            }
            // Ventana anfitriona: nunca se muestra.
            let madre = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("Static"), w!("OrillaVidrio"), WS_POPUP, 0, 0, 10, 10, None, None, None, None).ok()?;
            let lupa = CreateWindowExW(WINDOW_EX_STYLE(0), WC_MAGNIFIER, w!("OrillaVidrio"), WS_CHILD | WS_VISIBLE, 0, 0, ancho, alto, Some(madre), None, None, None).ok()?;
            MagSetImageScalingCallback(lupa, Some(recibir)).as_bool().then_some(Lector { madre, lupa, ancho, alto })
        }
    }

    pub fn mide(&self, ancho: i32, alto: i32) -> bool {
        (self.ancho, self.alto) == (ancho, alto)
    }

    /// huella: la de la última imagen que se usó.
    pub fn leer(&self, x: i32, y: i32, fuera: &mut [HWND], huella: &mut Option<u64>) -> Lectura {
        self.leer_tramos(x, y, 1, fuera, huella)
    }

    /// Varios tramos seguidos hacia abajo, como una sola imagen. Una lupa del alto de
    /// todos ocuparía decenas de MB que Windows no devuelve.
    pub fn leer_tramos(&self, x: i32, y: i32, tramos: i32, fuera: &mut [HWND], huella: &mut Option<u64>) -> Lectura {
        let mut imagen = Imagen::default();
        for i in 0..tramos {
            LEIDA.set(None);
            let y = y + i * self.alto;
            unsafe {
                let _ = MagSetWindowFilterList(self.lupa, MW_FILTERMODE_EXCLUDE, fuera.len() as i32, fuera.as_mut_ptr());
                let _ = MagSetWindowSource(self.lupa, RECT { left: x, top: y, right: x + self.ancho, bottom: y + self.alto });
            }
            let Some(tramo) = LEIDA.take() else { return Lectura::Nada };
            imagen.ancho = tramo.ancho;
            imagen.alto += tramo.alto;
            imagen.puntos.extend(tramo.puntos);
        }
        let nueva = Some(imagen.huella());
        if *huella == nueva {
            return Lectura::Igual;
        }
        *huella = nueva;
        Lectura::Nueva(imagen)
    }
}

impl Lector {
    /// Una zona más grande que la lupa, juntando varias lecturas. Se achica a 3 x 3 por punto.
    pub fn leer_mosaico(&self, x: i32, y: i32, ancho: i32, alto: i32, fuera: &mut [HWND], huella: &mut Option<u64>) -> Lectura {
        let r = REDUCCION as i32;
        let (w, h) = ((ancho / r) as usize, (alto / r) as usize);
        let mut imagen = Imagen { ancho: w, alto: h, puntos: vec![[0.0; 3]; w * h] };
        // La última de cada fila se corre hacia atrás, para no salirse.
        let partes = |total: i32, una: i32| (0..(total + una - 1) / una).map(move |i| (i * una).min((total - una).max(0)) / r * r).collect::<Vec<_>>();
        for oy in partes(alto, self.alto) {
            for ox in partes(ancho, self.ancho) {
                let Lectura::Nueva(t) = self.leer(x + ox, y + oy, fuera, &mut None) else { return Lectura::Nada };
                let (px, py) = ((ox / r) as usize, (oy / r) as usize);
                let n = t.ancho.min(w - px);
                for (fila, origen) in t.puntos.chunks_exact(t.ancho).enumerate().take(h - py) {
                    let k = (py + fila) * w + px;
                    imagen.puntos[k..k + n].copy_from_slice(&origen[..n]);
                }
            }
        }
        let nueva = Some(imagen.huella());
        if *huella == nueva {
            return Lectura::Igual;
        }
        *huella = nueva;
        Lectura::Nueva(imagen)
    }
}

#[cfg(test)]
mod pruebas {
    use super::Imagen;

    #[test]
    fn una_encima_de_otra() {
        let lisa = |ancho, alto, v| Imagen { ancho, alto, puntos: vec![[v; 3]; ancho * alto] };
        let mut a = lisa(4, 3, 0.0);
        a.poner(&lisa(2, 2, 1.0), 9, 6); // se sale por la derecha y por abajo
        a.poner(&lisa(2, 2, 2.0), -3, -3);
        a.poner(&lisa(2, 2, 9.0), 12, 0);
        assert_eq!(a.puntos.iter().map(|p| p[0]).collect::<Vec<_>>(), [2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
    }
}

impl Drop for Lector {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.madre);
        }
    }
}
