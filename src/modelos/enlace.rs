//! Una dirección web, partida en sus partes.
use std::fmt;
use windows::Win32::Globalization::{IDN_USE_STD3_ASCII_RULES, IdnToAscii};

#[derive(Clone, PartialEq, Debug)]
pub struct Enlace {
    /// https
    pub seguro: bool,
    pub sitio: String,
    pub puerto: u16,
    /// Desde la primera barra: "/ruta?x=1#parte".
    pub resto: String,
}

impl fmt::Display for Enlace {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}://{}{}{}", if self.seguro { "https" } else { "http" }, self.sitio, self.puerto_escrito(), self.resto)
    }
}

/// "https:" en "https://a.cl". None: no trae.
pub fn esquema(t: &str) -> Option<&str> {
    let antes = t.split_once(':')?.0;
    (antes.starts_with(|c: char| c.is_ascii_alphabetic()) && antes.bytes().all(|b| b.is_ascii_alphanumeric() || b"+.-".contains(&b))).then_some(antes)
}

fn sitio(t: &str) -> Option<String> {
    if t.starts_with('[') {
        let dentro = t.strip_prefix('[')?.strip_suffix(']')?;
        return dentro.parse::<std::net::Ipv6Addr>().ok().map(|ip| format!("[{ip}]"));
    }
    let mut t = t.to_lowercase();
    if !t.is_ascii() {
        let (de, mut a) = (t.encode_utf16().collect::<Vec<_>>(), [0u16; 256]);
        let n = unsafe { IdnToAscii(IDN_USE_STD3_ASCII_RULES, &de, Some(&mut a)) };
        t = String::from_utf16(&a[..usize::try_from(n).ok()?]).ok()?;
    }
    (!t.is_empty() && !t.starts_with('.') && !t.contains("..") && t.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b))).then_some(t)
}

/// Sin espacios ni letras que no van en una dirección, y sin "." ni "..".
fn limpio(resto: &str) -> String {
    let corte = resto.find(['?', '#']).unwrap_or(resto.len());
    let (ruta, cola) = resto.split_at(corte);
    let ruta = ruta.replace('\\', "/");
    let mut partes: Vec<&str> = vec![];
    let todas: Vec<&str> = ruta.split('/').skip(1).collect();
    for (i, p) in todas.iter().enumerate() {
        let ultima = i + 1 == todas.len();
        match *p {
            "." => {}
            ".." => { partes.pop(); }
            p => {
                partes.push(p);
                continue;
            }
        }
        if ultima {
            partes.push("");
        }
    }
    let mut t = String::new();
    for b in format!("/{}{cola}", partes.join("/")).bytes() {
        match b {
            0..=0x20 | 0x7F.. | b'"' | b'<' | b'>' | b'`' | b'{' | b'}' => t += &format!("%{b:02X}"),
            _ => t.push(b as char),
        }
    }
    t
}

impl Enlace {
    /// Solo páginas web, y sin usuario ni contraseña adentro.
    pub fn leer(t: &str) -> Option<Enlace> {
        let e = esquema(t)?;
        let seguro = match e.to_ascii_lowercase().as_str() { "https" => true, "http" => false, _ => return None };
        let t = t[e.len()..].strip_prefix("://")?;
        let (quien, resto) = t.split_at(t.find(['/', '?', '#', '\\']).unwrap_or(t.len()));
        if quien.contains('@') {
            return None;
        }
        let de_fabrica = if seguro { 443 } else { 80 };
        let (nombre, puerto) = match quien.rsplit_once(':').filter(|(_, p)| !p.contains(']')) {
            Some((n, "")) => (n, de_fabrica),
            Some((n, p)) => (n, p.bytes().all(|b| b.is_ascii_digit()).then(|| p.parse().ok()).flatten().filter(|p| *p > 0)?),
            None => (quien, de_fabrica),
        };
        let resto = if resto.starts_with(['/', '\\']) { resto.to_string() } else { format!("/{resto}") };
        Some(Enlace { seguro, sitio: sitio(nombre)?, puerto, resto: limpio(&resto) })
    }

