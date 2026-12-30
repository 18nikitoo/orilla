//! Lo que se ve en la píldora: Inicio, buscar, apps, hora, límite de Claude y mascota.
use super::lienzo::{Dibujante, Foto, Hacia, Letra};
use super::paleta::Paleta;
use super::panel_agentes::{AMBAR, signo_en};
use crate::modelos::config::Color;
use crate::modelos::limite::{Limite, Uso};
use crate::modelos::medidas::Caja;
use crate::modelos::plano::{LIMITE_H, Parte, Plano};
use crate::servicios::imagenes::Placa;

const MARCA: &str = "M3.9 1.5A2.6 2.6 0 0 1 6.5 4.1V12.1A8.4 8.4 0 0 0 14.9 20.5H17.1A8.4 8.4 0 0 0 25.5 12.1V4.1A2.6 2.6 0 0 1 28.1 1.5Z";
pub const LUPA: &[&str] = &["M4 11a7 7 0 1 0 14 0a7 7 0 1 0 -14 0", "m20 20-3.5-3.5"];
const HORA: Letra = Letra::nueva(16, 700).cifras();
const FECHA: Letra = Letra::nueva(11, 600);
const PCT: Letra = Letra::nueva(12, 600).cifras();
const LINEA: Letra = Letra::nueva(11, 600);
const CORTA: Letra = Letra::nueva(13, 900);
const ETIQUETA: Letra = Letra::nueva(12, 600).al(Hacia::Centro);

#[derive(Clone)]
pub struct Dibujo {
    pub foto: Foto,
    pub placa: Placa,
    pub web: bool,
}

/// Cómo se ve una app en la píldora.
pub struct Cara<'a> {
    pub dibujo: Option<&'a Dibujo>,
    pub inicial: char,
    pub ventanas: usize,
    pub activa: bool,
    /// Cuánto creció el ícono (1 es normal) y cuánto subió.
    pub crece: f32,
    pub sube: f32,
    /// Tamaño del botón entero, al apretarlo o al aparecer.
    pub boton: f32,
    pub opacidad: f32,
}

#[derive(Clone, Default, PartialEq)]
pub struct Hora {
    pub hora: String,
    pub fecha: String,
    pub bateria: Option<(u32, bool)>,
}

/// Ícono en su caja, con una placa detrás si se pierde contra el fondo.
pub fn icono(d: &Dibujante, a: &Paleta, i: &Dibujo, c: &Caja, radio: f32) {
    let placa = match i.placa {
        Placa::SiOscuro if a.oscuro => Some(Color::rgb(0xFAF6EF)),
        Placa::SiClaro if !a.oscuro => Some(Color::rgb(0x262624)),
        _ => None,
    };
    match placa {
        Some(color) => {
            d.redondeado(c, radio, color);
            d.imagen(&i.foto, &c.crecida(-3.0), (radio - 3.0).max(0.0));
        }
        None => d.imagen(&i.foto, c, radio),
    }
}

pub fn inicial(d: &Dibujante, letra: char, c: &Caja, radio: f32, fondo: Color, color: Color, tam: u32) {
    d.redondeado(c, radio, fondo);
    d.texto(&letra.to_uppercase().to_string(), Letra::nueva(tam, 700).al(Hacia::Centro), c, color);
}

fn al_medio(c: &Caja, w: f32, h: f32) -> Caja {
    Caja { x: c.x + (c.w - w) / 2.0, y: c.y + (c.h - h) / 2.0, w, h }
}

/// pestaneo: alto de los ojos, de 0 a 1.
pub fn marca(d: &Dibujante, a: &Paleta, c: &Caja, pestaneo: f32) {
    let m = al_medio(c, 28.0, 28.0);
    d.transformado(28.0 / 32.0, m.x, m.y, || {
        d.redondeado(&Caja { x: 0.0, y: 0.0, w: 32.0, h: 32.0 }, 7.4, a.acento);
        d.forma(MARCA, 0.0, 0.0, Color::rgb(0xFAF6EF));
        for x in [10.5, 18.0] {
            let h = 7.0 * pestaneo;
            d.redondeado(&Caja { x, y: 11.5 - h / 2.0, w: 3.5, h }, 1.6f32.min(h / 2.0), Color::rgb(0x1E1D1B));
        }
    });
}

