//! Lo que suena: barritas, fondo con los colores de la carátula y la página grande.
use super::isla::{Datos, Extra, Forma, NOTA};
use super::isla_controles::{deslizador, parlante, volumen};
use super::lienzo::{Dibujante, Hacia, Letra};
use super::pluma::*;
use crate::modelos::config::Color;
use crate::modelos::isla::{Toca, reloj};
use crate::modelos::medidas::Caja;

const ANTERIOR: &str = "M19 6.2v11.6a1 1 0 0 1-1.6.8L9.5 12.8V18a1 1 0 0 1-2 0V6a1 1 0 0 1 2 0v5.2l7.9-5.8a1 1 0 0 1 1.6.8z";
const SIGUIENTE: &str = "M5 6.2v11.6a1 1 0 0 0 1.6.8l7.9-5.8V18a1 1 0 0 0 2 0V6a1 1 0 0 0-2 0v5.2L6.6 5.4A1 1 0 0 0 5 6.2z";
const TOCA: &str = "M8 5.3v13.4a1 1 0 0 0 1.5.9l11-6.7a1 1 0 0 0 0-1.7l-11-6.7A1 1 0 0 0 8 5.3z";
const PAUSA: &str = "M7.4 5H8.8A1.4 1.4 0 0 1 10.2 6.4V17.6A1.4 1.4 0 0 1 8.8 19H7.4A1.4 1.4 0 0 1 6 17.6V6.4A1.4 1.4 0 0 1 7.4 5ZM15.2 5H16.6A1.4 1.4 0 0 1 18 6.4V17.6A1.4 1.4 0 0 1 16.6 19H15.2A1.4 1.4 0 0 1 13.8 17.6V6.4A1.4 1.4 0 0 1 15.2 5Z";
const AUDIFONOS: &[&str] = &["M3.5 15v-3a8.5 8.5 0 0 1 17 0v3", "M5.5 14H6A2 2 0 0 1 8 16V19A2 2 0 0 1 6 21H5.5A2 2 0 0 1 3.5 19V16A2 2 0 0 1 5.5 14Z", "M18 14H18.5A2 2 0 0 1 20.5 16V19A2 2 0 0 1 18.5 21H18A2 2 0 0 1 16 19V16A2 2 0 0 1 18 14Z"];

/// Va y vuelve entre 0 y 1, suave en las puntas.
fn vaiven(t: f32, dura: f32) -> f32 {
    let v = (t / dura).rem_euclid(2.0);
    let v = if v > 1.0 { 2.0 - v } else { v };
    v * v * (3.0 - 2.0 * v)
}

/// c: la primera barrita. t: segundos.
pub fn barritas(d: &Dibujante, c: &Caja, hueco: f32, color: Color, suena: bool, t: f32) {
    for (i, (adelanto, dura)) in [(0.2, 0.9), (0.7, 0.7), (0.4, 1.1), (0.9, 0.8), (0.1, 0.9)].into_iter().enumerate() {
        let alto = if suena { 0.25 + 0.75 * vaiven(t + adelanto, dura) } else { 0.25 } * c.h;
        let b = Caja { x: c.x + i as f32 * (c.w + hueco), y: c.y + (c.h - alto) / 2.0, w: c.w, h: alto };
        d.redondeado(&b, 2.0f32.min(c.w / 2.0), color);
    }
}

/// Tres manchas que se pasean por toda la isla.
pub fn manchas(d: &Dibujante, x: &Datos, f: &Forma) {
    let (w, h) = (f.w, f.alto());
    let izq = f.medio - w / 2.0;
    d.redondeado(&Caja { x: izq - 20.0, y: 0.0, w: w + 40.0, h }, 0.0, x.tonos.hondo);
    let entre = |a: f32, b: f32, t: f32| a + (b - a) * t;
    for (color, de, a, dura) in [(x.tonos.uno, (-130.0, -50.0, 1.0), (90.0, 50.0, 1.35), 11.0), (x.tonos.dos, (150.0, 70.0, 1.2), (-110.0, -40.0, 0.9), 14.0), (x.tonos.uno, (30.0, 90.0, 0.8), (130.0, -70.0, 1.25), 9.0)] {
        let t = vaiven(f.t_musica, dura);
        let k = entre(de.2, a.2, t);
        d.recortado(&Caja { x: izq, y: 0.0, w, h }, || d.mancha(f.medio + entre(de.0, a.0, t), h / 2.0 + entre(de.1, a.1, t), 190.0 * k, 160.0 * k, color));
    }
}

/// Aviso de página vacía.
pub fn nada(p: &mut Pluma, titulo: &str, texto: &str, izq: f32, y: f32, w: f32) -> f32 {
    let l = CHICA.al(Hacia::Centro);
    let mut h = 0.0;
    p.medir(|p| h = p.parrafo(texto, l, 0.0, 0.0, w - 32.0, 18.0, 9, p.a.suave));
    let alto = 22.0 + 19.5 + 2.0 + h + 22.0;
    p.gota(&Caja { x: izq, y, w, h: alto }, 14.0, false);
    p.texto(titulo, TITULO.al(Hacia::Centro), &Caja { x: izq, y: y + 22.0, w, h: 19.5 }, p.a.texto);
    p.parrafo(texto, l, izq + 16.0, y + 43.5, w - 32.0, 18.0, 9, p.a.suave);
    alto
}

