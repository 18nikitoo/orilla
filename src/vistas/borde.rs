//! Lo que se ve en volumen y brillo: número, pista e ícono.
use super::lienzo::Dibujante;
use crate::modelos::config::Color;
use crate::modelos::paisaje::Ambiente;
use crate::modelos::medidas::{Caja, Lado, RADIO_PISTA, partes};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo {
    Volumen,
    Brillo,
}

pub struct Aspecto {
    pub lado: Lado,
    pub tipo: Tipo,
    /// Altura del relleno, de 0 a 100. Puede ir en camino al valor.
    pub nivel: f32,
    pub valor: i32,
    pub silencio: bool,
    pub sobre_boton: bool,
    pub oscuro: bool,
    pub con_vidrio: bool,
    pub acento: Color,
}

const PARLANTE: &str = "M4 9v6h4l5 4V5L8 9z";
const ONDA: &str = "M16.5 8.5a5 5 0 0 1 0 7";
const ONDA_GRANDE: &str = "M19.5 5.5a9 9 0 0 1 0 13";
const CRUZ: &str = "m16 9 5 6M21 9l-5 6";
const SOL: &str = "M8 12a4 4 0 1 0 8 0a4 4 0 1 0 -8 0";
const RAYOS: &str = "M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4";

/// Fondo de la pieza cuando el vidrio está apagado o no se pudo leer la pantalla.
pub fn panel(a: Ambiente) -> Color {
    a.tenir(if a.oscuro { Color::rgb(0x1E1D1B).con(0.94) } else { Color::rgb(0xFAF9F5).con(0.95) })
}

pub fn dibujar(d: &Dibujante, a: &Aspecto, ancho: f32) {
    let p = partes(a.lado, ancho);
    let texto = if a.oscuro { Color::rgb(0xF4F3EE) } else { Color::TINTA };
    let (gota, gota_fuerte) = match (a.con_vidrio, a.oscuro) {
        (true, true) => (Color::BLANCO.con(0.10), Color::BLANCO.con(0.10)),
        (true, false) => (Color::BLANCO.con(0.42), Color::BLANCO.con(0.42)),
        (false, true) => (texto.con(0.07), texto.con(0.07)),
        (false, false) => (texto.con(0.05), texto.con(0.05)),
    };
    let callado = a.tipo == Tipo::Volumen && a.silencio;

    let numero = if callado { "Mudo".to_string() } else { format!("{}%", a.valor) };
    d.numero(&numero, &p.numero, texto);

    d.redondeado(&p.pista, RADIO_PISTA, gota);
    if a.con_vidrio {
        let (arriba, vuelta) = if a.oscuro { (Color::BLANCO.con(0.16), Color::BLANCO.con(0.10)) } else { (Color::BLANCO.con(0.9), Color::TINTA.con(0.10)) };
        d.canto(&p.pista, RADIO_PISTA, 0.5, &[(0.0, vuelta), (1.0, vuelta)]);
        d.canto(&p.pista, RADIO_PISTA, 1.0, &[(0.0, arriba), (RADIO_PISTA * 0.7 / p.pista.h, arriba.con(0.0))]);
    }
    d.con_opacidad(if callado { 0.5 } else { 1.0 }, || relleno(d, a, &p.pista, callado));

    if a.sobre_boton && a.tipo == Tipo::Volumen {
        d.redondeado(&p.boton, 18.0, gota_fuerte);
    }
    let partes_icono: &[&str] = match a.tipo {
        Tipo::Brillo => &[SOL, RAYOS],
        Tipo::Volumen if callado || a.valor == 0 => &[PARLANTE, CRUZ],
        Tipo::Volumen if a.valor < 50 => &[PARLANTE, ONDA],
        Tipo::Volumen => &[PARLANTE, ONDA, ONDA_GRANDE],
    };
    d.icono(partes_icono, &p.boton.crecida(-9.0), texto);
}

fn relleno(d: &Dibujante, a: &Aspecto, pista: &Caja, callado: bool) {
    let alto = pista.h * a.nivel / 100.0;
    if alto < 0.1 {
        return;
    }
    let suave = match (a.con_vidrio, a.oscuro) {
        (true, true) => Color::rgb(0xD2CEC5),
        (true, false) => Color::rgb(0x4A4843),
        (false, true) => Color::rgb(0xC2BEB5),
        (false, false) => Color::rgb(0x57554F),
    };
    let color = if callado { suave } else { a.acento };
    let lleno = Caja { y: pista.y + pista.h - alto, h: alto, ..*pista };
    d.recortado(&lleno, || {
        d.redondeado(pista, RADIO_PISTA, color);
        if a.con_vidrio {
            // El degradado mide lo que mide el relleno, pero respeta las esquinas de la pista.
            let desde = (pista.h - alto) / pista.h;
            let brillo = Color::BLANCO.con(0.28);
            d.degradado(pista, RADIO_PISTA, &[(desde, brillo), (desde + 0.55 * alto / pista.h, brillo.con(0.0))]);
            d.recortado(&Caja { h: 1.0, ..lleno }, || d.redondeado(pista, RADIO_PISTA, Color::BLANCO.con(0.45)));
        }
    });
    d.recortado(pista, || d.redondeado(&Caja { x: pista.x + 10.0, y: lleno.y + 6.0, w: 12.0, h: 3.0 }, 1.5, Color::TINTA.con(0.35)));
}
