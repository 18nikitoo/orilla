//! Proyectos recientes de Claude Code y abrir Claude en uno de ellos.
//! Claude Code guarda cada conversación en ~/.claude/projects/<carpeta>/*.jsonl. De ahí
//! solo se saca la carpeta de trabajo ("cwd") y la fecha.
use super::claude;
use super::novedades::{Buzon, Novedad, aparte};
use std::fs;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

const MAX: usize = 20;
const LEER: u64 = 256 * 1024;
const CONSOLA_NUEVA: u32 = 0x10;

#[derive(Clone, Debug, PartialEq)]
pub struct Proyecto {
    pub nombre: String,
    pub ruta: String,
    /// Con ~ en vez de la carpeta de la persona.
    pub corta: String,
    pub fecha: i64,
}

fn carpeta(variable: &str) -> Option<PathBuf> {
    std::env::var_os(variable).map(PathBuf::from)
}

pub fn pedir(buzon: &Buzon) {
    let buzon = buzon.clone();
    aparte(move || buzon.mandar(Novedad::Proyectos(recientes())));
}

fn cwd(archivo: &Path) -> Option<String> {
    let mut datos = Vec::new();
    fs::File::open(archivo).ok()?.take(LEER).read_to_end(&mut datos).ok()?;
    cwd_en(&String::from_utf8_lossy(&datos))
}
fn cwd_en(t: &str) -> Option<String> {
    let desde = &t[t.find("\"cwd\":\"")? + 6..];
    let mut lee = serde_json::Deserializer::from_str(desde).into_iter::<String>();
    lee.next()?.ok()
}

fn de_carpeta(dir: &Path) -> Option<(String, SystemTime)> {
    let mut archivos: Vec<(PathBuf, SystemTime)> = fs::read_dir(dir).ok()?.flatten()
        .filter(|a| a.path().extension().is_some_and(|e| e == "jsonl"))
        .filter_map(|a| Some((a.path(), a.metadata().ok()?.modified().ok()?))).collect();
    archivos.sort_by_key(|a| std::cmp::Reverse(a.1));
    let fecha = archivos.first()?.1;
    archivos.iter().take(3).find_map(|a| cwd(&a.0)).map(|c| (c, fecha))
}

/// Las carpetas temporales o internas no son proyectos de la persona.
fn es_proyecto(ruta: &str) -> bool {
    let r = format!("{}\\", ruta.to_lowercase().replace('/', "\\"));
    let fuera = [carpeta("TEMP"), carpeta("LOCALAPPDATA").map(|c| c.join("Claude-Data")), carpeta("APPDATA"), carpeta("USERPROFILE").map(|c| c.join(".orilla"))];
    let dentro_de = |c: PathBuf| r.starts_with(&format!("{}\\", c.to_string_lossy().to_lowercase()));
    Path::new(ruta).is_absolute() && !fuera.into_iter().flatten().any(dentro_de) && !r.contains("\\.claude\\") && Path::new(ruta).is_dir()
}

fn recientes() -> Vec<Proyecto> {
    let Some(casa) = carpeta("USERPROFILE") else { return vec![] };
    let mut leidos: Vec<(String, SystemTime)> = fs::read_dir(casa.join(r".claude\projects")).into_iter().flatten().flatten().filter_map(|d| de_carpeta(&d.path())).collect();
    leidos.sort_by_key(|p| std::cmp::Reverse(p.1));
    let casa = casa.to_string_lossy().to_string();
    let mut lista: Vec<Proyecto> = Vec::new();
    for (ruta, fecha) in leidos {
        let ruta = ruta.replace('/', "\\");
        if lista.len() == MAX || lista.iter().any(|p| p.ruta.to_lowercase() == ruta.to_lowercase()) || !es_proyecto(&ruta) {
            continue;
        }
        let nombre = Path::new(&ruta).file_name().map_or(ruta.clone(), |n| n.to_string_lossy().into_owned());
        let corta = ruta.get(..casa.len()).filter(|i| i.eq_ignore_ascii_case(&casa)).map_or(ruta.clone(), |_| format!("~{}", &ruta[casa.len()..]));
        let fecha = fecha.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        lista.push(Proyecto { nombre, ruta, corta, fecha });
    }
    lista
}

/// En Windows Terminal si está, o en una consola normal. sesion: la conversación que sigue,
/// o vacía para una nueva.
pub fn abrir(ruta: String, sesion: &str, buzon: &Buzon) {
    let buzon = buzon.clone();
    let sigue: Vec<String> = if sesion.is_empty() { vec![] } else { vec!["--resume".into(), sesion.into()] };
    aparte(move || {
        if !Path::new(&ruta).is_dir() {
            return buzon.mandar(Novedad::SinAbrir("Esa carpeta ya no existe."));
        }
        let Some(exe) = claude::ejecutable() else { return buzon.mandar(Novedad::SinAbrir("Claude Code no está instalado en este equipo.")) };
        // En wt el ";" separa órdenes: en una ruta va escapado.
        let limpia = |t: &str| t.replace(';', "\\;");
        let wt = carpeta("LOCALAPPDATA").map(|c| c.join(r"Microsoft\WindowsApps\wt.exe"));
        let hay_wt = wt.as_ref().is_some_and(|w| fs::symlink_metadata(w).is_ok());
        let mut c = match wt.filter(|_| hay_wt) {
            Some(wt) => {
                let mut c = Command::new(wt);
                c.args(["-d", &limpia(&ruta), &limpia(&exe.to_string_lossy())]);
                c
            }
            None => {
                let mut c = Command::new(&exe);
                c.creation_flags(CONSOLA_NUEVA);
                c
            }
        };
        c.args(sigue);
        claude::entorno_persona(&mut c);
        if c.current_dir(&ruta).spawn().is_err() {
            buzon.mandar(Novedad::SinAbrir("No se pudo abrir la terminal."));
        }
    });
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn saca_la_carpeta_de_una_conversacion() {
        assert_eq!(cwd_en(r#"{"type":"x"}\n{"cwd":"C:\\Users\\a \"b\"","z":1}"#).unwrap(), r#"C:\Users\a "b""#);
        assert!(cwd_en("{}").is_none() && cwd_en(r#"{"cwd":"cortad"#).is_none());
    }

    #[test]
    fn deja_fuera_lo_temporal() {
        assert!(es_proyecto(r"C:\Windows") && !es_proyecto("relativa") && !es_proyecto(&std::env::var("APPDATA").unwrap()) && !es_proyecto(r"C:\no-existe-esto"));
    }
}