pub fn musica(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    let Some(m) = &x.musica else {
        return y + nada(p, "No suena nada", "Pon algo en Spotify, YouTube u otra app y podrás controlarlo desde aquí.", izq, y, w);
    };
    let c = Caja { x: izq, y, w: 92.0, h: 92.0 };
    if !p.mide {
        match &x.caratula {
            Some(foto) => p.d.imagen(foto, &c, 18.0),
            None => {
                p.fondo(&c, 18.0, p.a.gota);
                p.icono(NOTA, 2.0, &al_medio(&c, 26.0), p.a.texto);
            }
        }
        barritas(p.d, &Caja { x: izq + w - 40.0, y: y + 33.0, w: 4.0, h: 26.0 }, 4.0, x.tonos.claro, m.suena, x.ms.rem_euclid(1_000_000) as f32 / 1000.0);
    }
    let (tx, tw) = (izq + 108.0, w - 108.0 - 16.0 - 40.0);
    let (l1, l2, l3) = (Letra::nueva(18, 700), Letra::nueva(14, 500), Letra::nueva(11, 600));
    let alto_artista = if m.artista.is_empty() { 0.0 } else { p.alto(l2) };
    let mut ty = y + (92.0 - p.alto(l1) - 3.0 - alto_artista - 6.0 - p.alto(l3)) / 2.0;
    ty += p.linea(if m.titulo.is_empty() { "Sin título" } else { &m.titulo }, l1, tx, ty, tw, p.a.texto) + 3.0;
    if alto_artista > 0.0 {
        p.linea(&m.artista, l2, tx, ty, tw, p.a.suave);
    }
    p.linea(&m.app, l3, tx, ty + alto_artista + 6.0, tw, p.a.suave);
    let mut y = y + 104.0;
    if m.dur > 0 {
        let (pasado, resta) = (reloj(m.pos), format!("-{}", reloj(m.dur - m.pos)));
        let (a, b) = (p.ancho(&pasado, CHICA_FUERTE.cifras()), p.ancho(&resta, CHICA_FUERTE.cifras()));
        p.texto(&pasado, CHICA_FUERTE.cifras(), &Caja { x: izq, y, w: a + 2.0, h: 18.0 }, p.a.texto);
        p.texto(&resta, CHICA_FUERTE.cifras(), &Caja { x: izq + w - b, y, w: b + 2.0, h: 18.0 }, p.a.texto);
        let pista = Caja { x: izq + a + 12.0, y, w: w - a - b - 24.0, h: 18.0 };
        deslizador(p, Toca::Avance, &pista, m.pos as f32 / m.dur as f32, 6.0, 12.0, m.ir, p.a.texto);
        y += 30.0;
    }
    let medio = izq + w / 2.0;
    let boton = |p: &mut Pluma, t: Toca, cx: f32, lado: f32, icono: f32, vivo: bool, prendido: bool, trazo: &str| {
        let c = Caja { x: cx - lado / 2.0, y: y + 29.0 - lado / 2.0, w: lado, h: lado };
        if prendido {
            p.fondo(&c, lado / 2.0, p.a.gota_fuerte);
        } else if vivo && p.encima(&t) {
            p.fondo(&c, lado / 2.0, p.a.gota);
        }
        let i = al_medio(&c, icono);
        let color = p.a.texto.con(if vivo { 1.0 } else { 0.35 });
        match t {
            _ if p.mide => {}
            Toca::Sonido => parlante(p, &i, x.volumen.1 || x.volumen.0 == 0, color),
            Toca::Donde => {
                p.icono(AUDIFONOS, 2.0, &i, color);
                p.d.transformado(icono / 24.0, i.x, i.y, || AUDIFONOS[1..].iter().for_each(|t| p.d.forma(t, 0.0, 0.0, color)));
            }
            _ => p.d.transformado(icono / 24.0, i.x, i.y, || p.d.forma(trazo, 0.0, 0.0, color)),
        }
        if vivo {
            p.zona(c, t);
        }
    };
    boton(p, Toca::Sonido, izq + 21.0, 42.0, 23.0, true, x.extra == Extra::Volumen, "");
    boton(p, Toca::Anterior, medio - 71.0, 48.0, 30.0, m.anterior, false, ANTERIOR);
    boton(p, Toca::Pausa, medio, 58.0, 42.0, m.pausa, false, if m.suena { PAUSA } else { TOCA });
    boton(p, Toca::Siguiente, medio + 71.0, 48.0, 30.0, m.siguiente, false, SIGUIENTE);
    boton(p, Toca::Donde, izq + w - 21.0, 42.0, 23.0, true, x.extra == Extra::Salidas, "");
    y += 58.0;
    match x.extra {
        Extra::Nada => {}
        Extra::Volumen => {
            volumen(p, x, izq, y + 12.0, w);
            y += 40.0;
        }
        Extra::Salidas => {
            y += 12.0;
            for (i, s) in x.salidas.iter().enumerate() {
                let c = Caja { x: izq, y, w, h: 36.0 };
                let t = Toca::Salida(i);
                p.fondo(&c, 18.0, if s.actual { p.a.acento } else if p.encima(&t) { p.a.gota_fuerte } else { p.a.gota });
                p.texto(&s.nombre, CHICA_FUERTE, &Caja { x: izq + 14.0, w: w - 28.0, ..c }, if s.actual { p.sobre_acento } else { p.a.texto });
                p.zona(c, t);
                y += 40.0;
            }
            y -= if x.salidas.is_empty() { 0.0 } else { 4.0 };
        }
    }
    y
}
