//! Reconoce Alt + Tab y Windows + Tab antes que Windows y avisa qué hacer. No guarda ni envía lo que se
//! escribe (ver modelos/teclas.rs). También recuerda en qué orden se usaron las ventanas.
use super::novedades::{Buzon, Novedad};
use crate::modelos::teclas::{Pulsada, Reglas};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::cell::{Cell, RefCell};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_HIGHEST};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Tecla sin uso: evita que soltar Alt abra el menú de la app, o soltar Windows el de Inicio.
const NEUTRA: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);
/// Windows quita el gancho sin avisar si alguna vez tardó, o al volver de suspender.
const OTRA_VEZ_MS: u32 = 20_000;
const VIGILAR: u32 = WM_APP + 1;

static REGLAS: Mutex<Reglas> = Mutex::new(Reglas::nuevas());
static HILO: AtomicU32 = AtomicU32::new(0);
static RECIENTES: Mutex<Vec<isize>> = Mutex::new(Vec::new());

thread_local! {
    static BUZON: RefCell<Option<Buzon>> = const { RefCell::new(None) };
    static GANCHO: Cell<Option<HHOOK>> = const { Cell::new(None) };
}

fn reglas<R>(f: impl FnOnce(&mut Reglas) -> R) -> R {
    f(&mut REGLAS.lock().unwrap_or_else(|e| e.into_inner()))
}
fn abajo(k: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(k.0 as i32) < 0 }
}

/// Lo prende o lo apaga. El hilo se crea recién la primera vez que hace falta.
pub fn vigilar(alt: bool, windows: bool, buzon: &Buzon) {
    let si = alt || windows;
    let cambia = reglas(|r| (std::mem::replace(&mut r.activo, alt), std::mem::replace(&mut r.con_windows, windows)) != (alt, windows));
    if !cambia {
        return;
    }
    if !alt {
        terminar();
    }
    match HILO.load(Ordering::Acquire) {
        0 if si => {
            let buzon = buzon.clone();
            let _ = std::thread::Builder::new().stack_size(256 * 1024).spawn(move || escuchar(buzon));
        }
        0 => {}
        h => { let _ = unsafe { PostThreadMessageW(h, VIGILAR, WPARAM(0), LPARAM(0)) }; }
    }
}

/// Orilla contestó: ya está armando la lista.
pub fn contestar() {
    reglas(|r| r.pedido = None);
}
/// Lo mismo, para Windows + Tab.
pub fn contestar_windows() {
    reglas(|r| r.llamada = None);
}
pub fn terminar() {
    reglas(Reglas::terminar);
}
/// Alt se soltó donde no se puede ver, como en la pantalla de bloqueo.
pub fn se_perdio() -> bool {
    reglas(|r| r.abierto) && !alt_abajo()
}
pub fn alt_abajo() -> bool {
    abajo(VK_MENU)
}
/// De la última ventana usada a la más antigua.
pub fn recientes() -> Vec<isize> {
    RECIENTES.lock().map(|r| r.clone()).unwrap_or_default()
}

/// Una tecla que no hace nada, mientras Alt o Windows sigue apretada.
pub fn neutra() {
    pulsar(&[NEUTRA]);
}

/// Aprieta esas teclas en orden y las suelta al revés.
pub fn pulsar(teclas: &[VIRTUAL_KEY]) {
    let tecla = |k: &VIRTUAL_KEY, suelta: KEYBD_EVENT_FLAGS| {
        let otra = if [VK_LEFT, VK_RIGHT, VK_LWIN].contains(k) { KEYEVENTF_EXTENDEDKEY } else { Default::default() };
        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: *k, dwFlags: otra | suelta, ..Default::default() } } }
    };
    let todas: Vec<INPUT> = teclas.iter().map(|k| tecla(k, Default::default())).chain(teclas.iter().rev().map(|k| tecla(k, KEYEVENTF_KEYUP))).collect();
    unsafe { SendInput(&todas, size_of::<INPUT>() as i32) };
}

fn escuchar(buzon: Buzon) {
    BUZON.set(Some(buzon));
    unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        usada(GetForegroundWindow());
        SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(al_frente), 0, 0, WINEVENT_OUTOFCONTEXT);
        let mut m = MSG::default();
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE); // crea la cola antes de que alguien le escriba
        HILO.store(GetCurrentThreadId(), Ordering::Release);
        SetTimer(None, 0, OTRA_VEZ_MS, None);
        poner_gancho();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            match m.message {
                VIGILAR => poner_gancho(),
                WM_TIMER if !reglas(|r| r.ocupadas()) => poner_gancho(),
                _ => { DispatchMessageW(&m); }
            }
        }
    }
}

fn poner_gancho() {
    unsafe {
        if let Some(g) = GANCHO.take() {
            let _ = UnhookWindowsHookEx(g);
        }
        let si = reglas(|r| {
            r.olvidar();
            r.activo || r.con_windows
        });
        if si {
            GANCHO.set(SetWindowsHookExW(WH_KEYBOARD_LL, Some(al_teclear), GetModuleHandleW(None).ok().map(Into::into), 0).ok());
        }
    }
}

unsafe extern "system" fn al_teclear(codigo: i32, m: WPARAM, datos: LPARAM) -> LRESULT {
    if codigo == 0 {
        let k = unsafe { &*(datos.0 as *const KBDLLHOOKSTRUCT) };
        let (traga, paso) = reglas(|r| {
            if !r.interesa(k.vkCode) {
                return (false, None);
            }
            let p = Pulsada {
                vk: k.vkCode, baja: !k.flags.contains(LLKHF_UP), alt: k.flags.contains(LLKHF_ALTDOWN),
                ctrl: abajo(VK_CONTROL), windows: abajo(VK_LWIN) || abajo(VK_RWIN), mayus: abajo(VK_SHIFT),
            };
            r.tecla(p, juego_completo)
        });
        if let Some(p) = paso {
            BUZON.with_borrow(|b| b.iter().for_each(|b| b.mandar(Novedad::Tecla(p))));
        }
        if traga {
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, codigo, m, datos) }
}

/// Encima de un juego a pantalla completa no se ve nada.
fn juego_completo() -> bool {
    unsafe { SHQueryUserNotificationState() }.is_ok_and(|e| e == QUNS_RUNNING_D3D_FULL_SCREEN)
}

unsafe extern "system" fn al_frente(_: HWINEVENTHOOK, _: u32, h: HWND, _: i32, _: i32, _: u32, _: u32) {
    usada(h);
}

fn usada(h: HWND) {
    if let Ok(mut r) = RECIENTES.lock() {
        let h = h.0 as isize;
        r.retain(|x| *x != h);
        r.insert(0, h);
        r.truncate(100);
    }
}
