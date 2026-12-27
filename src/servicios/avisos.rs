//! Recibe los avisos de Claude Code. Sus hooks ejecutan orilla-aviso.exe, que manda cada
//! evento por HTTP local (solo 127.0.0.1, con una clave que solo conocen Orilla y el hook).
//!
//! El puerto y la clave están en ~/.orilla/avisos.json, uno solo para las dos versiones de
//! Orilla: si la otra está abierta, los avisos son suyos y esta los toma cuando se cierra.
use super::equipo::al_azar;
use super::historial;
use super::novedades::{Buzon, Novedad, aparte};
use crate::modelos::charlas::{Quien, corto, proyecto};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const MAX_CUERPO: usize = 4 * 1024 * 1024; // el último mensaje de Claude viene entero
const MAX_CABECERA: usize = 16 * 1024;
const VIGILAR: Duration = Duration::from_secs(2);
const REVISAR: Duration = Duration::from_millis(1500);

pub enum Llega {
    Suceso(Value, Quien),
    /// Quedan esperando con ese número de conexión.
    Decidir(u64, Value, Quien),
    Esperar(u64, Value, Quien),
    /// Se fue quien esperaba.
    Corte(u64),
    /// Se respondió en Claude.
    Resuelta(u64),
    /// ¿Los avisos llegan a esta Orilla?
    Mios(bool),
}

type Conexiones = Arc<Mutex<HashMap<u64, TcpStream>>>;

pub struct Avisos {
    conexiones: Conexiones,
    archivo: PathBuf,
    puerto: Arc<Mutex<Option<u16>>>, // el nuestro, si está anotado
}

/// (puerto, clave) anotados.
fn anotado(archivo: &Path) -> Option<u16> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(archivo).ok()?).ok()?;
    u16::try_from(v["puerto"].as_u64()?).ok()
}
fn vive(puerto: u16) -> bool {
    TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], puerto)), Duration::from_millis(300)).is_ok()
}

impl Avisos {
    pub fn nuevos(carpeta: &Path, buzon: Buzon) -> Avisos {
        let a = Avisos { conexiones: Conexiones::default(), archivo: carpeta.join("avisos.json"), puerto: Arc::default() };
        let (conexiones, archivo, puerto) = (a.conexiones.clone(), a.archivo.clone(), a.puerto.clone());
        aparte(move || vigilar(&archivo, &puerto, &conexiones, &buzon));
        a
    }

    /// texto: lo que se le devuelve a Claude Code. None: nada que decir.
    pub fn contestar(&self, id: u64, texto: Option<String>) {
        if let Some(c) = self.conexiones.lock().ok().and_then(|mut m| m.remove(&id)) {
            contestar(c, if texto.is_some() { 200 } else { 204 }, &texto.unwrap_or_default());
        }
    }
}

impl Drop for Avisos {
    fn drop(&mut self) {
        let mio = self.puerto.lock().ok().and_then(|p| *p);
        if mio.is_some() && anotado(&self.archivo) == mio {
            let _ = std::fs::remove_file(&self.archivo);
        }
    }
}

/// Toma los avisos cuando nadie más los recibe, y los suelta si otra Orilla se abre.
fn vigilar(archivo: &Path, puerto: &Mutex<Option<u16>>, conexiones: &Conexiones, buzon: &Buzon) {
    let mut servidor: Option<(u16, Arc<AtomicBool>)> = None;
    let mut mios = None;
    loop {
        let quien = anotado(archivo);
        // Se anotó otra Orilla, o borraron el archivo.
        if servidor.is_none() || quien != servidor.as_ref().map(|s| s.0) {
            let hay_otra = quien.is_some_and(vive);
            if let Some((p, sigue)) = servidor.take() {
                sigue.store(false, SeqCst);
                let _ = vive(p); // despierta al que atiende, para que termine
                // Los que esperaban vuelven a buscar a Orilla solos.
                if let Ok(mut m) = conexiones.lock() {
                    m.drain().for_each(|(_, c)| drop(c.shutdown(std::net::Shutdown::Both)));
                }
            }
            if !hay_otra {
                servidor = escuchar(conexiones, buzon, archivo);
            }
        }
        if let Ok(mut p) = puerto.lock() {
            *p = servidor.as_ref().map(|s| s.0);
        }
        if mios != Some(servidor.is_some()) {
            mios = Some(servidor.is_some());
            buzon.mandar(Novedad::Claude(Llega::Mios(servidor.is_some())));
        }
        std::thread::sleep(VIGILAR);
    }
}