/// Todo menos la mascota, que se mueve a cada rato y va aparte.
pub struct Pildora<'a> {
    pub plano: &'a Plano,
    pub apps: &'a [Cara<'a>],
    pub sobre: Option<Parte>,
    pub apretado: Option<Parte>,
    pub menu: bool,
    pub detalle: bool,
    pub pestaneo: f32,
    pub hora: &'a Hora,
    /// La hora viene en camino: su lugar está vacío.
    pub sin_hora: bool,
    pub limite: Option<&'a Limite>,
    /// Cuántos trabajan solos y cuántos esperan a la persona.
    pub agentes: (usize, usize),
    pub corto: bool,
}

pub fn dibujar(d: &Dibujante, a: &Paleta, p: &Pildora) {
    let boton = |parte: Parte, c: &Caja, prendido: bool, adentro: &dyn Fn()| {
        let factor = if p.apretado == Some(parte) { 0.92 } else { 1.0 };
        d.crecido(factor, c.x + c.w / 2.0, c.y + c.h / 2.0, 0.0, || {
            if prendido || p.sobre == Some(parte) {
                d.redondeado(c, 23.0f32.min(c.w / 2.0), a.gota_fuerte);
            }
            adentro();
        });
    };
    let pl = p.plano;
    boton(Parte::Inicio, &pl.inicio, p.menu, &|| marca(d, a, &pl.inicio, p.pestaneo));
    boton(Parte::Buscar, &pl.buscar, false, &|| d.icono(LUPA, &al_medio(&pl.buscar, 22.0, 22.0), a.texto));
    boton(Parte::Mascota, &pl.mascota, false, &|| {});
    for x in &pl.seps {
        d.redondeado(&Caja { x: *x, y: pl.piso() + 15.0, w: 1.0, h: 28.0 }, 0.0, a.borde);
    }
    for (c, cara) in pl.apps.iter().zip(p.apps) {
        d.con_opacidad(cara.opacidad, || d.crecido(cara.boton, c.x + c.w / 2.0, c.y + c.h / 2.0, 0.0, || app(d, a, c, cara)));
    }
    if pl.agentes.w > 1.0 {
        d.recortado(&pl.agentes, || agentes(d, a, p.agentes, &pl.agentes, p.sobre == Some(Parte::Agentes)));
    }
    if pl.reloj.w > 1.0 {
        d.recortado(&pl.reloj, || {
            if p.sobre == Some(Parte::Reloj) {
                d.redondeado(&pl.reloj, 21.0, a.gota_fuerte);
            }
            if !p.sin_hora {
                reloj(d, a, p.hora, &pl.reloj);
            }
        });
    }
    if let Some(l) = p.limite.filter(|_| pl.limite.w > 1.0) {
        let prendido = p.detalle || p.sobre == Some(Parte::Limite);
        d.recortado(&pl.limite, || capsula(d, a, l, &pl.limite, p.corto, prendido));
    }
}

fn app(d: &Dibujante, a: &Paleta, c: &Caja, cara: &Cara) {
    let lado = 30.0f32.min(c.w); // con muchas apps, los botones se angostan
    let i = al_medio(c, lado, lado);
    d.crecido(cara.crece, i.x + lado / 2.0, i.y + lado, -cara.sube, || match cara.dibujo {
        Some(dibujo) => icono(d, a, dibujo, &i, if dibujo.web { 6.6 } else { 0.0 }),
        None => inicial(d, cara.inicial, &al_medio(c, 28.0, 28.0), 8.0, a.gota, a.texto, 14),
    });
    let medio = c.x + c.w / 2.0;
    let punto = |x: f32, w: f32, color: Color| d.redondeado(&Caja { x, y: c.y + c.h - 5.0, w, h: 3.0 }, 1.5, color);
    if cara.activa {
        punto(medio - 8.0, 16.0, a.acento);
    } else if cara.ventanas > 1 {
        punto(medio - 6.5, 5.0, a.suave);
        punto(medio + 1.5, 5.0, a.suave);
    } else if cara.ventanas == 1 {
        punto(medio - 2.5, 5.0, a.suave);
    }
}

fn textos(h: &Hora) -> String {
    h.bateria.map_or(String::new(), |b| format!("{}%", b.0))
}

