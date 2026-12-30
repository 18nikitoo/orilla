//! Convierte lo que Claude Code pide (herramienta y datos) en algo que se pueda leer y
//! decidir. Regla: solo se ofrece "Permitir" si se muestra completo lo que va a pasar.
use serde_json::{Map, Value, json};

const MAX: usize = 6000; // caracteres que se alcanzan a revisar en la isla

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Permiso,
    Pregunta,
    Plan,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Opcion {
    pub nombre: String,
    pub detalle: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pregunta {
    pub texto: String,
    pub varias: bool,
    pub opciones: Vec<Opcion>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Solicitud {
    pub tipo: Tipo,
    pub titulo: String,
    pub nota: String,
    pub contenido: String,
    /// Se puede responder desde acá.
    pub puede: bool,
    pub preguntas: Vec<Pregunta>,
}

pub enum Decision {
    Permitir,
    Negar,
    Respuestas(Vec<String>),
}

/// Caracteres que no se ven o que cambian el orden del texto: se escriben con su código,
/// para que un comando no parezca otra cosa.
fn oculto(c: char) -> bool {
    matches!(c as u32, 0..=8 | 0xb..=0x1f | 0x7f..=0x9f | 0xad | 0x61c | 0x180e | 0x200b..=0x200f | 0x2028..=0x202e | 0x2060..=0x206f | 0xfeff | 0xfff9..=0xfffb | 0xe0000..=0xe007f)
}
fn visible(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.replace("\r\n", "\n").chars() {
        if oculto(c) { s += &format!("⟨U+{:04X}⟩", c as u32) } else { s.push(c) }
    }
    s
}

fn bonito(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

/// Un dato que no es texto también se muestra.
fn dato(d: &Map<String, Value>, clave: &str) -> String {
    match d.get(clave) { None | Some(Value::Null) => String::new(), Some(Value::String(t)) => t.clone(), Some(otro) => bonito(otro) }
}

fn juntar(d: &Map<String, Value>, partes: &[String], mostrados: &[&str]) -> String {
    let resto: Map<String, Value> = d.iter().filter(|(k, _)| !mostrados.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
    let resto = if resto.is_empty() { String::new() } else { bonito(&Value::Object(resto)) };
    partes.iter().cloned().chain([resto]).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("\n\n")
}

fn lleno(v: &Value) -> Option<&str> {
    v.as_str().filter(|t| !t.trim().is_empty())
}

fn preguntas(datos: &Value) -> Option<Vec<Pregunta>> {
    let q = datos["questions"].as_array().filter(|q| (1..=8).contains(&q.len()))?;
    let lista = q.iter().map(|p| {
        let opciones = p["options"].as_array()?.iter().map(|o| Some(Opcion { nombre: visible(lleno(&o["label"])?), detalle: visible(o["description"].as_str().unwrap_or("")) })).collect::<Option<_>>()?;
        Some(Pregunta { texto: visible(lleno(&p["question"])?), varias: p["multiSelect"] == true, opciones })
    }).collect::<Option<Vec<_>>>()?;
    // Se responden por su texto: no pueden repetirse.
    let repetida = q.iter().enumerate().any(|(i, p)| q[..i].iter().any(|o| o["question"] == p["question"]));
    (!repetida).then_some(lista)
}

/// (título, lo que va a pasar, nota), sin recortar.
fn armar(herramienta: &str, datos: &Value) -> (String, String, String) {
    let vacio = Map::new();
    let d = datos.as_object().unwrap_or(&vacio);
    match herramienta {
        "Bash" | "PowerShell" => ("Quiere ejecutar este comando".into(), juntar(d, &[dato(d, "command")], &["command", "description", "timeout"]), dato(d, "description")),
        "Write" => ("Quiere escribir este archivo".into(), juntar(d, &[dato(d, "file_path"), dato(d, "content")], &["file_path", "content"]), String::new()),
        "Edit" => {
            let cambio = format!("Antes:\n{}\n\nDespués:\n{}", dato(d, "old_string"), dato(d, "new_string"));
            ("Quiere modificar este archivo".into(), juntar(d, &[dato(d, "file_path"), cambio], &["file_path", "old_string", "new_string"]), String::new())
        }
        "WebFetch" => ("Quiere leer esta página".into(), juntar(d, &[dato(d, "url")], &["url"]), String::new()),
        otra => (format!("Quiere usar {}", visible(otra).chars().take(80).collect::<String>()), bonito(datos), String::new()),
    }
}

/// Todo lo que pide, por largo que sea, para leerlo aparte.
pub fn completo(herramienta: &str, datos: &Value) -> String {
    let (titulo, crudo, _) = armar(herramienta, datos);
    format!("{titulo}\n\n{}\n", visible(&crudo))
}

pub fn describir(herramienta: &str, datos: &Value) -> Solicitud {
    let de = |tipo, titulo: &str, puede, preguntas| Solicitud { tipo, titulo: titulo.into(), nota: String::new(), contenido: String::new(), puede, preguntas };
    match herramienta {
        "AskUserQuestion" => {
            let p = preguntas(datos);
            return de(Tipo::Pregunta, "Tiene una pregunta para ti", p.is_some(), p.unwrap_or_default());
        }
        "ExitPlanMode" => return de(Tipo::Plan, "Tiene un plan para que lo revises", false, vec![]),
        _ => {}
    }
    let (titulo, crudo, nota) = armar(herramienta, datos);
    let contenido = visible(&crudo);
    let cabe = !contenido.trim().is_empty() && contenido.chars().count() <= MAX;
    Solicitud { tipo: Tipo::Permiso, titulo, nota: visible(&nota).chars().take(200).collect(), contenido: if cabe { contenido } else { String::new() }, puede: cabe, preguntas: vec![] }
}

/// Lo que se le devuelve a Claude Code. None si la decisión no corresponde.
pub fn responder(herramienta: &str, datos: &Value, decision: &Decision) -> Option<String> {
    let salida = |d: Value| Some(json!({ "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": d } }).to_string());
    let puede = describir(herramienta, datos).puede;
    match decision {
        Decision::Respuestas(r) if herramienta == "AskUserQuestion" && puede => {
            let q = datos["questions"].as_array()?;
            if r.len() != q.len() || r.iter().any(|t| t.trim().is_empty()) {
                return None;
            }
            let respuestas: Map<String, Value> = q.iter().zip(r).map(|(p, t)| (p["question"].as_str().unwrap_or("").into(), t.trim().chars().take(2000).collect::<String>().into())).collect();
            let mut nuevos = datos.clone();
            nuevos["answers"] = Value::Object(respuestas);
            salida(json!({ "behavior": "allow", "updatedInput": nuevos }))
        }
        _ if herramienta == "AskUserQuestion" => None,
        Decision::Permitir if puede && herramienta != "ExitPlanMode" => salida(json!({ "behavior": "allow" })),
        Decision::Negar => salida(json!({ "behavior": "deny", "message": "La persona no lo permitió." })),
        _ => None,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn muestra_todo_lo_que_va_a_pasar() {
        let s = describir("Bash", &json!({ "command": "ls", "description": "Lista", "run_in_background": true }));
        assert!(s.puede && s.nota == "Lista" && s.contenido.starts_with("ls\n\n") && s.contenido.contains("run_in_background"));
        let s = describir("Edit", &json!({ "file_path": "a", "old_string": "x", "new_string": "y", "replace_all": true }));
        assert!(s.contenido.contains("Antes:\nx") && s.contenido.contains("Después:\ny") && s.contenido.contains("replace_all"));
        assert!(describir("mcp__x__borrar", &json!({ "id": 5 })).contenido.contains("\"id\": 5"));
    }

    #[test]
    fn lo_que_no_se_alcanza_a_leer_no_se_puede_permitir() {
        for d in [json!({ "command": "x".repeat(MAX + 1) }), json!({ "command": "  " }), json!({}), json!(null)] {
            let s = describir("Bash", &d);
            assert!(!s.puede && s.contenido.is_empty(), "{d}");
            assert!(responder("Bash", &d, &Decision::Permitir).is_none());
            assert!(responder("Bash", &d, &Decision::Negar).is_some());
        }
    }

    #[test]
    fn lo_muy_largo_se_lee_completo_aparte() {
        let t = completo("Write", &json!({ "file_path": "a.txt", "content": "w\u{202e}".repeat(MAX) }));
        assert!(t.starts_with("Quiere escribir este archivo\n\na.txt\n\nw⟨U+202E⟩") && t.matches('w').count() == MAX);
    }

    #[test]
    fn los_caracteres_ocultos_quedan_a_la_vista() {
        let s = describir("Bash", &json!({ "command": "rm \u{202e}txt\u{200b}\r\nfin\u{7}" }));
        assert_eq!(s.contenido, "rm ⟨U+202E⟩txt⟨U+200B⟩\nfin⟨U+0007⟩");
    }

    #[test]
    fn las_preguntas_se_responden_por_su_texto() {
        let d = json!({ "questions": [{ "question": "¿Cuál?", "options": [{ "label": "A" }, { "label": "B", "description": "la b" }] }], "otro": 1 });
        let s = describir("AskUserQuestion", &d);
        assert!(s.puede && s.preguntas[0].opciones[1].detalle == "la b" && !s.preguntas[0].varias);
        let r: Value = serde_json::from_str(&responder("AskUserQuestion", &d, &Decision::Respuestas(vec![" A ".into()])).unwrap()).unwrap();
        let dec = &r["hookSpecificOutput"]["decision"];
        assert!(dec["behavior"] == "allow" && dec["updatedInput"]["answers"]["¿Cuál?"] == "A" && dec["updatedInput"]["otro"] == 1);
        assert!(responder("AskUserQuestion", &d, &Decision::Respuestas(vec![])).is_none());
        assert!(responder("AskUserQuestion", &d, &Decision::Permitir).is_none());
        let doble = json!({ "questions": [{ "question": "a", "options": [] }, { "question": "a", "options": [] }] });
        assert!(!describir("AskUserQuestion", &doble).puede);
    }

    #[test]
    fn un_plan_se_revisa_en_claude() {
        assert!(!describir("ExitPlanMode", &json!({ "plan": "x" })).puede);
        assert!(responder("ExitPlanMode", &json!({}), &Decision::Permitir).is_none());
    }
}
