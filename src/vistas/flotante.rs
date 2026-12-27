//! Lo que flota encima de la barra: menú de una app, detalle del límite y apagado.
use super::barra::via;
use super::lienzo::{Dibujante, Hacia, Letra};
use super::paleta::Paleta;
use crate::modelos::config::Color;
use crate::modelos::limite::{Limite, renueva};
use crate::modelos::medidas::Caja;
use crate::modelos::plano::Parte;

const OPCION: Letra = Letra::nueva(13, 500);
const NOTA: Letra = Letra::nueva(12, 500).larga();

#[derive(Clone, Debug, PartialEq)]
pub enum Renglon {
    Opcion { texto: String, fuerte: bool, apagada: bool },
    Raya,
}

pub enum Vista<'a> {
    /// Menú de clic derecho.
    App(&'a [Renglon]),
    Limite(&'a Limite, i64),
    Energia(&'a [&'a str]),
    /// Pregunta y nombre del botón.
    Confirmar(&'a str, &'a str),
}

const AVISO: &str = "Guarda tu trabajo antes de seguir.";

/// Dibuja (o solo mide) lo flotante con su borde de abajo en `piso`. Devuelve su caja y
/// la de cada opción.
pub struct Medido {
    pub caja: Caja,
    pub opciones: Vec<Caja>,
}

impl Medido {
    pub fn en(&self, x: f32, y: f32) -> Option<Parte> {
        self.opciones.iter().position(|c| c.tiene(x, y)).map(Parte::Opcion).or(self.caja.tiene(x, y).then_some(Parte::Fondo))
    }
}

/// centro: el del botón que lo abrió. entre: hasta dónde puede correrse a los lados.
pub fn medir(d: &Dibujante, v: &Vista, centro: f32, entre: (f32, f32), piso: f32) -> Medido {
    let (w, h) = match v {
        Vista::App(r) => (240.0, 14.0 + r.iter().map(alto).sum::<f32>()),
        Vista::Limite(l, ahora) => (340.0, 82.0 + 57.0 * cuantos(l) as f32 + d.medir(&l.nota(*ahora).0, NOTA, 306.0).1.round() - 16.0 + 6.0),
        Vista::Energia(o) => (164.0, 14.0 + 36.0 * o.len() as f32),
        Vista::Confirmar(..) => (224.0, 28.0 + 2.0 + 19.0 + 4.0 + d.medir(AVISO, NOTA, 194.0).1.round() + 14.0 + 36.0),
    };
    let x = (centro - w / 2.0).clamp(entre.0, (entre.1 - w).max(entre.0));
    let caja = Caja { x, y: piso - h, w, h };
    let mut opciones = Vec::new();
    match v {
        Vista::App(r) => {
            let mut y = caja.y + 7.0;
            for r in *r {
                if matches!(r, Renglon::Opcion { .. }) {
                    opciones.push(Caja { x: x + 7.0, y, w: 226.0, h: 34.0 });
                }
                y += alto(r);
            }
        }
        Vista::Energia(o) => opciones.extend((0..o.len()).map(|i| Caja { x: x + 7.0, y: caja.y + 7.0 + 36.0 * i as f32, w: 150.0, h: 36.0 })),
        Vista::Confirmar(..) => opciones.extend([0.0, 101.0].map(|dx| Caja { x: x + 15.0 + dx, y: caja.y + h - 51.0, w: 93.0, h: 36.0 })),
        Vista::Limite(..) => {}
    }
    Medido { caja, opciones }
}

fn alto(r: &Renglon) -> f32 {
    if *r == Renglon::Raya { 11.0 } else { 34.0 }
}
fn cuantos(l: &Limite) -> usize {
    l.sesion.is_some() as usize + l.semana.is_some() as usize
}

