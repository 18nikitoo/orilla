//! La mascota de Orilla: figurita pixelada de 16 x 16 que se mueve a saltos de píxel.
//! Cada animación dice en qué postura está a los tantos milisegundos.
use super::lienzo::Dibujante;
use super::paleta::Paleta;
use crate::modelos::config::Color;
use crate::modelos::medidas::Caja;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estado {
    /// Respira, pestañea y se le mece la flor.
    Quieta,
    Paseando,
    Listo,
    Durmiendo,
    Trabajando,
    /// Levanta la mano: Claude necesita algo.
    Permiso,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ojos {
    Abiertos,
    Cerrados,
    Felices,
}

/// Solo se vuelve a dibujar si cambia.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Postura {
    corre: i8, // en px, no en píxeles de la figura
    cuerpo: i8,
    piernas: (i8, i8),
    brazos: (i8, i8),
    globo: bool,
    flor: (i8, i8),
    ojos: Ojos,
    zeta: Option<(f32, f32, f32)>, // opacidad y corrimiento
}

impl Postura {
    pub fn de(estado: Estado, ms: u128) -> Postura {
        let ms = ms as f32;
        let va = |dura: f32| (ms / dura).fract();
        let segunda = |dura: f32| (va(dura) >= 0.5) as i8;
        let base = Postura { corre: 0, cuerpo: 0, piernas: (0, 0), brazos: (0, 0), globo: false, flor: (0, 0), ojos: Ojos::Abiertos, zeta: None };
        match estado {
            Estado::Paseando => Postura {
                corre: [0, 2, 4, 2, 0, -2, -4, -2][(va(4800.0) * 8.0) as usize % 8],
                cuerpo: segunda(600.0),
                piernas: (-segunda(600.0), if ms < 300.0 { 0 } else { segunda(600.0) - 1 }),
                flor: (segunda(600.0) * 2 - 1, 0),
                ojos: if (0.92..0.96).contains(&va(4200.0)) { Ojos::Cerrados } else { Ojos::Abiertos },
                ..base
            },
            Estado::Quieta => Postura {
                cuerpo: segunda(2400.0),
                flor: (segunda(2400.0) * 2 - 1, 0),
                ojos: if (0.92..0.96).contains(&va(4200.0)) { Ojos::Cerrados } else { Ojos::Abiertos },
                ..base
            },
            Estado::Listo => {
                let t = va(1600.0);
                let salto = match t { 0.15..0.25 | 0.40..0.50 => -2, 0.25..0.40 => -4, _ => 0 };
                Postura { cuerpo: salto, piernas: (salto, salto), brazos: if (0.15..0.5).contains(&t) { (-3, -3) } else { (0, 0) }, ojos: Ojos::Felices, ..base }
            }
            Estado::Trabajando => Postura {
                cuerpo: segunda(500.0),
                piernas: (-segunda(500.0), segunda(500.0) - 1),
                brazos: (segunda(300.0), 1 - segunda(300.0)),
                flor: (segunda(500.0) * 2 - 1, 0),
                ..base
            },
            Estado::Permiso => Postura { cuerpo: segunda(1600.0), brazos: (0, -3 - segunda(800.0)), globo: va(1000.0) < 0.7, ..base },
            Estado::Durmiendo => {
                let t = va(2400.0);
                let paso = |desde: f32, hasta: f32| (((t - desde) / (hasta - desde) * 4.0).floor() / 4.0).clamp(0.0, 1.0);
                let zeta = if t < 0.25 {
                    let p = paso(0.0, 0.25);
                    (p, 0.0, -p)
                } else if t < 0.75 {
                    let p = paso(0.25, 0.75);
                    (1.0 - 0.4 * p, p, -1.0 - 2.0 * p)
                } else {
                    let p = paso(0.75, 1.0);
                    (0.6 - 0.6 * p, 1.0, -3.0 - p)
                };
                Postura { cuerpo: segunda(3600.0), flor: (1, 1), ojos: Ojos::Cerrados, zeta: Some(zeta), ..base }
            }
        }
    }
}

