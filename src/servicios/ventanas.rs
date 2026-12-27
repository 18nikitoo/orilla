//! Ventanas abiertas de Windows: listarlas, traerlas al frente, minimizarlas y cerrarlas.
use super::escritorios;
use crate::modelos::dock::Ventana;
use std::cell::RefCell;
use std::collections::HashMap;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, PROPERTYKEY, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWM_CLOAKED_SHELL, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::ProcessStatus::K32EnumProcesses;
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_SZ, RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_MOUSE, SendInput};
use windows::Win32::UI::Shell::{KNOWN_FOLDER_FLAG, SHGetKnownFolderPath};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, GUID, HSTRING, PWSTR, w};

const APP_ID: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3), pid: 5 };

pub fn manejador(id: isize) -> HWND {
    HWND(id as _)
}

fn recorrer(mut f: impl FnMut(HWND)) {
    unsafe extern "system" fn paso(h: HWND, dato: LPARAM) -> BOOL {
        let f = unsafe { &mut *(dato.0 as *mut &mut dyn FnMut(HWND)) };
        f(h);
        true.into()
    }
    let mut f: &mut dyn FnMut(HWND) = &mut f;
    let _ = unsafe { EnumWindows(Some(paso), LPARAM(&mut f as *mut _ as isize)) };
}

fn clase_es(h: HWND, clases: &[&str]) -> bool {
    let mut c = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut c) } as usize;
    let nombre = String::from_utf16_lossy(&c[..n]);
    clases.contains(&nombre.as_str())
}

/// ¿Es de las que irían en la barra de tareas? Devuelve su estilo.
/// todas: también las de otros escritorios, que Windows mantiene ocultas.
fn de_app(h: HWND, todas: bool) -> Option<WINDOW_EX_STYLE> {
    unsafe {
        if !IsWindowVisible(h).as_bool() {
            return None;
        }
        let ex = WINDOW_EX_STYLE(GetWindowLongPtrW(h, GWL_EXSTYLE) as u32);
        let secundaria = ex.contains(WS_EX_TOOLWINDOW) || GetWindow(h, GW_OWNER).is_ok_and(|d| !d.is_invalid());
        if (secundaria && !ex.contains(WS_EX_APPWINDOW)) || ex.contains(WS_EX_NOACTIVATE) {
            return None;
        }
        let mut oculta = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut oculta as *mut u32 as _, 4);
        let se_ve = oculta == 0 || todas && oculta == DWM_CLOAKED_SHELL && escritorios::de(h.0 as isize).is_some();
        (se_ve && !clase_es(h, &["Progman", "WorkerW", "Shell_TrayWnd"])).then_some(ex)
    }
}

fn proceso(h: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    pid
}

/// (programa, AppID) de un proceso, vacíos si no se puede saber.
fn datos_proceso(pid: u32) -> (String, String) {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return Default::default() };
        let mut t = [0u16; 1024];
        let mut n = t.len() as u32;
        let exe = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(t.as_mut_ptr()), &mut n).map_or(String::new(), |_| String::from_utf16_lossy(&t[..n as usize]));
        n = t.len() as u32;
        let id = GetApplicationUserModelId(p, &mut n, Some(PWSTR(t.as_mut_ptr()))).is_ok().then(|| String::from_utf16_lossy(&t[..(n as usize).saturating_sub(1)]));
        let _ = CloseHandle(p);
        (exe, id.unwrap_or_default())
    }
}

fn app_id(h: HWND) -> String {
    unsafe {
        let Ok(s) = SHGetPropertyStoreForWindow::<IPropertyStore>(h) else { return String::new() };
        let Ok(mut v) = s.GetValue(&APP_ID) else { return String::new() };
        let t = PropVariantToStringAlloc(&v).map_or(String::new(), |p| {
            let t = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as _));
            t
        });
        let _ = PropVariantClear(&mut v);
        t
    }
}

/// El nombre que el programa se da a sí mismo, o el de su archivo.
fn nombre_programa(exe: &str) -> String {
    let archivo = exe.rsplit('\\').next().unwrap_or(exe);
    descripcion(exe).filter(|d| !d.trim().is_empty()).unwrap_or_else(|| archivo.rsplit_once('.').map_or(archivo, |(n, _)| n).to_string()).trim().to_string()
}
fn descripcion(exe: &str) -> Option<String> {
    unsafe {
        let ruta = HSTRING::from(exe);
        let mut datos = vec![0u8; GetFileVersionInfoSizeW(&ruta, None) as usize];
        if datos.is_empty() {
            return None;
        }
        GetFileVersionInfoW(&ruta, None, datos.len() as u32, datos.as_mut_ptr() as _).ok()?;
        let (mut p, mut n) = (std::ptr::null_mut(), 0u32);
        if !VerQueryValueW(datos.as_ptr() as _, w!(r"\VarFileInfo\Translation"), &mut p, &mut n).as_bool() || n < 4 {
            return None;
        }
        let idioma = *(p as *const [u16; 2]);
        let clave = HSTRING::from(format!(r"\StringFileInfo\{:04x}{:04x}\FileDescription", idioma[0], idioma[1]));
        if !VerQueryValueW(datos.as_ptr() as _, &clave, &mut p, &mut n).as_bool() || n < 2 {
            return None;
        }
        Some(String::from_utf16_lossy(std::slice::from_raw_parts(p as *const u16, n as usize - 1)))
    }
}

