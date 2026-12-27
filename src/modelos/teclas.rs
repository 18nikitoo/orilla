//! Qué teclas son para Alt + Tab y Windows + Tab. Solo se miran Tab, Alt, Escape, Enter y
//! las flechas.
use std::time::{Duration, Instant};

pub const TAB: u32 = 0x09;
const ENTER: u32 = 0x0D;
const ESCAPE: u32 = 0x1B;
const ALT: [u32; 3] = [0x12, 0xA4, 0xA5];

/// Si Orilla no contesta en este rato, las teclas vuelven a ser de Windows.
const SIN_RESPUESTA: Duration = Duration::from_secs(1);

/// Lo que hay que hacer. El número: hacia dónde.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Paso {
    Abrir(i32),
    Mover(i32),
    Fila(i32),
    /// Se soltó Alt, o se apretó Enter.
    Elegir,
    Cancelar,
    /// Windows + Tab: abrir, o cerrar si ya estaba.
    Panorama,
}

#[derive(Clone, Copy, Default)]
pub struct Pulsada {
    pub vk: u32,
    pub baja: bool,
    pub alt: bool,
    pub ctrl: bool,
    pub windows: bool,
    pub mayus: bool,
}

#[derive(Default)]
pub struct Reglas {
    /// Alt + Tab es de Orilla.
    pub activo: bool,
    /// Windows + Tab también.
    pub con_windows: bool,
    /// Se avisó de Windows + Tab y Orilla todavía no contesta.
    pub llamada: Option<Instant>,
    /// Hay una elección en curso.
    pub abierto: bool,
    /// Se pidió abrir y Orilla todavía no contesta.
    pub pedido: Option<Instant>,
    /// Las que se quedó Orilla: su "soltar" tampoco le llega a la app.
    tragadas: Vec<u32>,
}

impl Reglas {
    pub const fn nuevas() -> Reglas {
        Reglas { activo: false, con_windows: false, llamada: None, abierto: false, pedido: None, tragadas: Vec::new() }
    }
    /// Mientras no haya nada en curso, las demás teclas ni se miran.
    pub fn interesa(&self, vk: u32) -> bool {
        vk == TAB || self.ocupadas()
    }
    pub fn ocupadas(&self) -> bool {
        self.abierto || !self.tragadas.is_empty()
    }
    pub fn terminar(&mut self) {
        (self.abierto, self.pedido) = (false, None);
    }
    pub fn olvidar(&mut self) {
        self.tragadas.clear();
    }

