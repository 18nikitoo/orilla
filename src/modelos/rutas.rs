//! Las carpetas, los archivos y las páginas que nombra un mensaje, para poder tocarlos. Solo
//! valen los que existen: quien llama dice cuáles.
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum Destino {
    Pagina(String),
    Lugar(PathBuf),
}

/// Un trozo del mensaje que se puede abrir, contado de a 16 bits.
#[derive(Clone, Debug, PartialEq)]
pub struct Enlace {
    pub desde: usize,
    pub largo: usize,
    pub destino: Destino,
}

/// Lo que hay en la carpeta donde trabaja el agente.
#[derive(Default)]
pub struct Indice {
    base: PathBuf,
    /// Por nombre, en minúsculas. None: hay varios que se llaman así.
    archivos: HashMap<String, Option<PathBuf>>,
    /// Las carpetas y los archivos de más afuera.
    primeros: Vec<(String, bool)>,
}

impl Indice {
    pub fn nuevo(base: &Path) -> Indice {
        Indice { base: base.into(), ..Default::default() }
    }
    /// ruta: desde la carpeta base.
    pub fn agregar(&mut self, ruta: &Path, es_carpeta: bool) {
        let Some(nombre) = ruta.file_name().map(|n| n.to_string_lossy().to_lowercase()) else { return };
        if ruta.components().count() == 1 {
            self.primeros.push((nombre.clone(), es_carpeta));
        }
        if !es_carpeta {
            let r = self.base.join(ruta);
            self.archivos.entry(nombre).and_modify(|e| *e = None).or_insert(Some(r));
        }
    }
}

/// Lo que nunca es parte de un nombre en Windows.
const PROHIBIDO: &[char] = &['<', '>', '"', '|', '?', '*', '\t', '“', '”', '«', '»'];
/// Lo que suele venir pegado al final y no es de la ruta.
const COLA: &[char] = &['.', ',', ';', ':', ')', ']', '}', '!', '\'', '…', '—', '-', '(', ' '];
/// Cuántas palabras se quitan del final buscando algo que exista.
const INTENTOS: usize = 14;

/// Del comienzo de `resto`, lo más largo que exista.
fn mas_largo(resto: &str, busca: &dyn Fn(&str) -> Option<PathBuf>) -> Option<(usize, PathBuf)> {
    let mut t = &resto[..resto.find(PROHIBIDO).unwrap_or(resto.len())];
    for _ in 0..INTENTOS {
        // Puede terminar en punto o paréntesis de verdad: primero se prueba tal cual.
        for c in [t.trim_end(), t.trim_end_matches(COLA)] {
            if !c.is_empty() && let Some(r) = busca(c) {
                return Some((c.len(), r));
            }
        }
        t = t.trim_end_matches(COLA);
        t = &t[..t.rfind(char::is_whitespace)?];
    }
    None
}

fn pagina(resto: &str) -> Option<(usize, String)> {
    let bajo: String = resto.chars().take(8).collect::<String>().to_lowercase();
    let falta = if bajo.starts_with("https://") || bajo.starts_with("http://") { "" } else if bajo.starts_with("www.") { "https://" } else { return None };
    let t = &resto[..resto.find(|c: char| c.is_whitespace() || c.is_control() || PROHIBIDO.contains(&c) && c != '?' && c != '*').unwrap_or(resto.len())];
    let mut t = t.trim_end_matches(|c| COLA.contains(&c) && !")-".contains(c));
    // El paréntesis de cierre es de la dirección solo si adentro se abrió uno.
    while t.ends_with(')') && t.matches('(').count() < t.matches(')').count() {
        t = t[..t.len() - 1].trim_end_matches(['.', ',', ';', ':']);
    }
    let anfitrion = t[if falta.is_empty() { t.find("//")? + 2 } else { 0 }..].split(['/', '?', '#']).next()?;
    // Con arroba, el sitio de verdad no es el que parece.
    (anfitrion.contains('.') && !anfitrion.contains('@') && anfitrion.trim_matches('.').len() > 3).then(|| (t.len(), format!("{falta}{t}")))
}

/// existe: si esa ruta completa está en este equipo.
pub fn buscar(texto: &str, i: &Indice, existe: &dyn Fn(&Path) -> bool) -> Vec<Enlace> {
    let mut l = vec![];
    let mut van = 0; // en bytes
    let mut u16s = 0;
    let mut antes = ' ';
    while let Some(c) = texto[van..].chars().next() {
        let suelta = !antes.is_alphanumeric() && !matches!(antes, '\\' | '/' | '_' | '@');
        let linea = &texto[van..][..texto[van..].find(['\n', '\r']).unwrap_or(texto.len() - van)];
        let hallado = if suelta && !c.is_whitespace() { uno(linea, i, existe) } else { None };
        if let Some((largo, destino)) = hallado {
            let trozo = &linea[..largo];
            let ancho = trozo.encode_utf16().count();
            l.push(Enlace { desde: u16s, largo: ancho, destino });
            antes = trozo.chars().next_back().unwrap_or(' ');
            (van, u16s) = (van + largo, u16s + ancho);
        } else {
            antes = c;
            (van, u16s) = (van + c.len_utf8(), u16s + c.len_utf16());
        }
    }
    l
}

