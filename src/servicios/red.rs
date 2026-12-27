//! Pedir algo a una página, sin la sesión ni las cookies de la persona.
use crate::modelos::enlace::Enlace;
use std::ffi::c_void;
use std::time::{Duration, Instant};
use windows::Win32::Networking::WinHttp::*;
use windows::core::{HSTRING, PCWSTR, w};

const MAX_PASOS: usize = 8;

pub struct Pedido<'a> {
    pub agente: &'a str,
    pub acepta: &'a str,
    /// Para todo, no para cada parte.
    pub espera: Duration,
}

struct Asa(*mut c_void);
impl Asa {
    fn de(p: *mut c_void) -> Option<Asa> {
        (!p.is_null()).then_some(Asa(p))
    }
}
impl Drop for Asa {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// `recibe` va tomando los trozos; si devuelve false, se corta ahí.
/// Devuelve las direcciones por las que pasó, y si salió bien.
pub fn pedir(e: &Enlace, p: &Pedido, mut recibe: impl FnMut(&[u8]) -> bool) -> (Vec<Enlace>, Option<()>) {
    let (hasta, mut pasos) = (Instant::now() + p.espera, vec![e.clone()]);
    let quien = HSTRING::from(p.agente);
    let Some(sesion) = Asa::de(unsafe { WinHttpOpen(&quien, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0) }) else { return (pasos, None) };
    loop {
        let e = pasos[pasos.len() - 1].clone();
        match uno(&sesion, &e, p, hasta, &mut recibe) {
            Some(Fue::Listo) => return (pasos, Some(())),
            Some(Fue::Sigue(a)) if pasos.len() < MAX_PASOS => match e.unir(&a) {
                // De una página segura no se baja a una que no lo es.
                Some(n) if n.seguro || !e.seguro => pasos.push(n),
                _ => return (pasos, None),
            },
            _ => return (pasos, None),
        }
    }
}

enum Fue {
    Listo,
    Sigue(String),
}

fn uno(sesion: &Asa, e: &Enlace, p: &Pedido, hasta: Instant, recibe: &mut impl FnMut(&[u8]) -> bool) -> Option<Fue> {
    let queda = || hasta.checked_duration_since(Instant::now()).map(|d| (d.as_millis() as i32).max(1));
    unsafe {
        let c = Asa::de(WinHttpConnect(sesion.0, &HSTRING::from(e.sitio.as_str()), e.puerto, 0))?;
        let acepta = HSTRING::from(p.acepta);
        let tipos = [PCWSTR(acepta.as_ptr()), PCWSTR::null()];
        let r = Asa::de(WinHttpOpenRequest(c.0, w!("GET"), &HSTRING::from(e.pedido()), None, None, tipos.as_ptr(), if e.seguro { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) }))?;
        let sin = WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION | WINHTTP_DISABLE_REDIRECTS;
        WinHttpSetOption(Some(r.0), WINHTTP_OPTION_DISABLE_FEATURE, Some(&sin.to_ne_bytes())).ok()?;
        let _ = WinHttpSetOption(Some(r.0), WINHTTP_OPTION_DECOMPRESSION, Some(&(WINHTTP_DECOMPRESSION_FLAG_GZIP | WINHTTP_DECOMPRESSION_FLAG_DEFLATE).to_ne_bytes()));
        let ms = queda()?;
        WinHttpSetTimeouts(r.0, ms, ms, ms, ms).ok()?;
        WinHttpSendRequest(r.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).ok()?;
        let (mut estado, mut largo) = (0u32, 4u32);
        WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut estado as *mut u32 as _), &mut largo, std::ptr::null_mut()).ok()?;
        if matches!(estado, 301 | 302 | 303 | 307 | 308) {
            let mut t = vec![0u16; 4096];
            let mut largo = t.len() as u32 * 2;
            WinHttpQueryHeaders(r.0, WINHTTP_QUERY_LOCATION, None, Some(t.as_mut_ptr() as _), &mut largo, std::ptr::null_mut()).ok()?;
            return Some(Fue::Sigue(String::from_utf16_lossy(&t[..largo as usize / 2])));
        }
        if !(200..300).contains(&estado) {
            return None;
        }
        let mut trozo = vec![0u8; 32 * 1024];
        loop {
            let ms = queda()?;
            WinHttpSetTimeouts(r.0, ms, ms, ms, ms).ok()?;
            let mut n = 0u32;
            WinHttpReadData(r.0, trozo.as_mut_ptr() as _, trozo.len() as u32, &mut n).ok()?;
            if n == 0 || !recibe(&trozo[..n as usize]) {
                return Some(Fue::Listo);
            }
        }
    }
}

/// Todo de una vez, hasta `max`. Y si alcanzó a venir entero.
pub fn traer(e: &Enlace, p: &Pedido, max: usize) -> (Vec<Enlace>, Option<(Vec<u8>, bool)>) {
    let mut datos = vec![];
    let (pasos, bien) = pedir(e, p, |t| {
        datos.extend_from_slice(t);
        datos.len() <= max
    });
    let entero = datos.len() <= max;
    (pasos, bien.map(|_| (datos, entero)))
}

/// Un sitio de mentira, en este mismo equipo.
#[cfg(test)]
pub mod sitio {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// responde(ruta, cabeceras) devuelve la respuesta completa, tal como viaja.
    pub fn abrir(responde: impl Fn(&str, &str) -> Vec<u8> + Send + 'static) -> Enlace {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let puerto = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for mut c in l.incoming().map_while(Result::ok) {
                let (mut t, mut b) = (String::new(), [0u8; 4096]);
                while !t.contains("\r\n\r\n") {
                    let n = c.read(&mut b).unwrap_or(0);
                    if n == 0 { break }
                    t += &String::from_utf8_lossy(&b[..n]);
                }
                let ruta = t.split(' ').nth(1).unwrap_or("").to_string();
                let _ = c.write_all(&responde(&ruta, &t));
            }
        });
        Enlace::leer(&format!("http://127.0.0.1:{puerto}/")).unwrap()
    }
    pub fn bien(cuerpo: &[u8]) -> Vec<u8> {
        [format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", cuerpo.len()).as_bytes(), cuerpo].concat()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn sigue_corta_y_no_da_la_sesion() {
        let e = sitio::abrir(|ruta, todo| match ruta {
            "/" => b"HTTP/1.1 302 Found\r\nLocation: /b?x=1\r\nSet-Cookie: a=1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
            "/b?x=1" if todo.to_lowercase().contains("cookie:") => b"HTTP/1.1 500 No\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
            "/b?x=1" => sitio::bien(&vec![b'a'; 100_000]),
            "/vueltas" => b"HTTP/1.1 302 Found\r\nLocation: /vueltas\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
            _ => b"HTTP/1.1 404 No\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
        });
        let p = Pedido { agente: "Orilla", acepta: "*/*", espera: Duration::from_secs(5) };
        let (pasos, r) = traer(&e, &p, 200_000);
        assert_eq!((pasos.len(), pasos[1].resto.as_str(), r.map(|(d, e)| (d.len(), e))), (2, "/b?x=1", Some((100_000, true))));
        let (_, r) = traer(&e, &p, 1000);
        assert!(r.is_some_and(|(d, entero)| !entero && d.len() < 100_000));
        assert!(traer(&e.en_raiz("/nada"), &p, 10).1.is_none() && traer(&e.en_raiz("/vueltas"), &p, 10).1.is_none());
    }
}
