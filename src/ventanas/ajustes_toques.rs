//! Qué hace cada clic y cada tecla en la Configuración. Lo que es solo de la vista se
//! resuelve acá; lo demás queda anotado en `acciones` y lo hace app/ajustes.rs.
use super::ajustes::{VentanaAjustes, en_la_seccion};
use super::teclado::{self, Tecleo};
use crate::modelos::ajustes::{Cambia, EnAjustes, Seccion};
use crate::modelos::campo::Campo;
use crate::modelos::config::Atajo;
use crate::modelos::isla::{Cuadro, Lista, Toca};
use crate::vistas::ajustes::se_agarra;
use std::time::Instant;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

const PASO_LISTA: f32 = 84.0;
const RENGLON: f32 = 40.0;
/// Lo que se ve de una sección: desde y hasta dónde.
const SE_VE: (f32, f32) = (65.0, 539.0);

#[derive(Debug, PartialEq)]
pub enum Accion {
    Enfocar,
    Cerrar,
    Toca(EnAjustes),
    Entro(Cuadro),
    /// Ponerle ese nombre a esa página.
    Nombrar(usize, String),
    /// Se apretó una combinación para esa acción. Vacío: dejarla sin atajo.
    Grabo(Atajo, String),
    /// Empezó o terminó de esperar una combinación.
    Graba(bool),
}

/// Con qué está apretada una tecla.
#[derive(Clone, Copy, Default)]
pub struct Con {
    pub ctrl: bool,
    pub alt: bool,
    pub mayus: bool,
    pub windows: bool,
}

/// "Ctrl+Shift+F5". None: todavía solo Ctrl, Alt, Mayús…
pub fn combinacion(k: VIRTUAL_KEY, c: Con) -> Option<String> {
    let tecla = match k {
        VK_SPACE => "Space".into(),
        VK_UP => "Up".into(),
        VK_DOWN => "Down".into(),
        VK_LEFT => "Left".into(),
        VK_RIGHT => "Right".into(),
        VK_HOME => "Home".into(),
        VK_END => "End".into(),
        VK_PRIOR => "PageUp".into(),
        VK_NEXT => "PageDown".into(),
        VK_INSERT => "Insert".into(),
        VIRTUAL_KEY(n @ (0x30..=0x39 | 0x41..=0x5A)) => (n as u8 as char).to_string(),
        k if (VK_F1.0..=VK_F24.0).contains(&k.0) => format!("F{}", k.0 - VK_F1.0 + 1),
        _ => return None,
    };
    let mut t = String::new();
    for (si, nombre) in [(c.ctrl, "Ctrl+"), (c.alt, "Alt+"), (c.mayus, "Shift+"), (c.windows, "Super+")] {
        t += if si { nombre } else { "" };
    }
    Some(t + &tecla)
}

impl VentanaAjustes {
    fn campo<R>(&mut self, c: Cuadro, f: impl FnOnce(&mut Campo) -> R) -> R {
        self.tecleo = Instant::now();
        self.datos.cursor = true;
        self.sucio = true;
        f(self.datos.campos.get_mut(&c).expect("todos los cuadros tienen su campo"))
    }
    pub fn escribir_en(&mut self, c: Cuadro) {
        if c != Cuadro::NombrePagina {
            self.terminar_nombre(true);
        }
        self.datos.foco = Some(c);
        self.enfocado = None;
        self.campo(c, |_| ());
    }

    /// Se dejó de escribir el nombre de una página.
    fn terminar_nombre(&mut self, guardar: bool) {
        let Some(i) = self.datos.nombrando.take() else { return };
        if self.datos.foco == Some(Cuadro::NombrePagina) {
            self.datos.foco = None;
        }
        let nombre = self.datos.campos[&Cuadro::NombrePagina].texto().trim().to_string();
        if guardar && !nombre.is_empty() && self.datos.paginas.get(i).is_some_and(|p| p.ficha.nombre != nombre) {
            self.acciones.push(Accion::Nombrar(i, nombre));
        }
        self.sucio = true;
    }

    /// Deja de esperar una combinación.
    pub fn soltar_atajo(&mut self) {
        if self.datos.grabando.take().is_some() {
            self.acciones.push(Accion::Graba(false));
            self.sucio = true;
        }
    }

    /// La persona se fue a otra ventana.
    pub fn sale(&mut self) {
        self.terminar_nombre(true);
        self.soltar_atajo();
        self.datos.foco = None;
        self.enfocado = None;
        self.sucio = true;
    }

    pub fn ir_a(&mut self, s: Seccion) {
        if s == self.datos.seccion {
            return;
        }
        self.sale();
        self.datos.seccion = s;
        self.datos.baja = 0.0;
        self.salto = None;
    }

    // --- Mouse. x, y: en px de diseño ---