pub fn ancho_reloj(d: &Dibujante, h: &Hora) -> f32 {
    let texto = d.medir(&h.hora, HORA, 400.0).0.max(d.medir(&h.fecha, FECHA, 400.0).0);
    let pila = if h.bateria.is_some() { 12.0 + 27.0 + 5.0 + d.medir(&textos(h), PCT, 200.0).0 } else { 0.0 };
    24.0 + texto + pila
}

pub fn reloj(d: &Dibujante, a: &Paleta, h: &Hora, c: &Caja) {
    let x = c.x + 12.0;
    let y = c.y + (c.h - 31.0) / 2.0;
    let ancho = d.medir(&h.hora, HORA, 400.0).0.max(d.medir(&h.fecha, FECHA, 400.0).0);
    d.texto(&h.hora, HORA, &Caja { x, y: y - 1.0, w: ancho + 2.0, h: 20.4 }, a.texto);
    d.texto(&h.fecha, FECHA, &Caja { x, y: y + 17.4, w: ancho + 2.0, h: 14.65 }, a.suave);
    let Some((carga, enchufada)) = h.bateria else { return };
    let px = x + ancho + 12.0;
    pila(d, a, px, c.y + (c.h - 14.0) / 2.0, carga, enchufada);
    d.texto(&textos(h), PCT, &Caja { x: px + 32.0, y: c.y, w: 60.0, h: c.h }, a.suave);
}

/// Batería de 27 x 14: verde según la carga, con rayo solo si está enchufada.
pub fn pila(d: &Dibujante, a: &Paleta, x: f32, y: f32, carga: u32, enchufada: bool) {
    let color = if carga <= 20 && !enchufada { Color::rgb(0xE5484D) } else { Color::rgb(0x34C759) };
    let gris = a.suave.con(0.6);
    d.transformado(1.0, x, y, || {
        d.canto(&Caja { x: 0.1, y: 0.1, w: 23.8, h: 13.8 }, 4.65, 1.3, &[(0.0, gris), (1.0, gris)]);
        d.forma("M24.7 4.8c1 .3 1.6 1.2 1.6 2.2s-.6 1.9-1.6 2.2z", 0.0, 0.0, gris);
        let w = (19.0 * carga as f32 / 100.0).max(2.0);
        d.redondeado(&Caja { x: 2.5, y: 2.5, w, h: 9.0 }, 2.5f32.min(w / 2.0), color);
        if enchufada {
            let rayo = "M13.4 1.2L7.6 7.7H11.3L10.4 12.8L16.3 6.2H12.6Z";
            d.contorno(rayo, 1.1, Color::rgb(0x1B5E2C));
            d.forma(rayo, 0.0, 0.0, Color::BLANCO);
        }
    });
}

/// Con los 4 px de cada lado. corto: con muchas apps, solo la flor y un número.
pub fn ancho_limite(d: &Dibujante, l: &Limite, corto: bool) -> f32 {
    if corto { 8.0 + 9.0 + 22.0 + 7.0 + d.medir(&por_ciento(principal(l)), CORTA, 100.0).0 + 12.0 } else { 219.0 }
}

fn principal(l: &Limite) -> Uso {
    l.sesion.or(l.semana).unwrap_or(Uso { usado: 0, renueva: None, se_acaba: None })
}
fn por_ciento(u: Uso) -> String {
    format!("{} %", u.usado)
}

fn capsula(d: &Dibujante, a: &Paleta, l: &Limite, c: &Caja, corto: bool, prendido: bool) {
    let b = Caja { x: c.x + 4.0, w: ancho_limite(d, l, corto) - 8.0, ..*c };
    d.redondeado(&b, 21.0, if prendido { a.gota_fuerte } else { a.gota });
    let x = b.x + if corto { 9.0 } else { 11.0 };
    a.flor(d, &Caja { x, y: b.y + 10.0, w: 22.0, h: 22.0 });
    if corto {
        d.texto(&por_ciento(principal(l)), CORTA, &Caja { x: x + 29.0, y: b.y, w: 60.0, h: b.h }, a.texto);
        return;
    }
    let lineas: Vec<_> = [("Sesión", l.sesion), ("Semana", l.semana)].into_iter().filter_map(|(n, u)| u.map(|u| (n, u))).collect();
    let mut y = b.y + (LIMITE_H - lineas.len() as f32 * 18.0 + 3.0) / 2.0;
    for (nombre, u) in lineas {
        let x = x + 32.0;
        d.texto(nombre, LINEA, &Caja { x, y, w: 48.0, h: 15.0 }, a.suave);
        via(d, a, u.usado, &Caja { x: x + 50.0, y: y + 5.0, w: 58.0, h: 5.0 });
        d.texto(&por_ciento(u), Letra::nueva(11, 900).al(Hacia::Derecha), &Caja { x: x + 112.0, y, w: 42.0, h: 15.0 }, a.texto);
        y += 18.0;
    }
}

