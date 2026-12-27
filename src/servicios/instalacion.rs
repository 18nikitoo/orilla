//! Lo que el instalador y el desinstalador le piden a este mismo programa: cerrar la Orilla
//! que esté abierta y limpiar lo que la versión anterior, con su navegador adentro, ya no usa.
use super::aplicaciones::carpeta;
use super::arranque;
use crate::ventanas::control::NOMBRE;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW, TerminateProcess};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, FindWindowW, GetClassNameW, GetWindowThreadProcessId, PostMessageW, WM_CLOSE};
use windows::core::{BOOL, PWSTR};

const A_LA_BUENA: Duration = Duration::from_secs(8);
const DE_GOLPE: Duration = Duration::from_secs(4);

/// Del programa anterior, dentro de su carpeta. "resources" va al final: mientras esté,
/// queda algo por limpiar.
const PROGRAMA: [&str; 21] = [
    "locales", "chrome_100_percent.pak", "chrome_200_percent.pak", "d3dcompiler_47.dll", "dxcompiler.dll", "dxil.dll", "electron_wer.dll", "ffmpeg.dll", "icudtl.dat", "libEGL.dll", "libGLESv2.dll",
    "LICENSE.electron.txt", "LICENSES.chromium.html", "resources.pak", "snapshot_blob.bin", "uninstallerIcon.ico", "v8_context_snapshot.bin", "vk_swiftshader.dll", "vk_swiftshader_icd.json", "vulkan-1.dll", "resources",
];
/// De su navegador, en la carpeta de Orilla. Lo de la persona (ajustes, tareas, notas,
/// páginas, fondos) no está acá. "Local State" va al final por lo mismo.
const NAVEGADOR: [&str; 30] = [
    "Partitions", "Cache", "Code Cache", "GPUCache", "GrShaderCache", "ShaderCache", "GraphiteDawnCache", "DawnCache", "DawnWebGPUCache", "DawnGraphiteCache", "GPUPersistentCache", "Network",
    "Shared Dictionary", "Local Storage", "Session Storage", "Extension State", "blob_storage", "Crashpad", "Preferences", "lockfile", "DIPS", "DIPS-wal", "DIPS-shm", "DIPS-journal",
    "SharedStorage", "SharedStorage-wal", "declarative_performance_observer.db", "declarative_performance_observer.db-journal", "nativo", "Local State",
];

struct Proceso {
    id: u32,
    padre: u32,
}

/// Los que corren desde esa carpeta, menos este y quien lo abrió: puede ser el desinstalador.
fn procesos(donde: &Path) -> Vec<Proceso> {
    let mut l = vec![];
    unsafe {
        let Ok(foto) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return l };
        let mut p = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let (yo, mut padre) = (std::process::id(), 0);
        let mut hay = Process32FirstW(foto, &mut p).is_ok();
        while hay {
            if p.th32ProcessID == yo {
                padre = p.th32ParentProcessID;
            } else if programa(p.th32ProcessID).is_some_and(|e| dentro(&e, donde)) {
                l.push(Proceso { id: p.th32ProcessID, padre: p.th32ParentProcessID });
            }
            hay = Process32NextW(foto, &mut p).is_ok();
        }
        let _ = CloseHandle(foto);
        l.retain(|p| p.id != padre);
    }
    l
}
fn programa(id: u32) -> Option<PathBuf> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let (mut t, mut n) = ([0u16; 1024], 1024);
        let r = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(t.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        r.ok().map(|_| String::from_utf16_lossy(&t[..n as usize]).into())
    }
}
/// Windows no distingue mayúsculas en los nombres.
fn dentro(programa: &Path, donde: &Path) -> bool {
    let chica = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    !donde.as_os_str().is_empty() && chica(programa).starts_with(chica(donde))
}
fn terminar(id: u32) {
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_TERMINATE, false, id) {
            let _ = TerminateProcess(p, 1);
            let _ = CloseHandle(p);
        }
    }
}

fn dueno(h: HWND) -> u32 {
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut id)) };
    id
}
fn cerrar_ventana(h: HWND) {
    let _ = unsafe { PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)) };
}
/// Las ventanas de la versión anterior: sin ellas, se despide sola y devuelve la barra.
unsafe extern "system" fn una_ventana(h: HWND, l: LPARAM) -> BOOL {
    let ids = unsafe { &*(l.0 as *const Vec<u32>) };
    let mut t = [0u16; 32];
    let n = unsafe { GetClassNameW(h, &mut t) } as usize;
    if String::from_utf16_lossy(&t[..n]).starts_with("Chrome_WidgetWin") && ids.contains(&dueno(h)) {
        cerrar_ventana(h);
    }
    true.into()
}

