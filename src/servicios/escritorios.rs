//! Escritorios virtuales de Windows, para Windows + Tab: cuáles hay, en cuál está cada
//! ventana y cambiar entre ellos. Windows no ofrece una forma oficial de cambiar, crear o
//! quitar: se usan sus propios atajos de teclado.
use super::alt_tab::pulsar;
use super::ventanas::manejador;
use std::cell::RefCell;
use std::time::Duration;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::UI::Input::KeyboardAndMouse::{VIRTUAL_KEY, VK_CONTROL, VK_D, VK_F4, VK_LEFT, VK_LWIN, VK_RIGHT};
use windows::Win32::UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager};
use windows::core::{GUID, HSTRING, PCWSTR, w};

const CLAVE: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";
/// Lo que puede tardar Windows en aplicar un cambio.
const ESPERA: Duration = Duration::from_millis(1500);
const CADA: Duration = Duration::from_millis(15);

thread_local! { static ADMINISTRADOR: RefCell<Option<IVirtualDesktopManager>> = const { RefCell::new(None) }; }

/// En cuál está. None: en ninguno, como las piezas de Orilla.
pub fn de(ventana: isize) -> Option<GUID> {
    ADMINISTRADOR.with_borrow_mut(|a| {
        if a.is_none() {
            *a = unsafe { CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_ALL) }.ok();
        }
        let id = unsafe { a.as_ref()?.GetWindowDesktopId(manejador(ventana)) }.ok()?;
        (id != GUID::zeroed()).then_some(id)
    })
}
/// Al terminar de preguntar. Si siguiera viva al salir, Orilla no se cerraría.
pub fn soltar() {
    ADMINISTRADOR.take();
}

fn guids(valor: PCWSTR) -> Vec<GUID> {
    let clave = HSTRING::from(CLAVE);
    let mut datos = vec![0u8; 16 * 64];
    let mut n = datos.len() as u32;
    let hecho = unsafe { RegGetValueW(HKEY_CURRENT_USER, &clave, valor, RRF_RT_REG_BINARY, None, Some(datos.as_mut_ptr() as _), Some(&mut n)) };
    if hecho.is_err() {
        return vec![];
    }
    datos[..n as usize].as_chunks::<16>().0.iter().map(|b| GUID {
        data1: u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        data2: u16::from_le_bytes([b[4], b[5]]),
        data3: u16::from_le_bytes([b[6], b[7]]),
        data4: std::array::from_fn(|i| b[8 + i]),
    }).collect()
}

/// Todos, y cuál es el de ahora. Mientras no se haya creado otro, Windows no anota ninguno.
fn todos() -> (Vec<Option<GUID>>, usize) {
    let lista = guids(w!("VirtualDesktopIDs"));
    let actual = guids(w!("CurrentVirtualDesktop")).first().and_then(|a| lista.iter().position(|x| x == a)).unwrap_or(0);
    if lista.is_empty() { (vec![None], 0) } else { (lista.into_iter().map(Some).collect(), actual) }
}

fn nombre(id: Option<GUID>, i: usize) -> String {
    let suyo = id.and_then(|id| {
        let clave = HSTRING::from(format!(r"{CLAVE}\Desktops\{{{id:?}}}"));
        let mut t = [0u16; 128];
        let mut n = size_of_val(&t) as u32;
        unsafe { RegGetValueW(HKEY_CURRENT_USER, &clave, w!("Name"), RRF_RT_REG_SZ, None, Some(t.as_mut_ptr() as _), Some(&mut n)) }.is_ok().then(|| String::from_utf16_lossy(&t[..(n as usize / 2).saturating_sub(1)]))
    });
    suyo.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| format!("Escritorio {}", i + 1))
}

pub struct Escritorios {
    pub nombres: Vec<String>,
    pub actual: usize,
    ids: Vec<Option<GUID>>,
}

pub fn leer() -> Escritorios {
    let (ids, actual) = todos();
    Escritorios { nombres: ids.iter().enumerate().map(|(i, id)| nombre(*id, i)).collect(), actual, ids }
}

impl Escritorios {
    /// Si no se sabe, el de ahora.
    pub fn donde(&self, ventana: isize) -> usize {
        if self.ids.len() < 2 {
            return 0;
        }
        let id = de(ventana);
        self.ids.iter().position(|x| id.is_some() && *x == id).unwrap_or(self.actual)
    }
}

fn esperar(listo: impl Fn() -> bool) -> bool {
    let desde = std::time::Instant::now();
    while desde.elapsed() < ESPERA {
        if listo() {
            return true;
        }
        std::thread::sleep(CADA);
    }
    listo()
}
fn atajo(k: VIRTUAL_KEY) {
    pulsar(&[VK_CONTROL, VK_LWIN, k]);
}

// Lo que sigue espera a Windows: va en otro hilo.

pub fn ir(destino: usize) -> bool {
    let (lista, mut actual) = todos();
    if destino >= lista.len() {
        return false;
    }
    while actual != destino {
        let (sigue, tecla) = if destino > actual { (actual + 1, VK_RIGHT) } else { (actual - 1, VK_LEFT) };
        atajo(tecla);
        if !esperar(|| todos().1 == sigue) {
            return false;
        }
        actual = sigue;
    }
    true
}

/// Queda en el nuevo.
pub fn crear() -> bool {
    let antes = todos().0.len();
    atajo(VK_D);
    esperar(|| todos().0.len() == antes + 1)
}

/// Sus ventanas pasan al de al lado. Se vuelve a donde se estaba.
pub fn quitar(cual: usize) -> bool {
    let (lista, estaba) = todos();
    if lista.len() < 2 || !ir(cual) {
        return false;
    }
    atajo(VK_F4);
    if !esperar(|| todos().0.len() == lista.len() - 1) {
        return false;
    }
    cual == estaba || ir(if estaba > cual { estaba - 1 } else { estaba })
}
