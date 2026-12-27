//! Lo que hace este programa cuando se llama orilla-aviso.exe. Lo ejecuta Claude Code en
//! cada evento (ver ganchos.rs) y le pasa a Orilla, por HTTP local, lo que recibe. Usos:
//!   (evento)           avisa y termina.
//!   PermissionRequest  espera a que la persona decida en Orilla y le devuelve la
//!                      decisión a Claude Code. Sin decisión no escribe nada.
//!   Esperar            queda en segundo plano cuando Claude termina, por si la persona
//!                      le escribe desde Orilla. El mensaje despierta al chat (salida 2).
//! Nunca falla: si Orilla no está abierta, Claude Code sigue como siempre.
use serde_json::Value;
use std::io::{Read, Write, stderr, stdin, stdout};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::process::exit;
use std::time::Duration;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
use windows::Win32::System::Threading::{INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};

const LIMITE: Duration = Duration::from_millis(2500); // Claude Code espera a que termine
const REINTENTO: Duration = Duration::from_secs(4); // Orilla cerrada o reiniciándose
/// Solo dice de dónde viene: Claude decide cuánto confiar, como con cualquier hook.
const MENSAJE: &str = "Mensaje escrito por la persona en Orilla (su app de escritorio, conectada a este chat con un hook de su configuración):\n\n";

/// ¿Con ese nombre se abrió?
pub fn soy() -> bool {
    std::env::current_exe().is_ok_and(|e| e.file_stem().is_some_and(|n| n.eq_ignore_ascii_case("orilla-aviso")))
}

fn variable(n: &str) -> String {
    std::env::var(n).unwrap_or_default().chars().filter(|c| !c.is_control()).collect()
}

/// Con qué termina el programa.
pub fn correr() -> i32 {
    if !variable("ORILLA_INTERNO").is_empty() {
        return 0; // preguntas de la propia Orilla
    }
    let uso = std::env::args().nth(1).unwrap_or_default();
    let (decide, espera) = (uso == "PermissionRequest", uso == "Esperar");
    // Solo la app de escritorio muestra su cuadro a la vez: en la terminal, esperar la trabaría.
    if (decide || espera) && variable("CLAUDE_CODE_ENTRYPOINT") != "claude-desktop" {
        return 0;
    }
    std::thread::spawn(move || {
        if decide || espera { esperar_a_claude() } else { std::thread::sleep(LIMITE) }
        exit(0);
    });
    let mut datos = vec![];
    if stdin().read_to_end(&mut datos).is_err() {
        return 0;
    }
    let casa = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)).unwrap_or_default();
    let origen = (variable("CLAUDE_CODE_ENTRYPOINT"), variable("CLAUDE_CODE_HOST_SESSION_ID"));
    if espera {
        loop {
            match enviar(&casa, "/esperar", &datos, &origen, None) {
                Some(None) => return 0, // siguió en Claude
                Some(Some(t)) => {
                    let _ = stderr().write_all(format!("{MENSAJE}{t}").as_bytes());
                    return 2;
                }
                None => std::thread::sleep(REINTENTO),
            }
        }
    }
    if decide {
        if let Some(Some(t)) = enviar(&casa, "/decidir", &datos, &origen, None) {
            let _ = stdout().write_all(t.as_bytes()).and_then(|_| stdout().flush());
        }
    } else {
        enviar(&casa, "/evento", &datos, &origen, Some(LIMITE));
    }
    0
}

/// None: no se pudo. Some(None): Orilla no tiene nada que decir.
fn enviar(casa: &Path, ruta: &str, datos: &[u8], (origen, chat): &(String, String), tope: Option<Duration>) -> Option<Option<String>> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(casa.join("avisos.json")).ok()?).ok()?;
    let (puerto, clave) = (u16::try_from(v["puerto"].as_u64()?).ok()?, v["clave"].as_str()?);
    let mut c = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], puerto)), LIMITE).ok()?;
    c.set_read_timeout(tope).ok()?;
    let cabecera = format!(
        "POST {ruta} HTTP/1.1\r\nHost: 127.0.0.1:{puerto}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\nx-orilla-clave: {clave}\r\nx-orilla-origen: {origen}\r\nx-orilla-chat: {chat}\r\n\r\n",
        datos.len()
    );
    c.write_all(cabecera.as_bytes()).ok()?;
    c.write_all(datos).ok()?;
    respuesta(&mut c)
}

fn respuesta(c: &mut impl Read) -> Option<Option<String>> {
    let (mut todo, mut b) = (vec![], [0u8; 4096]);
    let corte = loop {
        if let Some(i) = todo.windows(4).position(|v| v == b"\r\n\r\n") {
            break i + 4;
        }
        match c.read(&mut b).ok()? {
            0 => return None,
            n => todo.extend_from_slice(&b[..n]),
        }
    };
    let cabecera = String::from_utf8_lossy(&todo[..corte]).to_lowercase();
    let estado: u32 = cabecera.split(' ').nth(1)?.parse().ok()?;
    if !(200..300).contains(&estado) {
        return None;
    }
    let largo = cabecera.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|l| l.trim().parse::<usize>().ok());
    while largo.is_none_or(|l| todo.len() < corte + l) {
        match c.read(&mut b) {
            Ok(n) if n > 0 => todo.extend_from_slice(&b[..n]),
            _ if largo.is_none() => break,
            _ => return None, // se cortó
        }
    }
    let hasta = largo.map_or(todo.len(), |l| corte + l);
    Some((estado == 200).then(|| String::from_utf8_lossy(&todo[corte..hasta]).into()))
}

/// Si Claude Code se cierra, este programa no se queda solo.
fn esperar_a_claude() {
    let nunca = || loop { std::thread::park() };
    unsafe {
        let Ok(foto) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return nunca() };
        let mut p = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let (yo, mut padre) = (std::process::id(), 0);
        let mut hay = Process32FirstW(foto, &mut p).is_ok();
        while hay && padre == 0 {
            if p.th32ProcessID == yo {
                padre = p.th32ParentProcessID;
            }
            hay = Process32NextW(foto, &mut p).is_ok();
        }
        let _ = CloseHandle(foto);
        match OpenProcess(PROCESS_SYNCHRONIZE, false, padre) {
            Ok(h) => { WaitForSingleObject(h, INFINITE); }
            Err(_) => nunca(),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn entiende_lo_que_contesta_orilla() {
        let r = |t: &str| respuesta(&mut t.as_bytes());
        assert_eq!(r("HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhola\n"), Some(Some("hola\n".into())));
        assert_eq!(r("HTTP/1.1 200 OK\r\n\r\nsin largo"), Some(Some("sin largo".into())));
        assert_eq!(r("HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n"), Some(None));
        for malo in ["", "HTTP/1.1 403 No\r\n\r\n", "HTTP/1.1 200 OK\r\nContent-Length: 50\r\n\r\ncorto", "HTTP/1.1 200 OK\r\n"] {
            assert_eq!(r(malo), None, "{malo}");
        }
    }
}
