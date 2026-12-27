//! El clic derecho en una parte vacía del escritorio, y las órdenes para el Explorador.
//! Encima de un ícono, o con Mayús, el menú sigue siendo el de Windows.
use super::novedades::{Buzon, Novedad};
use crate::modelos::escritorio::{Estado, Hace, Orden};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::time::Duration;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::System::Com::*;
use windows::Win32::System::DataExchange::{IsClipboardFormatAvailable, RegisterClipboardFormatW};
use windows::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE, VirtualAllocEx, VirtualFreeEx};
use windows::Win32::System::Threading::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{GUID, HSTRING, Interface, PCWSTR, Result, w};

/// Firma el clic que se le pasa a Windows, para no atajarlo de nuevo.
const PROPIO: usize = 0x6F72_696C;
/// Windows quita el gancho sin avisar si alguna vez tardó.
const OTRA_VEZ_MS: u32 = 20_000;
const VIGILAR: u32 = WM_APP + 1;
const LVM_HITTEST: u32 = 0x1012;
// Las órdenes del propio Explorador.
const PEGAR: usize = 0x701A;
const MOSTRAR_ICONOS: usize = 0x7402;

static ACTIVO: AtomicBool = AtomicBool::new(false);
static HILO: AtomicU32 = AtomicU32::new(0);
/// La ventana del menú mientras está abierto: un clic en otra parte lo cierra.
static ABIERTO: AtomicIsize = AtomicIsize::new(0);

thread_local! {
    static BUZON: RefCell<Option<Buzon>> = const { RefCell::new(None) };
    static GANCHO: Cell<Option<HHOOK>> = const { Cell::new(None) };
    static ATAJADO: Cell<bool> = const { Cell::new(false) }; // se tragó el apretar: falta el soltar
}

/// Lo prende o lo apaga. El hilo se crea recién la primera vez que hace falta.
pub fn vigilar(si: bool, buzon: &Buzon) {
    if ACTIVO.swap(si, Ordering::AcqRel) == si {
        return;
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

pub fn abierto(ventana: Option<HWND>) {
    ABIERTO.store(ventana.map_or(0, |v| v.0 as isize), Ordering::Release);
}

fn escuchar(buzon: Buzon) {
    BUZON.set(Some(buzon));
    unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        let mut m = MSG::default();
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE); // crea la cola antes de que alguien le escriba
        HILO.store(GetCurrentThreadId(), Ordering::Release);
        SetTimer(None, 0, OTRA_VEZ_MS, None);
        poner_gancho();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            match m.message {
                VIGILAR => poner_gancho(),
                WM_TIMER if !ATAJADO.get() => poner_gancho(),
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
        ATAJADO.set(false);
        if ACTIVO.load(Ordering::Acquire) {
            GANCHO.set(SetWindowsHookExW(WH_MOUSE_LL, Some(al_tocar), GetModuleHandleW(None).ok().map(Into::into), 0).ok());
        }
    }
}

fn mandar(n: Novedad) {
    BUZON.with_borrow(|b| if let Some(b) = b { b.mandar(n) });
}

unsafe extern "system" fn al_tocar(codigo: i32, m: WPARAM, datos: LPARAM) -> LRESULT {
    let que = m.0 as u32;
    if codigo == 0 && que != WM_MOUSEMOVE {
        let d = unsafe { &*(datos.0 as *const MSLLHOOKSTRUCT) };
        if d.dwExtraInfo != PROPIO {
            if matches!(que, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_MOUSEWHEEL) {
                let menu = ABIERTO.load(Ordering::Acquire);
                if menu != 0 && unsafe { WindowFromPoint(d.pt) }.0 as isize != menu {
                    mandar(Novedad::FueraDelMenu);
                }
            }
            if que == WM_RBUTTONDOWN && unsafe { GetAsyncKeyState(VK_SHIFT.0 as i32) } >= 0 && vacio(d.pt) {
                ATAJADO.set(true);
                return LRESULT(1);
            }
            if que == WM_RBUTTONUP && ATAJADO.replace(false) {
                let (p, buzon) = (d.pt, BUZON.with_borrow(Clone::clone));
                // El Explorador puede demorarse en contestar, y el gancho no puede esperarlo.
                en_hilo(move || {
                    let e = estado();
                    if let Some(b) = buzon {
                        b.mandar(Novedad::Escritorio(p, e));
                    }
                });
                return LRESULT(1);
            }
        }
    }
    unsafe { CallNextHookEx(None, codigo, m, datos) }
}

fn clase(h: HWND) -> String {
    let mut c = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut c) } as usize;
    String::from_utf16_lossy(&c[..n])
}

