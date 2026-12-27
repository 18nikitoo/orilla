//! Cuánto queda del plan de Claude. Lo responde Claude Code (`/usage`), sin gastar uso y
//! con la sesión de la persona: Orilla no lee ni guarda credenciales.
//! Cada lectura abre un proceso unos segundos, así que se lee poco: cuando se renueva,
//! al mirar el detalle y, si no pasa nada, cada tanto.
use super::claude;
use super::equipo::ahora;
use crate::modelos::limite::{self, Limite};
use crate::ventanas::control::{Control, LIMITE};
use serde_json::Value;
use std::io::Read;
use std::process::Stdio;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

const SIN_NOVEDAD: i64 = 20; // minutos
const TOPE: Duration = Duration::from_secs(45);

enum Respuesta {
    Dato(Option<Limite>),
    /// Esta versión de Claude Code no lo da gratis: no se insiste.
    Gasta,
    /// Un tropiezo de red no borra lo último.
    Error,
}

pub struct Limites {
    control: Control,
    envia: Sender<Respuesta>,
    recibe: Receiver<Respuesta>,
    leyendo: bool,
    intento: i64,
    gasta: bool,
    pub ultimo: Option<Limite>,
}

impl Limites {
    pub fn nuevos(control: Control) -> Limites {
        let (envia, recibe) = channel();
        Limites { control, envia, recibe, leyendo: false, intento: 0, gasta: false, ultimo: None }
    }

    /// ¿Ya toca leer? al_mirar: la persona abrió el detalle.
    pub fn revisar(&mut self, al_mirar: bool) {
        let t = ahora();
        let renovo = self.ultimo.is_some_and(|l| [l.sesion, l.semana].into_iter().flatten().filter_map(|u| u.renueva).any(|r| r <= t && self.intento <= r));
        if self.leyendo || self.gasta || !(renovo || t - self.intento >= if al_mirar { 1 } else { SIN_NOVEDAD }) {
            return;
        }
        self.leyendo = true;
        self.intento = t;
        let (envia, control) = (self.envia.clone(), self.control);
        std::thread::spawn(move || {
            let _ = envia.send(consultar());
            control.avisar(LIMITE, 0, 0);
        });
    }

    pub fn llego(&mut self) {
        while let Ok(r) = self.recibe.try_recv() {
            self.leyendo = false;
            match r {
                Respuesta::Dato(d) => self.ultimo = d,
                Respuesta::Gasta => (self.gasta, self.ultimo) = (true, None),
                Respuesta::Error => {}
            }
        }
    }
}

fn consultar() -> Respuesta {
    let Some(exe) = claude::ejecutable() else { return Respuesta::Dato(None) };
    let mut c = claude::orden(&exe);
    c.args(["-p", "/usage", "--setting-sources", "project", "--strict-mcp-config", "--no-session-persistence", "--max-turns", "1", "--output-format", "json"]);
    c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let Ok(mut proceso) = c.spawn() else { return Respuesta::Error };
    let Some(mut salida) = proceso.stdout.take() else { return Respuesta::Error };
    let lee = std::thread::spawn(move || {
        let mut t = String::new();
        let _ = salida.read_to_string(&mut t);
        t
    });
    let inicio = Instant::now();
    while matches!(proceso.try_wait(), Ok(None)) {
        if inicio.elapsed() > TOPE {
            let _ = proceso.kill();
            let _ = proceso.wait();
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    entender(&lee.join().unwrap_or_default())
}

fn entender(salida: &str) -> Respuesta {
    let Ok(r) = serde_json::from_str::<Value>(salida) else { return Respuesta::Error };
    // Si lo contestó un modelo, esta versión no lo trae: preguntar gastaría uso.
    if r["total_cost_usd"].as_f64().unwrap_or(0.0) > 0.0 || r["num_turns"].as_i64().unwrap_or(0) > 0 || r["modelUsage"].as_object().is_some_and(|m| !m.is_empty()) {
        return Respuesta::Gasta;
    }
    let texto = r["result"].as_str().unwrap_or("");
    if !r["is_error"].as_bool().unwrap_or(false) {
        return Respuesta::Dato(limite::leer(texto, ahora()));
    }
    // Sin cuenta no hay qué mostrar.
    if claude::falta_sesion(texto) { Respuesta::Dato(None) } else { Respuesta::Error }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn no_insiste_si_la_respuesta_gasta_uso() {
        assert!(matches!(entender(r#"{"total_cost_usd":0.01,"result":"x"}"#), Respuesta::Gasta));
        assert!(matches!(entender(r#"{"result":"Current session: 9% used"}"#), Respuesta::Dato(Some(_))));
        assert!(matches!(entender(r#"{"is_error":true,"result":"Please log in"}"#), Respuesta::Dato(None)));
        assert!(matches!(entender("nada"), Respuesta::Error));
    }
}
