//! Alt + Tab: las ventanas abiertas en tarjetas, y la elegida con el color de acento.
use super::barra::{Dibujo, icono};
use super::lienzo::{Dibujante, Foto, Hacia, Letra};
use super::pluma::{Pluma, al_medio};
use crate::modelos::config::Color;
use crate::modelos::medidas::Caja;
use crate::modelos::selector::{CABECERA, FOTO, lugar};

const CHICA: Letra = Letra::nueva(12, 600);
const HORA: Letra = Letra::nueva(15, 700).cifras();
const TITULO: Letra = Letra::nueva(13, 600);
const MARGEN: f32 = 20.0;

pub struct Tarjeta {
    pub id: isize,
    pub titulo: String,
    pub inicial: char,
    /// La app, para encontrar su ícono.
    pub app: String,
    pub dibujo: Option<Dibujo>,
    /// La miniatura, con su ancho y su alto.
    pub foto: Option<(Foto, f32, f32)>,
}

#[derive(Default)]
pub struct Datos {
    pub tarjetas: Vec<Tarjeta>,
    pub indice: usize,
    pub columnas: usize,
    /// Filas que quedaron más arriba.
    pub salta: usize,
    pub hora: String,
}

/// c: el panel. opacidad: la de todo menos la hora.
pub fn dibujar(p: &Pluma, x: &Datos, c: &Caja, sobre: Option<usize>, opacidad: f32) {
    let (d, a) = (p.d, &p.a);
    let cabeza = Caja { h: CABECERA, ..*c };
    d.recortado(c, || {
        p.texto(&x.hora, HORA.al(Hacia::Centro), &cabeza, a.texto);
        if opacidad <= 0.0 {
            return;
        }
        d.con_opacidad(opacidad, || {
            let orillas = Caja { x: c.x + MARGEN, w: c.w - 2.0 * MARGEN, ..cabeza };
            let n = x.tarjetas.len();
            p.texto(&if n == 1 { "1 ventana".into() } else { format!("{n} ventanas") }, CHICA, &orillas, a.suave);
            p.texto("Suelta Alt para abrir", CHICA.al(Hacia::Derecha), &orillas, a.suave);
            for (i, t) in x.tarjetas.iter().enumerate().skip(x.salta * x.columnas) {
                let l = lugar(i, x.columnas, x.salta, c.w);
                let l = Caja { x: c.x + l.x, y: c.y + l.y, ..l };
                if l.y >= c.y + c.h - 1.0 {
                    break;
                }
                tarjeta(p, t, &l, i == x.indice, sobre == Some(i));
            }
        });
    });
}

fn tarjeta(p: &Pluma, t: &Tarjeta, c: &Caja, elegida: bool, encima: bool) {
    let (d, a) = (p.d, &p.a);
    p.fondo(c, 16.0, if elegida { a.acento } else if encima { a.gota_fuerte } else { a.gota });
    let color = if elegida { Color::TINTA } else { a.texto };
    let vista = p.calza(&Caja { x: c.x + 8.0, y: c.y + 8.0, w: FOTO.0, h: FOTO.1 });
    d.redondeado(&vista, 10.0, a.gota);
    match &t.foto {
        Some((f, w, h)) => foto(d, f, *w, *h, &vista),
        None => cara(p, t, &al_medio(&vista, 44.0), 11.0, 24, color),
    }
    let pie = Caja { x: vista.x, y: c.y + 116.0, w: FOTO.0, h: 22.0 };
    cara(p, t, &p.calza(&Caja { y: pie.y + 1.0, w: 20.0, h: 20.0, ..pie }), 5.0, 13, color);
    p.texto(&t.titulo, TITULO, &Caja { x: pie.x + 28.0, w: pie.w - 28.0, ..pie }, color);
}

/// El ícono de la app, o su inicial.
pub fn cara(p: &Pluma, t: &Tarjeta, c: &Caja, radio: f32, letra: u32, color: Color) {
    match &t.dibujo {
        Some(i) => icono(p.d, &p.a, i, c, radio),
        None => p.texto(&t.inicial.to_uppercase().to_string(), Letra::nueva(letra, 700).al(Hacia::Centro), c, color),
    }
}

/// Casi de la misma forma: llena la tarjeta. Muy distinta: se ve entera.
fn foto(d: &Dibujante, f: &Foto, w: f32, h: f32, c: &Caja) {
    let (kx, ky) = (c.w / w, c.h / h);
    let forma = kx / ky;
    let entera = !(1.0 / 1.35..=1.0 / 0.75).contains(&forma);
    let k = if entera { kx.min(ky) } else { kx.max(ky) };
    let (w, h) = (w * k, h * k);
    let x = c.x + (c.w - w) / 2.0;
    if entera {
        d.imagen(f, &Caja { x, y: c.y + (c.h - h) / 2.0, w, h }, 0.0);
    } else {
        d.imagen_en(f, &Caja { x, y: c.y, w, h }, c, 10.0);
    }
}
