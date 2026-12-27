//! Atajos de teclado que funcionan desde cualquier app.
use crate::modelos::config::Atajo;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

pub struct Atajos {
    ventana: HWND,
    pide: Vec<(Atajo, String)>,
    activos: Vec<Atajo>,
    /// Se está eligiendo uno nuevo: que la combinación llegue a la Configuración.
    pausa: bool,
}
/// Ninguno usa este número: es para probar.
const PRUEBA: i32 = 100;

/// "Alt+Q" en lo que entiende Windows.
fn teclas(t: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let mut partes: Vec<&str> = t.split('+').collect();
    let tecla = partes.pop()?;
    let mut m = MOD_NOREPEAT;
    for p in partes {
        m |= match p { "Ctrl" => MOD_CONTROL, "Alt" => MOD_ALT, "Shift" => MOD_SHIFT, "Super" => MOD_WIN, _ => return None };
    }
    let k = match tecla {
        "Space" => VK_SPACE.0,
        "Up" => VK_UP.0,
        "Down" => VK_DOWN.0,
        "Left" => VK_LEFT.0,
        "Right" => VK_RIGHT.0,
        "Home" => VK_HOME.0,
        "End" => VK_END.0,
        "PageUp" => VK_PRIOR.0,
        "PageDown" => VK_NEXT.0,
        "Insert" => VK_INSERT.0,
        _ if tecla.len() == 1 && tecla.as_bytes()[0].is_ascii_alphanumeric() => tecla.as_bytes()[0].to_ascii_uppercase() as u16,
        _ => VK_F1.0 + tecla.strip_prefix('F')?.parse::<u16>().ok().filter(|n| (1..=24).contains(n))? - 1,
    };
    (m != MOD_NOREPEAT || k >= VK_F13.0).then_some((m, k as u32))
}

impl Atajos {
    pub fn nuevos(ventana: HWND) -> Atajos {
        Atajos { ventana, pide: vec![], activos: vec![], pausa: false }
    }

    pub fn poner(&mut self, pide: &[(Atajo, String)]) {
        if self.pide != pide {
            self.soltar();
            self.pide = pide.to_vec();
        }
        self.insistir();
    }

    /// Los que otra app (o la otra Orilla) tenía tomados pueden haberse liberado.
    pub fn insistir(&mut self) {
        if self.pausa {
            return;
        }
        for (a, t) in &self.pide {
            if self.activos.contains(a) {
                continue;
            }
            if let Some((m, k)) = teclas(t)
                && unsafe { RegisterHotKey(Some(self.ventana), *a as i32 + 1, m, k) }.is_ok()
            {
                self.activos.push(*a);
            }
        }
    }

    /// Cada uno, y si funciona.
    pub fn estado(&self) -> Vec<(Atajo, String, bool)> {
        self.pide.iter().map(|(a, t)| (*a, t.clone(), t.is_empty() || self.activos.contains(a))).collect()
    }

    pub fn pausar(&mut self, si: bool) {
        if si != self.pausa {
            self.pausa = si;
            if si { self.soltar() } else { self.insistir() }
        }
    }

    /// ¿Nadie más usa esa combinación?
    pub fn libre(&self, a: Atajo, t: &str) -> bool {
        // La que ya es suya la tiene Orilla.
        if self.activos.contains(&a) && self.pide.iter().any(|(x, suya)| *x == a && suya == t) {
            return true;
        }
        let Some((m, k)) = teclas(t) else { return false };
        let si = unsafe { RegisterHotKey(Some(self.ventana), PRUEBA, m, k) }.is_ok();
        if si {
            let _ = unsafe { UnregisterHotKey(Some(self.ventana), PRUEBA) };
        }
        si
    }

    pub fn cual(&self, id: usize) -> Option<Atajo> {
        self.activos.iter().copied().find(|a| *a as usize + 1 == id)
    }

    pub fn soltar(&mut self) {
        for a in self.activos.drain(..) {
            let _ = unsafe { UnregisterHotKey(Some(self.ventana), a as i32 + 1) };
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn entiende_las_combinaciones() {
        assert_eq!(teclas("Alt+Q"), Some((MOD_NOREPEAT | MOD_ALT, 'Q' as u32)));
        assert_eq!(teclas("Ctrl+Shift+F5"), Some((MOD_NOREPEAT | MOD_CONTROL | MOD_SHIFT, VK_F5.0 as u32)));
        assert_eq!(teclas("F13").map(|t| t.1), Some(VK_F13.0 as u32));
        for malo in ["", "Q", "Alt+", "Hola+Q", "Alt+F99", "Alt+ñ"] {
            assert!(teclas(malo).is_none(), "{malo}");
        }
    }
}
