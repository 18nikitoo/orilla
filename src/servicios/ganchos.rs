//! Agrega o quita los hooks de Orilla en la configuración de Claude Code
//! (~/.claude/settings.json). Solo toca las entradas de Orilla: lo demás queda igual, y
//! antes de cambiar nada se guarda un respaldo.
use super::aplicaciones::carpeta;
use super::equipo::ms;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};
use std::{fs, io};

const EVENTOS: [&str; 4] = ["UserPromptSubmit", "Notification", "Stop", "SessionEnd"];
// Responder desde Orilla: el permiso espera hasta 10 min; el chat que terminó, hasta 8 h.
const ESPERA_PERMISO: u32 = 600;
const ESPERA_MENSAJE: u32 = 8 * 3600;
/// Los dos últimos son de versiones anteriores, que usaban un script de Node.js.
const MARCAS: [&str; 3] = ["orilla-aviso.exe", "orilla-hook.js", "bloom-hook.js"];

pub fn archivo() -> PathBuf {
    std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default().join(".claude").join("settings.json")
}
/// Copia con ruta fija: queda escrita en la configuración de Claude Code.
fn programa() -> PathBuf {
    carpeta().join("orilla-aviso.exe")
}

/// Con `args`, Claude Code abre el programa directo, sin terminal de por medio.
fn gancho(programa: &str, uso: &str, mas: Value) -> Value {
    let mut h = json!({ "type": "command", "command": programa, "args": [uso] });
    if let (Some(h), Value::Object(mas)) = (h.as_object_mut(), mas) {
        h.extend(mas);
    }
    json!({ "hooks": [h] })
}
fn de_avisos(p: &str) -> Vec<(&'static str, Value)> {
    EVENTOS.iter().map(|e| (*e, gancho(p, e, json!({ "timeout": 5 })))).collect()
}
fn de_responder(p: &str) -> Vec<(&'static str, Value)> {
    vec![("PermissionRequest", gancho(p, "PermissionRequest", json!({ "timeout": ESPERA_PERMISO }))), ("Stop", gancho(p, "Esperar", json!({ "timeout": ESPERA_MENSAJE, "asyncRewake": true })))]
}

fn es_de_orilla(grupo: &Value) -> bool {
    grupo["hooks"].as_array().into_iter().flatten().any(|h| h["command"].as_str().is_some_and(|c| MARCAS.iter().any(|m| c.contains(m))))
}

/// La misma configuración, sin lo de Orilla. None: no es como la de Claude Code.
fn sin_orilla(mut datos: Map<String, Value>) -> Option<Map<String, Value>> {
    let Some(hooks) = datos.get_mut("hooks") else { return Some(datos) };
    let hooks = hooks.as_object_mut()?;
    for grupos in hooks.values_mut() {
        let grupos = grupos.as_array_mut()?;
        grupos.retain(|g| !es_de_orilla(g));
    }
    hooks.retain(|_, g| g.as_array().is_some_and(|g| !g.is_empty()));
    if hooks.is_empty() {
        datos.shift_remove("hooks");
    }
    Some(datos)
}
fn con_orilla(datos: Map<String, Value>, programa: &str, responder: bool) -> Option<Map<String, Value>> {
    let mut datos = sin_orilla(datos)?;
    let hooks = datos.entry("hooks").or_insert_with(|| json!({})).as_object_mut()?;
    for (evento, grupo) in de_avisos(programa).into_iter().chain(if responder { de_responder(programa) } else { vec![] }) {
        hooks.entry(evento).or_insert_with(|| json!([])).as_array_mut()?.push(grupo);
    }
    Some(datos)
}

