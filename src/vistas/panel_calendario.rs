//! El calendario grande: el mes a la izquierda y lo del día elegido a la derecha.
use super::lienzo::{Hacia, Letra};
use super::panel::{Datos, MAS, ancho_enlace, aviso, casilla, en, enlace, letra_tarea, titulo};
use super::pluma::{CHICA, CHICA_FUERTE, FUERTE, Pluma};
use crate::modelos::calendario::{self, MESES, civil, dia_semana, hora, primero};
use crate::modelos::config::Color;
use crate::modelos::isla::{Cuadro, Lista, Toca};
use crate::modelos::limite::{DIA, DIAS};
use crate::modelos::medidas::Caja;
use crate::modelos::paneles::{EnPanel, Ficha};
use crate::modelos::pendientes::{cuantas, del_dia};

pub const ANCHO: f32 = 900.0;
pub const ALTO: f32 = 14.0 + 32.0 + 8.0 + 15.0 + 6.0 + GRILLA + 18.0;
const GRILLA: f32 = 284.0;
const PUNTOS: usize = 4;
const LINEA: f32 = 17.55;
const ANTES: &str = "M15.43 4.29L7.71 12L15.43 19.71";
const SIGUE: &str = "M8.57 4.29L16.29 12L8.57 19.71";

#[derive(Clone, Copy, PartialEq)]
enum Punto {
    Tarea,
    Claude,
    Hecha,
}

fn verde(p: &Pluma) -> Color {
    Color::rgb(if p.a.oscuro { 0xA5C4A2 } else { 0x5F8A5B })
}

pub fn dibujar(p: &mut Pluma, x: &Datos, c: &Caja) {
    mes(p, x, c.x + 18.0, c.y + 14.0, 554.0);
    let fino = p.fino();
    p.fondo(&Caja { x: c.x + 590.0, y: c.y, w: fino, h: c.h }, 0.0, p.a.borde);
    agenda(p, x, &Caja { x: c.x + 606.0 + fino, y: c.y + 14.0, w: 286.0 - fino, h: c.h - 32.0 });
    let Some(a) = x.arrastre else { return };
    let Some(t) = x.tareas.get(a.tarea) else { return };
    let w = p.ancho(&t.texto, FUERTE).min(220.0) + 24.0;
    let f = Caja { x: a.x - w / 2.0, y: a.y - 16.5, w, h: 33.0 };
    p.fondo(&f, 12.0, p.a.acento);
    p.texto(&t.texto, FUERTE, &Caja { x: f.x + 12.0, w: w - 23.0, ..f }, p.sobre_acento);
}

// --- Mes ---

/// Etiqueta de 24 px. Devuelve su ancho; x es su orilla derecha.
fn etiqueta(p: &Pluma, texto: &str, x: f32, y: f32, encima: bool, color: Color) -> Caja {
    let w = p.ancho(texto, CHICA_FUERTE) + 20.0;
    let c = Caja { x: x - w, y, w, h: 24.0 };
    p.fondo(&c, 10.0, if encima { p.a.gota_fuerte } else { p.a.gota });
    p.texto(texto, CHICA_FUERTE.al(Hacia::Centro), &c, color);
    c
}

