//! Hora, batería, persona y apagado del equipo.
use crate::modelos::calendario::civil;
use crate::modelos::limite::{DIA, dias};
use std::os::windows::process::CommandExt;
use std::process::Command;
use windows::Win32::Foundation::{LPARAM, SYSTEMTIME, WPARAM};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW, SetClipboardData};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::System::Power::{GetPwrCapabilities, GetSystemPowerStatus, SYSTEM_POWER_CAPABILITIES, SYSTEM_POWER_STATUS, SetSuspendState};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::SystemInformation::{GetLocalTime, GetTickCount};
use windows::Win32::System::Time::{SystemTimeToTzSpecificLocalTime, TzSpecificLocalTimeToSystemTime};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{HWND_BROADCAST, PostMessageW, SC_MONITORPOWER, SW_SHOWNORMAL, WM_SYSCOMMAND};
use windows::core::{GUID, HSTRING, PCWSTR, w};

pub const SIN_CONSOLA: u32 = 0x0800_0000;

/// Minutos de la hora local desde 1970.
pub fn ahora() -> i64 {
    let t = unsafe { GetLocalTime() };
    dias(t.wYear as i64, t.wMonth as i64, t.wDay as i64) * DIA + t.wHour as i64 * 60 + t.wMinute as i64
}

/// ("09:41", "Dom 27 Dic")
pub fn reloj() -> (String, String) {
    const SEMANA: [&str; 7] = ["Dom", "Lun", "Mar", "Mié", "Jue", "Vie", "Sáb"];
    const MES: [&str; 12] = ["Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul", "Ago", "Sept", "Oct", "Nov", "Dic"];
    let t = unsafe { GetLocalTime() };
    (format!("{:02}:{:02}", t.wHour, t.wMinute), format!("{} {} {}", SEMANA[t.wDayOfWeek as usize % 7], t.wDay, MES[(t.wMonth as usize).clamp(1, 12) - 1]))
}

/// Carga de 0 a 100 y si está enchufado. None: no tiene batería.
pub fn bateria() -> Option<(u32, bool)> {
    let mut e = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut e) }.ok()?;
    (e.BatteryLifePercent <= 100 && e.BatteryFlag & 128 == 0).then_some((e.BatteryLifePercent as u32, e.ACLineStatus == 1))
}

pub fn persona() -> String {
    std::env::var("USERNAME").unwrap_or_default()
}

/// Lo copiado, si es texto.
pub fn pegar() -> Option<String> {
    unsafe {
        OpenClipboard(None).ok()?;
        let texto = GetClipboardData(CF_UNICODETEXT.0 as u32).ok().and_then(|h| {
            let h = windows::Win32::Foundation::HGLOBAL(h.0);
            let p = GlobalLock(h) as *const u16;
            let t = (!p.is_null()).then(|| PCWSTR(p).to_string().ok()).flatten();
            let _ = GlobalUnlock(h);
            t
        });
        let _ = CloseClipboard();
        texto
    }
}

/// Los gestores de contraseñas marcan así lo que copian.
pub fn copiado_es_privado() -> bool {
    [w!("ExcludeClipboardContentFromMonitorProcessing"), w!("Clipboard Viewer Ignore")].into_iter().any(|n| unsafe { IsClipboardFormatAvailable(RegisterClipboardFormatW(n)) }.is_ok())
}

pub fn copiar(texto: &str) {
    #[cfg(feature = "pruebas")]
    if desviado("ORILLA_COPIA", texto) {
        return;
    }
    let puntos: Vec<u16> = texto.encode_utf16().chain([0]).collect();
    unsafe {
        if OpenClipboard(None).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        if let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, puntos.len() * 2) {
            let p = GlobalLock(h) as *mut u16;
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(puntos.as_ptr(), p, puntos.len());
                let _ = GlobalUnlock(h);
                let _ = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(windows::Win32::Foundation::HANDLE(h.0))); // desde acá es de Windows
            }
        }
        let _ = CloseClipboard();
    }
}

/// Milisegundos desde 1970, sin importar la zona horaria.
pub fn ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// De milisegundos desde 1970 a minutos de la hora local, y al revés. Con el horario de
/// verano de esa fecha, no el de hoy.
pub fn a_local(ms: i64) -> i64 {
    convertir(ms.div_euclid(60_000), true)
}
pub fn a_ms(local: i64) -> i64 {
    convertir(local, false) * 60_000
}
fn convertir(minutos: i64, a_local: bool) -> i64 {
    let (a, m, d) = civil(minutos.div_euclid(DIA));
    let hoy = minutos.rem_euclid(DIA);
    let de = SYSTEMTIME { wYear: a as u16, wMonth: m as u16, wDay: d as u16, wHour: (hoy / 60) as u16, wMinute: (hoy % 60) as u16, ..Default::default() };
    let mut t = SYSTEMTIME::default();
    let r = unsafe { if a_local { SystemTimeToTzSpecificLocalTime(None, &de, &mut t) } else { TzSpecificLocalTimeToSystemTime(None, &de, &mut t) } };
    if r.is_err() { minutos } else { dias(t.wYear as i64, t.wMonth as i64, t.wDay as i64) * DIA + t.wHour as i64 * 60 + t.wMinute as i64 }
}

