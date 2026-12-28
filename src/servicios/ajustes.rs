//! Lee la configuración guardada, y solo de nuevo si el archivo cambió.
//!
//! Es el mismo archivo que usaba la versión anterior, con las mismas claves: al pasarse a
//! esta no se pierde nada, y tampoco al volver.
use crate::modelos::config::{Color, Config, Tema};
use crate::modelos::paisaje::Ambiente;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};
use std::{fs, time::SystemTime};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::core::w;

/// Las versiones de prueba guardaban aparte sus cambios: { clave: { era, es } }. Pasan a la
/// configuración la primera vez que se guarda algo.
const PRUEBA: &str = "orilla-rust.json";

pub struct Ajustes {
    archivo: PathBuf,
    fecha: Option<SystemTime>,
    guardado: Value,
    pub config: Config,
    pub oscuro: bool,
}

impl Ajustes {
    pub fn nuevos() -> Ajustes {
        Ajustes::en(&super::aplicaciones::carpeta())
    }
    fn en(carpeta: &Path) -> Ajustes {
        let mut a = Ajustes { archivo: carpeta.join("config.json"), fecha: None, guardado: mezcla(json!({}), &prueba(carpeta)), config: Config::default(), oscuro: true };
        a.config = Config::de(&a.guardado);
        a.revisar();
        a
    }

    /// true si algo cambió desde la última vez.
    pub fn revisar(&mut self) -> bool {
        let antes = (self.config.clone(), self.oscuro);
        let fecha = fecha(&self.archivo);
        if fecha.is_some() && fecha != self.fecha {
            // Si justo se está escribiendo puede venir a medias: se intenta en la próxima.
            if let Some(texto) = fs::read_to_string(&self.archivo).ok().filter(|t| t.trim_end().ends_with('}')) {
                self.guardado = mezcla(serde_json::from_str(&texto).unwrap_or_default(), &prueba(&self.carpeta()));
                self.config = Config::de(&self.guardado);
                self.fecha = fecha;
            }
        }
        self.oscuro = match self.config.tema {
            Tema::Oscuro => true,
            Tema::Claro => false,
            Tema::Sistema => windows_oscuro(),
        };
        antes != (self.config.clone(), self.oscuro)
    }

    /// El aspecto elegido, de noche o de día.
    pub fn ambiente(&self) -> Ambiente {
        Ambiente::nuevo(self.config.paisaje, self.oscuro)
    }
    pub fn acento(&self) -> Color {
        self.config.acento.unwrap_or(self.ambiente().acento())
    }

    /// Donde Orilla guarda lo suyo.
    pub fn carpeta(&self) -> PathBuf {
        self.archivo.parent().map(PathBuf::from).unwrap_or_default()
    }

    /// Tal como está guardado.
    pub fn valor(&self, clave: &str) -> &Value {
        &self.guardado[clave]
    }

    /// Vuelve al diseño original. La cuenta, las apps fijadas y los atajos se conservan.
    pub fn restablecer(&mut self) {
        for (clave, valor) in [
            ("aspecto", json!("orilla")), ("tamano", json!("mediano")), ("tema", json!("sistema")), ("acento", json!("#D97757")), ("islaModo", json!("inteligente")), ("barraModo", json!("fija")), ("horaViaja", json!(true)),
            ("limiteBarra", json!(true)), ("vidrio", json!(true)), ("mostrarTrabajando", json!(true)), ("sonidos", json!("todos")), ("sonidoEstilo", json!("burbujas")), ("sonidoVolumen", json!("medio")),
        ] {
            self.fijar(clave, valor);
        }
    }

    pub fn fijar(&mut self, clave: &str, valor: Value) {
        self.guardado[clave] = valor;
        self.config = Config::de(&self.guardado);
        let nuevo = self.archivo.with_extension("nuevo");
        let _ = fs::create_dir_all(self.carpeta());
        let texto = serde_json::to_string_pretty(&self.guardado).unwrap_or_default();
        if fs::write(&nuevo, texto).and_then(|_| fs::rename(&nuevo, &self.archivo)).is_ok() {
            self.fecha = fecha(&self.archivo);
            let _ = fs::remove_file(self.archivo.with_file_name(PRUEBA));
        }
    }
}

fn fecha(archivo: &Path) -> Option<SystemTime> {
    fs::metadata(archivo).and_then(|m| m.modified()).ok()
}
fn prueba(carpeta: &Path) -> Map<String, Value> {
    fs::read_to_string(carpeta.join(PRUEBA)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}
/// Un cambio de prueba manda, salvo que eso mismo se haya cambiado después en la otra versión.
fn mezcla(guardado: Value, prueba: &Map<String, Value>) -> Value {
    let mut m = if let Value::Object(m) = guardado { m } else { Map::new() };
    for (clave, cambio) in prueba.iter().filter(|c| c.0 != "barraDeWindows") {
        if m.get(clave).unwrap_or(&Value::Null) == &cambio["era"] {
            m.insert(clave.clone(), cambio["es"].clone());
        }
    }
    Value::Object(m)
}

fn windows_oscuro() -> bool {
    let (mut claro, mut largo) = (1u32, 4u32);
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"), w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD, None, Some(&mut claro as *mut u32 as _), Some(&mut largo))
    };
    r.is_ok() && claro == 0
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn sigue_con_lo_que_habia() {
        let d = std::env::temp_dir().join(format!("orilla-ajustes-{}", crate::servicios::equipo::id_nuevo()));
        let archivo = d.join("config.json");
        // Sin nada guardado, crea la carpeta al guardar.
        let mut a = Ajustes::en(&d);
        assert_eq!(a.valor("tema"), &Value::Null);
        a.fijar("tema", json!("claro"));
        assert!(!a.oscuro || a.revisar());
        // Lo de la versión anterior se conserva, también lo que esta no conoce.
        fs::write(&archivo, r##"{ "z": [1], "tamano": "grande", "tema": "oscuro", "acento": "#8BA888", "porEnviar": [] }"##).unwrap();
        fs::write(d.join(PRUEBA), r#"{ "tamano": { "era": "mediano", "es": "pequeno" }, "tema": { "era": "oscuro", "es": "claro" }, "borrador": { "era": null, "es": "Pan" }, "barraDeWindows": { "era": null, "es": 0 } }"#).unwrap();
        let mut a = Ajustes::en(&d);
        assert_eq!((a.valor("tamano"), a.valor("tema"), a.valor("borrador"), a.oscuro), (&json!("grande"), &json!("claro"), &json!("Pan"), false));
        a.fijar("vidrio", json!(false));
        assert!(!d.join(PRUEBA).exists() && !a.revisar());
        let v: Value = serde_json::from_str(&fs::read_to_string(&archivo).unwrap()).unwrap();
        assert_eq!(v, json!({ "z": [1], "tamano": "grande", "tema": "claro", "acento": "#8BA888", "porEnviar": [], "borrador": "Pan", "vidrio": false }));
        fs::remove_dir_all(d).unwrap();
    }
}
