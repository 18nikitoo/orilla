//! Desactiva la barra de tareas de Windows mientras Orilla corre, y la devuelve al salir.
//!
//! Lo hace un guardián: este mismo programa en un proceso aparte. Pone la barra en ocultar
//! automáticamente (así no reserva espacio), la esconde cada vez que Windows la muestra y,
//! si Orilla se cierra, aunque sea de golpe, la deja como estaba.
use super::equipo::SIN_CONSOLA;
use std::cell::RefCell;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WAIT_OBJECT_0, WPARAM};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE};
use windows::Win32::UI::Shell::{ABM_GETSTATE, ABM_SETSTATE, APPBARDATA, SHAppBarMessage};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

pub const GUARDIAN: &str = "--guardian";
const CADA_MS: u32 = 150;
const ESCONDIDA: isize = 1; // ocultar automáticamente

/// Las barras: la principal y las de otras pantallas. En las pruebas, unas de mentira.
fn clases() -> [HSTRING; 2] {
    #[cfg(feature = "pruebas")]
    if let Ok(c) = std::env::var("ORILLA_BARRA") {
        return [HSTRING::from(&c), HSTRING::from(format!("{c}2"))];
    }
    [HSTRING::from("Shell_TrayWnd"), HSTRING::from("Shell_SecondaryTrayWnd")]
}
fn de_mentira() -> bool {
    cfg!(feature = "pruebas") && std::env::var_os("ORILLA_BARRA").is_some()
}

fn todas(hacer: impl Fn(HWND)) {
    for c in clases() {
        let mut h = HWND::default();
        while let Ok(otra) = unsafe { FindWindowExW(None, Some(h).filter(|h| !h.is_invalid()), &c, PCWSTR::null()) } {
            hacer(otra);
            h = otra;
        }
    }
}
fn datos(estado: isize) -> APPBARDATA {
    let h = unsafe { FindWindowW(&clases()[0], None) }.unwrap_or_default();
    APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: h, lParam: LPARAM(estado), ..Default::default() }
}
pub fn estado() -> isize {
    if de_mentira() { ESCONDIDA } else { unsafe { SHAppBarMessage(ABM_GETSTATE, &mut datos(0)) as isize } }
}
fn fijar_estado(e: isize) {
    if !de_mentira() {
        unsafe { SHAppBarMessage(ABM_SETSTATE, &mut datos(e)) };
    }
}
fn esconder() {
    todas(|h| unsafe {
        if IsWindowVisible(h).as_bool() {
            let _ = ShowWindowAsync(h, SW_HIDE);
        }
    });
}
/// La deja a la vista, con el estado que tenía.
pub fn devolver(original: isize) {
    fijar_estado(original);
    todas(|h| {
        let _ = unsafe { ShowWindowAsync(h, SW_SHOW) };
    });
}

// --- Del lado de Orilla ---

pub struct BarraWindows {
    fin: PathBuf,
    pub escondida: bool,
}

impl BarraWindows {
    pub fn nueva(carpeta: &Path) -> BarraWindows {
        BarraWindows { fin: carpeta.join("barra.fin"), escondida: false }
    }

    /// original: cómo estaba antes de Orilla.
    pub fn aplicar(&mut self, esconder: bool, original: isize) {
        if esconder == self.escondida {
            return;
        }
        self.escondida = esconder;
        if esconder {
            let _ = std::fs::remove_file(&self.fin);
            if let Ok(yo) = std::env::current_exe() {
                let _ = Command::new(yo).args([GUARDIAN, &std::process::id().to_string(), &original.to_string()]).arg(&self.fin).creation_flags(SIN_CONSOLA).spawn();
            }
        } else {
            // Se le avisa al guardián y, por si no estaba, se devuelve también desde acá.
            let _ = std::fs::write(&self.fin, "");
            devolver(original);
        }
    }
}

// --- El guardián ---

thread_local! {
    static ORIGINAL: RefCell<Option<isize>> = const { RefCell::new(None) };
}
fn terminar() {
    if let Some(o) = ORIGINAL.take() {
        devolver(o);
    }
}

unsafe extern "system" fn al_apagar(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    // Al apagar o cerrar sesión hay que devolverla antes, o quedaría escondiéndose sola.
    if m == WM_ENDSESSION && a.0 != 0 {
        terminar();
    }
    unsafe { DefWindowProcW(h, m, a, b) }
}

/// Dura hasta que Orilla termine, o aparezca el archivo `fin`.
pub fn guardian(orilla: u32, original: isize, fin: &Path) {
    unsafe {
        let Ok(orilla) = OpenProcess(PROCESS_SYNCHRONIZE, false, orilla) else { return };
        let clase = w!("OrillaGuardian");
        RegisterClassExW(&WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(al_apagar), lpszClassName: clase, ..Default::default() });
        let _ventana = CreateWindowExW(WS_EX_TOOLWINDOW, clase, clase, WS_POPUP, 0, 0, 0, 0, None, None, None, None);
        ORIGINAL.set(Some(original));
        fijar_estado(ESCONDIDA);
        let mut vuelta = 0u32;
        let mut m = MSG::default();
        while ORIGINAL.with_borrow(Option::is_some) && !fin.exists() {
            esconder();
            // Si algo la sacó de ahí, volvería a quitarle espacio a las ventanas.
            if vuelta.is_multiple_of(10) && estado() != ESCONDIDA {
                fijar_estado(ESCONDIDA);
            }
            vuelta = vuelta.wrapping_add(1);
            if MsgWaitForMultipleObjects(Some(&[orilla]), false, CADA_MS, QS_ALLINPUT) == WAIT_OBJECT_0 {
                break;
            }
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
        }
        terminar();
        let _ = CloseHandle(orilla);
        let _ = std::fs::remove_file(fin);
    }
}