/// c: 32 x 34 px. La figura mide 18 x 19 y sus coordenadas parten en (-1, -4).
pub fn dibujar(d: &Dibujante, a: &Paleta, p: &Postura, c: &Caja) {
    let e = (c.w / 18.0).min(c.h / 19.0);
    let (x0, y0) = (c.x + (c.w - 18.0 * e) / 2.0 + e + p.corre as f32, c.y + (c.h - 19.0 * e) / 2.0 + 4.0 * e);
    let (crema, ojo, verde) = (Color::rgb(0xF2C9B4), Color::TINTA, Color::rgb(0x8BA888));
    let punto = |x: i8, y: i8, w: i8, h: i8, color: Color| d.pixel(&Caja { x: x0 + x as f32 * e, y: y0 + y as f32 * e, w: w as f32 * e, h: h as f32 * e }, color);
    for (x, sube) in [(4, p.piernas.0), (9, p.piernas.0), (6, p.piernas.1), (11, p.piernas.1)] {
        punto(x, 12 + sube, 1, 2, a.acento);
    }
    let b = p.cuerpo;
    for (x, sube) in [(1, p.brazos.0), (13, p.brazos.1)] {
        punto(x, 7 + b + sube, 2, 2, a.acento);
    }
    if p.globo {
        punto(15, -2, 1, 3, a.acento);
        punto(15, 2, 1, 1, a.acento);
    }
    punto(4, 4 + b, 8, 1, a.acento);
    punto(3, 5 + b, 10, 7, a.acento);
    for x in [4, 11] {
        punto(x, 9 + b, 1, 1, crema.con(0.85));
    }
    let ojos: &[(i8, i8, i8, i8)] = match p.ojos {
        Ojos::Abiertos => &[(5, 6, 1, 2), (10, 6, 1, 2)],
        Ojos::Cerrados => &[(4, 7, 2, 1), (10, 7, 2, 1)],
        Ojos::Felices => &[(4, 7, 1, 1), (5, 6, 1, 1), (6, 7, 1, 1), (9, 7, 1, 1), (10, 6, 1, 1), (11, 7, 1, 1)],
    };
    for &(x, y, w, h) in ojos {
        punto(x, y + b, w, h, ojo);
    }
    punto(7, 2 + b, 1, 2, verde);
    punto(8, 2 + b, 1, 1, verde);
    let (fx, fy) = (p.flor.0, p.flor.1 + b);
    for (x, y) in [(7, -1), (6, 0), (8, 0), (7, 1)] {
        punto(x + fx, y + fy, 1, 1, crema);
    }
    punto(7 + fx, fy, 1, 1, a.acento_fuerte);
    if let Some((opacidad, x, y)) = p.zeta {
        for (zx, zy, w) in [(13.0, -2.0, 4.0), (15.0, -1.0, 1.0), (14.0, 0.0, 1.0), (13.0, 1.0, 4.0)] {
            d.pixel(&Caja { x: x0 + (zx + x) * e, y: y0 + (zy + y) * e, w: w * e, h: e }, a.suave.con(opacidad));
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn pasea_ida_y_vuelta_y_pestanea() {
        let en = |ms| Postura::de(Estado::Paseando, ms);
        assert_eq!((en(0).corre, en(1300).corre, en(3700).corre), (0, 4, -4));
        assert_eq!((en(0).ojos, en(3900).ojos), (Ojos::Abiertos, Ojos::Cerrados));
        // Pocas posturas distintas: no hay que redibujar en cada cuadro.
        let cambios = (0..4800u128).filter(|ms| en(*ms) != en(ms + 1)).count();
        assert!(cambios < 25, "{cambios}");
    }

    #[test]
    fn salta_y_vuelve_al_suelo() {
        assert_eq!(Postura::de(Estado::Listo, 500).cuerpo, -4);
        assert_eq!(Postura::de(Estado::Listo, 1500).cuerpo, 0);
        assert!(Postura::de(Estado::Durmiendo, 2399).zeta.unwrap().0 < 0.2);
    }
}
