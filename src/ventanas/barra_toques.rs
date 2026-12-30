//! Qué hace cada clic y cada tecla en la barra y su menú de Inicio.
//! No toca el sistema: deja anotadas las acciones y app.rs las hace.
use super::barra::{Arrastre, Barra};
use crate::modelos::catalogo::{Ficha, MAX_FIJADAS};
use crate::modelos::config::Modo;
use crate::modelos::curva::salida;
use crate::modelos::plano::{Parte, topes};
use crate::servicios::equipo::{ENERGIA, Energia};
use crate::servicios::sonidos::Sonido;
use crate::vistas::flotante::Renglon;
use std::time::{Duration, Instant};

const MENU: Duration = Duration::from_millis(340);
const MIN_ARRASTRE: f32 = 8.0;
const MAX_VENTANAS: usize = 8;
const MAX_TEXTO: usize = 80;
const PASO_RUEDA: f32 = 84.0;

#[derive(Debug, PartialEq)]
pub enum Accion {
    Sonar(Sonido),
    Icono(Ficha),
    /// Abrir, traer o minimizar, según cómo esté.
    Tocar(Ficha, bool),
    Abrir(Ficha),
    Traer(isize),
    Cerrar(isize),
    Modo(Modo),
    Fijadas(Vec<Ficha>),
    Energia(Energia),
    MirarLimite,
    /// Se tocó la hora.
    Calendario,
    /// Se tocó el contador de agentes.
    Agentes,
    /// Volver a mirar qué ventanas hay.
    Actualizar,
    /// Para escribir en el buscador hace falta el foco.
    Enfocar,
    /// Devolverlo a quien lo tenía.
    Devolver(isize),
}

