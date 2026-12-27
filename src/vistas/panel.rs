//! Lo que tienen en común los paneles de los bordes: sus datos, sus medidas y las partes
//! que se repiten. Cada uno se dibuja en su propio archivo.
use super::barra::Dibujo;
use super::lienzo::{Hacia, Letra};
use super::pluma::{CHICA_FUERTE, Escrito, FUERTE, Pluma, TITULO, al_medio};
use super::{panel_calendario, panel_notificaciones, panel_pendientes};
use crate::modelos::campo::Campo;
use crate::modelos::config::Color;
use crate::modelos::isla::{Cuadro, Toca};
use crate::modelos::medidas::Caja;
use crate::modelos::notificacion::Grupo;
use crate::modelos::paneles::{EnPanel, Pestana, Vista};
use crate::modelos::pendientes::{Nota, Tarea};
use crate::servicios::tareas::{MAX_NOTA, MAX_TAREA};
use std::collections::{HashMap, HashSet};

pub const MAS: &str = "M12 5v14M5 12h14";
const CHECK: &str = "M20 6 9 17l-5-5";

/// Una tarea que va con el mouse hacia otro día.
#[derive(Clone, Copy, PartialEq)]
pub struct Arrastre {
    pub tarea: usize,
    pub x: f32,
    pub y: f32,
    pub hacia: Option<i64>,
}