/// Lo que se agrega, para mostrarlo antes.
pub fn vista(responder: bool) -> String {
    let p = escrito(&programa());
    let mut hooks = Map::new();
    for (e, g) in if responder { de_responder(&p) } else { de_avisos(&p) } {
        hooks.insert(e.into(), json!([g]));
    }
    serde_json::to_string_pretty(&json!({ "hooks": hooks })).unwrap_or_default()
}
fn escrito(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// Si no se entiende, no se toca.
fn leer() -> Result<Map<String, Value>, String> {
    let t = match fs::read_to_string(archivo()) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Map::new()),
        Err(e) => return Err(e.to_string()),
    };
    serde_json::from_str(&t).map_err(|_| "settings.json tiene un error de formato, así que Orilla no lo toca.".into())
}
fn escribir(datos: Map<String, Value>) -> Result<(), String> {
    let a = archivo();
    let texto = serde_json::to_string_pretty(&Value::Object(datos)).map_err(|e| e.to_string())?;
    let todo = || -> io::Result<()> {
        fs::create_dir_all(a.parent().unwrap_or(Path::new(".")))?;
        if a.exists() {
            fs::copy(&a, a.with_file_name("settings.json.orilla-respaldo"))?;
        }
        fs::write(&a, format!("{texto}\n"))
    };
    todo().map_err(|e| e.to_string())
}
const RARA: &str = "los hooks de settings.json no tienen la forma esperada, así que Orilla no los toca.";

/// El que avisa es este mismo programa, con otro nombre (ver avisador.rs).
fn preparar_programa() -> io::Result<()> {
    let (nuevo, suyo) = (fs::read(std::env::current_exe()?)?, programa());
    if fs::read(&suyo).is_ok_and(|b| b == nuevo) {
        return Ok(());
    }
    fs::create_dir_all(carpeta())?;
    // Puede estar abierto, esperando un mensaje: se aparta y se borra cuando termine.
    if suyo.exists() {
        fs::rename(&suyo, carpeta().join(format!("orilla-aviso-anterior-{}.exe", ms())))?;
    }
    fs::write(&suyo, nuevo)?;
    for f in fs::read_dir(carpeta())?.flatten() {
        let n = f.file_name().to_string_lossy().to_string();
        if n.strip_prefix("orilla-aviso-anterior-").and_then(|n| n.strip_suffix(".exe")).is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit())) {
            let _ = fs::remove_file(f.path());
        }
    }
    Ok(())
}

pub fn instalar(responder: bool) -> Result<(), String> {
    let nuevos = con_orilla(leer()?, &escrito(&programa()), responder).ok_or(RARA)?;
    preparar_programa().map_err(|_| "No se pudo preparar el programa de avisos en este equipo.")?;
    escribir(nuevos)
}
pub fn quitar() -> Result<(), String> {
    let datos = leer()?;
    if datos.contains_key("hooks") { escribir(sin_orilla(datos).ok_or(RARA)?) } else { Ok(()) }
}

/// Al actualizarse Orilla, quien avisa también.
pub fn actualizar_programa() {
    if super::avisos::conectado() {
        let _ = preparar_programa();
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn mapa(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn pone_y_saca_solo_lo_suyo() {
        let suyo = json!({ "model": "x", "hooks": { "Stop": [{ "hooks": [{ "type": "command", "command": "otro.exe" }] }], "PreToolUse": [{ "matcher": "Bash", "hooks": [] }] }, "z": 1, "a": 2 });
        let con = con_orilla(mapa(suyo.clone()), "C:/x/orilla-aviso.exe", true).unwrap();
        assert_eq!(con.keys().collect::<Vec<_>>(), ["model", "hooks", "z", "a"]); // en su orden
        let h = &con["hooks"];
        assert_eq!((h["Stop"].as_array().unwrap().len(), h["PermissionRequest"][0]["hooks"][0]["timeout"].as_u64()), (3, Some(600)));
        assert_eq!(h["Stop"][2]["hooks"][0]["args"], json!(["Esperar"]));
        // Ponerlos otra vez no los repite, y sin responder se van esos dos.
        let otra = con_orilla(con.clone(), "C:/x/orilla-aviso.exe", false).unwrap();
        assert_eq!((otra["hooks"]["Stop"].as_array().unwrap().len(), otra["hooks"].get("PermissionRequest")), (2, None));
        assert_eq!(Value::Object(sin_orilla(con).unwrap()), suyo);
    }

    #[test]
    fn deja_todo_como_estaba() {
        let con = con_orilla(Map::new(), "bloom-hook.js", false).unwrap();
        assert_eq!(con["hooks"].as_object().unwrap().len(), 4);
        assert!(sin_orilla(con).unwrap().is_empty());
        for raro in [json!({ "hooks": [] }), json!({ "hooks": { "Stop": "x" } })] {
            assert!(con_orilla(mapa(raro), "p", false).is_none());
        }
    }
}
