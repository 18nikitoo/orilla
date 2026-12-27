//! Accesos directos a páginas web: entender la dirección y leer de la página su nombre
//! y su ícono.
use super::enlace::{Enlace, esquema};
use regex_lite::Regex;
use std::sync::LazyLock;

pub const MAX: usize = 40;
const LARGO_NOMBRE: usize = 40;

fn regla(t: &str) -> Regex {
    Regex::new(t).expect("regla bien escrita")
}

fn es_local(sitio: &str) -> bool {
    ["localhost", "127.", "10.", "192.168.", "[::1]"].iter().any(|l| sitio.to_lowercase().starts_with(l))
}

/// "youtube.com" es "https://youtube.com/". None si no es una página web.
pub fn direccion(texto: &str) -> Option<Enlace> {
    let t = texto.trim();
    if t.is_empty() || t.chars().count() > 2000 || t.contains(char::is_whitespace) {
        return None;
    }
    let con = if t.contains("://") && esquema(t).is_some() { t.to_string() } else { format!("{}://{t}", if es_local(t) { "http" } else { "https" }) };
    Enlace::leer(&con).filter(|e| e.sitio.contains('.') || es_local(&e.sitio))
}

/// Sin entidades de HTML, letras invisibles ni espacios de más.
fn texto(t: &str) -> String {
    static ENTIDAD: LazyLock<Regex> = LazyLock::new(|| regla(r"(?i)&(?:#(\d{1,7})|#x([\da-f]{1,6})|([a-z]+));"));
    let t = ENTIDAD.replace_all(t, |c: &regex_lite::Captures| {
        if let Some(n) = c.get(3) {
            return match n.as_str().to_lowercase().as_str() { "amp" => "&", "lt" => "<", "gt" => ">", "quot" => "\"", "apos" => "'", "nbsp" => " ", _ => &c[0] }.to_string();
        }
        let n = c.get(1).map(|d| d.as_str().parse()).or(c.get(2).map(|h| u32::from_str_radix(h.as_str(), 16)));
        n.and_then(Result::ok).filter(|n| *n > 0).and_then(char::from_u32).map(String::from).unwrap_or_default()
    });
    let invisible = |c: char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    t.replace(invisible, " ").split_whitespace().collect::<Vec<_>>().join(" ")
}
pub fn limpiar_nombre(t: &str) -> String {
    texto(t).chars().take(LARGO_NOMBRE).collect::<String>().trim().to_string()
}

/// Sin sesión iniciada, estas solo muestran su página de acceso: el nombre va aparte.
const CONOCIDAS: [(&str, &str); 10] = [
    ("gmail.com", "Gmail"), ("mail.google.com", "Gmail"), ("calendar.google.com", "Calendario"), ("drive.google.com", "Drive"), ("docs.google.com", "Documentos"), ("photos.google.com", "Fotos"),
    ("meet.google.com", "Meet"), ("outlook.live.com", "Outlook"), ("outlook.office.com", "Outlook"), ("teams.microsoft.com", "Teams"),
];
fn sin_www(e: &Enlace) -> &str {
    e.sitio.strip_prefix("www.").unwrap_or(&e.sitio)
}
pub fn conocida(e: &Enlace) -> Option<&'static str> {
    CONOCIDAS.iter().find(|c| c.0 == sin_www(e)).map(|c| c.1)
}

/// Llevó a otro sitio a iniciar sesión: su nombre y su ícono no son los de la página.
pub fn es_acceso(pedida: &Enlace, final_: &Enlace) -> bool {
    static ACCESO: LazyLock<Regex> = LazyLock::new(|| regla(r"(?i)(^|[./-])(accounts?|login|signin|sso|auth)([./-]|$)"));
    pedida.sitio != final_.sitio && ACCESO.is_match(&format!("{}{}", final_.sitio, final_.ruta()))
}

