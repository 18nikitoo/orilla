//! Brillo de la pantalla del notebook. Se le habla directo a la pantalla: es más
//! liviano que WMI. Los cambios se mandan desde otro hilo y solo cuenta el último.
use std::sync::mpsc::{Sender, channel};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
use windows::Win32::System::IO::DeviceIoControl;
use windows::core::{Result, w};

const LEER: u32 = 0x230498; // IOCTL_VIDEO_QUERY_DISPLAY_BRIGHTNESS
const FIJAR: u32 = 0x23049C; // IOCTL_VIDEO_SET_DISPLAY_BRIGHTNESS
const AMBAS: u8 = 3; // con enchufe y con batería
const CON_BATERIA: u8 = 1;

struct Pantalla(HANDLE);

impl Pantalla {
    fn abrir() -> Result<Pantalla> {
        unsafe { CreateFileW(w!(r"\\.\LCD"), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None).map(Pantalla) }
    }
}
impl Drop for Pantalla {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// None si esta pantalla no deja cambiar el brillo.
pub fn leer() -> Option<i32> {
    let p = Pantalla::abrir().ok()?;
    let (mut d, mut n) = ([0u8; 3], 0u32);
    unsafe { DeviceIoControl(p.0, LEER, None, 0, Some(d.as_mut_ptr() as _), 3, Some(&mut n), None) }.ok()?;
    (n == 3).then_some(if d[0] == CON_BATERIA { d[2] } else { d[1] } as i32)
}

fn fijar(valor: i32) -> Result<()> {
    let p = Pantalla::abrir()?;
    let v = valor.clamp(0, 100) as u8;
    let d = [AMBAS, v, v];
    unsafe { DeviceIoControl(p.0, FIJAR, Some(d.as_ptr() as _), 3, None, 0, None, None) }
}

pub struct Brillo(Sender<i32>);

impl Brillo {
    pub fn nuevo() -> Brillo {
        let (envia, recibe) = channel::<i32>();
        let _ = std::thread::Builder::new().stack_size(64 * 1024).spawn(move || {
            while let Ok(primero) = recibe.recv() {
                let _ = fijar(recibe.try_iter().last().unwrap_or(primero));
            }
        });
        Brillo(envia)
    }
    pub fn fijar(&self, valor: i32) {
        let _ = self.0.send(valor);
    }
}