thread_local! { static NOMBRES: RefCell<HashMap<String, String>> = RefCell::default(); }

/// De la más reciente a la más antigua, sin las de Orilla.
/// todas: también las de otros escritorios.
pub fn lista(todas: bool) -> Vec<Ventana> {
    let mut lista = Vec::new();
    recorrer(|h| {
        let Some(ex) = de_app(h, todas) else { return };
        let mut t = [0u16; 300];
        let n = unsafe { GetWindowTextW(h, &mut t) } as usize;
        let pid = proceso(h);
        if n == 0 || pid == std::process::id() {
            return;
        }
        let titulo = String::from_utf16_lossy(&t[..n]);
        let (exe, del_proceso) = datos_proceso(pid);
        if exe.to_lowercase().ends_with(r"\orilla.exe") {
            return; // la Configuración de la versión anterior
        }
        let propio = app_id(h);
        let programa = if exe.is_empty() { titulo.clone() } else { NOMBRES.with_borrow_mut(|m| m.entry(exe.clone()).or_insert_with(|| nombre_programa(&exe)).clone()) };
        lista.push(Ventana {
            id: h.0 as isize, titulo, exe, app_id: if propio.is_empty() { del_proceso } else { propio }, programa,
            minimizada: unsafe { IsIconic(h) }.as_bool(), encima: ex.contains(WS_EX_TOPMOST),
        });
    });
    lista
}

/// Qué parte de su pantalla ocupa (izquierda, arriba, ancho y alto, de 0 a 1) y su ancho
/// dividido por su alto. De una minimizada, las que tendría al volver.
pub fn lugar(id: isize, minimizada: bool) -> Option<([f32; 4], f32)> {
    let h = manejador(id);
    unsafe {
        let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m).ok().ok()?;
        let mut r = RECT::default();
        if minimizada {
            let mut l = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            GetWindowPlacement(h, &mut l).ok()?;
            r = if l.flags.contains(WPF_RESTORETOMAXIMIZED) { m.rcWork } else { l.rcNormalPosition };
        } else if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut RECT as _, size_of::<RECT>() as u32).is_err() {
            GetWindowRect(h, &mut r).ok()?;
        }
        let (p, w, a) = (m.rcMonitor, (m.rcMonitor.right - m.rcMonitor.left) as f32, (m.rcMonitor.bottom - m.rcMonitor.top) as f32);
        let (rw, ra) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
        (rw > 0.0 && ra > 0.0 && w > 0.0 && a > 0.0).then(|| ([(r.left - p.left) as f32 / w, (r.top - p.top) as f32 / a, rw / w, ra / a], rw / ra))
    }
}

/// Apps que corren de fondo: las que ponen un ícono junto al reloj de Windows.
pub fn de_fondo() -> Vec<Ventana> {
    let mut con_icono = programas_con_icono();
    // Los íconos del propio Windows no son apps que se abran.
    let propia = std::env::current_exe().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    con_icono.retain(|r| ![r"\explorer.exe", r"\securityhealthsystray.exe"].iter().any(|f| r.ends_with(f)) && *r != propia);
    let mut pids = vec![0u32; 2048];
    let mut usados = 0u32;
    if unsafe { K32EnumProcesses(pids.as_mut_ptr(), (pids.len() * 4) as u32, &mut usados) }.as_bool() {
        pids.truncate(usados as usize / 4);
    }
    let mut lista = Vec::new();
    for pid in pids {
        let (exe, app_id) = datos_proceso(pid);
        // Una vez por programa.
        if let Some(i) = con_icono.iter().position(|r| !exe.is_empty() && *r == exe.to_lowercase()) {
            con_icono.swap_remove(i);
            lista.push(Ventana { programa: nombre_programa(&exe), exe, app_id, ..Default::default() });
        }
    }
    lista
}

fn programas_con_icono() -> Vec<String> {
    let mut rutas = Vec::new();
    unsafe {
        let mut lista = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, w!(r"Control Panel\NotifyIconSettings"), None, KEY_READ, &mut lista).is_err() {
            return rutas;
        }
        for i in 0.. {
            let mut nombre = [0u16; 256];
            let mut n = nombre.len() as u32;
            if RegEnumKeyExW(lista, i, Some(PWSTR(nombre.as_mut_ptr())), &mut n, None, None, None, None).is_err() {
                break;
            }
            let mut ruta = [0u16; 1024];
            let mut largo = size_of_val(&ruta) as u32;
            if RegGetValueW(lista, PWSTR(nombre.as_mut_ptr()), w!("ExecutablePath"), RRF_RT_REG_SZ, None, Some(ruta.as_mut_ptr() as _), Some(&mut largo)).is_ok() {
                let r = ruta_real(&String::from_utf16_lossy(&ruta[..(largo as usize / 2).saturating_sub(1)])).to_lowercase();
                if !r.is_empty() && !rutas.contains(&r) {
                    rutas.push(r);
                }
            }
        }
        let _ = RegCloseKey(lista);
    }
    rutas
}

