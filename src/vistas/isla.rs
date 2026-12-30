//! La isla: su cabecera (fecha, hora, batería o música), las franjas que bajan y el panel
//! con sus páginas.
use super::barra::{Dibujo, Hora, pila};
use super::lienzo::{Dibujante, Foto, Hacia, Letra};
use super::mascota::{self, Postura};
use super::paleta::Paleta;
use super::pluma::Pluma;
use super::{isla_claude, isla_controles, isla_franjas, isla_musica};
use crate::modelos::campo::Campo;
use crate::modelos::config::{Color, Modo};
use crate::modelos::isla::*;
use crate::modelos::medidas::Caja;
use crate::modelos::solicitudes::Solicitud;
use crate::modelos::temporizador::Temporizador;
use crate::modelos::tono::{DE_SIEMPRE, Tonos};
use crate::servicios::audio::Salida;
use crate::servicios::musica::Suena;
use crate::servicios::proyectos::Proyecto;
use std::collections::HashMap;

pub const CHICA_W: f32 = 244.0;
pub const GRANDE_W: f32 = 440.0;
pub const UNION: f32 = 18.0;
const MARGEN: f32 = 16.0;
const FLECHA_IZQ: &str = "M15.43 4.29L7.71 12L15.43 19.71";
const FLECHA_DER: &str = "M8.57 4.29L16.29 12L8.57 19.71";
pub const NOTA: &[&str] = &["M9 18V5l11-2v13", "M3 18a3 3 0 1 0 6 0a3 3 0 1 0 -6 0", "M14 16a3 3 0 1 0 6 0a3 3 0 1 0 -6 0"];

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Tile {
    pub hay: bool,
    pub encendido: bool,
    pub ocupado: bool,
    pub detalle: String,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Extra {
    #[default]
    Nada,
    Volumen,
    Salidas,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Respuesta {
    pub pregunta: String,
    pub texto: String,
    pub pensando: bool,
    pub falta_sesion: bool,
    pub fallo: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct FilaChat {
    pub sesion: String,
    pub nombre: String,
    pub detalle: String,
    pub estado: crate::modelos::charlas::Haciendo,
    pub elegido: bool,
    pub boton: &'static str,
}

#[derive(Clone, PartialEq, Debug)]
pub struct FilaAviso {
    pub id: u64,
    pub clase: crate::modelos::charlas::Clase,
    pub titulo: String,
    pub detalle: String,
    pub meta: String,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Toast {
    pub titulo: String,
    pub detalle: String,
    pub contento: bool,
    pub responder: bool,
}

/// Lo que Claude pide, y qué parte de la pregunta se está contestando.
#[derive(Clone, PartialEq, Debug)]
pub struct Pide {
    pub id: u64,
    pub chat: String,
    pub detalle: String,
    pub solicitud: Solicitud,
    pub parte: usize,
    pub marcadas: Vec<usize>,
    pub armando: bool,
    /// Lo pide un agente de Orilla; si quiere cambiar un archivo; si se abrió completo aparte.
    pub agente: bool,
    pub cambio: bool,
    pub leida: bool,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Aviso {
    pub titulo: String,
    pub detalle: String,
    pub clase: EnAviso,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum EnAviso {
    #[default]
    Tarea,
    Resumen,
    /// Hay otra versión de Orilla, y qué dice su botón.
    Version(&'static str),
    /// Se está bajando: cuánto lleva, de 0 a 100.
    Baja(u32),
    Instala,
}

/// Todo lo que se muestra.
pub struct Datos {
    pub hora: Hora,
    pub cuenta: Option<String>,
    pub trabaja: bool,
    pub con_avisos: bool,
    /// La isla chica muestra la carátula.
    pub con_musica: bool,
    pub pagina: Pagina,
    /// Abierta con un atajo: solo lo que se pidió.
    pub rapido: bool,
    pub ahora: i64, // minutos de la hora local
    pub ms: i64,

    pub radios: [Tile; 2],
    pub barra: Modo,
    pub isla: Modo,
    pub notificaciones: u32,
    pub pendientes: u32,
    pub reinicio: bool,
    pub volumen: (i32, bool),
    pub brillo: Option<i32>,
    pub fondo: Vec<(String, Option<Dibujo>)>,

    pub musica: Option<Suena>,
    pub caratula: Option<Foto>,
    pub tonos: Tonos,
    pub extra: Extra,
    pub salidas: Vec<Salida>,

    pub mes: (i64, i64),
    pub tiempo: Temporizador,

    pub campos: HashMap<Cuadro, Campo>,
    pub foco: Option<Cuadro>,
    pub cursor: bool,
    pub pista: String,
    pub sesion: bool,
    pub conectado: bool,
    pub contexto: Option<(String, String)>,
    pub destino: Option<String>,
    pub respuesta: Option<Respuesta>,
    pub chats: Vec<FilaChat>,
    pub avisos: Vec<FilaAviso>,
    pub hay_avisos: bool,
    pub nota: String,

    pub proyectos: Vec<Proyecto>,
    pub elegido: usize,
    pub nota_proyectos: String,

    pub toast: Toast,
    pub pista_anotar: String,
    pub anotado: bool,
    pub pide: Option<Pide>,
    pub recuerda: Aviso,
    pub bajan: HashMap<Lista, f32>,
    /// Cuánto giró el ícono bajo el mouse, de 0 a 1.
    pub giro: f32,
}

impl Default for Datos {
    fn default() -> Datos {
        let campos = [(Cuadro::Claude, 4000), (Cuadro::Proyectos, 80), (Cuadro::Anotar, 500), (Cuadro::OtraRespuesta, 2000)].map(|(c, n)| (c, Campo::nuevo(n))).into();
        Datos {
            hora: Hora::default(), cuenta: None, trabaja: false, con_avisos: false, con_musica: false, pagina: Pagina::Claude, rapido: false, ahora: 0, ms: 0,
            radios: Default::default(), barra: Modo::Fija, isla: Modo::Fija, notificaciones: 0, pendientes: 0, reinicio: false, volumen: (0, false), brillo: None, fondo: vec![],
            musica: None, caratula: None, tonos: DE_SIEMPRE, extra: Extra::Nada, salidas: vec![], mes: (2026, 1), tiempo: Temporizador::default(),
            campos, foco: None, cursor: true, pista: String::new(), sesion: false, conectado: false, contexto: None, destino: None, respuesta: None, chats: vec![], avisos: vec![], hay_avisos: false, nota: String::new(),
            proyectos: vec![], elegido: 0, nota_proyectos: String::new(), toast: Toast::default(), pista_anotar: String::new(), anotado: false, pide: None, recuerda: Aviso::default(), bajan: HashMap::new(), giro: 1.0,
        }
    }
}

impl Datos {
    pub fn baja(&self, l: Lista) -> f32 {
        self.bajan.get(&l).copied().unwrap_or(0.0)
    }
    /// La página de música, teñida con la carátula.
    pub fn tenida(&self) -> bool {
        self.pagina == Pagina::Musica && self.musica.is_some()
    }
    pub fn suena(&self) -> bool {
        self.musica.as_ref().is_some_and(|m| m.suena)
    }
}

/// Cuánto de cada parte está a la vista, de 0 a 1, y lo que se está moviendo.
#[derive(Clone, Copy, Default)]
pub struct Forma {
    /// Centro de la isla dentro del lienzo.
    pub medio: f32,
    pub w: f32,
    pub cabecera: f32,
    pub abierta: bool,
    pub panel: f32,
    pub alto_pagina: f32,
    pub toast: f32,
    pub anotar: f32,
    pub solicitud: f32,
    pub recordatorio: f32,
    /// Lo que falta para que el panel termine de aparecer, y la página de llegar.
    pub opacidad: f32,
    pub desliza: (f32, f32), // cuánto está corrida y su opacidad
    /// Alto de cada franja entera: toast, anotar, solicitud, recordatorio.
    pub franjas: [f32; 4],
    pub tinte: f32,
    pub radio: f32,
    pub mini: f32,
    /// Segundos que lleva moviéndose la música.
    pub t_musica: f32,
}

impl Forma {
    pub fn alto(&self) -> f32 {
        self.cabecera + self.franjas[0] * self.toast + self.franjas[1] * self.anotar + self.franjas[2] * self.solicitud + self.franjas[3] * self.recordatorio + self.alto_pagina * self.panel
    }
    /// Silueta como trazado, con la isla partiendo en y = 0.
    pub fn silueta(&self) -> String {
        let (w, h, r, u) = (self.w, self.alto(), self.radio, UNION);
        let x = self.medio - w / 2.0;
        format!("M{} 0H{}A{u} {u} 0 0 0 {} {u}V{}A{r} {r} 0 0 1 {} {h}H{}A{r} {r} 0 0 1 {x} {}V{u}A{u} {u} 0 0 0 {} 0Z", x - u, x + w + u, x + w, h - r, x + w - r, x + r, h - r, x - u)
    }
}

/// Alto de una página con todo lo que la rodea.
pub fn alto_pagina(p: &mut Pluma, x: &Datos) -> f32 {
    let mut h = 0.0;
    p.medir(|p| h = pagina(p, x, 0.0, 0.0));
    6.0 + 1.0 + 14.0 + h + if x.rapido { 0.0 } else { 18.0 } + 16.0
}

/// Alto de cada franja: toast, anotar, solicitud y recordatorio.
pub fn altos(p: &mut Pluma, x: &Datos) -> [f32; 4] {
    let mut h = [0.0; 4];
    p.medir(|p| h = [isla_franjas::toast(p, x, 0.0, 0.0, None), isla_franjas::anotar(p, x, 0.0, 0.0), isla_franjas::solicitud(p, x, 0.0, 0.0), isla_franjas::recordatorio(p, x, 0.0, 0.0)]);
    h
}

const PAGINA_W: f32 = GRANDE_W - 2.0 * MARGEN;

fn pagina(p: &mut Pluma, x: &Datos, izq: f32, y: f32) -> f32 {
    match x.pagina {
        Pagina::Claude => isla_claude::claude(p, x, izq, y, PAGINA_W),
        Pagina::Proyectos => isla_claude::proyectos(p, x, izq, y, PAGINA_W),
        Pagina::Controles => isla_controles::controles(p, x, izq, y, PAGINA_W),
        Pagina::Fondo => isla_controles::fondo(p, x, izq, y, PAGINA_W),
        Pagina::Musica => isla_musica::musica(p, x, izq, y, PAGINA_W),
        Pagina::Calendario => isla_controles::calendario(p, x, izq, y, PAGINA_W),
    }
}

/// Encima de los tonos de la carátula todo va en blanco.
fn en_blanco(a: Paleta) -> Paleta {
    let b = Color::BLANCO;
    Paleta { texto: b, suave: b.con(0.85), borde: b.con(0.22), gota: b.con(0.13), gota_fuerte: b.con(0.26), acento: b, acento_fuerte: b, ..a }
}

/// Pinta lo de adentro. El fondo (vidrio o color) ya está puesto.
pub fn dibujar(p: &mut Pluma, x: &Datos, f: &Forma, mascotas: (&Postura, &Postura)) {
    let forma = f.silueta();
    let d = p.d;
    if f.tinte > 0.0 {
        d.con_forma(&forma, 0.94 * f.tinte, || isla_musica::manchas(d, x, f));
    }
    if x.tenida() && f.abierta {
        p.a = en_blanco(p.a);
        p.acento_texto = Color::BLANCO;
    }
    d.con_forma(&forma, 1.0, || {
        cabecera(p, x, f, mascotas.0);
        let izq = f.medio - GRANDE_W / 2.0;
        let mut y = f.cabecera;
        let mut franja = |p: &mut Pluma, alto: f32, abre: f32, dibuja: &dyn Fn(&mut Pluma, f32) -> f32| {
            if abre > 0.0 {
                d.recortado(&Caja { x: izq, y, w: GRANDE_W, h: alto * abre }, || {
                    dibuja(p, y);
                });
                y += alto * abre;
            }
        };
        franja(p, f.franjas[0], f.toast, &|p, y| isla_franjas::toast(p, x, izq, y, Some(mascotas.1)));
        franja(p, f.franjas[1], f.anotar, &|p, y| isla_franjas::anotar(p, x, izq, y));
        franja(p, f.franjas[2], f.solicitud, &|p, y| isla_franjas::solicitud(p, x, izq, y));
        franja(p, f.franjas[3], f.recordatorio, &|p, y| isla_franjas::recordatorio(p, x, izq, y));
        franja(p, f.alto_pagina, f.panel, &|p, y| {
            d.con_opacidad(f.opacidad, || panel(p, x, f, izq + MARGEN, y));
            0.0
        });
    });
}

fn panel(p: &mut Pluma, x: &Datos, f: &Forma, izq: f32, y: f32) {
    p.fondo(&Caja { x: izq, y: y + 6.0, w: PAGINA_W, h: 1.0 }, 0.0, p.a.borde);
    let (corre, opacidad) = f.desliza;
    let d = p.d;
    d.con_opacidad(opacidad, || {
        pagina(p, x, izq + corre, y + 21.0);
    });
    if x.rapido {
        return;
    }
    // Los puntos van pegados al final del panel, aunque esté creciendo.
    let abajo = y + f.alto_pagina - 16.0 + 10.0;
    for (i, pag) in PAGINAS.into_iter().enumerate() {
        let c = Caja { x: f.medio - 40.0 + i as f32 * 20.0, y: abajo - 20.0, w: 20.0, h: 20.0 };
        let esta = pag == x.pagina.madre();
        let w = if esta { 14.0 } else { 6.0 };
        let punto = Caja { x: c.x + (20.0 - w) / 2.0, y: c.y + 7.0, w, h: 6.0 };
        let fuerza = if p.encima(&Toca::Punto(pag)) { 0.8 } else { 0.4 };
        p.fondo(&punto, 3.0, if esta { p.a.acento } else { p.a.suave.con(p.a.suave.a * fuerza) });
        p.zona(c, Toca::Punto(pag));
    }
}

fn cabecera(p: &mut Pluma, x: &Datos, f: &Forma, postura: &Postura) {
    let ab = f.abierta;
    let c = Caja { x: f.medio - f.w / 2.0, y: 0.0, w: f.w, h: f.cabecera };
    let (izq, der) = if ab { (20.0, 20.0) } else { (16.0, 14.0) };
    let (izq, der) = (c.x + izq, c.x + c.w - der);
    if !ab {
        p.zona(c, Toca::Asa);
    }
    // Al centro, la hora o la cuenta del temporizador.
    let letra = Letra::nueva(if ab { 17 } else { 15 }, 700).cifras();
    let centro = x.cuenta.as_ref().unwrap_or(&x.hora.hora);
    let w = p.ancho(centro, letra) + if ab { 0.8 } else { 0.7 };
    let insignia = x.con_avisos && !ab;
    let todo = w + if insignia { 2.0 + 5.0 + 7.0 } else { 0.0 };
    let medio = (izq + der) / 2.0;
    let hx = medio - todo / 2.0;
    let mut color = if x.cuenta.is_some() { p.acento_texto } else { p.a.texto };
    if x.cuenta.is_some() && x.tiempo.estado == crate::modelos::temporizador::Estado::Pausado {
        color = color.con(0.6);
    }
    p.texto(centro, letra, &Caja { x: hx, y: 0.0, w: w + 2.0, h: c.h }, color);
    if insignia {
        p.fondo(&Caja { x: hx + w + 7.0, y: c.h / 2.0 - 3.5, w: 7.0, h: 7.0 }, 3.5, p.a.acento);
    }
    if ab {
        for (sentido, trazo, fx) in [(-1, FLECHA_IZQ, hx - 30.0), (1, FLECHA_DER, hx + w + 2.0)] {
            p.boton_icono(Toca::Flecha(sentido), Caja { x: fx, y: c.h / 2.0 - 14.0, w: 28.0, h: 28.0 }, 14.0, &[trazo], 14.0, 3.43, p.a.suave);
        }
    }
    // A la izquierda: Claude trabajando, las barritas de la música o la fecha.
    let musica = x.con_musica && !ab;
    if x.trabaja {
        mascota::dibujar(p.d, &p.a, postura, &Caja { x: izq, y: c.h / 2.0 - 12.67 - 2.0, w: 24.0, h: 25.33 });
        if ab {
            p.texto("Trabajando", super::pluma::FUERTE, &Caja { x: izq + 30.0, y: 0.0, w: 100.0, h: c.h }, p.acento_texto);
        }
    } else if musica {
        let tono = x.tonos.claro;
        isla_musica::barritas(p.d, &Caja { x: izq, y: c.h / 2.0 - 8.0, w: 3.0, h: 16.0 }, 2.5, tono, x.suena(), f.t_musica);
    } else {
        let l = if ab { Letra::nueva(14, 500) } else { Letra::nueva(12, 600) }.cifras();
        p.texto(if x.cuenta.is_some() { &x.hora.hora } else { &x.hora.fecha }, l, &Caja { x: izq, y: 0.0, w: 110.0, h: c.h }, p.a.suave);
    }
    // A la derecha: la carátula o la batería.
    if musica {
        let m = Caja { x: der - 26.0, y: c.h / 2.0 - 13.0, w: 26.0, h: 26.0 };
        let d = p.d;
        d.crecido(1.0 + 0.12 * f.mini, m.x + 13.0, m.y + 13.0, 0.0, || match &x.caratula {
            Some(foto) => d.imagen(foto, &m, 7.0),
            None => {
                d.redondeado(&m, 7.0, p.a.gota_fuerte);
                d.icono_de(NOTA, 2.2, &m.crecida(-6.0), p.a.texto);
            }
        });
        p.zona(m, Toca::Mini);
    } else if let Some((carga, enchufada)) = x.hora.bateria {
        let l = if ab { Letra::nueva(14, 500) } else { Letra::nueva(12, 600) }.cifras();
        let t = format!("{carga}%");
        let w = p.ancho(&t, l);
        p.texto(&t, l.al(Hacia::Derecha), &Caja { x: der - w - 4.0, y: 0.0, w: w + 4.0, h: c.h }, p.a.suave);
        pila(p.d, &p.a, der - w - 32.0, c.h / 2.0 - 7.0, carga, enchufada);
    }
    if !ab && p.encima(&Toca::Asa) {
        p.fondo(&c, 0.0, p.a.gota);
    }
}

/// Sin vidrio: un solo color.
pub fn fondo_liso(d: &Dibujante, f: &Forma, color: Color) {
    d.forma(&f.silueta(), 0.0, 0.0, color);
}