const CUENTA: Letra = Letra::nueva(14, 800).cifras();
const SIGNO: f32 = 17.0;

/// Con los 4 px de cada lado.
pub fn ancho_agentes(d: &Dibujante, (trabajan, esperan): (usize, usize)) -> f32 {
    let uno = |n: usize| if n > 0 { SIGNO + 6.0 + d.medir(&n.to_string(), CUENTA, 60.0).0 } else { 0.0 };
    8.0 + 24.0 + uno(trabajan) + uno(esperan) + if trabajan > 0 && esperan > 0 { 12.0 } else { 0.0 }
}

/// Dónde gira el aro de los que trabajan. Va aparte, como la mascota: se mueve a cada rato.
pub fn lugar_aro(c: &Caja) -> Caja {
    Caja { x: c.x + 16.0, y: c.y + (c.h - SIGNO) / 2.0, w: SIGNO, h: SIGNO }
}

/// Un aro que gira por los que trabajan y un signo ámbar por los que esperan una respuesta.
fn agentes(d: &Dibujante, a: &Paleta, (trabajan, esperan): (usize, usize), c: &Caja, prendido: bool) {
    let w = ancho_agentes(d, (trabajan, esperan)) - 8.0;
    d.redondeado(&Caja { x: c.x + 4.0, w, ..*c }, 21.0, if prendido { a.gota_fuerte } else { a.gota });
    let mut s = lugar_aro(c);
    for (n, espera) in [(trabajan, false), (esperan, true)] {
        if n == 0 {
            continue;
        }
        if espera {
            signo_en(d, &s, AMBAR);
        }
        let (texto, x) = (n.to_string(), s.x + SIGNO + 6.0);
        let wt = d.medir(&texto, CUENTA, 60.0).0;
        d.texto(&texto, CUENTA, &Caja { x, y: c.y, w: wt + 2.0, h: c.h }, a.texto);
        s.x = x + wt + 12.0;
    }
}

/// Barrita de avance: se pone amarilla cuando queda poco y roja cuando no queda nada.
pub fn via(d: &Dibujante, a: &Paleta, usado: u32, c: &Caja) {
    let riel = if a.oscuro { Color::rgb(0xF4F3EE).con(0.17) } else { Color::TINTA.con(0.14) };
    d.redondeado(c, 2.5, riel);
    let color = match (usado, a.oscuro) {
        (95.., true) => Color::rgb(0xE5484D),
        (95.., false) => Color::rgb(0xCE3237),
        (80.., true) => Color::rgb(0xE8A33D),
        (80.., false) => Color::rgb(0xC47A12),
        _ => a.acento,
    };
    let w = c.w * usado as f32 / 100.0;
    if w > 0.0 {
        d.redondeado(&Caja { w, ..*c }, 2.5f32.min(w / 2.0), color);
    }
}

/// Nombre sobre el botón. baja: lo que le falta para llegar a su lugar.
pub fn etiqueta(d: &Dibujante, a: &Paleta, nombre: &str, sobre: &Caja, opacidad: f32) {
    let w = d.medir(nombre, ETIQUETA, 600.0).0 + 20.0;
    let c = Caja { x: sobre.x + sobre.w / 2.0 - w / 2.0, y: sobre.y - 16.0 - 26.0 + 4.0 * (1.0 - opacidad), w, h: 26.0 };
    d.con_opacidad(opacidad, || {
        d.redondeado(&c, 8.0, a.panel);
        d.texto(nombre, ETIQUETA, &c.crecida(1.0), a.texto);
    });
}