/// 64 letras y números que nadie puede adivinar.
pub fn al_azar() -> String {
    (0..2).map(|_| format!("{:032x}", GUID::new().unwrap_or_default().to_u128())).collect()
}
pub fn id_nuevo() -> String {
    format!("{:?}", GUID::new().unwrap_or_default()).to_lowercase()
}

/// Hace cuánto que la persona no toca nada.
pub fn sin_usar() -> std::time::Duration {
    let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe {
        let _ = GetLastInputInfo(&mut i);
        std::time::Duration::from_millis(GetTickCount().wrapping_sub(i.dwTime) as u64)
    }
}

/// Abre un enlace o la Configuración de Windows.
pub fn abrir_enlace(que: &str) {
    #[cfg(feature = "pruebas")]
    if desviado("ORILLA_ABRE", que) {
        return;
    }
    let que = HSTRING::from(que);
    unsafe { ShellExecuteW(None, w!("open"), &que, None, None, SW_SHOWNORMAL) };
}

/// En las pruebas, lo que iría al equipo de la persona queda en un archivo.
#[cfg(feature = "pruebas")]
fn desviado(clave: &str, texto: &str) -> bool {
    use std::io::Write;
    std::env::var(clave).is_ok_and(|r| std::fs::OpenOptions::new().create(true).append(true).open(r).is_ok_and(|mut f| writeln!(f, "{texto}").is_ok()))
}

/// En el Explorador: una carpeta se abre, y un archivo se muestra en la suya, sin ejecutarlo.
/// false: ya no está.
pub fn mostrar_lugar(ruta: &std::path::Path) -> bool {
    let explorador = std::path::Path::new(&std::env::var("SystemRoot").unwrap_or(r"C:\Windows".into())).join("explorer.exe");
    #[cfg(feature = "pruebas")]
    if desviado("ORILLA_ABRE", &ruta.to_string_lossy()) {
        return ruta.exists();
    }
    let que = ruta.to_string_lossy();
    let que = if ruta.is_dir() { format!("\"{}\"", que.trim_end_matches('\\')) } else { format!("/select,\"{que}\"") };
    ruta.exists() && Command::new(explorador).raw_arg(que).spawn().is_ok()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Energia {
    Bloquear,
    Suspender,
    Reiniciar,
    Apagar,
}

pub const ENERGIA: [(Energia, &str); 4] = [(Energia::Bloquear, "Bloquear"), (Energia::Suspender, "Suspender"), (Energia::Reiniciar, "Reiniciar"), (Energia::Apagar, "Apagar")];

pub fn energia(accion: Energia) {
    std::thread::spawn(move || unsafe {
        match accion {
            Energia::Bloquear => {
                let _ = LockWorkStation();
            }
            Energia::Suspender => {
                let mut c = SYSTEM_POWER_CAPABILITIES::default();
                if GetPwrCapabilities(&mut c) != 0 && c.SystemS3 != 0 {
                    SetSuspendState(0, 0, 0);
                    return;
                }
                // Con la espera moderna eso puede hibernar: se bloquea y se apaga la
                // pantalla, que es lo que inicia la espera.
                let _ = LockWorkStation();
                std::thread::sleep(std::time::Duration::from_millis(1200));
                let _ = PostMessageW(Some(HWND_BROADCAST), WM_SYSCOMMAND, WPARAM(SC_MONITORPOWER as usize), LPARAM(2));
            }
            // Sin /f: si hay un documento sin guardar, Windows avisa en vez de cerrarlo.
            Energia::Reiniciar | Energia::Apagar => {
                let programa = std::path::Path::new(&std::env::var("SystemRoot").unwrap_or(r"C:\Windows".into())).join(r"System32\shutdown.exe");
                let _ = Command::new(programa).args([if accion == Energia::Apagar { "/s" } else { "/r" }, "/t", "0"]).creation_flags(SIN_CONSOLA).spawn();
            }
        }
    });
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_hora_local_va_y_vuelve() {
        for m in [ms(), 1_800_000_000_000, 1_780_000_000_000, 0] {
            assert_eq!(a_ms(a_local(m)), m.div_euclid(60_000) * 60_000);
        }
        assert!((a_local(ms()) - ahora()).abs() <= 1);
        assert!(al_azar().len() == 64 && al_azar() != al_azar());
        assert_eq!(id_nuevo().len(), 36);
    }
}
