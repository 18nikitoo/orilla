//! Los aspectos de Orilla. Cada uno junta un fondo de píxeles, un color de acento y el tono
//! del vidrio, y tiene su noche y su día.
use super::config::Color;

pub struct Paisaje {
    /// Con qué nombre se guarda, y el de sus imágenes.
    pub clave: &'static str,
    pub nombre: &'static str,
    /// Dónde está la mascota.
    pub lugar: &'static str,
    pub color: &'static str,
    // De noche y de día:
    acento: [Color; 2],
    acento_texto: [Color; 2],
    tinte: [Color; 2],
}

const fn par(noche: u32, dia: u32) -> [Color; 2] {
    [Color::rgb(noche), Color::rgb(dia)]
}

pub const PAISAJES: [Paisaje; 6] = [
    Paisaje { clave: "orilla", nombre: "Orilla", lugar: "La mascota en la orilla", color: "Terracota", acento: par(0xD97757, 0xD97757), acento_texto: par(0xE8A58C, 0x9C4A2B), tinte: par(0x191816, 0xFBFAF6) },
    Paisaje { clave: "bosque", nombre: "Bosque", lugar: "La mascota en el bosque", color: "Pino", acento: par(0x8BB08A, 0x6C9A6E), acento_texto: par(0xB4D1B0, 0x3C6440), tinte: par(0x121E18, 0xF4FAF1) },
    Paisaje { clave: "aurora", nombre: "Aurora", lugar: "La mascota bajo la aurora", color: "Boreal", acento: par(0xA99CF0, 0x9385D8), acento_texto: par(0xC6BDF6, 0x5A4C9E), tinte: par(0x17142A, 0xF6F4FE) },
    Paisaje { clave: "marea", nombre: "Marea", lugar: "La mascota junto al faro", color: "Turquesa", acento: par(0x4FC3C7, 0x2E9AA3), acento_texto: par(0x92DEDF, 0x17646C), tinte: par(0x0E1E27, 0xF1FAFA) },
    Paisaje { clave: "cerezo", nombre: "Cerezo", lugar: "La mascota bajo el cerezo", color: "Rosa", acento: par(0xF09DB5, 0xD9728F), acento_texto: par(0xF7C2D0, 0x9A3D5A), tinte: par(0x24141F, 0xFFF5F6) },
    Paisaje { clave: "ciudad", nombre: "Ciudad", lugar: "La mascota en la ciudad", color: "Ámbar", acento: par(0xF0B95C, 0xC98C2B), acento_texto: par(0xF6D292, 0x7E530E), tinte: par(0x151B29, 0xF5F7FB) },
];

/// Un aspecto, de noche o de día: de qué color va cada cosa.
#[derive(Clone, Copy)]
pub struct Ambiente {
    pub oscuro: bool,
    paisaje: &'static Paisaje,
}

impl Ambiente {
    pub fn nuevo(cual: usize, oscuro: bool) -> Ambiente {
        Ambiente { oscuro, paisaje: PAISAJES.get(cual).unwrap_or(&PAISAJES[0]) }
    }
    fn de(self, par: &[Color; 2]) -> Color {
        par[if self.oscuro { 0 } else { 1 }]
    }
    /// El suyo, si la persona no eligió otro.
    pub fn acento(self) -> Color {
        self.de(&self.paisaje.acento)
    }
    /// Para escribir con él: más claro de noche, más hondo de día.
    pub fn acento_texto(self) -> Color {
        self.de(&self.paisaje.acento_texto)
    }
    /// Lo que se mezcla con lo que hay detrás del vidrio.
    pub fn tinte(self) -> Color {
        self.de(&self.paisaje.tinte)
    }
    /// Un color del aspecto de siempre, corrido hacia el de este.
    pub fn tenir(self, c: Color) -> Color {
        let (hacia, desde) = (self.tinte(), self.de(&PAISAJES[0].tinte));
        let corre = |v: f32, a: f32, b: f32| (v + (a - b)).clamp(0.0, 1.0);
        Color { r: corre(c.r, hacia.r, desde.r), g: corre(c.g, hacia.g, desde.g), b: corre(c.b, hacia.b, desde.b), a: c.a }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn contraste(a: Color, b: Color) -> f32 {
        let luz = |c: Color| [(c.r, 0.2126), (c.g, 0.7152), (c.b, 0.0722)].iter().map(|(v, k)| k * if *v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }).sum::<f32>();
        let (a, b) = (luz(a) + 0.05, luz(b) + 0.05);
        a.max(b) / a.min(b)
    }

    #[test]
    fn se_lee_en_todos() {
        for (i, p) in PAISAJES.iter().enumerate() {
            for oscuro in [true, false] {
                let t = Ambiente::nuevo(i, oscuro);
                let (sobre, con, en) = (contraste(t.acento(), Color::TINTA), contraste(t.acento_texto(), t.tinte()), contraste(t.acento(), t.tinte()));
                assert!(sobre >= 5.0 && con >= 5.0 && en >= 2.6, "{} oscuro {oscuro}: {sobre:.1} {con:.1} {en:.1}", p.clave);
            }
        }
    }

    #[test]
    fn el_de_siempre_no_cambia_nada() {
        for oscuro in [true, false] {
            let c = Color::rgb(0x262522).con(0.97);
            assert_eq!(Ambiente::nuevo(0, oscuro).tenir(c), c);
        }
        assert_eq!(Ambiente::nuevo(99, true).acento(), Color::rgb(0xD97757));
    }
}
