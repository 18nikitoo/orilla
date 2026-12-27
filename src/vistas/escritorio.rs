//! Cómo se ve el menú de clic derecho del escritorio.
use super::lienzo::{Dibujante, Letra};
use super::paleta::Paleta;
use crate::modelos::escritorio::{Hace, Item, Que, Sub, cajas};
use crate::modelos::medidas::Caja;

const OPCION: Letra = Letra::nueva(13, 500);
const MARCADA: Letra = Letra::nueva(13, 600);
const FLECHA: &str = "M9 5l7 7-7 7";
const LISTO: &str = "M20 6 9 17l-5-5";
pub const RADIO: f32 = 16.0;

fn icono(q: Que) -> &'static [&'static str] {
    match q {
        Que::Abre(Sub::Ver) => &["M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z"],
        Que::Abre(Sub::Ordenar) => &["M7 4v16M3 16l4 4 4-4M13 6h8M13 12h6M13 18h4"],
        Que::Abre(Sub::Nuevo) => &["M12 5v14M5 12h14"],
        Que::Hace(h) => match h {
            Hace::Actualizar => &["M21 12a9 9 0 1 1-2.8-6.5L21 8", "M21 3v5h-5"],
            Hace::Pegar => &["M9 4H6a1.5 1.5 0 0 0-1.5 1.5v14A1.5 1.5 0 0 0 6 21h12a1.5 1.5 0 0 0 1.5-1.5v-14A1.5 1.5 0 0 0 18 4h-3", "M9 2.5h6v4H9z"],
            Hace::Terminal => &["M5 5l7 7-7 7M13 19h7"],
            Hace::Pantalla => &["M3 4h18v12H3zM12 16v4M8 20h8"],
            Hace::Personalizar => &["M4 20l1-4L16 5l3 3L8 19z", "M13.5 7.5l3 3"],
            Hace::Mas => &["M4 12a1 1 0 1 0 2 0a1 1 0 1 0-2 0", "M11 12a1 1 0 1 0 2 0a1 1 0 1 0-2 0", "M18 12a1 1 0 1 0 2 0a1 1 0 1 0-2 0"],
            Hace::Carpeta => &["M3 6h6l2 2.5h10V19H3z"],
            Hace::Texto => &["M6 3h8l4 4v14H6zM14 3v4h4M9 12h6M9 16h6"],
            _ => &[],
        },
    }
}

/// abre: el que tiene su menú al lado. sobre: dónde está el mouse o el teclado.
pub fn dibujar(d: &Dibujante, a: &Paleta, c: &Caja, items: &[Item], sobre: Option<usize>, abre: Option<Sub>) {
    if !a.vidrio {
        a.tarjeta(d, c, RADIO, a.panel);
    }
    for (i, (item, o)) in items.iter().zip(cajas(items, c)).enumerate() {
        let Item::Opcion { texto, que, marcada, apagada } = item else {
            d.redondeado(&Caja { x: o.x + 10.0, y: o.y + 5.0, w: o.w - 20.0, h: 1.0 }, 0.0, a.borde);
            continue;
        };
        if !apagada && (sobre == Some(i) || abre.is_some_and(|s| *que == Que::Abre(s))) {
            d.redondeado(&o, 10.0, a.gota_fuerte);
            a.brillo_de_gota(d, &o, 10.0);
        }
        let color = if *apagada { a.suave.con(0.5) } else { a.texto };
        let dibujo = Caja { x: o.x + 11.0, y: o.y + (o.h - 17.0) / 2.0, w: 17.0, h: 17.0 };
        if *marcada {
            d.icono_de(&[LISTO], 2.6, &dibujo, a.acento);
        } else {
            d.icono_de(icono(*que), 1.9, &dibujo, if *apagada { color } else { a.suave });
        }
        let flecha = matches!(que, Que::Abre(_));
        d.texto(texto, if *marcada { MARCADA } else { OPCION }, &Caja { x: o.x + 39.0, w: o.w - 39.0 - if flecha { 30.0 } else { 8.0 }, ..o }, color);
        if flecha {
            d.icono_de(&[FLECHA], 2.4, &Caja { x: o.x + o.w - 23.0, y: o.y + (o.h - 12.0) / 2.0, w: 12.0, h: 12.0 }, a.suave);
        }
    }
}