    /// A dónde lleva un enlace escrito dentro de esa página.
    pub fn unir(&self, t: &str) -> Option<Enlace> {
        let t = t.trim();
        if esquema(t).is_some() {
            return Enlace::leer(t);
        }
        if t.starts_with("//") {
            return Enlace::leer(&format!("{}:{t}", if self.seguro { "https" } else { "http" }));
        }
        let sin = |corta: &[char]| &self.resto[..self.resto.find(corta).unwrap_or(self.resto.len())];
        let ruta = sin(&['?', '#']);
        let resto = match t.chars().next() {
            None => sin(&['#']).to_string(),
            Some('/' | '\\') => t.to_string(),
            Some('?') => format!("{ruta}{t}"),
            Some('#') => format!("{}{t}", sin(&['#'])),
            _ => format!("{}{t}", &ruta[..ruta.rfind('/').map_or(0, |i| i + 1)]),
        };
        Some(Enlace { resto: limpio(&resto), ..self.clone() })
    }

    pub fn puerto_escrito(&self) -> String {
        if self.puerto == if self.seguro { 443 } else { 80 } { String::new() } else { format!(":{}", self.puerto) }
    }
    /// Lo que se le pide al sitio: lo que va después de # es solo del navegador.
    pub fn pedido(&self) -> &str {
        self.resto.split('#').next().unwrap_or("/")
    }
    pub fn ruta(&self) -> &str {
        self.resto.split(['?', '#']).next().unwrap_or("/")
    }
    /// Otra cosa del mismo sitio.
    pub fn en_raiz(&self, ruta: &str) -> Enlace {
        Enlace { resto: ruta.into(), ..self.clone() }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn deja_la_direccion_como_la_escribe_un_navegador() {
        for (de, a) in [
            ("https://YouTube.com", "https://youtube.com/"), ("http://a.cl:80/x", "http://a.cl/x"), ("https://a.cl:8443?q=1", "https://a.cl:8443/?q=1"), ("https://mail.google.com/mail/u/0/#inbox", "https://mail.google.com/mail/u/0/#inbox"),
            ("https://a.cl/ñu y/./b/../c", "https://a.cl/%C3%B1u%20y/c"), ("https://ñandú.cl/", "https://xn--and-6ma2c.cl/"), ("http://[::1]:3000/", "http://[::1]:3000/"), ("https://a.cl/b/..", "https://a.cl/"),
        ] {
            assert_eq!(Enlace::leer(de).map(|e| e.to_string()).as_deref(), Some(a), "{de}");
        }
        for malo in ["ftp://a.cl", "https://", "https://u:c@a.cl", "javascript:alert(1)", "https://a.cl:x/", "https://a.cl:99999/", "https://a..cl", "https://a b.cl", "a.cl"] {
            assert!(Enlace::leer(malo).is_none(), "{malo}");
        }
    }

    #[test]
    fn sigue_los_enlaces_de_una_pagina() {
        let e = Enlace::leer("https://a.cl/uno/dos?x=1#y").unwrap();
        for (t, a) in [("/i.png", "https://a.cl/i.png"), ("i.png", "https://a.cl/uno/i.png"), ("../i.png?v=2", "https://a.cl/i.png?v=2"), ("//b.cl/i", "https://b.cl/i"), ("http://c.cl", "http://c.cl/"), ("?z", "https://a.cl/uno/dos?z"), ("", "https://a.cl/uno/dos?x=1")] {
            assert_eq!(e.unir(t).unwrap().to_string(), a, "{t}");
        }
        assert!(e.unir("data:image/png;base64,AA").is_none());
        assert_eq!((e.pedido(), e.ruta()), ("/uno/dos?x=1", "/uno/dos"));
    }
}
