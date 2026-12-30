//! Lo que tienen en común los paneles de los bordes: sus datos, sus medidas y las partes
//! que se repiten. Cada uno se dibuja en su propio archivo.
use super::barra::Dibujo;
use super::lienzo::{Hacia, Letra};
use super::pluma::{CHICA_FUERTE, Escrito, FUERTE, LETRA_CUADRO, Pluma, TITULO, al_medio};
use super::{panel_agentes, panel_calendario, panel_notificaciones, panel_pendientes};
use super::panel_pendientes::{AIRE_NOTA, LINEA_NOTA};
use crate::modelos::agentes::{Agente, MAX_ENCARGO};
use crate::modelos::campo::Campo;
use crate::modelos::config::Color;
use crate::modelos::charlas::Haciendo;
use crate::modelos::isla::{Cuadro, Lista, Toca};
use crate::modelos::medidas::Caja;
use crate::modelos::notificacion::Grupo;
use crate::modelos::paneles::{EnPanel, Pestana, Vista};
use crate::modelos::perfiles::{Esfuerzo, MAX_NOMBRE, MAX_PROMPT, Perfil};
use crate::modelos::pendientes::{Nota, Tarea};
use crate::modelos::rutas::Enlace;
use crate::servicios::proyectos::Proyecto;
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
    // Agentes
    /// En milisegundos desde 1970.
    pub t: i64,
    pub agentes: Vec<Agente>,
    /// Cuántos encargos se hicieron hoy.
    pub hoy: usize,
    pub proyectos: Vec<Proyecto>,
    pub proyecto: Option<Proyecto>,
    pub eligiendo: bool,
    /// Los agentes que armó la persona, sin sus prompts.
    pub perfiles: Vec<Perfil>,
    /// La carpeta que comparten los que trabajan juntos.
    pub equipo: Option<String>,
    /// Cuántos pedidos de los demás tiene cada uno por hacer.
    pub pedidos: HashMap<u64, usize>,
    /// Con cuál de ellos se está, y en qué conversación.
    pub con: Option<u64>,
    pub charla: Option<u64>,
    /// Lo que se puede abrir de cada mensaje de esa conversación.
    pub enlaces: Vec<Vec<Enlace>>,
    /// Lo elegido con el mouse: qué mensaje, y desde y hasta dónde, de a 16 bits.
    pub marca: Option<(usize, u32, u32)>,
    /// El mensaje que se acaba de copiar.
    pub copiado: Option<usize>,
    /// Se está creando o cambiando uno.
    pub edita: Option<Edita>,
    /// Lo que queda de la sesión de Claude, en %.
    pub queda: Option<u32>,
    /// Por qué no se lanzó, y si se puede igual.
    pub freno: String,
    pub insiste: bool,
    pub otros: Vec<Otro>,
}

/// Lo que se elige de un agente; su nombre y su prompt se escriben.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edita {
    /// None: es nuevo.
    pub id: Option<u64>,
    pub esfuerzo: Esfuerzo,
    pub busca: bool,
    pub guarda: bool,
    pub solo: bool,
    /// El nombre salió del prompt: la persona todavía no lo escribe.
    pub nombre_solo: bool,
    /// Ya tocó Eliminar una vez.
    pub borra: bool,
    /// Por qué no se guardó.
    pub falta: String,
}

/// Un chat de Claude que Orilla no lanzó y que no está quieto.
#[derive(Clone, Debug, PartialEq)]
pub struct Otro {
    pub sesion: String,
    pub nombre: String,
    pub donde: &'static str,
    pub estado: Haciendo,
}