    /// true: se agarró para mover la ventana.
    pub fn aprieta(&mut self, x: f32, y: f32, mayus: bool, doble: bool) -> bool {
        let que = self.que_hay(x, y);
        self.enfocado = None;
        self.apretado = que;
        self.sucio = true;
        if let Some(Toca::Cuadro(c)) = que {
            self.escribir_en(c);
            if doble {
                self.campo(c, |f| f.palabra());
                self.apretado = None;
            } else {
                self.mide_en = Some((c, x, mayus));
            }
            return false;
        }
        self.terminar_nombre(true);
        self.datos.foco = None;
        if !matches!(que, Some(Toca::Ajuste(EnAjustes::Teclas(_)))) {
            self.soltar_atajo();
        }
        que.is_none() && se_agarra(x, y)
    }

    pub fn mueve(&mut self, x: f32) {
        if let Some(Toca::Cuadro(c)) = self.apretado {
            self.mide_en = Some((c, x, true));
            self.sucio = true;
        }
    }

    pub fn suelta(&mut self, x: f32, y: f32) {
        self.lleva = None;
        let Some(que) = self.apretado.take() else { return };
        self.sucio = true;
        if let Toca::Ajuste(e) = que
            && self.que_hay(x, y) == Some(que)
        {
            self.tocar(e);
        }
    }
    pub fn interrumpe(&mut self) {
        self.lleva = None;
        if self.apretado.take().is_some() {
            self.sucio = true;
        }
    }

    fn tocar(&mut self, e: EnAjustes) {
        self.sucio = true;
        match e {
            EnAjustes::Ir(s) => self.ir_a(s),
            EnAjustes::Cerrar => self.acciones.push(Accion::Cerrar),
            EnAjustes::Mascota => self.salto = Some(Instant::now()),
            EnAjustes::TengoCodigo => {
                self.datos.con_codigo = true;
                self.escribir_en(Cuadro::Codigo);
            }
            EnAjustes::NombrePagina(i) => {
                let Some(nombre) = self.datos.paginas.get(i).map(|p| p.ficha.nombre.clone()) else { return };
                self.terminar_nombre(true);
                self.datos.nombrando = Some(i);
                self.campo(Cuadro::NombrePagina, |f| f.poner(&nombre));
                self.escribir_en(Cuadro::NombrePagina);
            }
            // Activar los avisos o responder: primero se muestra qué se va a agregar.
            EnAjustes::Cambia(Cambia::Avisos) if !self.datos.avisos => (self.datos.confirma_avisos, self.datos.error_avisos) = (true, String::new()),
            EnAjustes::Cambia(Cambia::Responder) if !self.datos.responde => (self.datos.confirma_responder, self.datos.error_avisos) = (true, String::new()),
            EnAjustes::ActivarAvisos(false) => self.datos.confirma_avisos = false,
            EnAjustes::ActivarResponder(false) => self.datos.confirma_responder = false,
            EnAjustes::Teclas(a) if self.datos.grabando == Some(a) => self.soltar_atajo(),
            EnAjustes::Teclas(a) => {
                if self.datos.grabando.replace(a).is_none() {
                    self.acciones.push(Accion::Graba(true));
                }
                self.datos.error_atajos.clear();
            }
            EnAjustes::AgregarPagina => self.acciones.push(Accion::Entro(Cuadro::Pagina)),
            EnAjustes::EntregarCodigo => self.acciones.push(Accion::Entro(Cuadro::Codigo)),
            _ => self.acciones.push(Accion::Toca(e)),
        }
    }

    /// d: positivo hacia abajo (o hacia la derecha, si es de lado), en muescas.
    pub fn rueda(&mut self, d: f32, de_lado: bool, x: f32, y: f32) {
        for (_, l, tope) in self.listas.clone().into_iter().rev().filter(|l| l.0.tiene(x, y)) {
            let vista = match l { Lista::VistaAvisos => Some(0), Lista::VistaResponder => Some(1), _ => None };
            let topes = self.datos.tope_vista.get();
            let (valor, tope) = match vista {
                Some(i) if de_lado => (&mut self.datos.baja_vista[i].1, topes[i]),
                _ if de_lado => return,
                Some(i) => (&mut self.datos.baja_vista[i].0, tope),
                None => (&mut self.datos.baja, tope),
            };
            let antes = valor.min(tope);
            *valor = (antes + d * PASO_LISTA).clamp(0.0, tope);
            if *valor != antes {
                self.sucio = true;
                return; // si llegó al final, sigue la de afuera
            }
        }
    }

    // --- Teclado ---

    pub fn escribe(&mut self, letra: char, pegar: impl FnOnce() -> Option<String>, copiar: impl FnOnce(&str)) {
        if self.datos.grabando.is_some() {
            return;
        }
        let Some(c) = self.datos.foco else { return };
        if letra == '\u{1b}' || letra == '\t' {
            return; // ya se atendieron como teclas
        }
        if self.campo(c, |f| teclado::letra(f, letra, pegar, copiar)) == Tecleo::Entro {
            match c {
                Cuadro::NombrePagina => self.terminar_nombre(true),
                _ => self.acciones.push(Accion::Entro(c)),
            }
        }
    }

