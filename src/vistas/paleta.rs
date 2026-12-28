//! Los colores de la barra según el tema, y las formas que se repiten.
use super::lienzo::Dibujante;
use crate::modelos::config::Color;
use crate::modelos::medidas::Caja;
use crate::modelos::paisaje::Ambiente;

#[derive(Clone, Copy)]
pub struct Paleta {
    pub ambiente: Ambiente,
    pub oscuro: bool,
    pub vidrio: bool,
    pub texto: Color,
    pub suave: Color,
    pub gota: Color,
    pub gota_fuerte: Color,
    pub borde: Color,
    /// Fondo de lo que flota encima: casi sólido, porque no tiene vidrio detrás.
    pub panel: Color,
    pub acento: Color,
    pub acento_fuerte: Color,
}

pub const FLOR: [f32; 6] = [0.0, 60.0, 120.0, 180.0, 240.0, 300.0];

impl Paleta {
    pub fn nueva(ambiente: Ambiente, vidrio: bool, acento: Color) -> Paleta {
        let oscuro = ambiente.oscuro;
        let (blanco, tinta, crema) = (Color::BLANCO, Color::TINTA, Color::rgb(0xF4F3EE));
        let texto = if oscuro { crema } else { tinta };
        let (suave, gota, gota_fuerte, borde, panel) = match (vidrio, oscuro) {
            (true, true) => (0xD2CEC5, blanco.con(0.10), blanco.con(0.18), blanco.con(0.14), Color::rgb(0x262522).con(0.97)),
            (true, false) => (0x4A4843, blanco.con(0.42), blanco.con(0.72), tinta.con(0.12), Color::rgb(0xFAF9F5).con(0.97)),
            (false, true) => (0xC2BEB5, crema.con(0.07), crema.con(0.12), crema.con(0.10), Color::rgb(0x1E1D1B).con(0.94)),
            (false, false) => (0x57554F, tinta.con(0.05), tinta.con(0.09), tinta.con(0.10), Color::rgb(0xFAF9F5).con(0.95)),
        };
        let fuertes = [(0xD97757, 0xC96442), (0xC96442, 0xA9502F), (0x8BA888, 0x6F8C6C), (0x9C8FD9, 0x7F72BF)];
        let acento_fuerte = fuertes.iter().find(|f| Color::rgb(f.0) == acento).map_or(acento.hondo(), |f| Color::rgb(f.1));
        Paleta { ambiente, oscuro, vidrio, texto, suave: Color::rgb(suave), gota, gota_fuerte, borde, panel: ambiente.tenir(panel), acento, acento_fuerte }
    }

    /// Fondo con un borde fino, como los menús que flotan.
    pub fn tarjeta(&self, d: &Dibujante, c: &Caja, radio: f32, fondo: Color) {
        d.redondeado(c, radio, fondo);
        d.canto(c, radio, 1.0, &[(0.0, self.borde), (1.0, self.borde)]);
    }

    /// Gota de vidrio encima del vidrio.
    pub fn brillo_de_gota(&self, d: &Dibujante, c: &Caja, radio: f32) {
        if self.vidrio {
            let (arriba, vuelta) = if self.oscuro { (Color::BLANCO.con(0.16), Color::BLANCO.con(0.10)) } else { (Color::BLANCO.con(0.9), Color::TINTA.con(0.10)) };
            d.canto(c, radio, 0.5, &[(0.0, vuelta), (1.0, vuelta)]);
            d.canto(c, radio, 1.0, &[(0.0, arriba), (radio * 0.7 / c.h, arriba.con(0.0))]);
        }
    }

    /// La flor de Claude: seis pétalos en una cuadrícula de 28 x 28.
    pub fn flor(&self, d: &Dibujante, c: &Caja) {
        self.flor_de(d, c, self.acento);
    }
    pub fn flor_de(&self, d: &Dibujante, c: &Caja, color: Color) {
        let mut t = String::new();
        for giro in FLOR {
            let (s, k) = giro.to_radians().sin_cos();
            // De la punta de adentro a la de afuera del pétalo, y vuelta.
            let p = |r: f32| (14.0 + r * s, 14.0 - r * k);
            let ((x0, y0), (x1, y1)) = (p(0.5), p(12.5));
            t += &format!("M{x0:.3} {y0:.3}A3.6 6 {giro} 1 1 {x1:.3} {y1:.3}A3.6 6 {giro} 1 1 {x0:.3} {y0:.3}Z");
        }
        d.transformado(c.w / 28.0, c.x, c.y, || d.forma(&t, 0.0, 0.0, color));
    }
}