/// ¿Es el escritorio, y no hay un ícono ahí? Ante la duda, no: que lo atienda Windows.
pub fn vacio(p: POINT) -> bool {
    unsafe {
        let h = WindowFromPoint(p);
        let vista = match clase(h).as_str() {
            "SHELLDLL_DefView" => h, // con los íconos escondidos
            "SysListView32" => GetParent(h).unwrap_or_default(),
            _ => return false,
        };
        if clase(vista) != "SHELLDLL_DefView" || !matches!(clase(GetParent(vista).unwrap_or_default()).as_str(), "Progman" | "WorkerW") {
            return false;
        }
        h == vista || sin_icono(h, p) == Some(true)
    }
}

/// La lista vive en el Explorador: la pregunta y la respuesta van en memoria suya.
unsafe fn sin_icono(lista: HWND, p: POINT) -> Option<bool> {
    #[repr(C)]
    struct Toque { p: POINT, marcas: u32, item: i32, sub: i32, grupo: i32 }
    unsafe {
        let mut t = Toque { p, marcas: 0, item: -1, sub: 0, grupo: 0 };
        ScreenToClient(lista, &mut t.p).ok().ok()?;
        let mut pid = 0;
        GetWindowThreadProcessId(lista, Some(&mut pid));
        let proceso = OpenProcess(PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE, false, pid).ok()?;
        let largo = size_of::<Toque>();
        let alla = VirtualAllocEx(proceso, None, largo, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        let mut contesto = false;
        if !alla.is_null() {
            let mut r = 0usize;
            contesto = WriteProcessMemory(proceso, alla, &t as *const _ as _, largo, None).is_ok()
                && SendMessageTimeoutW(lista, LVM_HITTEST, WPARAM(0), LPARAM(alla as isize), SMTO_ABORTIFHUNG | SMTO_BLOCK, 80, Some(&mut r)).0 != 0
                && ReadProcessMemory(proceso, alla, &mut t as *mut _ as _, largo, None).is_ok();
            // Si no contestó, todavía puede escribir ahí: esos bytes se dejan.
            if contesto {
                let _ = VirtualFreeEx(proceso, alla, 0, MEM_RELEASE);
            }
        }
        let _ = CloseHandle(proceso);
        contesto.then_some(t.item < 0)
    }
}

// --- El Explorador ---

fn en_hilo(f: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        f();
        CoUninitialize();
    });
}

/// La vista del escritorio, dentro del Explorador, y su ventana.
fn vista() -> Result<(IFolderView2, IShellView, HWND)> {
    unsafe {
        let abiertas: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
        let (nada, mut h) = (VARIANT::default(), 0i32);
        let escritorio = abiertas.FindWindowSW(&VARIANT::from(CSIDL_DESKTOP as i32), &nada, SWC_DESKTOP, &mut h, SWFO_NEEDDISPATCH)?;
        let nav: IShellBrowser = escritorio.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
        let v = nav.QueryActiveShellView()?;
        let ventana = v.GetWindow()?;
        Ok((v.cast()?, v, ventana))
    }
}

const ORDENES: [(Orden, u32); 4] = [(Orden::Nombre, 10), (Orden::Tamano, 12), (Orden::Tipo, 4), (Orden::Fecha, 14)];
fn columna(pid: u32) -> PROPERTYKEY {
    PROPERTYKEY { fmtid: GUID::from_u128(0xB725F130_47EF_101A_A5F1_02608C9EEBAC), pid }
}

fn estado() -> Estado {
    let pega = unsafe { [15, RegisterClipboardFormatW(w!("Shell IDList Array")), RegisterClipboardFormatW(w!("FileGroupDescriptorW"))].iter().any(|f| IsClipboardFormatAvailable(*f).is_ok()) };
    let de_fabrica = Estado { iconos: 48, organiza: false, alinea: true, muestra: true, orden: None, pega };
    let leer = || -> Result<Estado> {
        unsafe {
            let (carpeta, v, _) = vista()?;
            // Como en Windows: tocar lo vacío suelta lo que estaba elegido.
            let _ = v.SelectItem(std::ptr::null(), SVSI_DESELECTOTHERS.0 as u32);
            let (mut modo, mut iconos) = (Default::default(), 0);
            carpeta.GetViewModeAndIconSize(&mut modo, &mut iconos)?;
            let marcas = carpeta.GetCurrentFolderFlags()?;
            let tiene = |m: FOLDERFLAGS| marcas & m.0 as u32 != 0;
            let mut l = [SORTCOLUMN::default()];
            let orden = carpeta.GetSortColumns(&mut l).ok().and_then(|_| ORDENES.iter().find(|o| columna(o.1) == l[0].propkey)).map(|o| o.0);
            Ok(Estado { iconos, organiza: tiene(FWF_AUTOARRANGE), alinea: tiene(FWF_SNAPTOGRID), muestra: !tiene(FWF_NOICONS), orden, pega })
        }
    };
    leer().unwrap_or(de_fabrica)
}

