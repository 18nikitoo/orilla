//! Colores de una carátula para teñir el fondo de Música. Salen siempre lo bastante
//! oscuros para que el texto blanco se lea encima.
use super::config::Color;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tonos {
    pub uno: Color,
    pub dos: Color,
    pub hondo: Color,
    pub claro: Color,
}

/// Sin carátula: terracota.
pub const DE_SIEMPRE: Tonos = Tonos { uno: Color::rgb(0x8F4227), dos: Color::rgb(0x6B3A56), hondo: Color::rgb(0x33180F), claro: Color::rgb(0xE8A58C) };

type Hsl = (f32, f32, f32);

fn a_hsl([r, g, b]: [f32; 3]) -> Hsl {
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (d, l) = (max - min, (max + min) / 2.0);
    if d == 0.0 {
        return (0.0, 0.0, l);
    }
    let h = if max == r { ((g - b) / d + 6.0) % 6.0 } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    (h * 60.0, d / (1.0 - (2.0 * l - 1.0).abs()), l)
}

fn a_rgb((h, s, l): Hsl) -> Color {
    let f = |n: f32| {
        let k = (n + h / 30.0) % 12.0;
        l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    Color { r: f(0.0), g: f(8.0), b: f(4.0), a: 1.0 }
}

fn luz(c: Color) -> f32 {
    let f = |c: f32| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
}

/// Baja el color hasta que el blanco encima tenga contraste de 5 a 1 o más.
fn oscurecer((h, s, mut l): Hsl, tope: f32) -> Color {
    while l > 0.05 && luz(a_rgb((h, s, l))) > tope {
        l -= 0.01;
    }
    a_rgb((h, s, l))
}

/// puntos: rojo, verde y azul de 0 a 1, de la carátula achicada.
pub fn de_imagen(puntos: &[[f32; 3]]) -> Tonos {
    // Doce familias de color; pesan más los colores vivos que los apagados.
    let mut familias = [[0f32; 5]; 12]; // peso, s, l, x, y
    let mut gris = 0;
    for p in puntos {
        let (h, s, l) = a_hsl(*p);
        let peso = s * (1.0 - (2.0 * l - 1.0).abs());
        if peso < 0.12 {
            gris += 1;
            continue;
        }
        let a = h.to_radians();
        for (suma, v) in familias[(h / 30.0) as usize % 12].iter_mut().zip([1.0, s, l, a.cos(), a.sin()]) {
            *suma += v * peso;
        }
    }
    familias.sort_by(|a, b| b[0].total_cmp(&a[0]));
    let color = |f: &[f32; 5]| (f[4].atan2(f[3]).to_degrees().rem_euclid(360.0), (f[1] / f[0]).min(0.9), (f[2] / f[0]).max(0.42));
    // Portada en blanco y negro: grises tibios.
    let uno = if familias[0][0] > 0.0 && (gris as f32) < puntos.len() as f32 * 0.985 { color(&familias[0]) } else { (30.0, 0.06, 0.42) };
    let dos = if familias[1][0] > familias[0][0] * 0.12 { color(&familias[1]) } else { ((uno.0 + 25.0) % 360.0, uno.1, uno.2 * 0.8) };
    Tonos {
        uno: oscurecer(uno, 0.16),
        dos: oscurecer(dos, 0.16),
        hondo: oscurecer((uno.0, uno.1 * 0.8, 0.2), 0.03),
        claro: a_rgb((uno.0, uno.1.max(0.1), 0.68)),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_blanco_siempre_se_lee() {
        for p in [[1.0, 1.0, 0.0], [0.0, 1.0, 1.0], [1.0, 0.0, 0.0], [0.5, 0.5, 0.5], [1.0, 1.0, 1.0], [0.0, 0.0, 0.0]] {
            let t = de_imagen(&[p; 64]);
            assert!(luz(t.uno) <= 0.165 && luz(t.dos) <= 0.165 && luz(t.hondo) <= 0.035, "{p:?} {t:?}");
        }
    }

    #[test]
    fn conserva_la_familia_de_color() {
        let t = de_imagen(&[[0.9, 0.2, 0.1]; 64]);
        assert!(t.uno.r > t.uno.g * 2.0 && t.uno.r > t.uno.b * 2.0);
    }
}
