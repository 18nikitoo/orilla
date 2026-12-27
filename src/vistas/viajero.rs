//! La hora de camino: el texto de la isla se va mientras llega el de la barra.
use super::barra::{Hora, pila, reloj};
use super::borde::panel;
use super::isla::CHICA_W;
use super::lienzo::{Dibujante, Hacia, Letra};
use super::paleta::Paleta;
use crate::modelos::medidas::Caja;

pub const ALTO: f32 = 48.0;

pub struct Vuelo<'a> {
    pub caja: Caja,
    pub arriba: f32,
    pub abajo: f32,
    /// De 0 a 1.
    pub t: f32,
    pub baja: bool,
    pub hora: &'a Hora,
}

fn entre(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

pub fn dibujar(d: &Dibujante, a: &Paleta, oscuro: bool, v: &Vuelo) {
    let Caja { x, y, w, h } = v.caja;
    let (r, s) = (v.arriba.max(0.01), v.abajo.min(h / 2.0));
    let silueta = format!("M{} {y}H{}A{r} {r} 0 0 1 {} {}V{}A{s} {s} 0 0 1 {} {}H{}A{s} {s} 0 0 1 {x} {}V{}A{r} {r} 0 0 1 {} {y}Z", x + r, x + w - r, x + w, y + r, y + h - s, x + w - s, y + h, x + s, y + h - s, y + r, x + r);
    d.forma(&silueta, 0.0, 0.0, panel(oscuro));
    let (se_va, llega) = (1.0 - entre(v.t, 0.2, 0.45), entre(v.t, 0.4, 0.7));
    let (de_isla, de_barra) = if v.baja { (se_va, llega) } else { (llega, se_va) };
    // Fecha y batería se van antes de que la píldora se achique y las corte.
    let orillas = 1.0 - entre(if v.baja { v.t } else { 1.0 - v.t }, 0.0, 0.12);
    let medio = Caja { x: x + (w - CHICA_W) / 2.0, y: y + (h - 36.0) / 2.0, w: CHICA_W, h: 36.0 };
    d.recortado(&v.caja, || {
        if de_isla > 0.0 {
            d.con_opacidad(de_isla, || {
                d.texto(&v.hora.hora, Letra::nueva(15, 700).cifras().al(Hacia::Centro), &Caja { x: medio.x + 1.0, ..medio }, a.texto);
                if orillas > 0.0 {
                    d.con_opacidad(orillas, || islotes(d, a, v.hora, &medio));
                }
            });
        }
        if de_barra > 0.0 {
            d.con_opacidad(de_barra, || reloj(d, a, v.hora, &Caja { x: x + (w - super::barra::ancho_reloj(d, v.hora)) / 2.0, ..v.caja }));
        }
    });
}

fn islotes(d: &Dibujante, a: &Paleta, h: &Hora, c: &Caja) {
    let l = Letra::nueva(12, 600).cifras();
    d.texto(&h.fecha, l, &Caja { x: c.x + 16.0, w: 90.0, ..*c }, a.suave);
    if let Some((carga, enchufada)) = h.bateria {
        let t = format!("{carga}%");
        let (der, w) = (c.x + c.w - 14.0, d.medir(&t, l, 200.0).0);
        d.texto(&t, l.al(Hacia::Derecha), &Caja { x: der - w - 4.0, w: w + 4.0, ..*c }, a.suave);
        pila(d, a, der - w - 32.0, c.y + c.h / 2.0 - 7.0, carga, enchufada);
    }
}