/// p: dónde se había hecho clic.
pub fn hacer(que: Hace, e: Estado, p: POINT) {
    en_hilo(move || { let _ = hacer_ya(que, e, p); });
}

fn hacer_ya(que: Hace, e: Estado, p: POINT) -> Result<()> {
    unsafe {
        let marca = |m: FOLDERFLAGS, si: bool| vista()?.0.SetCurrentFolderFlags(m.0 as u32, if si { m.0 as u32 } else { 0 });
        match que {
            Hace::Iconos(n) => vista()?.0.SetViewModeAndIconSize(FVM_ICON, n)?,
            Hace::Organizar => marca(FWF_AUTOARRANGE, !e.organiza)?,
            Hace::Alinear => marca(FWF_SNAPTOGRID, !e.alinea)?,
            Hace::Mostrar => PostMessageW(Some(vista()?.2), WM_COMMAND, WPARAM(MOSTRAR_ICONOS), LPARAM(0))?,
            Hace::Ordenar(o) => {
                // Lo más nuevo y lo más grande, primero.
                let hacia = if matches!(o, Orden::Tamano | Orden::Fecha) { SORT_DESCENDING } else { SORT_ASCENDING };
                let pid = ORDENES.iter().find(|x| x.0 == o).map_or(10, |x| x.1);
                vista()?.0.SetSortColumns(&[SORTCOLUMN { propkey: columna(pid), direction: hacia }])?;
            }
            Hace::Actualizar => vista()?.1.Refresh()?,
            Hace::Pegar => {
                let (_, _, h) = vista()?;
                super::ventanas::enfocar(GetAncestor(h, GA_ROOT));
                PostMessageW(Some(h), WM_COMMAND, WPARAM(PEGAR), LPARAM(0))?;
            }
            Hace::Carpeta | Hace::Texto => {
                let ruta = crear(&carpeta()?, que == Hace::Texto)?;
                nombrar(&ruta)?;
            }
            Hace::Terminal => {
                let aqui = HSTRING::from(carpeta()?.as_os_str());
                let abrir = |que: PCWSTR, con: &HSTRING| ShellExecuteW(None, w!("open"), que, con, &aqui, SW_SHOWNORMAL).0 as usize > 32;
                if !abrir(w!("wt.exe"), &HSTRING::from(format!("-d \"{}\"", carpeta()?.display()))) {
                    abrir(w!("powershell.exe"), &HSTRING::new());
                }
            }
            Hace::Pantalla => super::equipo::abrir_enlace("ms-settings:display"),
            Hace::Personalizar => super::equipo::abrir_enlace("ms-settings:personalization"),
            Hace::Mas => {
                let _ = SetCursorPos(p.x, p.y);
                let boton = |f| INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: f, dwExtraInfo: PROPIO, ..Default::default() } } };
                let mayus = |f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_SHIFT, dwFlags: f, ..Default::default() } } };
                let largo = size_of::<INPUT>() as i32;
                // Sin Mayús, Windows 11 abre su menú resumido, que repite casi todo lo del nuestro.
                SendInput(&[mayus(KEYBD_EVENT_FLAGS(0)), boton(MOUSEEVENTF_RIGHTDOWN), boton(MOUSEEVENTF_RIGHTUP)], largo);
                std::thread::sleep(Duration::from_millis(150)); // el Explorador la mira al abrirlo
                SendInput(&[mayus(KEYEVENTF_KEYUP)], largo);
            }
        }
    }
    Ok(())
}

fn carpeta() -> Result<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None)?;
        let t = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as _));
        Ok(t.into())
    }
}

/// Nunca pisa algo que ya existe: le agrega un número.
fn crear(donde: &Path, texto: bool) -> std::io::Result<PathBuf> {
    let (nombre, fin) = if texto { ("Nuevo documento de texto", ".txt") } else { ("Nueva carpeta", "") };
    for n in 1..1000 {
        let ruta = donde.join(if n == 1 { format!("{nombre}{fin}") } else { format!("{nombre} ({n}){fin}") });
        let hecho = if texto { std::fs::File::create_new(&ruta).map(drop) } else { std::fs::create_dir(&ruta) };
        match hecho {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            r => return r.map(|_| ruta),
        }
    }
    Err(std::io::ErrorKind::AlreadyExists.into())
}

