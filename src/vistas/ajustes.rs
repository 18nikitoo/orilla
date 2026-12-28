//! La ventana de Configuración: su marco, la lista de secciones y las partes que se repiten.
//! Cada sección se dibuja en ajustes_paginas.rs o ajustes_claude.rs.
use super::barra::Dibujo;
use super::lienzo::{Foto, Hacia, Letra};
use super::pluma::{CHICA, Escrito, FUERTE, Pluma, al_medio};
use super::{ajustes_claude, ajustes_paginas};
use crate::modelos::ajustes::{Cambia, EnAjustes, Fase, GRUPOS, Grupo, SECCIONES, Seccion, Version};
use crate::modelos::campo::Campo;
use crate::modelos::catalogo::Ficha;
use crate::modelos::config::{Atajo, Color, Config};
use crate::modelos::isla::{Cuadro, Lista, Toca};
use crate::modelos::medidas::Caja;
use std::cell::Cell;
use std::collections::HashMap;

pub const ANCHO: f32 = 760.0;
pub const ALTO: f32 = 540.0;
pub const RADIO: f32 = 22.0;
const LATERAL: f32 = 210.0;
const TITULO: f32 = 64.0;
const MARGEN: f32 = 28.0;
pub const ROJO: Color = Color::rgb(0xE5484D);
pub const ENTRE_GRUPOS: f32 = 22.0;
pub const TITULO_GRUPO: Letra = Letra::nueva(14, 600);
const EQUIS: [&str; 1] = ["M4 4l10 10M14 4 4 14"];

pub struct Pagina {
    pub ficha: Ficha,
    pub url: String,
    pub dibujo: Option<Dibujo>,
    pub en_barra: bool,
}

pub struct Datos {
    pub seccion: Seccion,
    pub baja: f32,
    pub config: Config,
    pub elegidas: [usize; GRUPOS.len()],
    /// Los que van de un lado al otro, y dónde van.
    pub mueve: Vec<(Cambia, f32)>,
    pub campos: HashMap<Cuadro, Campo>,
    pub foco: Option<Cuadro>,
    pub cursor: bool,
    // Apariencia
    /// La muestra de cada aspecto, de noche y de día.
    pub fondos: Vec<(Foto, Foto)>,
    pub fondo_ocupado: bool,
    pub fondo_error: bool,
    // Piezas. None: solo puede la versión instalada.
    pub arranque: Option<bool>,
    // Páginas
    pub paginas: Vec<Pagina>,
    pub agregando: bool,
    pub error_paginas: String,
    /// A cuál se le está cambiando el nombre.
    pub nombrando: Option<usize>,
    // Claude
    pub instalado: bool,
    pub sesion: bool,
    pub fase: Fase,
    pub con_codigo: bool,
    pub codigo_malo: bool,
    pub avisos: bool,
    pub responde: bool,
    pub confirma_avisos: bool,
    pub confirma_responder: bool,
    pub archivo: String,
    pub vista_avisos: String,
    pub vista_responder: String,
    /// Cuánto se bajó y se corrió cada una.
    pub baja_vista: [(f32, f32); 2],
    /// Hasta dónde se puede correr cada una hacia el lado. Lo anota el dibujo.
    pub tope_vista: Cell<[f32; 2]>,
    pub error_avisos: String,
    // Atajos: y si está funcionando.
    pub atajos: Vec<(Atajo, String, bool)>,
    pub grabando: Option<Atajo>,
    pub error_atajos: String,
    // Acerca de
    pub salta: bool,
    pub ms: u128,
    pub version: Version,
    pub se_actualiza: bool,
}