    fn escapa(&mut self) {
        if self.datos.nombrando.is_some() {
            self.terminar_nombre(false); // cancela el cambio, no cierra la ventana
        } else {
            self.acciones.push(Accion::Cerrar);
        }
    }

    /// true: era para Orilla y Windows no debe hacer nada con ella.
    pub fn tecla(&mut self, k: VIRTUAL_KEY, con: Con, repetida: bool) -> bool {
        if let Some(a) = self.datos.grabando {
            match k {
                VK_TAB => self.soltar_atajo(),
                _ if repetida => {}
                VK_ESCAPE => self.soltar_atajo(),
                VK_BACK if !con.ctrl && !con.alt => self.acciones.push(Accion::Grabo(a, String::new())),
                _ => {
                    if let Some(t) = combinacion(k, con) {
                        self.acciones.push(Accion::Grabo(a, t));
                    }
                }
            }
            return true;
        }
        if con.alt {
            return false; // Alt + F4 y las demás son de Windows
        }
        match k {
            VK_ESCAPE => self.escapa(),
            VK_TAB if !con.ctrl => self.pasar(if con.mayus { -1 } else { 1 }),
            _ if self.datos.foco.is_some() => {
                let c = self.datos.foco.unwrap_or(Cuadro::Pagina);
                self.campo(c, |f| teclado::tecla(f, k, con.ctrl, con.mayus));
            }
            VK_RETURN | VK_SPACE if !repetida => {
                if let Some(Toca::Ajuste(e)) = self.enfocado {
                    self.tocar(e);
                }
            }
            VK_UP => self.bajar(-RENGLON),
            VK_DOWN => self.bajar(RENGLON),
            VK_PRIOR => self.bajar(-400.0),
            VK_NEXT => self.bajar(400.0),
            VK_HOME => self.bajar(-1e6),
            VK_END => self.bajar(1e6),
            _ => {}
        }
        true
    }

    fn bajar(&mut self, d: f32) {
        let tope = self.listas.iter().find(|l| l.1 == Lista::Ajustes).map_or(0.0, |l| l.2);
        self.datos.baja = (self.datos.baja.min(tope) + d).clamp(0.0, tope);
        self.sucio = true;
    }

    /// Con Tab se recorre todo lo que se puede usar.
    fn pasar(&mut self, d: isize) {
        let mut l: Vec<Toca> = vec![];
        for (_, t) in &self.todas {
            if !l.contains(t) && *t != Toca::Ajuste(EnAjustes::Mascota) {
                l.push(*t);
            }
        }
        if l.is_empty() {
            return;
        }
        let en = self.enfocado.or(self.datos.foco.map(|c| if c == Cuadro::NombrePagina { Toca::Ajuste(EnAjustes::NombrePagina(self.datos.nombrando.unwrap_or(0))) } else { Toca::Cuadro(c) }));
        self.terminar_nombre(true);
        self.datos.foco = None;
        let i = en.and_then(|t| l.iter().position(|x| *x == t || t == Toca::Ajuste(EnAjustes::NombrePagina(0)) && *x == Toca::Cuadro(Cuadro::NombrePagina)));
        let n = l.len() as isize;
        let t = l[match i { Some(i) => (i as isize + d).rem_euclid(n), None if d > 0 => 0, None => n - 1 } as usize];
        if let Toca::Cuadro(c) = t {
            self.escribir_en(c);
            self.campo(c, |f| f.todo());
        } else {
            self.enfocado = Some(t);
        }
        // Que se vea.
        if en_la_seccion(&t)
            && let Some(c) = self.todas.iter().find(|x| x.1 == t).map(|x| x.0)
        {
            let falta = (c.y - 12.0 - SE_VE.0).min(0.0) + (c.y + c.h + 12.0 - SE_VE.1).max(0.0);
            self.bajar(falta);
        }
        self.sucio = true;
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn arma_la_combinacion_apretada() {
        let c = Con { ctrl: true, mayus: true, ..Con::default() };
        assert_eq!(combinacion(VK_F5, c).as_deref(), Some("Ctrl+Shift+F5"));
        assert_eq!(combinacion(VIRTUAL_KEY(b'Q' as u16), Con { alt: true, ..Con::default() }).as_deref(), Some("Alt+Q"));
        assert_eq!(combinacion(VK_PRIOR, Con { windows: true, ..Con::default() }).as_deref(), Some("Super+PageUp"));
        for sola in [VK_CONTROL, VK_LMENU, VK_SHIFT, VK_NUMPAD1, VK_OEM_1, VK_RETURN] {
            assert_eq!(combinacion(sola, c), None);
        }
    }
}