fn mes(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) {
    let hoy = x.ahora.div_euclid(DIA);
    let (a, m) = x.mes;
    titulo(p, &calendario::titulo(a, m), &Caja { x: izq, y, w: 320.0, h: 32.0 });
    for (d, trazo, corre) in [(-1, ANTES, 66.0), (1, SIGUE, 30.0)] {
        let suave = p.a.suave;
        p.boton_icono(en(EnPanel::Mes(d)), Caja { x: izq + w - corre, y: y + 1.0, w: 30.0, h: 30.0 }, 15.0, &[trazo], 14.0, 3.43, suave);
    }
    let (ha, hm, _) = civil(hoy);
    if (x.elegido, x.mes) != (hoy, (ha, hm)) {
        let t = en(EnPanel::IrAHoy);
        let c = etiqueta(p, "Hoy", izq + w - 72.0, y + 4.0, p.encima(&t), p.a.texto);
        p.zona(c, t);
    }
    let paso = (w + 4.0) / 7.0;
    for (i, n) in ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"].into_iter().enumerate() {
        p.linea(n, Letra::nueva(11, 600).al(Hacia::Centro), izq + i as f32 * paso, y + 40.0, paso - 4.0, p.a.suave);
    }
    let uno = primero(a, m);
    let huecos = (dia_semana(uno) as i64 + 6) % 7;
    let total = primero(a, m + 1) - uno;
    let filas = (huecos + total + 6) / 7;
    let alto = (GRILLA + 4.0) / filas as f32;
    for n in 0..total {
        let lugar = n + huecos;
        let c = Caja { x: izq + (lugar % 7) as f32 * paso, y: y + 61.0 + (lugar / 7) as f32 * alto, w: paso - 4.0, h: alto - 4.0 };
        dia(p, x, uno + n, n + 1, hoy, &c);
    }
}

fn dia(p: &mut Pluma, x: &Datos, d: i64, n: i64, hoy: i64, c: &Caja) {
    let t = en(EnPanel::Dia(d));
    let recibe = x.arrastre.is_some_and(|a| a.hacia == Some(d));
    let (es_hoy, encima) = (d == hoy, recibe || (x.arrastre.is_none() && p.encima(&t)));
    let fondo = match (es_hoy, encima) {
        (true, _) => if recibe { p.a.acento_fuerte } else { p.a.acento },
        (_, true) => p.a.gota_fuerte,
        _ => p.a.gota,
    };
    p.fondo(c, 12.0, fondo);
    if !es_hoy && (recibe || d == x.elegido) {
        let q = p.calza(c);
        p.d.canto(&q, 12.0, 2.0, &[(0.0, p.a.acento), (1.0, p.a.acento)]);
    }
    let color = if es_hoy { p.sobre_acento } else if d < hoy { p.a.suave } else { p.a.texto };
    p.texto(&n.to_string(), Letra::nueva(13, if es_hoy { 700 } else { 600 }), &Caja { x: c.x + 10.0, y: c.y + 6.0, w: 40.0, h: 15.6 }, color);
    p.zona(*c, t);
    let [_, faltan, hechas] = del_dia(&x.tareas, d, -1);
    let renuevan = x.renuevan.iter().filter(|r| r.0.div_euclid(DIA) == d).count();
    let puntos: Vec<Punto> = [(Punto::Tarea, faltan.len()), (Punto::Claude, renuevan), (Punto::Hecha, hechas.len())].into_iter().flat_map(|(q, n)| std::iter::repeat_n(q, n)).collect();
    let (mut px, py) = (c.x + 10.0, c.y + c.h - 13.0);
    for q in puntos.iter().take(PUNTOS) {
        let b = Caja { x: px, y: py, w: 6.0, h: 6.0 };
        match q {
            Punto::Hecha => {
                let color = if es_hoy { p.sobre_acento } else { p.a.suave };
                p.d.canto(&b, 3.0, 1.5, &[(0.0, color), (1.0, color)]);
            }
            _ if es_hoy => p.d.redondeado(&b, 3.0, p.sobre_acento),
            Punto::Tarea => p.d.redondeado(&b, 3.0, p.a.acento),
            Punto::Claude => p.d.redondeado(&b, 3.0, verde(p)),
        }
        px += 9.0;
    }
    if puntos.len() > PUNTOS {
        p.texto(&format!("+{}", puntos.len() - PUNTOS), Letra::nueva(10, if es_hoy { 700 } else { 600 }), &Caja { x: px, y: py - 5.0, w: 30.0, h: 16.0 }, color);
    }
}

// --- Lo del día ---

