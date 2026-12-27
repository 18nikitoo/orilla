//! Lo que hace cada tecla mientras se escribe, igual en la isla y en los paneles.
use crate::modelos::campo::{Campo, Mueve};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tecleo {
    Nada,
    Cambio,
    Entro,
}

fn si(cambia: bool) -> Tecleo {
    if cambia { Tecleo::Cambio } else { Tecleo::Nada }
}

/// Una letra, o Ctrl y una letra.
pub fn letra(f: &mut Campo, l: char, pegar: impl FnOnce() -> Option<String>, copiar: impl FnOnce(&str)) -> Tecleo {
    match l {
        '\r' => return Tecleo::Entro,
        '\u{8}' => f.borrar(true, false),
        '\u{7f}' => f.borrar(true, true),
        '\u{1}' => {
            f.todo();
            return Tecleo::Nada;
        }
        '\u{1a}' => return si(f.deshacer()),
        '\u{3}' | '\u{18}' => {
            let t = f.copiar();
            if !t.is_empty() {
                copiar(&t);
            }
            if t.is_empty() || l == '\u{3}' {
                return Tecleo::Nada;
            }
            f.borrar(true, false);
        }
        '\u{16}' => match pegar() {
            Some(t) => f.escribir(&t),
            None => return Tecleo::Nada,
        },
        l if l.is_control() => return Tecleo::Nada,
        l => f.escribir(l.encode_utf8(&mut [0; 4])),
    }
    Tecleo::Cambio
}

pub fn tecla(f: &mut Campo, k: VIRTUAL_KEY, ctrl: bool, mayus: bool) -> Tecleo {
    let mueve = match k {
        VK_LEFT => Mueve::Izquierda,
        VK_RIGHT => Mueve::Derecha,
        VK_HOME => Mueve::Inicio,
        VK_END => Mueve::Fin,
        VK_DELETE => {
            f.borrar(false, ctrl);
            return Tecleo::Cambio;
        }
        _ => return Tecleo::Nada,
    };
    f.mover(mueve, ctrl, mayus);
    Tecleo::Nada
}
