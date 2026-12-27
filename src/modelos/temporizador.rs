//! Temporizador de concentración. Los momentos van en milisegundos desde 1970: así sigue
//! contando aunque el equipo se suspenda o Orilla se reinicie.
use serde_json::{Value, json};

pub const MINUTOS: [i64; 4] = [5, 15, 25, 50];
const MIN: i64 = 60_000;
const TARDE: i64 = 2 * MIN; // si terminó con Orilla cerrada hace más que esto, ya no se avisa

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estado {
    Quieto,
    Corriendo,
    Pausado,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Temporizador {
    pub estado: Estado,
    pub duracion: i64,
    pub inicio: i64,
    pub fin: i64,
    pub resta: i64,
}

/// Llegó a cero: cuántos minutos fueron y desde cuándo. a_tiempo: vale la pena avisar.
pub struct Termino {
    pub minutos: i64,
    pub inicio: i64,
    pub a_tiempo: bool,
}

impl Default for Temporizador {
    fn default() -> Self {
        Temporizador { estado: Estado::Quieto, duracion: 25 * MIN, inicio: 0, fin: 0, resta: 0 }
    }
}

impl Temporizador {
    pub fn de(v: &Value) -> Temporizador {
        let n = |k: &str| v[k].as_f64().map(|n| n as i64);
        let estado = match v["estado"].as_str() { Some("quieto") => Estado::Quieto, Some("corriendo") => Estado::Corriendo, Some("pausado") => Estado::Pausado, _ => return Default::default() };
        match (n("duracion"), n("inicio"), n("fin"), n("resta")) {
            (Some(duracion), Some(inicio), Some(fin), Some(resta)) if MINUTOS.iter().any(|m| m * MIN == duracion) => Temporizador { estado, duracion, inicio, fin, resta },
            _ => Default::default(),
        }
    }

    pub fn guardar(&self) -> Value {
        let estado = match self.estado { Estado::Quieto => "quieto", Estado::Corriendo => "corriendo", Estado::Pausado => "pausado" };
        json!({ "estado": estado, "duracion": self.duracion, "inicio": self.inicio, "fin": self.fin, "resta": self.resta })
    }

    pub fn elegir(&mut self, minutos: i64) {
        if self.estado == Estado::Quieto && MINUTOS.contains(&minutos) {
            self.duracion = minutos * MIN;
        }
    }

    /// El botón grande: empezar, pausar o seguir.
    pub fn tocar(&mut self, ahora: i64) {
        *self = match self.estado {
            Estado::Quieto => Temporizador { estado: Estado::Corriendo, inicio: ahora, fin: ahora + self.duracion, ..*self },
            Estado::Corriendo => Temporizador { estado: Estado::Pausado, resta: self.queda(ahora), fin: 0, ..*self },
            Estado::Pausado => Temporizador { estado: Estado::Corriendo, fin: ahora + self.resta, resta: 0, ..*self },
        };
    }

    pub fn reiniciar(&mut self) {
        *self = Temporizador { duracion: self.duracion, ..Default::default() };
    }

    pub fn queda(&self, ahora: i64) -> i64 {
        match self.estado { Estado::Quieto => self.duracion, Estado::Corriendo => (self.fin - ahora).max(0), Estado::Pausado => self.resta }
    }

    /// "24:59"
    pub fn cuenta(&self, ahora: i64) -> String {
        let s = (self.queda(ahora) + 999) / 1000;
        format!("{:02}:{:02}", s / 60, s % 60)
    }

    pub fn revisar(&mut self, ahora: i64) -> Option<Termino> {
        if self.estado != Estado::Corriendo || ahora < self.fin {
            return None;
        }
        let t = Termino { minutos: self.duracion / MIN, inicio: self.inicio, a_tiempo: ahora - self.fin < TARDE };
        self.reiniciar();
        Some(t)
    }
}

/// "Pasaron 25 minutos. Mientras tanto, Claude terminó 2 tareas."
pub fn final_(minutos: i64, tareas: usize) -> String {
    let claude = match tareas { 0 => String::new(), 1 => " Mientras tanto, Claude terminó una tarea.".into(), n => format!(" Mientras tanto, Claude terminó {n} tareas.") };
    format!("Pasaron {minutos} minutos.{claude}")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cuenta_pausa_y_termina() {
        let mut t = Temporizador::default();
        t.elegir(5);
        t.elegir(7); // no es de las opciones
        assert_eq!(t.cuenta(0), "05:00");
        t.tocar(1000);
        t.elegir(50); // andando no cambia
        assert_eq!(t.cuenta(61_000), "04:00");
        t.tocar(61_000);
        assert_eq!(t.cuenta(999_000), "04:00");
        t.tocar(1_000_000);
        assert!(t.revisar(1_239_999).is_none());
        let f = t.revisar(1_240_000).unwrap();
        assert!(f.minutos == 5 && f.a_tiempo && t.estado == Estado::Quieto && t.duracion == 5 * MIN);
    }

    #[test]
    fn se_guarda_y_vuelve() {
        let mut t = Temporizador::default();
        t.tocar(5000);
        assert_eq!(Temporizador::de(&t.guardar()), t);
        assert_eq!(Temporizador::de(&json!({ "estado": "corriendo", "duracion": 7 })), Temporizador::default());
        assert!(!t.revisar(5000 + 25 * MIN + TARDE).unwrap().a_tiempo);
    }
}