impl Datos {
    pub fn nuevos(vista: Vista) -> Datos {
        let campos = [(Cuadro::Tarea, Campo::nuevo(MAX_TAREA)), (Cuadro::Editar, Campo::nuevo(MAX_TAREA)), (Cuadro::Nota, Campo::de_varias_lineas(MAX_NOTA)), (Cuadro::Encargo, Campo::de_varias_lineas(MAX_ENCARGO)), (Cuadro::NombreAgente, Campo::nuevo(MAX_NOMBRE)), (Cuadro::Prompt, Campo::de_varias_lineas(MAX_PROMPT))].into();
        Datos {
            vista, ahora: 0, campos, foco: None, cursor: true, baja: 0.0, baja_nota: 0.0, aviso: None, permiso: true, grupos: vec![], iconos: HashMap::new(), desplegados: HashSet::new(), ms: 0,
            pestana: Pestana::Tareas, tareas: vec![], notas: vec![], pista: String::new(), editando: None, todas_las_hechas: false, chats: vec![], a_claude: false, en_nota: false,
            mes: (1970, 1), elegido: 0, renuevan: vec![], arrastre: None,
            t: 0, agentes: vec![], hoy: 0, proyectos: vec![], proyecto: None, eligiendo: false, perfiles: vec![], equipo: None, pedidos: HashMap::new(), con: None, charla: None, enlaces: vec![], marca: None, copiado: None, edita: None, queda: None, freno: String::new(), insiste: false, otros: vec![],
        }
    }
    pub fn ancho(&self) -> f32 {
        if self.vista == Vista::Calendario { panel_calendario::ANCHO } else { 372.0 }
    }
    pub fn escrito<'a>(&'a self, cual: Cuadro, pista: &'a str) -> Escrito<'a> {
        Escrito { cual, campo: &self.campos[&cual], pista, foco: self.foco == Some(cual), cursor: self.cursor }
    }
    /// Un mensaje de la conversación que está a la vista.
    pub fn dicho(&self, n: usize) -> Option<&str> {
        let a = self.agentes.iter().find(|a| Some(a.id) == self.charla)?;
        a.dichos.get(n).map(|d| d.texto.as_str())
    }
    /// Con quiénes trabaja, o trabajaría si no fuera solo.
    pub fn companeros(&self, id: Option<u64>) -> Vec<&str> {
        self.perfiles.iter().filter(|p| !p.solo && Some(p.id) != id).map(|p| p.nombre.as_str()).collect()
    }
    /// La carpeta que comparte con ellos. None: va solo.
    pub fn junto(&self, q: &Perfil) -> Option<&str> {
        self.equipo.as_deref().filter(|_| !q.solo)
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
        Vista::Agentes => panel_agentes::alto(p, x).clamp(300.0, maximo.max(300.0)),
    }
}

pub fn dibujar(p: &mut Pluma, x: &Datos, c: &Caja) {
    match x.vista {
        Vista::Notificaciones => panel_notificaciones::dibujar(p, x, c),
        Vista::Pendientes => panel_pendientes::dibujar(p, x, c),
        Vista::Calendario => panel_calendario::dibujar(p, x, c),
        Vista::Agentes => panel_agentes::dibujar(p, x, c),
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

/// Lo que ocupa un texto de varias líneas.
pub fn alto_escrito(p: &Pluma, texto: &str, ancho: f32) -> f32 {
    p.d.tendido_largo(texto, LETRA_CUADRO, ancho, LINEA_NOTA).map_or(0.0, |t| t.alto()).max(LINEA_NOTA)
}

/// Varias líneas que se escriben dentro de `ver`, y su barra si no caben.
pub fn hoja(p: &mut Pluma, x: &Datos, e: &Escrito, ver: &Caja) {
    if p.mide {
        return;
    }
    let (ax, ay) = AIRE_NOTA;
    let texto = e.campo.texto();
    let d = p.d;
    // Con barra, el texto se angosta para dejarle su lugar.
    let ancho = ver.w - 2.0 * ax;
    let armar = |w: f32| d.tendido_largo(&texto, LETRA_CUADRO, w, LINEA_NOTA);
    let Some(mut t) = armar(ancho) else { return };
    let cabe = t.alto() + 2.0 * ay <= ver.h + 0.5;
    let ancho = if cabe { ancho } else { ancho - 6.0 };
    if !cabe {
        let Some(otro) = armar(ancho) else { return };
        t = otro;
    }
    let total = t.alto() + 2.0 * ay;
    let tope = (total - ver.h).max(0.0);
    let baja = x.baja_nota.clamp(0.0, tope);
    let (x0, y0) = (ver.x + ax, ver.y + ay - baja);
    d.recortado(ver, || {
        let r = e.campo.elegido();
        if e.foco && !r.is_empty() {
            let (a, b) = (e.campo.a_u16(r.start), e.campo.a_u16(r.end));
            for q in t.trozo(a, b - a) {
                d.redondeado(&Caja { x: x0 + q.x, y: y0 + q.y, ..q }, 0.0, p.a.acento.con(0.45));
            }
        }
        if texto.is_empty() {
            d.parrafo(e.pista, LETRA_CUADRO, &Caja { x: x0, y: y0, w: ancho, h: LINEA_NOTA }, LINEA_NOTA, 1, p.a.suave);
        } else {
            d.poner(&t, x0, y0, p.a.texto);
        }
        if e.foco && e.cursor {
            let (cx, cy) = t.punto(e.campo.a_u16(e.campo.cursor()));
            d.redondeado(&Caja { x: x0 + cx, y: y0 + cy + (LINEA_NOTA - 17.0) / 2.0, w: 1.0, h: 17.0 }, 0.0, p.a.texto);
        }
    });
    p.cuadros.push((Caja { x: ver.x + ax, y: ver.y, w: ancho, h: ver.h }, e.cual, baja));
    if tope > 0.0 {
        p.listas.push((*ver, Lista::Nota, tope));
        let h = (ver.h * ver.h / total).max(18.0);
        p.fondo(&Caja { x: ver.x + ver.w - 6.0, y: ver.y + (ver.h - h) * baja / tope, w: 6.0, h }, 3.0, p.a.gota_fuerte);
    }
}
