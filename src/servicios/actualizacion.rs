//! Versiones nuevas de Orilla. Pregunta a GitHub cuál es la última, y solo la baja e
//! instala cuando la persona lo pide. Solo la versión instalada.
use super::aplicaciones::carpeta;
use super::novedades::{Buzon, Novedad, aparte};
use super::red::{Pedido, pedir, traer};
use crate::modelos::ajustes::Version;
use crate::modelos::enlace::Enlace;
use crate::modelos::version::{Instalador, REPOSITORIO, instalador_de, mas_nueva};
use std::fs;
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use windows::Win32::Security::Cryptography::*;

pub const ESTA: &str = env!("CARGO_PKG_VERSION");
pub const AL_ABRIR: Duration = Duration::from_secs(60);
pub const CADA: Duration = Duration::from_secs(6 * 3600);
const AGENTE: &str = "Orilla";
const SUELTO: u32 = 0x0000_0008 | 0x0000_0200; // sigue aunque Orilla se cierre

fn guardada() -> PathBuf {
    carpeta().join("actualizacion")
}
/// El instalador ya usado.
pub fn limpiar() {
    let _ = fs::remove_dir_all(guardada());
}

fn ultima(e: &Enlace) -> Option<Option<Instalador>> {
    let p = Pedido { agente: AGENTE, acepta: "application/vnd.github+json", espera: Duration::from_secs(15) };
    let (datos, _) = traer(e, &p, 2 * 1024 * 1024).1.filter(|r| r.1)?;
    let i = instalador_de(&serde_json::from_slice(&datos).ok()?);
    Some(i.filter(|i| mas_nueva(&i.version, ESTA)))
}

/// Llega después una Novedad::Version. a_mano: la pidió la persona, así que también se
/// cuenta si falló.
pub fn buscar(a_mano: bool, buzon: &Buzon) {
    let buzon = buzon.clone();
    aparte(move || {
        let e = Enlace::leer(&format!("https://api.github.com/repos/{REPOSITORIO}/releases/latest"));
        buzon.mandar(Novedad::Version(match e.as_ref().and_then(ultima) {
            Some(Some(i)) => Version::Disponible(i),
            Some(None) => Version::AlDia,
            None => Version::SinBuscar,
        }, a_mano));
    });
}

struct Huella(BCRYPT_HASH_HANDLE);
impl Huella {
    fn nueva() -> Option<Huella> {
        let mut h = BCRYPT_HASH_HANDLE::default();
        unsafe { BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &mut h, None, None, 0) }.is_ok().then_some(Huella(h))
    }
    fn suma(&self, b: &[u8]) -> bool {
        unsafe { BCryptHashData(self.0, b, 0) }.is_ok()
    }
    fn final_(self) -> Option<String> {
        let mut b = [0u8; 32];
        unsafe { BCryptFinishHash(self.0, &mut b, 0) }.is_ok().then(|| b.iter().map(|b| format!("{b:02x}")).collect())
    }
}
impl Drop for Huella {
    fn drop(&mut self) {
        let _ = unsafe { BCryptDestroyHash(self.0) };
    }
}

/// Lo baja y comprueba que sea el publicado.
fn bajar(e: &Enlace, i: &Instalador, donde: &Path, mut va: impl FnMut(u32)) -> Option<PathBuf> {
    let _ = fs::remove_dir_all(donde);
    fs::create_dir_all(donde).ok()?;
    let archivo = donde.join(format!("Orilla-Instalador-{}.exe", i.version));
    let (mut salida, huella) = (fs::File::create(&archivo).ok()?, Huella::nueva()?);
    let (mut van, mut avance, mut bien) = (0u64, 0, true);
    let p = Pedido { agente: AGENTE, acepta: "*/*", espera: Duration::from_secs(1800) };
    let (_, r) = pedir(e, &p, |t| {
        van += t.len() as u64;
        bien = van <= i.tamano && huella.suma(t) && salida.write_all(t).is_ok();
        let n = (van * 100 / i.tamano) as u32;
        if n != avance {
            avance = n;
            va(n);
        }
        bien
    });
    salida.flush().ok()?;
    (r.is_some() && bien && van == i.tamano && huella.final_()? == i.huella).then_some(archivo)
}

/// Baja, comprueba y abre el instalador, que cierra Orilla, la cambia y la vuelve a abrir.
pub fn instalar(i: Instalador, buzon: &Buzon) {
    let buzon = buzon.clone();
    aparte(move || {
        let va = |n| buzon.mandar(Novedad::Version(Version::Bajando(i.clone(), n), true));
        va(0);
        let archivo = Enlace::leer(&i.url).and_then(|e| bajar(&e, &i, &guardada(), va));
        let abierto = archivo.is_some_and(|a| Command::new(a).args(["--updated", "/S", "--force-run"]).creation_flags(SUELTO).spawn().is_ok());
        if !abierto {
            limpiar();
        }
        buzon.mandar(Novedad::Version(if abierto { Version::Instalando } else { Version::SinInstalar(i.clone()) }, true));
    });
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::servicios::red::sitio;

    #[test]
    fn solo_acepta_el_archivo_publicado() {
        let e = sitio::abrir(|ruta, _| match ruta {
            "/x" => b"HTTP/1.1 302 Found\r\nLocation: /bueno\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
            _ => sitio::bien(b"abc"),
        });
        let donde = std::env::temp_dir().join(format!("orilla-baja-{}", crate::servicios::equipo::id_nuevo()));
        let i = |huella: &str, tamano| Instalador { version: "9.9.9".into(), url: String::new(), huella: huella.into(), tamano };
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let mut avances = vec![];
        let a = bajar(&e.en_raiz("/x"), &i(abc, 3), &donde, |n| avances.push(n)).unwrap();
        assert_eq!((fs::read(a).unwrap().as_slice(), avances.last()), (&b"abc"[..], Some(&100)));
        for malo in [i(abc, 2), i(abc, 4), i(&"0".repeat(64), 3)] {
            assert!(bajar(&e, &malo, &donde, |_| ()).is_none());
        }
        fs::remove_dir_all(donde).unwrap();
    }
}