    /// (es de Orilla y no debe llegarle a nadie más, qué hacer).
    /// juego: ¿hay un juego a pantalla completa? Ahí decide Windows.
    pub fn tecla(&mut self, p: Pulsada, juego: impl FnOnce() -> bool) -> (bool, Option<Paso>) {
        if !p.baja {
            if self.abierto && ALT.contains(&p.vk) {
                self.abierto = false;
                return (false, Some(Paso::Elegir));
            }
            let antes = self.tragadas.len();
            self.tragadas.retain(|t| *t != p.vk);
            return (self.tragadas.len() < antes, None);
        }
        if p.vk == TAB && p.windows && !p.alt && !p.ctrl && self.con_windows && !self.abierto {
            if self.tragadas.contains(&TAB) {
                return (true, None); // sigue apretada
            }
            if self.llamada.is_some_and(|t| t.elapsed() >= SIN_RESPUESTA) || juego() {
                return (false, None);
            }
            self.llamada.get_or_insert_with(Instant::now);
            self.tragadas.push(TAB);
            return (true, Some(Paso::Panorama));
        }
        if self.pedido.is_some_and(|t| t.elapsed() >= SIN_RESPUESTA) {
            // Queda anotado el pedido sin contestar: no se insiste con Orilla trabada.
            self.abierto = false;
            return (false, None);
        }
        let hacia = if p.mayus { -1 } else { 1 };
        let paso = if !self.abierto {
            if p.vk != TAB || !p.alt || p.ctrl || p.windows || !self.activo || juego() {
                return (false, None);
            }
            self.abierto = true;
            self.pedido = Some(Instant::now());
            Paso::Abrir(hacia)
        } else {
            match p.vk {
                TAB => Paso::Mover(hacia),
                0x27 => Paso::Mover(1),
                0x25 => Paso::Mover(-1),
                0x28 => Paso::Fila(1),
                0x26 => Paso::Fila(-1),
                ENTER => Paso::Elegir,
                ESCAPE => Paso::Cancelar,
                _ => return (false, None),
            }
        };
        if matches!(paso, Paso::Elegir | Paso::Cancelar) {
            self.abierto = false;
        }
        if !self.tragadas.contains(&p.vk) {
            self.tragadas.push(p.vk);
        }
        (true, Some(paso))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn abajo(vk: u32) -> Pulsada {
        Pulsada { vk, baja: true, alt: true, ..Default::default() }
    }
    fn arriba(vk: u32) -> Pulsada {
        Pulsada { vk, ..Default::default() }
    }
    fn listas() -> Reglas {
        Reglas { activo: true, ..Reglas::nuevas() }
    }

    #[test]
    fn abre_avanza_y_elige_al_soltar() {
        let mut r = listas();
        assert_eq!(r.tecla(abajo(TAB), || false), (true, Some(Paso::Abrir(1))));
        r.pedido = None;
        assert_eq!(r.tecla(abajo(TAB), || false), (true, Some(Paso::Mover(1))));
        assert_eq!(r.tecla(Pulsada { mayus: true, ..abajo(TAB) }, || false), (true, Some(Paso::Mover(-1))));
        assert_eq!(r.tecla(arriba(TAB), || false), (true, None));
        assert_eq!(r.tecla(abajo(0x41), || false), (false, None)); // una letra sigue su camino
        assert_eq!(r.tecla(arriba(0xA4), || false), (false, Some(Paso::Elegir)));
        assert!(!r.ocupadas());
    }

    #[test]
    fn escape_cancela_y_su_soltar_no_llega() {
        let mut r = listas();
        r.tecla(abajo(TAB), || false);
        assert_eq!(r.tecla(abajo(ESCAPE), || false), (true, Some(Paso::Cancelar)));
        assert_eq!(r.tecla(arriba(0x12), || false), (false, None)); // ya no elige
        assert_eq!(r.tecla(arriba(ESCAPE), || false), (true, None));
        assert_eq!(r.tecla(arriba(ESCAPE), || false), (false, None));
    }

    #[test]
    fn lo_demas_es_de_windows() {
        assert_eq!(Reglas::nuevas().tecla(abajo(TAB), || false), (false, None));
        assert_eq!(listas().tecla(abajo(TAB), || true), (false, None));
        assert_eq!(listas().tecla(Pulsada { alt: false, ..abajo(TAB) }, || false), (false, None));
        assert_eq!(listas().tecla(Pulsada { ctrl: true, ..abajo(TAB) }, || false), (false, None));
        assert_eq!(listas().tecla(Pulsada { windows: true, ..abajo(TAB) }, || false), (false, None));
    }

    #[test]
    fn windows_tab_abre_una_vez_por_toque() {
        let con = Pulsada { windows: true, alt: false, ..abajo(TAB) };
        let mut r = Reglas { con_windows: true, ..Reglas::nuevas() };
        assert_eq!(r.tecla(con, || true), (false, None));
        assert_eq!(r.tecla(con, || false), (true, Some(Paso::Panorama)));
        assert_eq!(r.tecla(con, || false), (true, None)); // sigue apretada
        assert_eq!(r.tecla(arriba(TAB), || false), (true, None));
        assert_eq!(r.tecla(Pulsada { ctrl: true, ..con }, || false), (false, None));
        assert_eq!(r.tecla(con, || false), (true, Some(Paso::Panorama)));
        r.tecla(arriba(TAB), || false);
        r.llamada = Instant::now().checked_sub(Duration::from_secs(2)); // Orilla no contesta
        assert_eq!(r.tecla(con, || false), (false, None));
        r.llamada = None;
        assert_eq!(r.tecla(con, || false), (true, Some(Paso::Panorama)));
        assert_eq!(listas().tecla(con, || false), (false, None)); // apagado en Configuración
    }

    #[test]
    fn si_orilla_no_contesta_vuelven_a_windows() {
        let mut r = listas();
        r.tecla(abajo(TAB), || false);
        r.pedido = Instant::now().checked_sub(Duration::from_secs(2));
        assert_eq!(r.tecla(abajo(TAB), || false), (false, None));
        assert!(!r.abierto);
        assert_eq!(r.tecla(abajo(TAB), || false), (false, None)); // sigue trabada
        r.terminar();
        assert_eq!(r.tecla(abajo(TAB), || false), (true, Some(Paso::Abrir(1))));
    }
}