fn hasta_que(tope: Duration, listo: impl Fn() -> bool) -> bool {
    let fin = Instant::now() + tope;
    loop {
        if listo() {
            return true;
        }
        if Instant::now() > fin {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Cierra la Orilla instalada en esa carpeta, y también una suelta que esté abierta.
/// Primero se le pide; si no contesta, se corta. false: sigue abierta.
pub fn cerrar(donde: &Path) -> bool {
    let ids: Vec<u32> = procesos(donde).iter().map(|p| p.id).collect();
    let control = unsafe { FindWindowW(NOMBRE, NOMBRE) }.ok().filter(|h| !cfg!(feature = "pruebas") || ids.contains(&dueno(*h)));
    if let Some(h) = control {
        cerrar_ventana(h);
    }
    let _ = unsafe { EnumWindows(Some(una_ventana), LPARAM(&ids as *const _ as isize)) };
    let suelta = control.map(dueno);
    let listo = || procesos(donde).is_empty() && suelta.is_none_or(|id| programa(id).is_none());
    if hasta_que(A_LA_BUENA, listo) {
        return true;
    }
    // Primero las principales: las que abrieron ellas alcanzan a devolver la barra de Windows.
    let quedan = procesos(donde);
    for p in quedan.iter().filter(|p| !quedan.iter().any(|o| o.id == p.padre)) {
        terminar(p.id);
    }
    if let Some(id) = suelta {
        terminar(id);
    }
    if hasta_que(DE_GOLPE, listo) {
        return true;
    }
    procesos(donde).iter().for_each(|p| terminar(p.id));
    hasta_que(DE_GOLPE, listo)
}

/// En orden. Si algo está ocupado, el último espera a la próxima vez.
fn borrar(donde: &Path, nombres: &[&str]) {
    let Some((ultimo, antes)) = nombres.split_last() else { return };
    if !donde.join(ultimo).exists() {
        return;
    }
    let mut todo = true;
    for n in antes {
        todo &= quitar(&donde.join(n));
    }
    if todo {
        quitar(&donde.join(ultimo));
    }
}
fn quitar(cual: &Path) -> bool {
    let _ = if cual.is_dir() { fs::remove_dir_all(cual) } else { fs::remove_file(cual) };
    !cual.exists()
}

/// Lo que dejó la versión anterior. Solo lo hace la instalada, que tomó su lugar: una copia
/// suelta puede estar de visita.
pub fn limpiar() {
    let Some(donde) = arranque::instalada().and_then(|yo| yo.parent().map(PathBuf::from)) else { return };
    borrar(&donde, &PROGRAMA);
    borrar(&carpeta(), &NAVEGADOR);
    // Una copia de su instalador.
    if let Some(d) = std::env::var_os("LOCALAPPDATA") {
        let d = PathBuf::from(d).join("orilla-updater");
        quitar(&d.join("installer.exe"));
        let _ = fs::remove_dir(d); // solo si quedó vacía
    }
}

/// Al desinstalar, si la persona eligió borrar también sus ajustes.
pub fn borrar_todo() {
    let suya = carpeta();
    // Puede haber alguno esperando un mensaje para un chat.
    procesos(&suya).iter().for_each(|p| terminar(p.id));
    hasta_que(DE_GOLPE, || procesos(&suya).is_empty());
    let _ = fs::remove_dir_all(suya);
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;

    #[test]
    fn solo_lo_de_esa_carpeta() {
        let d = |a: &str, b: &str| dentro(Path::new(a), Path::new(b));
        assert!(d(r"C:\Users\Ana\Programs\orilla\Orilla.exe", r"c:\users\ana\programs\Orilla"));
        assert!(d(r"C:\p\orilla\resources\elevate.exe", r"C:\p\orilla\"));
        assert!(!d(r"C:\p\orilla-otra\Orilla.exe", r"C:\p\orilla") && !d(r"C:\p\Orilla.exe", ""));
    }

    #[test]
    fn no_borra_lo_de_la_persona() {
        for suyo in ["config.json", "tareas.json", "paginas.json", "avisos.json", "fondos", "orilla-aviso.exe", "orilla-hook.js"] {
            assert!(!NAVEGADOR.contains(&suyo));
        }
    }

    #[test]
    fn lo_ocupado_queda_para_despues() {
        let d = std::env::temp_dir().join(format!("orilla-limpia-{}", super::super::equipo::id_nuevo()));
        fs::create_dir_all(d.join("Cache/x")).unwrap();
        for n in ["Cache/x/1", "DIPS", "Local State", "config.json"] {
            fs::write(d.join(n), "").unwrap();
        }
        let ocupado = fs::OpenOptions::new().read(true).share_mode(0).open(d.join("DIPS")).unwrap();
        borrar(&d, &NAVEGADOR);
        assert!(!d.join("Cache").exists() && d.join("DIPS").exists() && d.join("Local State").exists());
        drop(ocupado);
        borrar(&d, &NAVEGADOR);
        assert_eq!(fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name()).collect::<Vec<_>>(), ["config.json"]);
        // Sin la señal, no hay nada que limpiar.
        fs::write(d.join("DIPS"), "").unwrap();
        borrar(&d, &NAVEGADOR);
        assert!(d.join("DIPS").exists());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn cierra_lo_que_corre_ahi() {
        let d = std::env::temp_dir().join(format!("orilla-cierra-{}", super::super::equipo::id_nuevo()));
        fs::create_dir_all(&d).unwrap();
        let exe = d.join("Orilla.exe");
        fs::copy(r"C:\Windows\System32\PING.EXE", &exe).unwrap();
        let mut p = std::process::Command::new(&exe).args(["-n", "30", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        assert_eq!(procesos(&d).iter().map(|p| p.id).collect::<Vec<_>>(), [p.id()]);
        terminar(p.id());
        p.wait().unwrap();
        assert!(cerrar(&d));
        fs::remove_dir_all(d).unwrap();
    }
}