pub struct Datos {
    pub vista: Vista,
    /// En minutos de la hora local.
    pub ahora: i64,
    pub campos: HashMap<Cuadro, Campo>,
    pub foco: Option<Cuadro>,
    pub cursor: bool,
    /// Cuánto se bajó la lista, y el texto de la nota.
    pub baja: f32,
    pub baja_nota: f32,
    /// Lo que se dice abajo, y si se puede deshacer.
    pub aviso: Option<(String, bool)>,
    // Notificaciones
    pub permiso: bool,
    pub grupos: Vec<Grupo>,
    pub iconos: HashMap<String, Option<Dibujo>>,
    pub desplegados: HashSet<String>,
    pub ms: u128,
    // Pendientes
    pub pestana: Pestana,
    pub tareas: Vec<Tarea>,
    pub notas: Vec<Nota>,
    /// Lo que se entendió de lo que se está escribiendo.
    pub pista: String,
    /// La tarea que se está cambiando.
    pub editando: Option<String>,
    pub todas_las_hechas: bool,
    /// (sesión, nombre) de los chats de Claude que reciben mensajes.
    pub chats: Vec<(String, String)>,
    pub a_claude: bool,
    /// Hay una nota abierta.
    pub en_nota: bool,
    // Calendario
    pub mes: (i64, i64),
    pub elegido: i64,
    /// Cuándo se renueva cada límite de Claude, y cuál es.
    pub renuevan: Vec<(i64, &'static str)>,
    pub arrastre: Option<Arrastre>,
}

impl Datos {
    pub fn nuevos(vista: Vista) -> Datos {
        let campos = [(Cuadro::Tarea, Campo::nuevo(MAX_TAREA)), (Cuadro::Editar, Campo::nuevo(MAX_TAREA)), (Cuadro::Nota, Campo::de_varias_lineas(MAX_NOTA))].into();
        Datos {
            vista, ahora: 0, campos, foco: None, cursor: true, baja: 0.0, baja_nota: 0.0, aviso: None, permiso: true, grupos: vec![], iconos: HashMap::new(), desplegados: HashSet::new(), ms: 0,
            pestana: Pestana::Tareas, tareas: vec![], notas: vec![], pista: String::new(), editando: None, todas_las_hechas: false, chats: vec![], a_claude: false, en_nota: false,
            mes: (1970, 1), elegido: 0, renuevan: vec![], arrastre: None,
        }
    }
    pub fn ancho(&self) -> f32 {
        if self.vista == Vista::Calendario { panel_calendario::ANCHO } else { 372.0 }
    }
    pub fn escrito(&self, cual: Cuadro, pista: &'static str) -> Escrito<'_> {
        Escrito { cual, campo: &self.campos[&cual], pista, foco: self.foco == Some(cual), cursor: self.cursor }
    }
    pub fn edita(&self, t: &Tarea) -> bool {
        self.editando.as_ref() == Some(&t.id)
    }
}

/// maximo: lo que cabe en la pantalla.
pub fn alto(p: &mut Pluma, x: &Datos, maximo: f32) -> f32 {
    match x.vista {
        Vista::Notificaciones => panel_notificaciones::alto(p, x).clamp(300.0, maximo.max(300.0)),
        Vista::Pendientes => panel_pendientes::alto(p, x).clamp(420.0, maximo.max(420.0)),
        Vista::Calendario => panel_calendario::ALTO,
    }
}

pub fn dibujar(p: &mut Pluma, x: &Datos, c: &Caja) {
    match x.vista {
        Vista::Notificaciones => panel_notificaciones::dibujar(p, x, c),
        Vista::Pendientes => panel_pendientes::dibujar(p, x, c),
        Vista::Calendario => panel_calendario::dibujar(p, x, c),
    }
}

// --- Partes que se repiten ---

pub fn en(e: EnPanel) -> Toca {
    Toca::Panel(e)
}

pub fn titulo(p: &Pluma, texto: &str, c: &Caja) {
    p.texto(texto, Letra::nueva(17, 700), c, p.a.texto);
}

pub fn ancho_enlace(p: &Pluma, texto: &str) -> f32 {
    p.ancho(texto, CHICA_FUERTE) + 12.0
}
/// Texto que se toca, de 24 px de alto.
pub fn enlace(p: &mut Pluma, e: EnPanel, texto: &str, x: f32, y: f32) {
    let c = Caja { x, y, w: ancho_enlace(p, texto), h: 24.0 };
    p.enlace_en(en(e), texto, c, 6.0);
}

/// Botón de un solo color, de 32 px de alto.
pub fn boton(p: &mut Pluma, e: EnPanel, texto: &str, c: Caja) {
    p.fondo(&c, 16.0, if p.encima(&en(e)) { p.a.gota_fuerte } else { p.a.gota });
    p.texto(texto, CHICA_FUERTE.al(Hacia::Centro), &c, p.a.texto);
    p.zona(c, en(e));
}

/// c: todo lo que se puede tocar. centro: del cuadrado.
pub fn casilla(p: &mut Pluma, i: usize, marcada: bool, c: Caja, centro: (f32, f32)) {
    let t = en(EnPanel::Casilla(i));
    let q = p.calza(&Caja { x: centro.0 - 9.0, y: centro.1 - 9.0, w: 18.0, h: 18.0 });
    if marcada {
        p.fondo(&q, 6.0, p.a.acento);
        p.icono(&[CHECK], 4.0, &al_medio(&q, 11.0), p.sobre_acento);
    } else if !p.mide {
        let color = if p.encima(&t) { p.a.acento } else { p.a.suave };
        p.d.canto(&q, 6.0, 2.0, &[(0.0, color), (1.0, color)]);
    }
    p.zona(c, t);
}

/// La barra de "Tarea eliminada", con su Deshacer.
pub fn aviso(p: &mut Pluma, x: &Datos, c: &Caja, margen: f32) {
    let Some((texto, deshacer)) = &x.aviso else { return };
    p.fondo(c, 12.0, p.a.gota_fuerte);
    let w = if *deshacer { ancho_enlace(p, "Deshacer") + 6.0 } else { 6.0 };
    p.texto(texto, CHICA_FUERTE, &Caja { x: c.x + margen, w: c.w - margen - w, ..*c }, p.a.texto);
    if *deshacer {
        enlace(p, EnPanel::Deshacer, "Deshacer", c.x + c.w - w, c.y + (c.h - 24.0) / 2.0);
    }
}

/// Un título corto y una explicación, al centro. Devuelve su alto.
pub fn nada(p: &Pluma, titulo: &str, texto: &str, c: &Caja) -> f32 {
    let (w, t) = (c.w - 48.0, TITULO.al(Hacia::Centro));
    let l = super::pluma::CHICA.al(Hacia::Centro);
    let hp = p.d.alto_parrafo(texto, l, w, 18.0, 9);
    let h = 24.0 + p.alto(t) + 4.0 + hp + 24.0;
    if !p.mide {
        let y = c.y + (c.h - h) / 2.0 + 24.0;
        let ht = p.linea(titulo, t, c.x + 24.0, y, w, p.a.texto);
        p.parrafo(texto, l, c.x + 24.0, y + ht + 4.0, w, 18.0, 9, p.a.suave);
    }
    h
}

/// El texto de una tarea, tachado si ya se hizo. (letra, color)
pub fn letra_tarea(p: &Pluma, hecha: bool) -> (Letra, Color) {
    if hecha { (Letra::nueva(13, 500).tachada(), p.a.suave) } else { (FUERTE, p.a.texto) }
}
