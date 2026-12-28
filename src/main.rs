//! Orilla en Rust: volumen, brillo, la barra de abajo, el menú de arriba, los paneles, Alt + Tab,
//! Windows + Tab y la Configuración.
#![windows_subsystem = "windows"]

mod app;
#[cfg(feature = "pruebas")]
mod fotos;
mod modelos;
mod servicios;
mod ventanas;
mod vistas;

use servicios::barra_windows;
use ventanas::control::{ABRIR, NOMBRE};
use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, LPARAM, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, FindWindowW, GetWindowThreadProcessId, PostMessageW};
use windows::core::{Result, w};

/// La de pruebas puede estar abierta al lado de la de verdad.
const TURNO: windows::core::PCWSTR = if cfg!(feature = "pruebas") { w!("OrillaRustTurnoPruebas") } else { w!("OrillaRustTurno") };

fn main() -> Result<()> {
    // Este mismo programa, con otro nombre, es el que Claude Code abre en cada aviso.
    if servicios::avisador::soy() {
        std::process::exit(servicios::avisador::correr());
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [barra_windows::GUARDIAN, orilla, original, fin] => {
            if let (Ok(o), Ok(e)) = (orilla.parse(), original.parse()) {
                barra_windows::guardian(o, e, std::path::Path::new(fin));
            }
            return Ok(());
        }
        ["--restaurar-barra"] => {
            app::devolver_windows();
            return Ok(());
        }
        ["--desinstalar"] => {
            app::desinstalar();
            return Ok(());
        }
        // Las usa el instalador (ver instalador/orilla.nsi).
        ["--cerrar", donde] => std::process::exit(!servicios::instalacion::cerrar(std::path::Path::new(donde)) as i32),
        ["--limpiar"] => {
            servicios::instalacion::limpiar();
            return Ok(());
        }
        ["--borrar-todo"] => {
            servicios::instalacion::borrar_todo();
            return Ok(());
        }
        _ => {}
    }
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)?;
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    }
    #[cfg(feature = "pruebas")]
    if std::env::args().nth(1).as_deref() == Some("--fotos") {
        return fotos::sacar();
    }
    #[cfg(feature = "pruebas")]
    if std::env::args().nth(1).as_deref() == Some("--fotos-barra") {
        return fotos::barra();
    }
    #[cfg(feature = "pruebas")]
    if std::env::args().nth(1).as_deref() == Some("--fotos-isla") {
        return fotos::isla();
    }
    #[cfg(feature = "pruebas")]
    if std::env::args().nth(1).as_deref() == Some("--fotos-paneles") {
        return fotos::paneles();
    }
    #[cfg(feature = "pruebas")]
    if std::env::args().nth(1).as_deref() == Some("--fotos-escritorio") {
        return fotos::escritorio();
    }
    #[cfg(feature = "pruebas")]
    if std::env::args().nth(1).as_deref() == Some("--fotos-selector") {
        return fotos::selector();
    }
    #[cfg(feature = "pruebas")]
    if std::env::args().nth(1).as_deref() == Some("--fotos-panorama") {
        return fotos::panorama();
    }
    #[cfg(feature = "pruebas")]
    if std::env::args().nth(1).as_deref() == Some("--fotos-ajustes") {
        return fotos::ajustes();
    }
    // Una sola a la vez. Abrirla de nuevo muestra su Configuración.
    let mut turno = unsafe { CreateMutexW(None, true, TURNO)? };
    let mut ocupado = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    // Al reiniciar, la anterior alcanza a cerrarse.
    let otra_vez = std::env::args().nth(1).as_deref() == Some(app::OTRA_VEZ);
    for _ in 0..50 {
        if !ocupado || !otra_vez {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        unsafe {
            let _ = CloseHandle(turno);
            turno = CreateMutexW(None, true, TURNO)?;
            ocupado = GetLastError() == ERROR_ALREADY_EXISTS;
        }
    }
    if ocupado {
        return unsafe {
            FindWindowW(NOMBRE, NOMBRE).and_then(|v| {
                // Solo quien acaba de abrir la persona puede dejar que otro pase al frente.
                let mut pid = 0;
                GetWindowThreadProcessId(v, Some(&mut pid));
                let _ = AllowSetForegroundWindow(pid);
                PostMessageW(Some(v), ABRIR, WPARAM(0), LPARAM(0))
            })
        };
    }
    app::correr()
}
