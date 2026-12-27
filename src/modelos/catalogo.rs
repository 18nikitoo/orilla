//! Las apps que Orilla conoce de antemano, y cómo se nombra a las demás.
//! Cada app tiene un id estable: el de esta lista ("chrome"), "app:<AppID>" si está
//! en el menú Inicio, "exe:<ruta>" si no aparece ahí, o "web:…" si es una página.

use serde_json::{Value, json};

pub const MAX_FIJADAS: usize = 14;

pub struct Modelo {
    pub id: &'static str,
    pub nombre: &'static str,
    pub corto: &'static str,
    /// Su AppID en el menú Inicio.
    pub app_id: &'static str,
    /// El programa, con %VARIABLES%. Vacío en las de Microsoft Store.
    pub ruta: &'static str,
    pub argumentos: &'static str,
    /// Cuando el programa trae un ícono genérico.
    pub icono: &'static str,
    pub procesos: &'static [&'static str],
}

const fn m(id: &'static str, nombre: &'static str, corto: &'static str, app_id: &'static str, ruta: &'static str, procesos: &'static [&'static str]) -> Modelo {
    Modelo { id, nombre, corto, app_id, ruta, argumentos: "", icono: "", procesos }
}

pub static MODELOS: [Modelo; 7] = [
    m("explorador", "Explorador de archivos", "Explorador", "Microsoft.Windows.Explorer", r"%WINDIR%\explorer.exe", &["explorer.exe"]),
    m("chrome", "Google Chrome", "Chrome", "Chrome", r"%ProgramFiles%\Google\Chrome\Application\chrome.exe", &["chrome.exe"]),
    m("whatsapp", "WhatsApp", "WhatsApp", "5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App", "", &["whatsapp.exe", "whatsapp.root.exe"]),
    m("terminal", "Terminal", "Terminal", "Microsoft.WindowsTerminal_8wekyb3d8bbwe!App", "", &["windowsterminal.exe"]),
    m("vscode", "Visual Studio Code", "VS Code", "Microsoft.VisualStudioCode", r"%LOCALAPPDATA%\Programs\Microsoft VS Code\Code.exe", &["code.exe"]),
    m("spotify", "Spotify", "Spotify", "", r"%APPDATA%\Spotify\Spotify.exe", &["spotify.exe"]),
    Modelo {
        argumentos: "--processStart Discord.exe",
        icono: r"%LOCALAPPDATA%\Discord\app.ico",
        ..m("discord", "Discord", "Discord", "com.squirrel.Discord.Discord", r"%LOCALAPPDATA%\Discord\Update.exe", &["discord.exe"])
    },
];

pub fn modelo(id: &str) -> Option<&'static Modelo> {
    MODELOS.iter().find(|m| m.id == id)
}