/// Windows anota algunas rutas como "{carpeta conocida}\app.exe".
fn ruta_real(r: &str) -> String {
    let Some((id, resto)) = r.strip_prefix('{').and_then(|r| r.split_once('}')) else { return r.into() };
    let Ok(id) = u128::from_str_radix(&id.replace('-', ""), 16) else { return r.into() };
    unsafe {
        SHGetKnownFolderPath(&GUID::from_u128(id), KNOWN_FOLDER_FLAG(0), None).map_or(r.into(), |p| {
            let t = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as _));
            t + resto
        })
    }
}

/// ¿Hay una ventana sobre esa zona? No cuentan las capas transparentes de otras apps.
pub fn tapada(zona: &RECT) -> bool {
    let mut si = false;
    recorrer(|h| {
        if si { return; }
        let Some(ex) = de_app(h, false) else { return };
        let mut r = RECT::default();
        let capa = ex.contains(WS_EX_LAYERED | WS_EX_TOPMOST);
        if capa || proceso(h) == std::process::id() || unsafe { IsIconic(h).as_bool() || GetWindowRect(h, &mut r).is_err() } {
            return;
        }
        // En las pruebas solo cuenta la ventana de prueba, no las de quien usa el equipo.
        #[cfg(feature = "pruebas")]
        if let Some(solo) = std::env::var_os("ORILLA_SOLO") {
            let mut t = [0u16; 64];
            let n = unsafe { GetWindowTextW(h, &mut t) } as usize;
            if String::from_utf16_lossy(&t[..n]) != solo.to_string_lossy() {
                return;
            }
        }
        si = r.left < zona.right && r.right > zona.left && r.top < zona.bottom && r.bottom > zona.top;
    });
    si
}

/// ¿La ventana activa ocupa toda la pantalla? (video, juego, presentación)
pub fn completa() -> bool {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() || proceso(h) == std::process::id() {
            return false;
        }
        // Una ventana maximizada también cubre la pantalla, pero conserva su marco.
        if IsZoomed(h).as_bool() && GetWindowLongPtrW(h, GWL_STYLE) as u32 & (WS_CAPTION.0 | WS_THICKFRAME.0) != 0 {
            return false;
        }
        // El escritorio y las pantallas del sistema también miden toda la pantalla.
        if clase_es(h, &["Progman", "WorkerW", "Windows.UI.Core.CoreWindow", "XamlExplorerHostIslandWindow", "ForegroundStaging"]) {
            return false;
        }
        let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m);
        let (mut r, p) = (RECT::default(), m.rcMonitor);
        m.dwFlags & 1 != 0 && GetWindowRect(h, &mut r).is_ok() && r.left <= p.left && r.top <= p.top && r.right >= p.right && r.bottom >= p.bottom
    }
}

/// Windows solo deja cambiar la ventana activa a quien recibió la última entrada:
/// un movimiento de mouse de 0 px cumple ese requisito.
pub fn enfocar(h: HWND) {
    let nada = INPUT { r#type: INPUT_MOUSE, ..Default::default() };
    unsafe {
        SendInput(&[nada], size_of::<INPUT>() as i32);
        let _ = SetForegroundWindow(h);
    }
}

pub fn al_frente() -> HWND {
    unsafe { GetForegroundWindow() }
}

/// Insiste un momento, así que va en otro hilo.
pub fn traer(id: isize) {
    std::thread::spawn(move || unsafe {
        let h = manejador(id);
        if IsIconic(h).as_bool() {
            let _ = ShowWindowAsync(h, SW_RESTORE);
        }
        enfocar(h);
        for _ in 0..15 {
            if GetForegroundWindow() == h || !IsWindow(Some(h)).as_bool() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
            let _ = SetForegroundWindow(h);
        }
    });
}

/// Al cambiar de escritorio, el teclado puede quedar en una barra o en nada: pasa a la ventana
/// que está más arriba.
pub fn enfocar_primera() {
    let (frente, abiertas) = (al_frente().0 as isize, lista(false));
    if !abiertas.iter().any(|v| v.id == frente)
        && let Some(v) = abiertas.iter().find(|v| !v.minimizada)
    {
        traer(v.id);
    }
}

pub fn existe(id: isize) -> bool {
    unsafe { IsWindow(Some(manejador(id))) }.as_bool()
}

pub fn minimizar(id: isize) {
    let _ = unsafe { ShowWindowAsync(manejador(id), SW_MINIMIZE) };
}

/// Cierre normal: la app puede preguntar si hay cambios sin guardar.
pub fn cerrar(id: isize) {
    let _ = unsafe { PostMessageW(Some(manejador(id)), WM_CLOSE, WPARAM(0), LPARAM(0)) };
}
