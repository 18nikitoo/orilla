//! El historial que Claude Code guarda de cada chat: su título y si una herramienta ya
//! tuvo respuesta. Solo se lee el final.
use serde_json::Value;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

const FINAL: u64 = 256 * 1024;

fn final_(ruta: &str) -> String {
    let leer = || {
        let mut f = File::open(ruta).ok()?;
        let largo = f.metadata().ok()?.len();
        f.seek(SeekFrom::Start(largo.saturating_sub(FINAL))).ok()?;
        let mut datos = Vec::new();
        f.take(FINAL).read_to_end(&mut datos).ok()?;
        Some(String::from_utf8_lossy(&datos).into_owned())
    };
    if ruta.ends_with(".jsonl") { leer().unwrap_or_default() } else { String::new() }
}

pub fn titulo(ruta: &str) -> String {
    titulo_en(&final_(ruta))
}
fn titulo_en(texto: &str) -> String {
    texto.lines().rev().filter(|l| l.contains("-title\"")).find_map(|l| {
        let v: Value = serde_json::from_str(l).ok()?;
        let clave = match v["type"].as_str()? { "custom-title" => "customTitle", "ai-title" => "aiTitle", _ => return None };
        v[clave].as_str().map(String::from)
    }).unwrap_or_default()
}

/// true si esa herramienta ya tiene resultado: se permitió o se negó en Claude.
pub fn resuelta(ruta: &str, herramienta: &str, datos: &Value) -> bool {
    resuelta_en(&final_(ruta), herramienta, datos)
}
fn resuelta_en(texto: &str, herramienta: &str, datos: &Value) -> bool {
    // La primera línea puede venir cortada.
    let partes: Vec<Value> = texto.lines().filter(|l| l.contains("\"tool_")).filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter_map(|v| v["message"]["content"].as_array().cloned()).flatten().collect();
    let Some(uso) = partes.iter().rev().find(|p| p["type"] == "tool_use" && p["name"] == herramienta && p["input"] == *datos) else { return false };
    partes.iter().any(|p| p["type"] == "tool_result" && p["tool_use_id"] == uso["id"])
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[test]
    fn usa_el_ultimo_titulo() {
        let t = "corta\"}\n{\"type\":\"ai-title\",\"aiTitle\":\"Uno\"}\n{\"type\":\"custom-title\",\"customTitle\":\"Dos \\\"x\\\"\"}\n{\"type\":\"user\"}";
        assert_eq!(titulo_en(t), "Dos \"x\"");
        assert_eq!(titulo_en("{\"type\":\"user\",\"x\":\"ai-title\"}"), "");
        assert_eq!(titulo(r"C:\no\existe.jsonl"), "");
    }

    #[test]
    fn sabe_si_ya_se_respondio() {
        let uso = json!({ "message": { "content": [{ "type": "tool_use", "id": "1", "name": "Bash", "input": { "command": "ls" } }] } }).to_string();
        let fin = json!({ "message": { "content": [{ "type": "tool_result", "tool_use_id": "1" }] } }).to_string();
        let d = json!({ "command": "ls" });
        assert!(!resuelta_en(&uso, "Bash", &d));
        assert!(resuelta_en(&format!("{uso}\n{fin}"), "Bash", &d));
        assert!(!resuelta_en(&format!("{uso}\n{fin}"), "Bash", &json!({ "command": "rm" })));
    }
}