pub fn dibujar(d: &Dibujante, a: &Paleta, v: &Vista, m: &Medido, sobre: Option<Parte>) {
    let c = &m.caja;
    let encima = |i: usize| sobre == Some(Parte::Opcion(i));
    match v {
        Vista::App(renglones) => {
            a.tarjeta(d, c, 16.0, a.panel);
            let (mut y, mut i) = (c.y + 7.0, 0);
            for r in *renglones {
                match r {
                    Renglon::Raya => d.redondeado(&Caja { x: c.x + 17.0, y: y + 5.0, w: c.w - 34.0, h: 1.0 }, 0.0, a.borde),
                    Renglon::Opcion { texto, fuerte, apagada } => {
                        let o = &m.opciones[i];
                        if encima(i) {
                            d.redondeado(o, 10.0, a.gota_fuerte);
                        }
                        let letra = if *fuerte { Letra::nueva(13, 600) } else { OPCION };
                        d.texto(texto, letra, &Caja { x: o.x + 12.0, w: o.w - 24.0, ..*o }, if *apagada { a.suave } else { a.texto });
                        i += 1;
                    }
                }
                y += alto(r);
            }
        }
        Vista::Energia(nombres) => {
            a.tarjeta(d, c, 14.0, a.panel);
            for (i, (o, n)) in m.opciones.iter().zip(*nombres).enumerate() {
                if encima(i) {
                    d.redondeado(o, 9.0, a.gota_fuerte);
                }
                d.texto(n, OPCION, &Caja { x: o.x + 12.0, w: o.w - 24.0, ..*o }, a.texto);
            }
        }
        Vista::Confirmar(pregunta, si) => {
            a.tarjeta(d, c, 14.0, a.panel);
            d.texto(pregunta, Letra::nueva(14, 700), &Caja { x: c.x + 15.0, y: c.y + 15.0, w: 200.0, h: 19.0 }, a.texto);
            let y = c.y + 38.0;
            d.texto(AVISO, Letra::nueva(12, 400).larga(), &Caja { x: c.x + 15.0, y, w: 194.0, h: m.opciones[0].y - 14.0 - y }, a.suave);
            let centro = OPCION.al(Hacia::Centro);
            d.redondeado(&m.opciones[0], 9.0, if encima(0) { a.gota_fuerte } else { a.gota });
            d.texto("Cancelar", centro, &m.opciones[0], a.texto);
            d.redondeado(&m.opciones[1], 9.0, if encima(1) { a.acento_fuerte } else { a.acento });
            d.texto(si, Letra::nueva(13, 600).al(Hacia::Centro), &m.opciones[1], Color::TINTA);
        }
        Vista::Limite(l, ahora) => detalle(d, a, l, *ahora, c),
    }
}

fn detalle(d: &Dibujante, a: &Paleta, l: &Limite, ahora: i64, c: &Caja) {
    a.tarjeta(d, c, 22.0, a.panel);
    let (x, w) = (c.x + 17.0, c.w - 34.0);
    let mut y = c.y + 17.0;
    a.flor(d, &Caja { x, y, w: 22.0, h: 22.0 });
    d.texto("Límite de Claude", Letra::nueva(15, 700), &Caja { x: x + 32.0, y, w: 200.0, h: 22.0 }, a.texto);
    let leido = match ahora - l.leido {
        ..1 => "Recién".to_string(),
        m @ 1..60 => format!("Hace {m} min"),
        m => format!("Hace {} h", m / 60),
    };
    d.texto(&leido, Letra::nueva(11, 600).al(Hacia::Derecha), &Caja { x, y, w, h: 22.0 }, a.suave);
    y += 34.0;
    for (nombre, u) in [("Sesión", l.sesion), ("Semana", l.semana)] {
        let Some(u) = u else { continue };
        d.redondeado(&Caja { x, y, w, h: 49.0 }, 13.0, a.gota);
        let fila = Caja { x: x + 12.0, y: y + 10.0, w: w - 24.0, h: 17.0 };
        let numero = format!("{} %", u.usado);
        let fuerte = Letra::nueva(13, 900).al(Hacia::Derecha);
        d.texto(nombre, Letra::nueva(13, 600), &fila, a.texto);
        d.texto(&numero, fuerte, &fila, a.texto);
        let largo = d.medir(&numero, fuerte, 100.0).0;
        d.texto(&renueva(u.renueva, ahora), Letra::nueva(12, 500).al(Hacia::Derecha), &Caja { w: fila.w - largo - 7.0, ..fila }, a.suave);
        via(d, a, u.usado, &Caja { x: fila.x, y: y + 34.0, w: fila.w, h: 5.0 });
        y += 57.0;
    }
    let (texto, ojo) = l.nota(ahora);
    let (letra, color) = if ojo { (Letra::nueva(12, 600).larga(), a.texto) } else { (NOTA, a.suave) };
    y += 4.0;
    d.texto(&texto, letra, &Caja { x, y, w, h: c.y + c.h - 17.0 - y }, color);
}