pub struct Menu {
    pub texto: String,
    pub foco: bool,
    pub cursor: bool,
    pub tecleo: Instant,
    pub filas: Vec<Ficha>,
    pub bajan: (f32, f32),
    pub aviso: Option<(usize, &'static str, Instant)>,
    /// La ventana que estaba al frente.
    pub antes: isize,
}

impl Default for Menu {
    fn default() -> Menu {
        Menu { texto: String::new(), foco: false, cursor: true, tecleo: Instant::now(), filas: vec![], bajan: (0.0, 0.0), aviso: None, antes: 0 }
    }
}

impl Menu {
    pub fn buscando(&self) -> bool {
        !self.texto.trim().is_empty()
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Hace {
    Traer(isize),
    Abrir,
    Fijar,
    Quitar,
    Cerrar,
}

#[derive(Debug, PartialEq)]
pub enum Flotante {
    App { id: String, renglones: Vec<Renglon>, hacen: Vec<Hace> },
    Limite,
    Energia,
    Confirmar(Energia),
}

impl Barra {
    fn sonar(&mut self, s: Sonido) {
        self.acciones.push(Accion::Sonar(s));
    }

    fn fijadas(&self) -> Vec<Ficha> {
        self.apps.iter().filter(|a| a.fijada).map(|a| a.ficha.clone()).collect()
    }

    // --- Mouse ---

    pub fn aprieta(&mut self, x: f32, y: f32) {
        let parte = self.parte_en(x, y);
        // Tocar fuera de lo que flota lo cierra, salvo el botón que lo abrió.
        let de_flotante = matches!(parte, Some(Parte::Opcion(_))) || self.flota.as_ref().is_some_and(|f| f.caja.tiene(x, y));
        let suyo = match self.flotante {
            Some(Flotante::Limite) => parte == Some(Parte::Limite),
            Some(Flotante::Energia | Flotante::Confirmar(_)) => parte == Some(Parte::Encendido),
            _ => false,
        };
        if !de_flotante && !suyo {
            self.cerrar_flotante();
        }
        self.apretado = parte;
        self.sucio = true;
        if let Some(Parte::App(i)) = parte
            && let Some(a) = self.apps.get(i).filter(|a| a.fijada)
        {
            self.arrastre = Some(Arrastre { id: a.ficha.id.clone(), desde: x, anda: false });
        }
    }

    /// Ordenar arrastrando, solo las fijadas.
    pub fn mueve(&mut self, x: f32) {
        let Some(a) = &mut self.arrastre else { return };
        if !a.anda {
            if (x - a.desde).abs() < MIN_ARRASTRE {
                return;
            }
            a.anda = true;
            self.apretado = None;
            self.sobre = None;
        }
        let id = a.id.clone();
        self.acomodar_iconos();
        self.sucio = true;
        let Some(p) = &self.plano else { return };
        let fijadas = self.cuantas_fijadas();
        let Some(hasta) = p.apps.iter().take(fijadas).position(|c| x >= c.x && x < c.x + c.w) else { return };
        let Some(desde) = self.apps.iter().position(|a| a.ficha.id == id) else { return };
        if desde != hasta && desde < fijadas {
            let app = self.apps.remove(desde);
            self.apps.insert(hasta, app);
        }
    }

    pub fn suelta(&mut self, x: f32, y: f32) {
        let apretado = self.apretado.take();
        self.sucio = true;
        if self.arrastre.take().is_some_and(|a| a.anda) {
            self.acomodar_iconos();
            self.acciones.push(Accion::Fijadas(self.fijadas()));
            return;
        }
        if apretado.is_some() && apretado == self.parte_en(x, y) {
            self.toca(apretado.unwrap_or(Parte::Fondo));
        }
    }

    /// Otro se llevó el mouse a mitad de camino.
    pub fn interrumpe(&mut self) {
        self.apretado = None;
        if self.arrastre.take().is_some_and(|a| a.anda) {
            self.acomodar_iconos();
            self.acciones.push(Accion::Actualizar);
        }
        self.sucio = true;
    }

    fn toca(&mut self, parte: Parte) {
        if !matches!(parte, Parte::Fondo | Parte::Inicio | Parte::Buscador | Parte::Reloj | Parte::Agentes) {
            self.sonar(Sonido::Toque);
        }
        match parte {
            Parte::Inicio if self.menu.is_some() => self.cerrar_menu(true),
            Parte::Inicio => self.abrir_menu(false),
            Parte::Buscar | Parte::Buscador => {
                match &mut self.menu {
                    Some(m) => (m.foco, m.tecleo) = (true, Instant::now()),
                    None => self.abrir_menu(true),
                }
                self.sucio = true;
            }
            Parte::App(i) => {
                if let Some(f) = self.apps.get(i).map(|a| a.ficha.clone()) {
                    self.cerrar_menu(false);
                    self.acciones.push(Accion::Tocar(f, true));
                }
            }
            Parte::Reloj => self.acciones.push(Accion::Calendario),
            Parte::Agentes => self.acciones.push(Accion::Agentes),
            Parte::Limite if self.menu.is_none() => {
                if self.flotante == Some(Flotante::Limite) {
                    self.cerrar_flotante();
                } else {
                    self.abrir_flotante(Flotante::Limite);
                    self.acciones.push(Accion::MirarLimite);
                }
            }
            Parte::Mascota => {
                let modo = if self.modo == Modo::Oculta { Modo::Fija } else { Modo::Oculta };
                self.saltar();
                self.poner_modo(modo);
                self.acciones.push(Accion::Modo(modo));
            }
            Parte::Fija(i) => {
                if let Some(f) = self.fijadas().get(i).cloned() {
                    self.cerrar_menu(false);
                    self.acciones.push(Accion::Tocar(f, false));
                }
            }
            Parte::Fila(i) => {
                if let Some(f) = self.menu.as_ref().and_then(|m| m.filas.get(i)).cloned() {
                    self.cerrar_menu(false);
                    self.acciones.push(Accion::Abrir(f));
                }
            }
            Parte::Fijar(i) => self.fijar_fila(i),
            Parte::Encendido => {
                if matches!(self.flotante, Some(Flotante::Energia | Flotante::Confirmar(_))) { self.cerrar_flotante() } else { self.abrir_flotante(Flotante::Energia) }
            }
            Parte::Opcion(i) => self.elige(i),
            Parte::Limite | Parte::Fondo => {}
        }
    }

    fn elige(&mut self, i: usize) {
        match self.flotante.take() {
            Some(Flotante::App { id, hacen, .. }) => {
                let (Some(app), Some(hace)) = (self.apps.iter().find(|a| a.ficha.id == id).cloned(), hacen.get(i)) else { return };
                match hace {
                    Hace::Traer(v) => self.acciones.push(Accion::Traer(*v)),
                    Hace::Abrir => self.acciones.push(Accion::Abrir(app.ficha)),
                    Hace::Cerrar => self.acciones.extend(app.ventanas.iter().map(|v| Accion::Cerrar(v.id))),
                    Hace::Fijar => {
                        let mut l = self.fijadas();
                        if l.len() < MAX_FIJADAS {
                            l.push(app.ficha);
                            self.acciones.push(Accion::Fijadas(l));
                        }
                    }
                    Hace::Quitar => {
                        let l = self.fijadas().into_iter().filter(|f| f.id != id).collect();
                        self.acciones.push(Accion::Fijadas(l));
                    }
                }
            }
            Some(Flotante::Energia) => match ENERGIA.get(i) {
                // Reiniciar y apagar piden confirmación.
                Some((e @ (Energia::Reiniciar | Energia::Apagar), _)) => self.abrir_flotante(Flotante::Confirmar(*e)),
                Some((e, _)) => {
                    self.cerrar_menu(false);
                    self.acciones.push(Accion::Energia(*e));
                }
                None => {}
            },
            Some(Flotante::Confirmar(e)) if i == 1 => {
                self.cerrar_menu(false);
                self.acciones.push(Accion::Energia(e));
            }
            _ => {}
        }
        self.sucio = true;
    }

    fn fijar_fila(&mut self, i: usize) {
        let mut l = self.fijadas();
        let Some(m) = &mut self.menu else { return };
        let Some(f) = m.filas.get(i).cloned() else { return };
        let cabe = !l.iter().any(|x| x.id == f.id) && l.len() < MAX_FIJADAS;
        m.aviso = Some((i, if cabe { "Lista" } else { "Ya está" }, Instant::now()));
        if cabe {
            l.push(f);
            self.acciones.push(Accion::Fijadas(l));
        }
        self.sucio = true;
    }

    /// Clic derecho en una app: sus ventanas y qué hacer con ella.
    pub fn derecho(&mut self, x: f32, y: f32) {
        let parte = self.parte_en(x, y);
        if self.flota.as_ref().is_some_and(|f| self.flotante.is_some() && f.caja.tiene(x, y)) {
            return;
        }
        self.cerrar_flotante();
        let Some(Parte::App(i)) = parte else { return };
        let Some(a) = self.apps.get(i).filter(|_| self.menu.is_none()) else { return };
        let (mut renglones, mut hacen) = (vec![], vec![]);
        let mut opcion = |texto: String, fuerte: bool, apagada: bool, hace: Hace, raya: bool| {
            if raya {
                renglones.push(Renglon::Raya);
            }
            renglones.push(Renglon::Opcion { texto, fuerte, apagada });
            hacen.push(hace);
        };
        let n = a.ventanas.len();
        for v in a.ventanas.iter().take(MAX_VENTANAS) {
            opcion(v.titulo.clone(), !v.minimizada, v.minimizada, Hace::Traer(v.id), false);
        }
        opcion(if n > 0 { "Nueva ventana" } else { "Abrir" }.into(), false, false, Hace::Abrir, n > 0);
        if a.fijada {
            opcion("Quitar de la barra".into(), false, false, Hace::Quitar, false);
        } else {
            opcion("Dejar en la barra".into(), false, false, Hace::Fijar, false);
        }
        if n > 0 {
            opcion(if n == 1 { "Cerrar ventana".into() } else { format!("Cerrar las {n} ventanas") }, false, false, Hace::Cerrar, true);
        }
        let id = a.ficha.id.clone();
        self.abrir_flotante(Flotante::App { id, renglones, hacen });
    }

    pub fn rueda(&mut self, sube: bool, x: f32, y: f32) {
        let Some(p) = &self.plano_menu else { return };
        let en_rejilla = p.rejilla.tiene(x, y);
        let fijadas = self.cuantas_fijadas();
        let Some(m) = &mut self.menu else { return };
        let t = topes(fijadas, m.filas.len());
        let paso = if sube { -PASO_RUEDA } else { PASO_RUEDA };
        if en_rejilla {
            m.bajan.0 = (m.bajan.0 + paso).clamp(0.0, t.0);
        } else {
            m.bajan.1 = (m.bajan.1 + paso).clamp(0.0, t.1);
        }
        self.sucio = true;
    }

    // --- Menú de Inicio ---

    pub fn abrir_menu(&mut self, foco: bool) {
        self.cerrar_flotante();
        self.sonar(Sonido::Abrir);
        self.menu = Some(Menu { foco, ..Default::default() });
        self.filtrar();
        self.abre_menu.ir(1.0, MENU, salida);
        self.mostrar(None);
        self.otra_zona();
        self.acciones.push(Accion::Enfocar);
    }

    /// devolver: el foco vuelve a la ventana de antes. Si se va a abrir otra cosa, no.
    pub fn cerrar_menu(&mut self, devolver: bool) {
        let Some(m) = self.menu.take() else { return };
        self.cerrar_flotante();
        self.sonar(Sonido::Cerrar);
        self.abre_menu.ir(0.0, MENU, salida);
        self.otra_zona();
        self.sucio = true;
        if devolver && m.antes != 0 {
            self.acciones.push(Accion::Devolver(m.antes));
        }
    }

    /// Se tocó otra ventana.
    pub fn sale(&mut self) {
        self.cerrar_menu(false);
        self.cerrar_flotante();
    }

    // --- Teclado, solo con el menú abierto ---

    pub fn escribe(&mut self, c: char, pegado: impl FnOnce() -> Option<String>) {
        let Some(m) = &mut self.menu else { return };
        m.tecleo = Instant::now();
        match c {
            '\u{1b}' => return self.cerrar_menu(true),
            '\r' => {
                if matches!(self.flotante, Some(Flotante::Confirmar(_))) {
                    self.cerrar_flotante(); // Enter por accidente no apaga nada
                } else if m.buscando() && !m.filas.is_empty() {
                    self.toca(Parte::Fila(0));
                }
                return;
            }
            '\u{8}' => { m.texto.pop(); }
            '\u{7f}' => m.texto.clear(), // Ctrl + Retroceso
            '\u{16}' => m.texto.extend(pegado().unwrap_or_default().chars().filter(|c| !c.is_control()).take(MAX_TEXTO)),
            c if !c.is_control() => m.texto.push(c),
            _ => return,
        }
        m.foco = true;
        m.texto = m.texto.chars().take(MAX_TEXTO).collect();
        self.filtrar();
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::modelos::catalogo::{EnInicio, MODELOS};
    use crate::modelos::dock::{Ventana, armar};
    use crate::modelos::plano::{Medidas, Plano};
    use windows::Win32::Foundation::HWND;

    fn barra() -> Barra {
        let mut b = Barra::nueva(HWND::default());
        let v = |id| Ventana { id, titulo: format!("v{id}"), exe: "chrome.exe".into(), ..Default::default() };
        b.poner_apps(armar(MODELOS[..4].iter().map(Ficha::de_modelo).collect(), vec![v(1), v(2)], &[], &[]));
        b.todas = ["Árbol", "Bloc", "Zoom"].map(|n| EnInicio { nombre: n.into(), app_id: format!("{n}!A") }).to_vec();
        b.plano = Some(Plano::nuevo(&Medidas { fijadas: 4, ..Default::default() }, 800.0, 100.0));
        b.acciones.clear();
        b
    }
    fn clic(b: &mut Barra, p: Parte) -> Vec<Accion> {
        let c = b.plano.as_ref().unwrap().caja(p).unwrap();
        b.aprieta(c.x + 9.0, c.y + 9.0);
        b.suelta(c.x + 9.0, c.y + 9.0);
        std::mem::take(&mut b.acciones)
    }

    #[test]
    fn la_mascota_cambia_el_modo() {
        let mut b = barra();
        assert!(clic(&mut b, Parte::Mascota).contains(&Accion::Modo(Modo::Oculta)));
        assert!(clic(&mut b, Parte::Mascota).contains(&Accion::Modo(Modo::Fija)));
    }

    #[test]
    fn arrastrar_ordena_y_no_abre_nada() {
        let mut b = barra();
        let c = b.plano.as_ref().unwrap().apps.clone();
        b.aprieta(c[0].x + 5.0, c[0].y + 5.0);
        b.mueve(c[0].x + 9.0);
        assert!(!b.arrastre.as_ref().unwrap().anda);
        b.mueve(c[2].x + 9.0);
        b.suelta(c[2].x + 9.0, c[2].y);
        let Some(Accion::Fijadas(l)) = b.acciones.last() else { panic!("{:?}", b.acciones) };
        assert_eq!(l.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["chrome", "whatsapp", "explorador", "terminal"]);
        assert!(!b.acciones.iter().any(|a| matches!(a, Accion::Tocar(..))));
    }

    #[test]
    fn el_clic_derecho_lista_ventanas_y_cierra_todas() {
        let mut b = barra();
        let c = b.plano.as_ref().unwrap().apps[1];
        b.derecho(c.x + 5.0, c.y + 5.0);
        let Some(Flotante::App { hacen, .. }) = &b.flotante else { panic!() };
        assert_eq!(*hacen, [Hace::Traer(1), Hace::Traer(2), Hace::Abrir, Hace::Quitar, Hace::Cerrar]);
        b.elige(4);
        assert_eq!(b.acciones, [Accion::Cerrar(1), Accion::Cerrar(2)]);
        assert!(b.flotante.is_none());
    }

    #[test]
    fn buscar_filtra_sin_tildes_y_enter_abre_la_primera() {
        let mut b = barra();
        b.abrir_menu(true);
        for c in "arb".chars() {
            b.escribe(c, || None);
        }
        assert_eq!(b.menu.as_ref().unwrap().filas.len(), 1);
        b.escribe('\r', || None);
        assert!(b.menu.is_none() && matches!(b.acciones.last(), Some(Accion::Abrir(f)) if f.nombre == "Árbol"));
    }

    #[test]
    fn apagar_siempre_pide_confirmacion() {
        let mut b = barra();
        b.abrir_menu(false);
        b.abrir_flotante(Flotante::Energia);
        b.elige(3);
        assert_eq!(b.flotante, Some(Flotante::Confirmar(Energia::Apagar)));
        b.escribe('\r', || None);
        assert!(b.flotante.is_none() && !b.acciones.iter().any(|a| matches!(a, Accion::Energia(_))));
        b.abrir_flotante(Flotante::Confirmar(Energia::Apagar));
        b.elige(0);
        assert!(!b.acciones.iter().any(|a| matches!(a, Accion::Energia(_))));
    }
}