pub fn por_defecto(e: &Enlace) -> String {
    if let Some(n) = conocida(e) {
        return n.into();
    }
    let (sitio, puerto) = (sin_www(e), e.puerto_escrito());
    if !puerto.is_empty() {
        return format!("{sitio}{puerto}");
    }
    let mut c = sitio.chars();
    c.next().map(|p| p.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// Una página como se muestra: sin https, sin www y sin la barra del final.
pub fn corta(url: &str) -> String {
    let t = url.split_once("://").map_or(url, |p| p.1);
    let t = t.strip_prefix("www.").unwrap_or(t);
    t.strip_suffix('/').unwrap_or(t).into()
}

/// El nombre que se da la página, y sus íconos: del mejor al peor.
pub fn leer(html: &str, e: &Enlace) -> (String, Vec<Enlace>) {
    static ETIQUETA: LazyLock<Regex> = LazyLock::new(|| regla(r"(?i)<(meta|link)\b[^>]*>"));
    static ATRIBUTO: LazyLock<Regex> = LazyLock::new(|| regla(r#"(?i)([a-z:-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))"#));
    static TITULO: LazyLock<Regex> = LazyLock::new(|| regla(r"(?i)<title[^>]*>([^<]*)"));
    static SEPARA: LazyLock<Regex> = LazyLock::new(|| regla(r"\s+[|·–—-]\s+"));
    struct Etiqueta<'a>(bool, Vec<(String, &'a str)>);
    impl Etiqueta<'_> {
        fn en(&self, cual: &str) -> &str {
            self.1.iter().rev().find(|a| a.0 == cual).map_or("", |a| a.1)
        }
    }
    let etiquetas: Vec<Etiqueta> = ETIQUETA.captures_iter(html).map(|c| {
        let (todo, tipo) = c.extract::<1>();
        let suyos = ATRIBUTO.captures_iter(todo).map(|a| (a[1].to_lowercase(), a.get(2).or(a.get(3)).or(a.get(4)).map_or("", |v| v.as_str()))).collect();
        Etiqueta(tipo[0].eq_ignore_ascii_case("link"), suyos)
    }).collect();
    let meta = |n: &str| {
        let suya = etiquetas.iter().find(|t| !t.0 && [t.en("name"), t.en("property")].into_iter().find(|v| !v.is_empty()).is_some_and(|v| v.eq_ignore_ascii_case(n)));
        limpiar_nombre(suya.map_or("", |t| t.en("content")))
    };
    // El título suele traer más que el nombre: "Inicio | Mi tienda".
    let titulo = TITULO.captures(html).map(|c| texto(&c[1])).unwrap_or_default();
    let titulo = limpiar_nombre(SEPARA.split(&titulo).next().unwrap_or(""));
    let nombre = [meta("application-name"), meta("og:site_name"), titulo].into_iter().find(|n| !n.is_empty()).unwrap_or_else(|| por_defecto(e));

    let mut iconos: Vec<(u32, Enlace)> = etiquetas.iter().filter_map(|t| {
        let (rel, donde) = (t.en("rel").to_lowercase(), t.en("href"));
        // Los dibujados con líneas (svg) Windows no los sabe abrir.
        let svg = t.en("type").to_lowercase().contains("svg") || donde.split(['?', '#']).next().is_some_and(|d| d.to_lowercase().ends_with(".svg"));
        if !t.0 || donde.is_empty() || !rel.contains("icon") || rel.contains("mask") || svg {
            return None;
        }
        let lado: String = t.en("sizes").chars().take_while(char::is_ascii_digit).collect();
        let puntos = if rel.contains("apple-touch-icon") { 180 } else { lado.parse().unwrap_or(16).clamp(1, 256) };
        Some((puntos, e.unir(&texto(donde))?))
    }).collect();
    iconos.sort_by_key(|i| std::cmp::Reverse(i.0));
    let mut l: Vec<Enlace> = vec![];
    for i in iconos.into_iter().map(|i| i.1).chain([e.en_raiz("/favicon.ico")]) {
        if !l.contains(&i) {
            l.push(i);
        }
    }
    l.truncate(5);
    (nombre, l)
}

/// El tipo se reconoce por el contenido, no por lo que diga el sitio.
pub fn tipo_imagen(b: &[u8]) -> Option<&'static str> {
    Some(match b {
        [0x89, b'P', b'N', b'G', ..] => "png",
        [0xFF, 0xD8, 0xFF, ..] => "jpeg",
        [b'G', b'I', b'F', b'8', ..] => "gif",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "webp",
        [0, 0, 1, 0, ..] => "x-icon",
        _ => return None,
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn entiende_lo_que_se_escribe() {
        for (t, a) in [("youtube.com", "https://youtube.com/"), (" localhost:3000/x ", "http://localhost:3000/x"), ("HTTP://a.cl", "http://a.cl/"), ("192.168.0.1", "http://192.168.0.1/")] {
            assert_eq!(direccion(t).map(|e| e.to_string()).as_deref(), Some(a), "{t}");
        }
        for malo in ["", "hola", "no es página", "file:///c:/x", "javascript:alert(1)", "https://u:c@a.cl", "ftp://a.cl"] {
            assert!(direccion(malo).is_none(), "{malo}");
        }
        assert_eq!(corta("https://www.a.cl/b/"), "a.cl/b");
    }

    #[test]
    fn saca_el_nombre_y_los_iconos() {
        let e = direccion("a.cl/x/").unwrap();
        let (n, i) = leer(r#"<title>Inicio &amp; m&aacute;s | Mi tienda</title><link rel="icon" sizes="32x32" href="/c.png"><LINK REL=apple-touch-icon href='g.png?a&amp;b'><link rel="mask-icon" href="/no.png"><link rel="icon" type="image/svg+xml" href="/no.svg">"#, &e);
        assert_eq!(n, "Inicio & m&aacute;s");
        assert_eq!(i.iter().map(|e| e.to_string()).collect::<Vec<_>>(), ["https://a.cl/x/g.png?a&b", "https://a.cl/c.png", "https://a.cl/favicon.ico"]);
        assert_eq!(leer(r#"<meta property="og:site_name" content="  Mi   sitio "><title>Otra</title>"#, &e).0, "Mi sitio");
        assert_eq!(leer("", &e).0, "A.cl");
        assert_eq!(leer(&format!("<title>{}</title>", "ñ".repeat(90)), &e).0.chars().count(), 40);
    }

    #[test]
    fn no_confunde_la_pagina_de_acceso() {
        let e = |t| direccion(t).unwrap();
        assert!(es_acceso(&e("mail.google.com"), &e("accounts.google.com/x")) && es_acceso(&e("a.cl"), &e("b.cl/login")));
        assert!(!es_acceso(&e("a.cl"), &e("a.cl/login")) && !es_acceso(&e("a.cl"), &e("www.a.cl")));
        assert_eq!((por_defecto(&e("www.mail.google.com")), por_defecto(&e("localhost:3000")), por_defecto(&e("www.hola.cl"))), ("Gmail".into(), "localhost:3000".into(), "Hola.cl".into()));
    }

    #[test]
    fn reconoce_las_imagenes_por_dentro() {
        assert_eq!((tipo_imagen(b"\x89PNG\r\n"), tipo_imagen(b"RIFF1234WEBP"), tipo_imagen(b"<svg>"), tipo_imagen(b"")), (Some("png"), Some("webp"), None, None));
    }
}
