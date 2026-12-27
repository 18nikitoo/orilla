//! Ventana escondida que recibe los avisos de Windows y de los otros hilos.
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::{PCWSTR, w};

pub const NOMBRE: PCWSTR = w!("OrillaControl");

pub const VOLUMEN: u32 = WM_APP + 1; // otro cambió el volumen: valor, silencio
pub const SALIDA: u32 = WM_APP + 2; // se escucha por otra salida de audio
pub const BRILLO: u32 = WM_APP + 3; // cambió el brillo: valor
pub const ENCHUFE: u32 = WM_APP + 4;
pub const MEDIDAS: u32 = WM_APP + 5; // cambió la resolución o la escala
pub const LEIDO: u32 = WM_APP + 6; // hay íconos o apps nuevas
pub const LIMITE: u32 = WM_APP + 7; // Claude Code contestó cuánto queda
pub const NOVEDAD: u32 = WM_APP + 8; // ver servicios/novedades.rs
pub const ABRIR: u32 = WM_APP + 9; // se abrió Orilla otra vez

/// Se puede usar desde cualquier hilo.
#[derive(Clone, Copy)]
pub struct Control(isize);

impl Control {
    pub fn nuevo(ventana: HWND) -> Control {
        Control(ventana.0 as isize)
    }
    pub fn ventana(self) -> HWND {
        HWND(self.0 as _)
    }
    pub fn avisar(self, que: u32, a: usize, b: isize) {
        let _ = unsafe { PostMessageW(Some(self.ventana()), que, WPARAM(a), LPARAM(b)) };
    }
}
