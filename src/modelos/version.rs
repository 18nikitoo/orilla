//! Versiones "1.2.3" y lo que trae una publicación de GitHub.
use serde_json::Value;

pub const REPOSITORIO: &str = "18nikitoo/orilla";

/// De dónde se baja una versión, y con qué se comprueba.
#[derive(Clone, PartialEq, Debug)]
pub struct Instalador {
    pub version: String,
    pub url: String,
    /// SHA-256, en minúsculas.
    pub huella: String,
    pub tamano: u64,
}

fn partes(v: &str) -> Option<[u32; 3]> {
    let mut p = v.strip_prefix('v').unwrap_or(v).split('.').map(|n| n.bytes().all(|b| b.is_ascii_digit()).then(|| n.parse().ok()).flatten());
    let tres = [p.next()??, p.next()??, p.next()??];
    p.next().is_none().then_some(tres)
}

/// ¿Es `a` más nueva que `b`? Lo que no parezca una versión, no.
pub fn mas_nueva(a: &str, b: &str) -> bool {
    partes(a).zip(partes(b)).is_some_and(|(a, b)| a > b)
}

/// Solo sirve un instalador de este mismo repositorio y con su huella.
pub fn instalador_de(p: &Value) -> Option<Instalador> {
    let version = partes(p["tag_name"].as_str()?)?.map(|n| n.to_string()).join(".");
    if p["draft"] == true || p["prerelease"] == true {
        return None;
    }
    let nombre = format!("Orilla-Instalador-{version}.exe");
    let a = p["assets"].as_array()?.iter().find(|a| a["name"] == nombre.as_str())?;
    let huella = a["digest"].as_str()?.strip_prefix("sha256:").filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))?;
    let url = format!("https://github.com/{REPOSITORIO}/releases/download/v{version}/{nombre}");
    let tamano = a["size"].as_u64().filter(|t| *t > 0)?;
    (a["browser_download_url"] == url.as_str()).then(|| Instalador { version, url, huella: huella.into(), tamano })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[test]
    fn compara_versiones() {
        assert!(mas_nueva("0.10.0", "0.9.9") && mas_nueva("v1.0.0", "0.9.0"));
        for (a, b) in [("0.4.0", "0.4.0"), ("0.3.9", "0.4.0"), ("1.0", "0.1.0"), ("1.0.0.0", "0.1.0"), ("", "0.1.0"), ("1.0.x", "0.1.0"), ("+1.0.0", "0.1.0")] {
            assert!(!mas_nueva(a, b), "{a} {b}");
        }
    }

    #[test]
    fn solo_acepta_el_instalador_propio_y_con_huella() {
        let h = "a".repeat(64);
        let url = "https://github.com/18nikitoo/orilla/releases/download/v1.2.3/Orilla-Instalador-1.2.3.exe";
        let buena = json!({ "tag_name": "v1.2.3", "assets": [{ "name": "otro" }, { "name": "Orilla-Instalador-1.2.3.exe", "digest": format!("sha256:{h}"), "size": 5, "browser_download_url": url }] });
        assert_eq!(instalador_de(&buena), Some(Instalador { version: "1.2.3".into(), url: url.into(), huella: h, tamano: 5 }));
        for (donde, malo) in [("/assets/1/digest", json!("sha256:zz")), ("/assets/1/size", json!(0)), ("/assets/1/browser_download_url", json!("https://otro.com/x.exe")), ("/tag_name", json!("v2.0.0")), ("/assets", json!(null))] {
            let mut p = buena.clone();
            *p.pointer_mut(donde).unwrap() = malo;
            assert_eq!(instalador_de(&p), None, "{donde}");
        }
        let mut previa = buena;
        previa["prerelease"] = json!(true);
        assert_eq!(instalador_de(&previa), None);
    }
}