fn escuchar(conexiones: &Conexiones, buzon: &Buzon, archivo: &Path) -> Option<(u16, Arc<AtomicBool>)> {
    static CUENTA: AtomicU64 = AtomicU64::new(1_000_000); // no se confunden con los avisos
    let oido = TcpListener::bind(("127.0.0.1", 0)).ok()?; // puerto libre al azar
    let puerto = oido.local_addr().ok()?.port();
    let clave: Arc<str> = al_azar().into();
    let _ = std::fs::create_dir_all(archivo.parent()?);
    std::fs::write(archivo, json!({ "puerto": puerto, "clave": &*clave }).to_string()).ok()?;
    let sigue = Arc::new(AtomicBool::new(true));
    let (vivo, conexiones, buzon) = (sigue.clone(), conexiones.clone(), buzon.clone());
    aparte(move || {
        for c in oido.incoming().flatten() {
            if !vivo.load(SeqCst) {
                return;
            }
            let (clave, conexiones, buzon) = (clave.clone(), conexiones.clone(), buzon.clone());
            aparte(move || {
                atender(c, &clave, CUENTA.fetch_add(1, SeqCst), &conexiones, &buzon);
            });
        }
    });
    Some((puerto, sigue))
}

struct Pedido {
    ruta: String,
    cabeceras: HashMap<String, String>,
    cuerpo: Vec<u8>,
}

fn leer(c: &mut impl Read) -> Option<Pedido> {
    let (mut datos, mut trozo) = (Vec::new(), [0u8; 8192]);
    let fin = loop {
        let n = c.read(&mut trozo).ok().filter(|n| *n > 0)?;
        datos.extend_from_slice(&trozo[..n]);
        if let Some(i) = datos.windows(4).position(|v| v == b"\r\n\r\n") {
            break i;
        }
        if datos.len() > MAX_CABECERA {
            return None;
        }
    };
    let cabecera = String::from_utf8_lossy(&datos[..fin]).into_owned();
    let mut lineas = cabecera.split("\r\n");
    let mut primera = lineas.next()?.split(' ');
    let ruta = (primera.next() == Some("POST")).then(|| primera.next()).flatten()?.to_string();
    let cabeceras: HashMap<String, String> = lineas.filter_map(|l| l.split_once(':')).map(|(k, v)| (k.trim().to_lowercase(), v.trim().to_string())).collect();
    let largo: usize = cabeceras.get("content-length")?.parse().ok().filter(|l| *l <= MAX_CUERPO)?;
    let mut cuerpo = datos.split_off(fin + 4);
    while cuerpo.len() < largo {
        let n = c.read(&mut trozo).ok().filter(|n| *n > 0)?;
        cuerpo.extend_from_slice(&trozo[..n]);
    }
    cuerpo.truncate(largo);
    Some(Pedido { ruta, cabeceras, cuerpo })
}

fn contestar(mut c: TcpStream, codigo: u16, texto: &str) {
    let motivo = match codigo { 200 => "OK", 204 => "No Content", _ => "Forbidden" };
    let largo = if codigo == 204 { String::new() } else { format!("Content-Length: {}\r\n", texto.len()) };
    let _ = c.write_all(format!("HTTP/1.1 {codigo} {motivo}\r\nContent-Type: text/plain; charset=utf-8\r\n{largo}Connection: close\r\n\r\n{texto}").as_bytes());
    let _ = c.shutdown(std::net::Shutdown::Write);
}