pub fn nombre_dia(d: i64, hoy: i64) -> String {
    let t = if (d - hoy).abs() <= 1 {
        calendario::dia(d * DIA, hoy * DIA)
    } else {
        let (_, m, n) = civil(d);
        format!("{} {n} de {}", DIAS[dia_semana(d)], MESES[m as usize - 1])
    };
    let mut l = t.chars();
    l.next().map_or(String::new(), |a| a.to_uppercase().chain(l).collect())
}

fn agenda(p: &mut Pluma, x: &Datos, c: &Caja) {
    let hoy = x.ahora.div_euclid(DIA);
    let w = c.w - 10.0;
    let g = del_dia(&x.tareas, x.elegido, hoy);
    let n = g[0].len() + g[1].len();
    p.texto(&nombre_dia(x.elegido, hoy), Letra::nueva(15, 700), &Caja { w: w - 80.0, h: 32.0, ..*c }, p.a.texto);
    if n > 0 {
        etiqueta(p, &cuantas(n), c.x + w, c.y + 4.0, false, p.a.suave);
    }
    // De abajo hacia arriba: lo que sobra es para la lista.
    let mut fin = c.y + c.h;
    if x.elegido >= hoy {
        fin -= 38.0 + 2.0 * p.fino();
        p.cuadro_de(38.0, &x.escrito(Cuadro::Tarea, "Anota algo… a las 18:00"), c.x, fin, w, Some((en(EnPanel::Agregar), &[MAS])));
        if !x.pista.is_empty() {
            fin -= 22.0;
            p.linea(&x.pista, CHICA, c.x + 12.0, fin, w - 12.0, p.a.suave);
        }
        fin -= 8.0;
    }
    let sueltas = x.tareas.iter().filter(|t| t.hecha.is_none() && t.fecha.is_none()).count();
    if sueltas > 0 {
        fin -= 24.0;
        enlace(p, EnPanel::SinFecha, &format!("{} sin fecha", cuantas(sueltas)), c.x - 6.0, fin);
        fin -= 8.0;
    }
    if x.aviso.is_some() {
        fin -= 34.0;
        aviso(p, x, &Caja { x: c.x, y: fin, w, h: 34.0 }, 12.0);
        fin -= 8.0;
    }
    let l = Caja { x: c.x, y: c.y + 40.0, w: c.w, h: fin - c.y - 40.0 };
    let barra = p.a.gota_fuerte;
    p.deslizable(Lista::Panel, l.x, l.y, l.w, l.h, x.baja, barra, &|p, y, _| lista(p, x, &g, hoy, l.x, y, c.w - 6.0));
}