/// Lo deja listo para escribirle el nombre, apenas el Explorador lo muestre.
fn nombrar(ruta: &Path) -> Result<()> {
    unsafe {
        let (carpeta, v, h) = vista()?;
        let entero: *mut ITEMIDLIST = ILCreateFromPathW(&HSTRING::from(ruta.as_os_str()));
        if entero.is_null() {
            return Ok(());
        }
        let hijo = ILFindLastID(entero);
        for _ in 0..25 {
            if carpeta.GetItemPosition(hijo).is_ok() {
                super::ventanas::enfocar(GetAncestor(h, GA_ROOT));
                let _ = v.SelectItem(hijo, (SVSI_EDIT.0 | SVSI_DESELECTOTHERS.0 | SVSI_ENSUREVISIBLE.0 | SVSI_FOCUSED.0) as u32);
                break;
            }
            std::thread::sleep(Duration::from_millis(60));
        }
        ILFree(Some(entero));
        Ok(())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lo_nuevo_no_pisa_lo_que_hay() {
        let d = std::env::temp_dir().join(format!("orilla-escritorio-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let nombre = |r: PathBuf| r.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!([crear(&d, false).unwrap(), crear(&d, false).unwrap()].map(nombre), ["Nueva carpeta", "Nueva carpeta (2)"]);
        assert_eq!([crear(&d, true).unwrap(), crear(&d, true).unwrap()].map(nombre), ["Nuevo documento de texto.txt", "Nuevo documento de texto (2).txt"]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// Solo mira el escritorio de verdad: cargo test -- --ignored lee_el_escritorio --nocapture
    #[test]
    #[ignore]
    fn lee_el_escritorio() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        let (carpeta, _, h) = vista().expect("la vista del escritorio");
        println!("{:?}", estado());
        // Aunque lo tape otra ventana, la lista contesta por sus propios puntos.
        unsafe {
            let lista = FindWindowExW(Some(h), None, w!("SysListView32"), None).unwrap();
            let mira = |x: i32, y: i32| {
                let mut p = POINT { x, y };
                let _ = windows::Win32::Graphics::Gdi::ClientToScreen(lista, &mut p);
                sin_icono(lista, p)
            };
            let n = carpeta.ItemCount(SVGIO_ALLVIEW).unwrap();
            for i in 0..n {
                let p = carpeta.GetItemPosition(carpeta.Item(i).unwrap()).unwrap();
                assert_eq!(mira(p.x + 24, p.y + 24), Some(false), "ícono {i} en {p:?}");
            }
            let mut r = RECT::default();
            GetClientRect(lista, &mut r).unwrap();
            println!("{n} íconos bien; abajo a la derecha, vacío: {:?}", mira(r.right - 4, r.bottom - 4));
        }
    }

    /// Hace clic de verdad en `ORILLA_PUNTO` ("x,y", vacío y a la vista) y cierra lo que se abra.
    #[test]
    #[ignore]
    fn mas_abre_el_menu_completo() {
        let punto = std::env::var("ORILLA_PUNTO").expect("ORILLA_PUNTO");
        let (x, y) = punto.split_once(',').unwrap();
        let p = POINT { x: x.parse().unwrap(), y: y.parse().unwrap() };
        unsafe {
            let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            assert!(vacio(p), "ahí no se ve el escritorio");
            let mut antes = POINT::default();
            let _ = GetCursorPos(&mut antes);
            hacer_ya(Hace::Mas, estado(), p).unwrap();
            std::thread::sleep(Duration::from_millis(900));
            let completo = FindWindowW(w!("#32768"), None).is_ok_and(|h| IsWindowVisible(h).as_bool());
            let suelta = GetAsyncKeyState(VK_SHIFT.0 as i32) >= 0;
            let escape = |f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_ESCAPE, dwFlags: f, ..Default::default() } } };
            SendInput(&[escape(KEYBD_EVENT_FLAGS(0)), escape(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32);
            let _ = SetCursorPos(antes.x, antes.y);
            assert!(completo && suelta, "completo: {completo}, Mayús suelta: {suelta}");
        }
    }

    /// Pide lo que ya está puesto: nada tiene que moverse.
    #[test]
    #[ignore]
    fn el_explorador_acepta_las_ordenes() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        let lugares = || unsafe {
            let c = vista().unwrap().0;
            (0..c.ItemCount(SVGIO_ALLVIEW).unwrap()).map(|i| c.GetItemPosition(c.Item(i).unwrap()).unwrap()).map(|p| (p.x, p.y)).collect::<Vec<_>>()
        };
        let (e, antes) = (estado(), lugares());
        let p = POINT::default();
        hacer_ya(Hace::Iconos(e.iconos), e, p).unwrap();
        hacer_ya(Hace::Alinear, Estado { alinea: !e.alinea, ..e }, p).unwrap();
        hacer_ya(Hace::Organizar, Estado { organiza: !e.organiza, ..e }, p).unwrap();
        hacer_ya(Hace::Actualizar, e, p).unwrap();
        std::thread::sleep(Duration::from_millis(1500));
        assert_eq!((estado(), lugares()), (e, antes));
        println!("{:?}", carpeta().unwrap());
    }
}
