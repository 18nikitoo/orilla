//! Medidas de volumen y brillo, en px de diseño (se multiplican por la escala).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lado {
    Izquierda,
    Derecha,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Caja {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Caja {
    pub fn tiene(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    pub fn crecida(&self, m: f32) -> Caja {
        Caja { x: self.x - m, y: self.y - m, w: self.w + 2.0 * m, h: self.h + 2.0 * m }
    }
}

/// Curva que une la pieza al borde de la pantalla.
pub const UNION: f32 = 14.0;
/// Esquinas de afuera.
pub const ESQUINA: f32 = 18.0;
/// Aire alrededor, para la luz del canto.
pub const AIRE: f32 = 3.0;
pub const PANEL_W: f32 = 56.0;
pub const PANEL_H: f32 = 222.0;
pub const PIEZA_H: f32 = PANEL_H + 2.0 * UNION;
/// Lo que ocupa la ventana.
pub const LIENZO_W: f32 = PANEL_W + AIRE;
pub const LIENZO_H: f32 = PIEZA_H + 2.0 * AIRE;
/// Parte de la pantalla que se lee para el vidrio, centrada en la pieza.
pub const ZONA_W: f32 = 130.0;
pub const ZONA_H: f32 = 400.0;
/// Largo del borde de la pantalla que hace salir la pieza.
pub const LARGO_BORDE: f32 = ZONA_H * 0.65;
pub const RADIO_PISTA: f32 = 11.0;

/// Las partes de la pieza, dentro de su ventana.
pub struct Partes {
    pub panel: Caja,
    pub numero: Caja,
    pub pista: Caja,
    pub boton: Caja,
}

/// ancho: el de la ventana, que se redondea a píxeles enteros. Pegada al borde siempre.
pub fn partes(lado: Lado, ancho: f32) -> Partes {
    let x = if lado == Lado::Izquierda { 0.0 } else { ancho - PANEL_W };
    let y = AIRE + UNION;
    Partes {
        panel: Caja { x, y, w: PANEL_W, h: PANEL_H },
        numero: Caja { x, y: y + 12.0, w: PANEL_W, h: 16.0 },
        pista: Caja { x: x + 12.0, y: y + 36.0, w: 32.0, h: 136.0 },
        boton: Caja { x: x + 10.0, y: y + 180.0, w: 36.0, h: 36.0 },
    }
}

/// El contorno, como un trazado SVG, con el origen en la esquina de la pieza.
pub fn silueta(lado: Lado) -> String {
    let (f, r, h) = (UNION, ESQUINA, PIEZA_H);
    let x = |v: f32| if lado == Lado::Izquierda { v } else { PANEL_W - v };
    // Al otro lado, las curvas giran al revés.
    let (dentro, fuera) = if lado == Lado::Izquierda { (0, 1) } else { (1, 0) };
    format!(
        "M{} 0 A{f} {f} 0 0 {dentro} {} {f} L{} {f} A{r} {r} 0 0 {fuera} {} {} L{} {} A{r} {r} 0 0 {fuera} {} {} L{} {} A{f} {f} 0 0 {dentro} {} {h} Z",
        x(0.0), x(f), x(PANEL_W - r), x(PANEL_W), f + r, x(PANEL_W), h - f - r, x(PANEL_W - r), h - f, x(f), h - f, x(0.0)
    )
}

/// De 0 a 100 según la altura del mouse en la pista.
pub fn valor_en(pista: &Caja, y: f32) -> i32 {
    (((pista.y + pista.h - y) / pista.h * 100.0).round() as i32).clamp(0, 100)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_pista_va_de_cero_abajo_a_cien_arriba() {
        let p = partes(Lado::Izquierda, LIENZO_W).pista;
        assert_eq!(valor_en(&p, p.y), 100);
        assert_eq!(valor_en(&p, p.y + p.h), 0);
        assert_eq!(valor_en(&p, p.y + p.h / 2.0), 50);
        assert_eq!(valor_en(&p, -500.0), 100);
        assert_eq!(valor_en(&p, 5000.0), 0);
    }

    #[test]
    fn todo_cabe_en_la_ventana() {
        for lado in [Lado::Izquierda, Lado::Derecha] {
            let p = partes(lado, LIENZO_W);
            for c in [p.panel, p.numero, p.pista, p.boton] {
                assert!(c.x >= 0.0 && c.x + c.w <= LIENZO_W && c.y >= 0.0 && c.y + c.h <= LIENZO_H, "{c:?}");
            }
        }
    }
}