enum Cosa {
    Tarea(usize),
    Claude(i64, &'static str),
}

fn lista(p: &mut Pluma, x: &Datos, g: &[Vec<usize>; 3], hoy: i64, izq: f32, y: f32, w: f32) -> f32 {
    let mut medio: Vec<(i64, Cosa)> = g[1].iter().map(|i| (x.tareas[*i].orden(), Cosa::Tarea(*i))).collect();
    medio.extend(x.renuevan.iter().filter(|r| r.0.div_euclid(DIA) == x.elegido).map(|r| (r.0, Cosa::Claude(r.0, r.1))));
    medio.sort_by_key(|c| c.0);
    let filas: Vec<Cosa> = g[0].iter().map(|i| Cosa::Tarea(*i)).chain(medio.into_iter().map(|c| c.1)).chain(g[2].iter().map(|i| Cosa::Tarea(*i))).collect();
    if filas.is_empty() {
        let l = Letra::nueva(13, 400).al(Hacia::Centro);
        return 68.0 + p.linea(if x.elegido < hoy { "Ese día no tuvo tareas" } else { "Nada para este día" }, l, izq + 10.0, y + 34.0, w - 20.0, p.a.suave);
    }
    let (mut van, fino) = (y, p.fino());
    for (i, f) in filas.iter().enumerate() {
        if i > 0 {
            p.fondo(&Caja { x: izq, y: van, w, h: fino }, 0.0, p.a.borde);
            van += fino;
        }
        van += match f {
            Cosa::Tarea(i) => tarea(p, x, *i, izq, van, w),
            Cosa::Claude(cuando, cual) => claude(p, *cuando, cual, izq, van, w),
        };
    }
    van - y
}

/// La hora y la raya de color. Devuelve dónde parte el texto.
fn al_lado(p: &Pluma, cuando: &str, tarde: bool, raya: Color, izq: f32, y: f32, h: f32) -> f32 {
    let l = Letra::nueva(12, if tarde { 700 } else { 400 }).cifras();
    p.texto(cuando, l, &Caja { x: izq, y, w: 52.0, h }, if tarde { p.acento_texto } else { p.a.suave });
    p.fondo(&Caja { x: izq + 56.0, y: y + (h - 26.0) / 2.0, w: 4.0, h: 26.0 }, 2.0, raya);
    izq + 70.0
}

fn tarea(p: &mut Pluma, x: &Datos, i: usize, izq: f32, y: f32, w: f32) -> f32 {
    let t = &x.tareas[i];
    if x.edita(t) {
        edicion(p, x, izq, y, w);
        return 44.0;
    }
    let hecha = t.hecha.is_some();
    let (l, color) = letra_tarea(p, hecha);
    let wt = w - 116.0;
    let ht = p.d.alto_parrafo(&t.texto, l, wt, LINEA, 99);
    let h = (20.0 + ht).max(44.0);
    if p.mide {
        return h;
    }
    let antes = t.dia().is_some_and(|d| d < x.elegido); // atrasada: se dice de cuándo era
    let f = t.fecha.unwrap_or(0);
    let cuando = if antes { calendario::dia(f, x.ahora) } else if t.con_hora { hora(f) } else { String::new() };
    let sale = x.arrastre.is_some_and(|a| a.tarea == i);
    let d = p.d;
    d.con_opacidad(if sale { 0.4 } else { 1.0 }, || {
        let raya = if hecha { p.a.gota_fuerte } else { p.a.acento };
        let tx = al_lado(p, &cuando, t.tarde(x.ahora), raya, izq, y, h);
        p.parrafo(&t.texto, l, tx, y + (h - ht) / 2.0, wt, LINEA, 99, color);
        if !hecha {
            p.zona(Caja { x: tx, y, w: wt, h }, en(EnPanel::Texto(i)));
        }
        casilla(p, i, hecha, Caja { x: izq + w - 36.0, y, w: 36.0, h }, (izq + w - 18.0, y + h / 2.0));
    });
    h
}

fn claude(p: &Pluma, cuando: i64, cual: &str, izq: f32, y: f32, w: f32) -> f32 {
    let (chica, linea) = (Letra::nueva(11, 500), 14.85);
    let h = (20.0 + LINEA + linea).max(44.0);
    if !p.mide {
        let tx = al_lado(p, &hora(cuando), false, verde(p), izq, y, h);
        p.parrafo("Se renueva tu límite", FUERTE, tx, y + 10.0, w - 116.0, LINEA, 2, p.a.texto);
        p.parrafo(cual, chica, tx, y + 10.0 + LINEA, w - 116.0, linea, 1, p.a.suave);
    }
    h
}

fn edicion(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) {
    if p.mide {
        return;
    }
    let quitar = ancho_enlace(p, "Eliminar");
    let c = p.calza(&Caja { x: izq, y: y + 6.0, w: w - quitar - 6.0, h: 32.0 });
    p.fondo(&c, 10.0, p.a.gota);
    p.d.canto(&c, 10.0, 1.5, &[(0.0, p.a.acento), (1.0, p.a.acento)]);
    p.zona(c, Toca::Cuadro(Cuadro::Editar));
    p.escrito(&x.escrito(Cuadro::Editar, ""), Caja { x: c.x + 11.5, w: c.w - 23.0, ..c });
    enlace(p, EnPanel::Ficha(Ficha::Eliminar), "Eliminar", izq + w - quitar, y + 10.0);
}