fn atender(mut c: TcpStream, clave: &str, id: u64, conexiones: &Conexiones, buzon: &Buzon) -> Option<()> {
    let _ = c.set_read_timeout(Some(Duration::from_secs(5)));
    let Some(p) = leer(&mut c).filter(|p| p.cabeceras.get("x-orilla-clave").is_some_and(|k| k == clave)) else {
        contestar(c, 403, "");
        return None;
    };
    let de = |k: &str, n| p.cabeceras.get(k).map(|t| corto(t, n)).unwrap_or_default();
    let datos: Option<Value> = serde_json::from_slice(&p.cuerpo).ok();
    let espera = matches!(p.ruta.as_str(), "/decidir" | "/esperar") && datos.is_some();
    let copia = c.try_clone().ok()?;
    if !espera {
        // Claude Code espera a que esto conteste: se anota después.
        contestar(c.try_clone().ok()?, if p.ruta == "/evento" { 204 } else { 403 }, "");
        if p.ruta != "/evento" {
            return None;
        }
    }
    let d = datos?;
    let dato = |k: &str| d[k].as_str().unwrap_or("").to_string();
    let ruta = dato("transcript_path");
    let titulo = corto(&historial::titulo(&ruta), 60);
    let sesion = Some(dato("session_id")).filter(|s| !s.is_empty()).unwrap_or("sin-sesion".into());
    let quien = Quien { sesion, origen: de("x-orilla-origen", 40), chat: de("x-orilla-chat", 60), nombre: if titulo.is_empty() { proyecto(&dato("cwd")) } else { titulo } };
    if !espera {
        buzon.mandar(Novedad::Claude(Llega::Suceso(d, quien)));
        return Some(());
    }
    conexiones.lock().ok()?.insert(id, copia);
    let decide = p.ruta == "/decidir";
    let (herramienta, entrada) = (dato("tool_name"), d["tool_input"].clone());
    buzon.mandar(Novedad::Claude(if decide { Llega::Decidir(id, d, quien) } else { Llega::Esperar(id, d, quien) }));

    // Queda abierto hasta que la persona responda en la isla. Claude Code no avisa cuando se
    // responde en la app: se nota en el historial del chat.
    let _ = c.set_read_timeout(decide.then_some(REVISAR));
    let mut nada = [0u8; 256];
    loop {
        match c.read(&mut nada) {
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                if conexiones.lock().ok()?.contains_key(&id) && historial::resuelta(&ruta, &herramienta, &entrada) {
                    buzon.mandar(Novedad::Claude(Llega::Resuelta(id)));
                }
            }
            Ok(n) if n > 0 => {}
            _ => break,
        }
    }
    if conexiones.lock().ok()?.remove(&id).is_some() {
        buzon.mandar(Novedad::Claude(Llega::Corte(id)));
    }
    Some(())
}

/// "Responder desde Orilla" lo enciende la persona en la Configuración, que agrega un hook
/// a Claude Code. Acá solo se mira si está.
pub fn responde() -> bool {
    con_hook("PermissionRequest")
}
/// Los avisos de Claude Code pasan por Orilla.
pub fn conectado() -> bool {
    con_hook("Stop")
}
fn con_hook(cual: &str) -> bool {
    let archivo = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default().join(r".claude\settings.json");
    let v: Value = std::fs::read_to_string(archivo).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    v["hooks"][cual].as_array().into_iter().flatten().filter_map(|g| g["hooks"].as_array()).flatten().any(|h| h["command"].as_str().is_some_and(|c| c.contains("orilla-aviso.exe")))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn entiende_un_pedido_aunque_llegue_cortado() {
        struct DeAPoco(Vec<u8>, usize);
        impl Read for DeAPoco {
            fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
                let n = (self.0.len() - self.1).min(7).min(b.len());
                b[..n].copy_from_slice(&self.0[self.1..self.1 + n]);
                self.1 += n;
                Ok(n)
            }
        }
        let p = leer(&mut DeAPoco(b"POST /evento HTTP/1.1\r\nX-Orilla-Clave: abc\r\nContent-Length: 11\r\n\r\n{\"a\":\"\xc3\xb1o\"}".to_vec(), 0)).unwrap();
        assert_eq!((p.ruta.as_str(), p.cabeceras["x-orilla-clave"].as_str(), p.cuerpo.len()), ("/evento", "abc", 11));
        for malo in [&b"GET / HTTP/1.1\r\nContent-Length: 0\r\n\r\n"[..], b"POST / HTTP/1.1\r\n\r\n", b"POST / HTTP/1.1\r\nContent-Length: 99999999\r\n\r\n", b"POST / HT"] {
            assert!(leer(&mut &malo[..]).is_none());
        }
    }
}
