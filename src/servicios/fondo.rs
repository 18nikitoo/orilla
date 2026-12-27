//! El fondo de pantalla que se ve ahora, chico, para mostrarlo desenfocado detrás de
//! Windows + Tab. Solo se lee.
use super::imagenes::{Icono, de_archivo};
use super::novedades::{Buzon, Novedad, aparte};
use super::pantalla::Imagen;
use crate::vistas::vidrio::desenfocada;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::WindowsAndMessaging::{SPI_GETDESKWALLPAPER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW};

const LADO: u32 = 270;
/// Lo que la imagen se pasa de la pantalla por cada lado: así el desenfoque no aclara la orilla.
pub const SOBRA: f32 = 60.0;
const DESENFOQUE: f32 = 22.0;

/// Cambia si cambia la imagen, o la pantalla que tiene que cubrir.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Clave {
    ruta: PathBuf,
    fecha: Option<SystemTime>,
    pantalla: (u32, u32),
}

pub struct Muestra {
    pub clave: Clave,
    pub imagen: Icono,
    /// La misma, ya desenfocada.
    pub borrosa: Imagen,
}

/// None: es un color liso. pantalla: lo que mide, en px de diseño.
pub fn clave(pantalla: (f32, f32)) -> Option<Clave> {
    let mut t = [0u16; 1024];
    unsafe { SystemParametersInfoW(SPI_GETDESKWALLPAPER, t.len() as u32, Some(t.as_mut_ptr() as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) }.ok()?;
    let ruta = String::from_utf16_lossy(&t[..t.iter().position(|c| *c == 0).unwrap_or(0)]);
    if ruta.is_empty() {
        return None;
    }
    // Si la imagen original ya no está, Windows muestra una copia suya.
    let copia = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(r"Microsoft\Windows\Themes\TranscodedWallpaper");
    let ruta = [PathBuf::from(ruta), copia].into_iter().find(|r| r.is_file())?;
    let fecha = std::fs::metadata(&ruta).and_then(|m| m.modified()).ok();
    Some(Clave { ruta, fecha, pantalla: (pantalla.0 as u32, pantalla.1 as u32) })
}

/// La imagen puede ser enorme: se lee aparte.
pub fn leer(clave: Clave, buzon: &Buzon) {
    let buzon = buzon.clone();
    aparte(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if let Some(m) = muestra(clave) {
            buzon.mandar(Novedad::Fondo(m));
        }
    });
}

fn muestra(clave: Clave) -> Option<Muestra> {
    let imagen = achicada(&clave.ruta)?;
    let borrosa = borrosa(&imagen, (clave.pantalla.0 as f32, clave.pantalla.1 as f32));
    Some(Muestra { clave, imagen, borrosa })
}
pub fn achicada(ruta: &Path) -> Option<Icono> {
    de_archivo(&std::fs::read(ruta).ok()?, LADO)
}
pub fn borrosa(i: &Icono, pantalla: (f32, f32)) -> Imagen {
    // Desenfocada no se nota que tenga la mitad de los puntos.
    let (w, h) = ((i.ancho as usize / 2).max(1), (i.alto as usize / 2).max(1));
    let color = |x: usize, y: usize| {
        let p = i.puntos[y.min(i.alto as usize - 1) * i.ancho as usize + x.min(i.ancho as usize - 1)];
        [(p >> 16) & 255, (p >> 8) & 255, p & 255].map(|v| v as f32)
    };
    let puntos = (0..w * h).map(|k| {
        let (x, y) = (k % w * 2, k / w * 2);
        let c = [color(x, y), color(x + 1, y), color(x, y + 1), color(x + 1, y + 1)];
        std::array::from_fn(|n| c.iter().map(|p| p[n]).sum::<f32>() / 4.0)
    }).collect();
    let por_punto = ((pantalla.0 + 2.0 * SOBRA) / w as f32).max((pantalla.1 + 2.0 * SOBRA) / h as f32);
    desenfocada(&Imagen { ancho: w, alto: h, puntos }, DESENFOQUE / por_punto)
}