fn uno(linea: &str, i: &Indice, existe: &dyn Fn(&Path) -> bool) -> Option<(usize, Destino)> {
    if let Some((n, p)) = pagina(linea) {
        return Some((n, Destino::Pagina(p)));
    }
    let b = linea.as_bytes();
    if b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/') {
        let (n, r) = mas_largo(linea, &|t| Some(PathBuf::from(t.replace('/', "\\"))).filter(|r| t.len() > 3 && !t[2..].contains(':') && existe(r)))?;
        return Some((n, Destino::Lugar(r)));
    }
    // Desde la carpeta donde trabaja: "Documentos/P001.txt", "00_CENTRAL".
    let sin_punto = linea.strip_prefix("./").or(linea.strip_prefix(".\\")).unwrap_or(linea);
    let quita = linea.len() - sin_punto.len();
    for (nombre, es_carpeta) in &i.primeros {
        let Some(inicio) = sin_punto.get(..nombre.len()).filter(|t| t.to_lowercase() == *nombre) else { continue };
        let sigue = sin_punto[inicio.len()..].chars().next();
        if *es_carpeta && matches!(sigue, Some('/' | '\\')) {
            let desde_base = |t: &str| {
                let r = Path::new(t);
                (t.len() >= inicio.len() && !t.contains(':') && r.components().all(|c| matches!(c, Component::Normal(_)))).then(|| i.base.join(t.replace('/', "\\"))).filter(|r| existe(r))
            };
            if let Some((n, r)) = mas_largo(sin_punto, &desde_base) {
                return Some((n + quita, Destino::Lugar(r)));
            }
        } else if (!es_carpeta || nombre.contains('_')) && sigue.is_none_or(|c| !c.is_alphanumeric() && c != '_') {
            // Una carpeta con nombre de palabra común no se marca suelta.
            return Some((inicio.len() + quita, Destino::Lugar(i.base.join(inicio))));
        }
    }
    // Un archivo por su nombre, esté en la subcarpeta que esté.
    let palabra = &linea[..linea.find(|c: char| c.is_whitespace() || PROHIBIDO.contains(&c)).unwrap_or(linea.len())];
    let palabra = palabra.trim_end_matches(COLA);
    let r = i.archivos.get(&palabra.to_lowercase())?.clone()?;
    (palabra.contains('.')).then_some((palabra.len(), Destino::Lugar(r)))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn indice() -> Indice {
        let mut i = Indice::nuevo(Path::new(r"C:\Orilla\Caza Temas"));
        for (r, c) in [("Documentos", true), ("00_CENTRAL", true), ("Ficha.txt", false), (r"Documentos\P001_Pan.txt", false), (r"Documentos\nota.md", false), (r"00_CENTRAL\nota.md", false)] {
            i.agregar(Path::new(r), c);
        }
        i
    }
    const HAY: [&str; 6] = [r"C:\Orilla\Caza Temas", r"C:\Orilla\Caza Temas\Documentos", r"C:\Orilla\Caza Temas\Documentos\P001_Pan.txt", r"C:\Orilla\Caza Temas\Ficha.txt", r"C:\Orilla\Caza Temas\00_CENTRAL", r"C:\Orilla"];
    /// Lo que quedó marcado y a dónde lleva.
    fn ve(t: &str) -> Vec<(String, String)> {
        let letras: Vec<u16> = t.encode_utf16().collect();
        buscar(t, &indice(), &|r| HAY.iter().any(|h| Path::new(h) == r)).into_iter().map(|e| {
            let d = match e.destino { Destino::Pagina(p) => p, Destino::Lugar(r) => r.to_string_lossy().replace(r"C:\Orilla\Caza Temas", "~") };
            (String::from_utf16_lossy(&letras[e.desde..e.desde + e.largo]), d)
        }).collect()
    }
    fn uno(t: &str) -> (String, String) {
        let l = ve(t);
        assert_eq!(l.len(), 1, "{t}: {l:?}");
        l[0].clone()
    }

    #[test]
    fn encuentra_rutas_con_espacios() {
        assert_eq!(uno("🙂 Está en C:\\Orilla\\Caza Temas\\Documentos (13 fichas).").0, r"C:\Orilla\Caza Temas\Documentos");
        assert_eq!(uno("«C:/Orilla/Caza Temas/Ficha.txt».").1, r"~\Ficha.txt");
        assert_eq!(uno("Abre C:\\Orilla\\Caza Temas\\ y mira").1, "~\\");
        assert!(ve(r"C:\No\Existe\a.txt, \\servidor\cosa y file:///C:/x").is_empty());
    }

    #[test]
    fn encuentra_lo_de_su_carpeta() {
        assert_eq!(uno("- Documentos/P001_Pan.txt: lista"), ("Documentos/P001_Pan.txt".into(), r"~\Documentos\P001_Pan.txt".into()));
        assert_eq!(uno("Revisa p001_pan.txt, por favor").1, r"~\Documentos\P001_Pan.txt");
        assert_eq!(uno("Leí Ficha.txt.").0, "Ficha.txt");
        assert_eq!(uno("Quedó en 00_CENTRAL.").1, r"~\00_CENTRAL");
        // Palabras comunes, nombres repetidos y salidas de la carpeta no se marcan.
        assert!(ve("Documentos nuevos: 13. nota.md. MiFicha.txt. Ficha.txt2").is_empty());
        assert!(ve("Documentos/../../secreto").iter().all(|e| !e.1.contains("..")));
    }

    #[test]
    fn encuentra_paginas() {
        assert_eq!(uno("Mira (https://ejemplo.cl/a_(b)?x=1&y=2).").0, "https://ejemplo.cl/a_(b)?x=1&y=2");
        assert_eq!(uno("sitio www.ejemplo.cl, sin página móvil").1, "https://www.ejemplo.cl");
        assert!(ve("https://banco.cl@malo.cl http://x javascript:alert(1) correo@www.a.cl").is_empty());
    }
}