impl Datos {
    pub fn nuevos() -> Datos {
        let campos = [(Cuadro::Codigo, Campo::nuevo(2000)), (Cuadro::Pagina, Campo::nuevo(2000)), (Cuadro::NombrePagina, Campo::nuevo(40))].into();
        Datos {
            seccion: Seccion::Apariencia, baja: 0.0, config: Config::default(), elegidas: [0; GRUPOS.len()], mueve: vec![], campos, foco: None, cursor: true, fondos: vec![], fondo_ocupado: false, fondo_error: false,
            arranque: None, paginas: vec![], agregando: false, error_paginas: String::new(), nombrando: None, instalado: false, sesion: false, fase: Fase::Quieta, con_codigo: false, codigo_malo: false,
            avisos: false, responde: false, confirma_avisos: false, confirma_responder: false, archivo: String::new(), vista_avisos: String::new(), vista_responder: String::new(), baja_vista: [(0.0, 0.0); 2], tope_vista: Cell::default(),
            error_avisos: String::new(), atajos: vec![], grabando: None, error_atajos: String::new(), salta: false, ms: 0, version: Version::Quieta, se_actualiza: false,
        }
    }

    pub fn prendido(&self, c: Cambia) -> bool {
        let g = &self.config;
        match c {
            Cambia::Vidrio => g.vidrio,
            Cambia::PiezaIsla => g.piezas.isla,
            Cambia::PiezaVolumen => g.piezas.volumen,
            Cambia::PiezaBrillo => g.piezas.brillo,
            Cambia::PiezaBarra => g.piezas.barra,
            Cambia::HoraViaja => g.hora_viaja,
            Cambia::Arranque => self.arranque == Some(true),
            Cambia::SinBarraWindows => g.sin_barra_windows,
            Cambia::Selector => g.selector,
            Cambia::Panorama => g.panorama,
            Cambia::MenuEscritorio => g.menu_escritorio,
            Cambia::Avisos => self.avisos,
            Cambia::Responder => self.responde,
            Cambia::Trabajando => g.mostrar_trabajando,
            Cambia::Limite => g.limite,
            Cambia::Versiones => g.avisar_versiones,
            Cambia::Pagina(i) => self.paginas.get(i).is_some_and(|p| p.en_barra),
        }
    }
    pub fn elegida(&self, g: Grupo) -> usize {
        self.elegidas[GRUPOS.iter().position(|x| *x == g).unwrap_or(0)]
    }
    pub fn escrito(&self, cual: Cuadro, pista: &'static str) -> Escrito<'_> {
        Escrito { cual, campo: &self.campos[&cual], pista, foco: self.foco == Some(cual), cursor: self.cursor }
    }
}

pub fn en(e: EnAjustes) -> Toca {
    Toca::Ajuste(e)
}

/// Lo que se puede agarrar para mover la ventana.
pub fn se_agarra(x: f32, y: f32) -> bool {
    x < LATERAL || y < TITULO
}

/// Todo, sobre un fondo que ya tiene la forma de la ventana.
pub fn dibujar(p: &mut Pluma, x: &Datos) {
    let b = p.fino(); // el borde de la ventana
    lateral(p, x, b);
    let nombre = SECCIONES.iter().find(|s| s.0 == x.seccion).map_or("", |s| s.1);
    p.texto(nombre, Letra::nueva(20, 700), &Caja { x: b + LATERAL + MARGEN, y: b, w: 400.0, h: TITULO }, p.a.texto);
    let c = Caja { x: ANCHO - b - 14.0 - 36.0, y: b + 14.0, w: 36.0, h: 36.0 };
    let t = en(EnAjustes::Cerrar);
    if p.encima(&t) {
        p.fondo(&c, 18.0, p.a.gota_fuerte);
    }
    let trazo = al_medio(&c, 16.0);
    p.icono(&EQUIS, 2.0, &Caja { w: 24.0 * 16.0 / 18.0, h: 24.0 * 16.0 / 18.0, ..trazo }, p.a.texto);
    p.contorno_de_foco(t, &c, 18.0);
    p.zona(c, t);
    let (ancho, alto, barra) = (ANCHO - 2.0 * b - LATERAL, ALTO - 2.0 * b - TITULO, p.a.gota_fuerte);
    p.deslizable(Lista::Ajustes, b + LATERAL, b + TITULO, ancho, alto, x.baja, barra, &|p, y, w| {
        let (cx, cw) = (b + LATERAL + MARGEN, w - 2.0 * MARGEN);
        24.0 + match x.seccion {
            Seccion::Apariencia => ajustes_paginas::apariencia(p, x, cx, y, cw),
            Seccion::Piezas => ajustes_paginas::piezas(p, x, cx, y, cw),
            Seccion::Paginas => ajustes_paginas::paginas(p, x, cx, y, cw),
            Seccion::Sonidos => ajustes_paginas::sonidos(p, x, cx, y, cw),
            Seccion::Claude => ajustes_claude::claude(p, x, cx, y, cw),
            Seccion::Atajos => ajustes_paginas::atajos(p, x, cx, y, cw),
            Seccion::Acerca => ajustes_paginas::acerca(p, x, cx, y, cw),
        }
    });
}

fn lateral(p: &mut Pluma, x: &Datos, b: f32) {
    let (r, abajo, lado) = (RADIO - b, ALTO - b, b + LATERAL);
    p.d.forma(&format!("M{lado} {b}H{}A{r} {r} 0 0 0 {b} {}V{}A{r} {r} 0 0 0 {} {abajo}H{lado}Z", b + r, b + r, abajo - r, b + r), 0.0, 0.0, p.a.gota);
    p.d.transformado(24.0 / 32.0, b + 22.0, b + 22.0, || {
        p.d.redondeado(&Caja { x: 0.0, y: 0.0, w: 32.0, h: 32.0 }, 7.4, p.a.acento);
        p.d.forma("M3.9 1.5A2.6 2.6 0 0 1 6.5 4.1V12.1A8.4 8.4 0 0 0 14.9 20.5H17.1A8.4 8.4 0 0 0 25.5 12.1V4.1A2.6 2.6 0 0 1 28.1 1.5Z", 0.0, 0.0, Color::rgb(0xFAF6EF));
        for ojo in [10.5, 18.0] {
            p.d.redondeado(&Caja { x: ojo, y: 8.0, w: 3.5, h: 7.0 }, 1.6, Color::rgb(0x1E1D1B));
        }
    });
    p.texto("Orilla", Letra::nueva(17, 700), &Caja { x: b + 56.0, y: b + 22.0, w: 130.0, h: 24.0 }, p.a.texto);
    for (i, (s, nombre)) in SECCIONES.into_iter().enumerate() {
        let c = Caja { x: b + 12.0, y: b + 68.0 + 42.0 * i as f32, w: 186.0, h: 40.0 };
        let (elegida, t) = (s == x.seccion, en(EnAjustes::Ir(s)));
        if elegida && !p.a.vidrio {
            p.fondo(&c, 11.0, p.a.panel);
        } else if elegida || p.encima(&t) {
            p.fondo(&c, 11.0, p.a.gota_fuerte);
        }
        let icono = Caja { x: c.x + 12.0, y: c.y + 11.0, w: 18.0, h: 18.0 };
        icono_de(p, s, &icono, if elegida { p.a.acento } else { p.a.texto });
        p.texto(nombre, Letra::nueva(14, if elegida { 600 } else { 500 }), &Caja { x: c.x + 42.0, w: c.w - 54.0, ..c }, p.a.texto);
        p.contorno_de_foco(t, &c, 11.0);
        p.zona(c, t);
    }
    let (c, t) = (Caja { x: b + 12.0, y: ALTO - b - 54.0, w: 186.0, h: 40.0 }, en(EnAjustes::Salir));
    if p.encima(&t) {
        p.fondo(&c, 11.0, p.a.gota_fuerte);
    }
    p.icono(&["M12 3v9", "M6.3 6.3a8 8 0 1 0 11.4 0"], 2.0, &Caja { x: c.x + 12.0, y: c.y + 12.0, w: 16.0, h: 16.0 }, p.a.suave);
    p.texto("Salir de Orilla", Letra::nueva(13, 500), &Caja { x: c.x + 40.0, w: c.w - 52.0, ..c }, p.a.suave);
    p.contorno_de_foco(t, &c, 11.0);
    p.zona(c, t);
}

const REDONDA: &str = "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0Z";
const CUADRADA: &str = "M6 3H18A3 3 0 0 1 21 6V18A3 3 0 0 1 18 21H6A3 3 0 0 1 3 18V6A3 3 0 0 1 6 3Z";

fn icono_de(p: &Pluma, s: Seccion, c: &Caja, color: Color) {
    let trazos: &[&str] = match s {
        Seccion::Apariencia => {
            p.d.transformado(c.w / 24.0, c.x, c.y, || p.d.forma("M12 3a9 9 0 0 0 0 18z", 0.0, 0.0, color));
            &[REDONDA, "M12 3a9 9 0 0 0 0 18z"]
        }
        Seccion::Piezas => &[CUADRADA, "M3 9h18M9 21V9"],
        Seccion::Paginas => &[REDONDA, "M3 12h18M12 3c2.5 2.6 3.8 5.6 3.8 9s-1.3 6.4-3.8 9c-2.5-2.6-3.8-5.6-3.8-9s1.3-6.4 3.8-9z"],
        Seccion::Sonidos => &["M3 14.5a6 6 0 1 0 12 0a6 6 0 1 0-12 0Z", "M15 6.5a3 3 0 1 0 6 0a3 3 0 1 0-6 0Z", "M6 14a3 3 0 0 1 2.5-2.5", "M19 15.5h.01"],
        Seccion::Claude => return p.a.flor_de(p.d, c, color),
        Seccion::Atajos => &["M5 6H19A2.5 2.5 0 0 1 21.5 8.5V15.5A2.5 2.5 0 0 1 19 18H5A2.5 2.5 0 0 1 2.5 15.5V8.5A2.5 2.5 0 0 1 5 6Z", "M6.5 10h.01M10.2 10h.01M13.8 10h.01M17.5 10h.01M8 14h8"],
        Seccion::Acerca => &[REDONDA, "M12 11v6M12 7.5v.5"],
    };
    p.icono(trazos, 2.0, c, color);
}

// --- Partes que se repiten ---

/// El título de un grupo y su explicación. Devuelve hasta dónde llegó.
pub fn encabezado(p: &Pluma, titulo: &str, ayuda: &str, x: f32, y: f32, w: f32) -> f32 {
    let mut abajo = y + p.linea(titulo, TITULO_GRUPO, x, y, w, p.a.texto);
    if !ayuda.is_empty() {
        abajo += 6.0;
        abajo += chico(p, ayuda, x, abajo, w, p.a.suave);
    }
    abajo + 10.0
}

/// Texto chico, en las líneas que ocupe. Devuelve su alto.
pub fn chico(p: &Pluma, t: &str, x: f32, y: f32, w: f32, color: Color) -> f32 {
    p.parrafo(t, CHICA, x, y, w, p.alto(CHICA), 20, color)
}

/// Uno de varios. Devuelve su alto.
pub fn segmentado(p: &mut Pluma, d: &Datos, g: Grupo, x: f32, y: f32, w: f32) -> f32 {
    p.gota(&Caja { x, y, w, h: 48.0 }, 14.0, false);
    let opciones = g.opciones();
    let n = opciones.len() as f32;
    let ancho = (w - 8.0 - 4.0 * (n - 1.0)) / n;
    for (i, (_, nombre)) in opciones.iter().enumerate() {
        let c = Caja { x: x + 4.0 + (ancho + 4.0) * i as f32, y: y + 4.0, w: ancho, h: 40.0 };
        let (elegida, t) = (d.elegida(g) == i, en(EnAjustes::Elige(g, i)));
        if elegida {
            p.fondo(&c, 10.0, p.a.acento);
        } else if p.encima(&t) {
            p.fondo(&c, 10.0, p.a.gota_fuerte);
        }
        let (l, color) = if elegida { (FUERTE, p.sobre_acento) } else { (Letra::nueva(13, 500), p.a.texto) };
        if g == Grupo::Tamano {
            // Una pantallita de cada tamaño al lado del nombre.
            let (mw, mh) = [(14.0, 12.0), (18.0, 15.0), (22.0, 18.0)][i];
            let tw = p.ancho(nombre, l);
            let mx = c.x + (c.w - mw - 8.0 - tw) / 2.0;
            let q = p.calza(&Caja { x: mx, y: c.y + (c.h - mh) / 2.0, w: mw, h: mh });
            if !p.mide {
                let color = color.con(0.8);
                p.d.canto(&q, 4.0, 2.0, &[(0.0, color), (1.0, color)]);
            }
            p.texto(nombre, l, &Caja { x: mx + mw + 8.0, w: tw + 1.0, ..c }, color);
        } else {
            p.texto(nombre, l.al(Hacia::Centro), &c, color);
        }
        p.contorno_de_foco(t, &c, 10.0);
        p.zona(c, t);
    }
    48.0
}

pub fn interruptor(p: &mut Pluma, d: &Datos, cual: Cambia, x: f32, y: f32) {
    if p.mide {
        return;
    }
    let c = p.calza(&Caja { x, y, w: 40.0, h: 22.0 });
    let va = d.mueve.iter().find(|m| m.0 == cual).map_or(d.prendido(cual) as u8 as f32, |m| m.1);
    if va < 1.0 {
        p.d.redondeado(&c, 11.0, p.a.gota_fuerte.con(p.a.gota_fuerte.a * (1.0 - va)));
    }
    if va > 0.0 {
        p.d.redondeado(&c, 11.0, p.a.acento.con(va));
    }
    let bola = Caja { x: c.x + 3.0 + 18.0 * va, y: c.y + 3.0, w: 16.0, h: 16.0 };
    p.d.redondeado(&bola, 8.0, if d.prendido(cual) { p.sobre_acento } else { p.a.texto });
    p.contorno_de_foco(en(EnAjustes::Cambia(cual)), &c, 11.0);
}

/// Lo que lleva una fila al final.
#[derive(Clone, Copy)]
pub enum Final<'a> {
    Interruptor(Cambia),
    Boton(EnAjustes, &'a str),
    /// Toda la fila es el botón.
    Afuera(EnAjustes),
    Teclas(Atajo, &'a str),
}

pub struct Fila<'a> {
    pub titulo: &'a str,
    pub texto: &'a str,
    pub mal: bool,
    pub al_final: Final<'a>,
}

impl<'a> Fila<'a> {
    pub fn nueva(titulo: &'a str, texto: &'a str, al_final: Final<'a>) -> Fila<'a> {
        Fila { titulo, texto, mal: false, al_final }
    }
    pub fn interruptor(cual: Cambia, titulo: &'a str, texto: &'a str) -> Fila<'a> {
        Fila::nueva(titulo, texto, Final::Interruptor(cual))
    }
}

/// Filas una debajo de otra, en una sola placa. Devuelve su alto.
pub fn filas(p: &mut Pluma, d: &Datos, filas: &[Fila], x: f32, y: f32, w: f32) -> f32 {
    let fino = p.fino();
    let ancho_final = |p: &Pluma, f: &Final| match f {
        Final::Interruptor(_) => 40.0,
        Final::Boton(_, t) => ancho_boton(p, t, 14.0),
        Final::Afuera(_) => 16.0,
        Final::Teclas(a, t) => ancho_teclas(p, d, *a, t),
    };
    let altos: Vec<(f32, f32, f32)> = filas.iter().enumerate().map(|(i, f)| {
        let final_ = ancho_final(p, &f.al_final);
        let texto = w - 32.0 - 16.0 - final_;
        let alto = p.alto(FUERTE) + if f.texto.is_empty() { 0.0 } else { 2.0 + p.d.alto_parrafo(f.texto, CHICA, texto, p.alto(CHICA), 20) };
        (alto, (alto + 20.0 + if i > 0 { fino } else { 0.0 }).max(58.0), final_)
    }).collect();
    let total: f32 = altos.iter().map(|a| a.1).sum();
    p.gota(&Caja { x, y, w, h: total }, 14.0, false);
    let mut arriba = y;
    for (i, (f, (alto, h, final_))) in filas.iter().zip(altos).enumerate() {
        let c = Caja { x, y: arriba, w, h };
        let raya = if i > 0 { fino } else { 0.0 };
        if let Final::Afuera(e) = f.al_final && p.encima(&en(e)) {
            fondo_de_fila(p, &c, i == 0, i + 1 == filas.len());
        }
        if i > 0 {
            p.separador(c.x, c.y, c.w);
        }
        let medio = arriba + raya + (h - raya) / 2.0;
        let ty = medio - alto / 2.0;
        let tw = w - 48.0 - final_;
        let th = p.linea(f.titulo, FUERTE, x + 16.0, ty, tw, p.a.texto);
        if !f.texto.is_empty() {
            chico(p, f.texto, x + 16.0, ty + th + 2.0, tw, if f.mal { ROJO } else { p.a.suave });
        }
        let fx = x + w - 16.0 - final_;
        match f.al_final {
            Final::Interruptor(cual) => {
                interruptor(p, d, cual, fx, medio - 11.0);
                p.zona(c, en(EnAjustes::Cambia(cual)));
            }
            Final::Boton(e, t) => boton(p, e, t, Caja { x: fx, y: medio - 16.0, w: final_, h: 32.0 }),
            Final::Afuera(e) => {
                p.icono(&["M7 17 17 7M9 7h8v8"], 2.0, &Caja { x: fx, y: medio - 8.0, w: 16.0, h: 16.0 }, p.a.texto);
                p.contorno_de_foco(en(e), &c, 14.0);
                p.zona(c, en(e));
            }
            Final::Teclas(a, t) => teclas(p, d, a, t, Caja { x: fx, y: medio - 18.0, w: final_, h: 36.0 }),
        }
        arriba += h;
    }
    total
}

/// El fondo de una fila de la placa, con las esquinas de afuera redondas.
fn fondo_de_fila(p: &Pluma, c: &Caja, primera: bool, ultima: bool) {
    let (a, b) = (if primera { 14.0 } else { 0.01 }, if ultima { 14.0 } else { 0.01 });
    let (d, f) = (c.x + c.w, c.y + c.h);
    let t = format!(
        "M{} {}H{}A{a} {a} 0 0 1 {d} {}V{}A{b} {b} 0 0 1 {} {f}H{}A{b} {b} 0 0 1 {} {}V{}A{a} {a} 0 0 1 {} {}Z",
        c.x + a, c.y, d - a, c.y + a, f - b, d - b, c.x + b, c.x, f - b, c.y + a, c.x + a, c.y
    );
    if !p.mide {
        p.d.forma(&t, 0.0, 0.0, p.a.gota_fuerte);
    }
}

pub fn ancho_boton(p: &Pluma, t: &str, margen: f32) -> f32 {
    p.ancho(t, FUERTE) + 2.0 * margen
}
/// Un botón de los que no llaman la atención.
pub fn boton(p: &mut Pluma, e: EnAjustes, t: &str, c: Caja) {
    p.fondo(&c, 11.0, p.a.gota_fuerte);
    p.texto(t, FUERTE.al(Hacia::Centro), &c, p.a.texto);
    p.contorno_de_foco(en(e), &c, 11.0);
    p.zona(c, en(e));
}
/// El que sí. Apagado se ve a medias y no se puede tocar.
pub fn boton_fuerte(p: &mut Pluma, e: EnAjustes, t: &str, c: Caja, apagado: bool) {
    if p.mide {
        return;
    }
    let (d, encima) = (p.d, p.encima(&en(e)));
    d.con_opacidad(if apagado { 0.5 } else { 1.0 }, || {
        p.lleno(&c, 11.0, encima);
        p.texto(t, FUERTE.al(Hacia::Centro), &c, p.sobre_acento);
    });
    if !apagado {
        p.contorno_de_foco(en(e), &c, 11.0);
        p.zona(c, en(e));
    }
}

/// Donde se escribe algo, de 38 px de alto.
pub fn caja_de_texto(p: &mut Pluma, e: &Escrito, margen: f32, c: Caja) {
    let (fino, q) = (p.fino(), p.calza(&c));
    p.fondo(&q, 11.0, p.a.gota);
    if !p.mide {
        let borde = if e.foco { p.a.acento } else { p.a.borde };
        p.d.canto(&q, 11.0, fino, &[(0.0, borde), (1.0, borde)]);
    }
    p.zona(c, Toca::Cuadro(e.cual));
    p.escrito(e, Caja { x: c.x + margen + fino, w: c.w - 2.0 * (margen + fino), ..c });
}

const TECLA: Letra = Letra::nueva(12, 600);
const PIDE: &str = "Presiona las teclas…";

fn anchos_de_teclas(p: &Pluma, t: &str) -> Vec<f32> {
    crate::modelos::ajustes::partes_de_atajo(t).iter().map(|k| p.ancho(k, TECLA).max(14.0) + 16.0 + 2.0 * p.fino()).collect()
}
fn ancho_teclas(p: &Pluma, d: &Datos, a: Atajo, t: &str) -> f32 {
    let dentro = if d.grabando == Some(a) {
        p.ancho(PIDE, CHICA) + 12.0
    } else {
        let w = anchos_de_teclas(p, t);
        w.iter().sum::<f32>() + 4.0 * w.len().saturating_sub(1) as f32
    };
    (dentro + 16.0 + 2.0 * p.fino()).max(112.0)
}
fn teclas(p: &mut Pluma, d: &Datos, a: Atajo, t: &str, c: Caja) {
    let (toca, fino) = (en(EnAjustes::Teclas(a)), p.fino());
    let graba = d.grabando == Some(a);
    if p.encima(&toca) {
        p.fondo(&c, 10.0, p.a.gota_fuerte);
    }
    if graba {
        p.texto(PIDE, CHICA.al(Hacia::Centro), &c, p.a.texto);
        if !p.mide {
            p.d.canto(&p.calza(&c), 10.0, fino, &[(0.0, p.a.acento), (1.0, p.a.acento)]);
        }
    } else if t.is_empty() {
        p.texto("Sin atajo", CHICA.al(Hacia::Derecha), &Caja { w: c.w - 8.0 - fino, ..c }, p.a.suave);
    } else {
        let (anchos, h) = (anchos_de_teclas(p, t), p.alto(TECLA) + 8.0 + 2.0 * fino);
        let mut x = c.x + c.w - 8.0 - fino - anchos.iter().sum::<f32>() - 4.0 * (anchos.len() - 1) as f32;
        for (k, w) in crate::modelos::ajustes::partes_de_atajo(t).iter().zip(anchos) {
            let q = p.calza(&Caja { x, y: c.y + (c.h - h) / 2.0, w, h });
            p.fondo(&q, 7.0, p.a.panel);
            if !p.mide {
                p.d.canto(&q, 7.0, fino, &[(0.0, p.a.borde), (1.0, p.a.borde)]);
            }
            p.texto(k, TECLA.al(Hacia::Centro), &q, p.a.texto);
            x += w + 4.0;
        }
    }
    if !graba {
        p.contorno_de_foco(toca, &c, 10.0);
    }
    p.zona(c, toca);
}
