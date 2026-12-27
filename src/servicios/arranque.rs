//! Abrir Orilla al iniciar Windows. Solo la versión instalada.
use std::path::PathBuf;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_BINARY, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW};
use windows::core::{HSTRING, PCWSTR, w};

const NOMBRE: PCWSTR = if cfg!(feature = "pruebas") { w!("app.orilla.prueba") } else { w!("app.orilla.escritorio") };
const LISTA: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
/// Donde el Administrador de tareas anota las que se apagaron ahí.
const PERMISOS: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");

/// None: es una copia suelta, no la instalada.
pub fn instalada() -> Option<PathBuf> {
    let yo = std::env::current_exe().ok()?;
    yo.with_file_name("Uninstall Orilla.exe").exists().then_some(yo)
}

/// None: no se puede elegir.
pub fn estado() -> Option<bool> {
    let yo = instalada()?.to_string_lossy().to_lowercase();
    let mut t = [0u16; 1024];
    let mut largo = size_of_val(&t) as u32;
    let esta = unsafe { RegGetValueW(HKEY_CURRENT_USER, LISTA, NOMBRE, RRF_RT_REG_SZ, None, Some(t.as_mut_ptr() as _), Some(&mut largo)) } == ERROR_SUCCESS
        && String::from_utf16_lossy(&t[..(largo as usize / 2).saturating_sub(1)]).to_lowercase().trim_start_matches('"').starts_with(&yo);
    let (mut b, mut largo) = ([0u8; 12], 12u32);
    let apagada = unsafe { RegGetValueW(HKEY_CURRENT_USER, PERMISOS, NOMBRE, RRF_RT_REG_BINARY, None, Some(b.as_mut_ptr() as _), Some(&mut largo)) } == ERROR_SUCCESS && b[0] & 1 == 1;
    Some(esta && !apagada)
}

pub fn fijar(si: bool) {
    let Some(yo) = instalada() else { return };
    unsafe {
        if si {
            let t = HSTRING::from(format!("\"{}\"", yo.display()));
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, LISTA, NOMBRE, REG_SZ.0, Some(t.as_ptr() as _), (t.len() as u32 + 1) * 2);
            // La vuelve a activar si se había apagado desde el Administrador de tareas.
            let b = [2u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, PERMISOS, NOMBRE, REG_BINARY.0, Some(b.as_ptr() as _), 12);
        } else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, LISTA, NOMBRE);
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, PERMISOS, NOMBRE);
        }
    }
}
