//! Las páginas web que la persona guarda como acceso directo (~/.orilla/paginas.json).
//! Al agregar una se visita una vez, sin su sesión, para tomar el nombre y el ícono.
use super::aplicaciones::carpeta;
use super::equipo::id_nuevo;
use super::novedades::{Buzon, Novedad, aparte};
use super::red::{Pedido, traer};
use crate::modelos::enlace::Enlace;
use crate::modelos::paginas::{MAX, conocida, direccion, es_acceso, leer, limpiar_nombre, por_defecto, tipo_imagen};
use serde_json::{Value, json};
use std::time::Duration;

const ESPERA: Duration = Duration::from_secs(6);
const MAX_HTML: usize = 600 * 1024;
const MAX_ICONO: usize = 300 * 1024;
const YA_ESTA: &str = "Esa página ya está en tu lista.";
const NO_SE_PUDO: &str = "No se pudo guardar. Inténtalo otra vez.";
/// Como cualquier navegador: algunos sitios rechazan programas que no conocen.
const AGENTE: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36";

fn cargar() -> Vec<Value> {
    let texto = std::fs::read_to_string(carpeta().join("paginas.json")).unwrap_or_default();
    serde_json::from_str(&texto).unwrap_or_default()
}
fn guardar(l: Vec<Value>) -> std::io::Result<()> {
    let archivo = carpeta().join("paginas.json");
    let nuevo = archivo.with_extension("json.nuevo");
    std::fs::create_dir_all(carpeta())?;
    std::fs::write(&nuevo, Value::Array(l).to_string())?;
    std::fs::rename(nuevo, archivo)
}

fn base64(b: &[u8]) -> String {
    const L: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut t = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            t.push(if i <= c.len() { L[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    t
}

/// Su nombre, y su ícono listo para guardar.
fn averiguar(e: &Enlace) -> (String, Option<String>) {
    let p = |acepta| Pedido { agente: AGENTE, acepta, espera: ESPERA };
    let (pasos, r) = traer(e, &p("text/html,*/*;q=0.8"), MAX_HTML);
    let final_ = &pasos[pasos.len() - 1];
    let (nombre, iconos) = match r.filter(|_| !es_acceso(e, final_)) {
        Some((datos, _)) => {
            let (n, i) = leer(&String::from_utf8_lossy(&datos), final_);
            (conocida(e).map_or(n, String::from), i)
        }
        None => {
            let mut i: Vec<Enlace> = vec![];
            for p in pasos.iter().filter(|p| !es_acceso(e, p)).map(|p| p.en_raiz("/favicon.ico")) {
                if !i.contains(&p) {
                    i.push(p);
                }
            }
            (por_defecto(e), i.split_off(i.len().saturating_sub(3)))
        }
    };
    let icono = iconos.iter().find_map(|i| {
        let (datos, _) = traer(i, &p("image/*,*/*;q=0.8"), MAX_ICONO).1.filter(|r| r.1)?;
        Some(format!("data:image/{};base64,{}", tipo_imagen(&datos)?, base64(&datos)))
    });
    (nombre, icono)
}

/// Llega después una Novedad::Pagina, con su identificador o por qué no se pudo.
pub fn agregar(texto: &str, buzon: &Buzon) {
    let (texto, buzon) = (texto.to_string(), buzon.clone());
    aparte(move || buzon.mandar(Novedad::Pagina(agregada(&texto))));
}
fn agregada(texto: &str) -> Result<String, String> {
    let e = direccion(texto).ok_or("Escribe la dirección de una página, por ejemplo youtube.com.")?;
    let url = e.to_string();
    let hay_lugar = || {
        let l = cargar();
        if l.iter().any(|p| p["url"] == url.as_str()) {
            return Err(YA_ESTA.to_string());
        }
        if l.len() >= MAX { Err(format!("Puedes guardar hasta {MAX} páginas.")) } else { Ok(l) }
    };
    hay_lugar()?;
    let (nombre, icono) = averiguar(&e);
    let mut l = hay_lugar()?; // pudo cambiar mientras tanto
    let id = format!("web:{}", id_nuevo());
    l.push(json!({ "id": id, "url": url, "nombre": nombre, "icono": icono }));
    guardar(l).map_err(|_| NO_SE_PUDO.to_string())?;
    Ok(id)
}

pub fn renombrar(id: &str, nombre: &str) {
    let (mut l, n) = (cargar(), limpiar_nombre(nombre));
    if let Some(p) = l.iter_mut().find(|p| p["id"] == id).filter(|_| !n.is_empty()) {
        p["nombre"] = n.into();
        let _ = guardar(l);
    }
}
pub fn quitar(id: &str) {
    let mut l = cargar();
    l.retain(|p| p["id"] != id);
    let _ = guardar(l);
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::servicios::red::sitio;

    #[test]
    fn escribe_en_base64() {
        for (de, a) in [("", ""), ("a", "YQ=="), ("ab", "YWI="), ("abc", "YWJj"), ("abcd", "YWJjZA==")] {
            assert_eq!(base64(de.as_bytes()), a);
        }
    }

    #[test]
    fn toma_el_nombre_y_el_primer_icono_que_sirva() {
        let e = sitio::abrir(|ruta, _| match ruta {
            "/" => sitio::bien(b"<title>Mi sitio - Inicio</title><link rel=icon sizes=64x64 href=/roto.png><link rel=icon href=/bueno.png>"),
            "/roto.png" => sitio::bien(b"<html>no es una imagen"),
            "/bueno.png" => sitio::bien(b"\x89PNG"),
            _ => b"HTTP/1.1 404 No\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
        });
        assert_eq!(averiguar(&e), ("Mi sitio".into(), Some("data:image/png;base64,iVBORw==".into())));
        let (n, i) = averiguar(&e.en_raiz("/nada"));
        assert!(n.starts_with("127.0.0.1:") && i.is_none());
    }
}