/// Una app o página que se puede mostrar y abrir.
#[derive(Clone, Debug, PartialEq)]
pub struct Ficha {
    pub id: String,
    pub nombre: String,
    pub corto: String,
    pub origen: Origen,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Origen {
    Modelo,
    Inicio(String),
    Ruta(String),
    Web { url: String, icono: String },
}

impl Ficha {
    pub fn de_modelo(m: &Modelo) -> Ficha {
        Ficha { id: m.id.into(), nombre: m.nombre.into(), corto: m.corto.into(), origen: Origen::Modelo }
    }
    pub fn de_inicio(app_id: &str, nombre: &str) -> Ficha {
        match MODELOS.iter().find(|m| !m.app_id.is_empty() && m.app_id == app_id) {
            Some(m) => Ficha::de_modelo(m),
            None => Ficha { id: format!("app:{app_id}"), nombre: nombre.into(), corto: nombre.into(), origen: Origen::Inicio(app_id.into()) },
        }
    }
    pub fn de_ruta(ruta: &str, nombre: &str) -> Ficha {
        Ficha { id: format!("exe:{}", ruta.to_lowercase()), nombre: nombre.into(), corto: nombre.into(), origen: Origen::Ruta(ruta.into()) }
    }
    pub fn es_web(&self) -> bool {
        matches!(self.origen, Origen::Web { .. })
    }
}

/// Las apps de la barra. guardadas: lo que dice la configuración; null son las de fábrica.
pub fn fijadas(guardadas: &Value, paginas: &[Ficha]) -> Vec<Ficha> {
    let Some(lista) = guardadas.as_array() else { return MODELOS.iter().map(Ficha::de_modelo).collect() };
    lista.iter().filter_map(|v| {
        let en = |k: &str| v[k].as_str().map(String::from);
        let id = en("id")?;
        if let Some(p) = paginas.iter().find(|p| p.id == id) {
            return Some(p.clone());
        }
        if let Some(m) = modelo(&id) {
            return Some(Ficha::de_modelo(m));
        }
        let origen = en("appId").map(Origen::Inicio).or(en("ruta").map(Origen::Ruta))?;
        let nombre = en("nombre")?;
        Some(Ficha { corto: en("corto").unwrap_or(nombre.clone()), id, nombre, origen })
    }).collect()
}

/// Como las guarda la versión anterior: las conocidas, solo con su id.
pub fn guardar(lista: &[Ficha]) -> Value {
    lista.iter().map(|f| match &f.origen {
        Origen::Modelo | Origen::Web { .. } => json!({ "id": f.id }),
        Origen::Inicio(a) => json!({ "id": f.id, "nombre": f.nombre, "corto": f.corto, "appId": a }),
        Origen::Ruta(r) => json!({ "id": f.id, "nombre": f.nombre, "corto": f.corto, "ruta": r }),
    }).collect()
}

/// Lo que figura en el menú Inicio de Windows.
#[derive(Clone, Debug, PartialEq)]
pub struct EnInicio {
    pub nombre: String,
    pub app_id: String,
}

const RUIDO: [&str; 14] = [
    "uninstall", "desinstal", "help", "ayuda", "documentation", "documentaci", "website", "release notes", "readme", "manual", "faq", "install additional", "sample", "\0",
];

/// Sin desinstaladores, manuales ni repetidas, por orden alfabético.
pub fn ordenar_inicio(mut lista: Vec<EnInicio>) -> Vec<EnInicio> {
    let mut vistos = std::collections::HashSet::new();
    lista.retain(|a| {
        let n = a.nombre.to_lowercase();
        !n.trim().is_empty() && !a.app_id.is_empty() && !RUIDO.iter().any(|r| n.contains(r)) && vistos.insert(a.nombre.clone())
    });
    lista.sort_by_cached_key(|a| llano(&a.nombre));
    lista
}

/// Sin mayúsculas ni tildes, para buscar y ordenar.
pub fn llano(texto: &str) -> String {
    texto.to_lowercase().chars().map(|c| match c {
        'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        otra => otra,
    }).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn guarda_y_vuelve_a_leer_las_fijadas() {
        let web = Ficha { id: "web:1".into(), nombre: "Mail".into(), corto: "Mail".into(), origen: Origen::Web { url: "https://a.b".into(), icono: String::new() } };
        let l = vec![Ficha::de_modelo(&MODELOS[1]), web.clone(), Ficha::de_inicio("Paint!App", "Paint"), Ficha::de_ruta(r"C:\x\y.exe", "Y")];
        assert_eq!(fijadas(&guardar(&l), &[web]), l);
        assert_eq!(fijadas(&Value::Null, &[]).len(), MODELOS.len());
        assert!(fijadas(&json!([{ "id": "web:borrada" }, 5, { "id": "app:sin" }]), &[]).is_empty());
    }

    #[test]
    fn ordena_y_limpia_el_menu_inicio() {
        let l = ["Zoom", "Árbol", "Desinstalar Zoom", "Bloc", "Zoom", ""].map(|n| EnInicio { nombre: n.into(), app_id: "x".into() });
        let nombres: Vec<_> = ordenar_inicio(l.to_vec()).into_iter().map(|a| a.nombre).collect();
        assert_eq!(nombres, ["Árbol", "Bloc", "Zoom"]);
    }
}
