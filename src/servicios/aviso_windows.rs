//! El aviso de volumen y brillo del propio Windows: se esconde, porque Orilla
//! muestra el suyo. Es una ventana chica del Explorador, abajo al centro.
use std::cell::Cell;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

/// Cuánto rato un cambio justifica esconderlo: esa ventana también muestra otros avisos.
const VIGENCIA: Duration = Duration::from_millis(2500);

thread_local! {
    static AVISO: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static CAMBIO: Cell<Option<Instant>> = const { Cell::new(None) };
}

pub struct AvisoWindows([HWINEVENTHOOK; 2]);

impl AvisoWindows {
    /// Hay que rehacerlo cada vez que se reinicia el Explorador.
    pub fn vigilar() -> AvisoWindows {
        let mut pid = 0u32;
        unsafe {
            if let Ok(barra) = FindWindowW(w!("Shell_TrayWnd"), None) {
                GetWindowThreadProcessId(barra, Some(&mut pid));
            }
            let gancho = |evento| if pid == 0 { HWINEVENTHOOK::default() } else { SetWinEventHook(evento, evento, None, Some(al_evento), pid, 0, WINEVENT_OUTOFCONTEXT) };
            AvisoWindows([gancho(EVENT_OBJECT_SHOW), gancho(EVENT_OBJECT_LOCATIONCHANGE)])
        }
    }

    /// Acaba de cambiar el volumen o el brillo.
    pub fn hubo_cambio(&self) {
        CAMBIO.set(Some(Instant::now()));
        esconder(AVISO.get());
    }
}

impl Drop for AvisoWindows {
    fn drop(&mut self) {
        for g in self.0.iter().filter(|g| !g.is_invalid()) {
            let _ = unsafe { UnhookWinEvent(*g) };
        }
    }
}

unsafe extern "system" fn al_evento(_: HWINEVENTHOOK, _: u32, h: HWND, objeto: i32, _: i32, _: u32, _: u32) {
    if objeto == 0 && es_el_aviso(h) {
        AVISO.set(h);
        esconder(h);
    }
}

fn es_el_aviso(h: HWND) -> bool {
    if h.is_invalid() {
        return false;
    }
    if h == AVISO.get() {
        return true;
    }
    unsafe {
        let (mut clase, mut r) = ([0u16; 64], RECT::default());
        let n = GetClassNameW(h, &mut clase) as usize;
        if clase[..n] != *w!("XamlExplorerHostIslandWindow").as_wide() || GetWindowRect(h, &mut r).is_err() {
            return false;
        }
        let (ancho, alto) = (GetSystemMetrics(SM_CXSCREEN) as f32, GetSystemMetrics(SM_CYSCREEN) as f32);
        let (w, h, medio) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32, (r.left + r.right) as f32 / 2.0);
        w > 0.0 && w < ancho * 0.35 && h < alto * 0.2 && r.top as f32 > alto * 0.75 && (medio - ancho / 2.0).abs() < ancho * 0.05
    }
}

fn esconder(h: HWND) {
    let reciente = CAMBIO.get().is_some_and(|c| c.elapsed() < VIGENCIA);
    if reciente && !h.is_invalid() && unsafe { IsWindowVisible(h) }.as_bool() {
        let _ = unsafe { ShowWindowAsync(h, SW_HIDE) };
    }
}
