//! Con qué se dibujan la isla y los paneles: la misma pasada pinta, mide y anota qué se puede tocar.
use super::lienzo::{Dibujante, Hacia, Letra};
use super::paleta::Paleta;
use crate::modelos::config::Color;
use crate::modelos::isla::{Cuadro, Lista, Toca};
use crate::modelos::medidas::Caja;

pub struct Pluma<'a> {
    pub d: &'a Dibujante,
    pub a: Paleta,
    pub acento_texto: Color,
    pub sobre_acento: Color,
    /// Dónde está el mouse.
    pub sobre: Option<Toca>,
    pub escala: f32,
    /// Solo medir: no pinta ni anota.
    pub mide: bool,
    pub zonas: Vec<(Caja, Toca)>,
    pub listas: Vec<(Caja, Lista, f32)>, // y cuánto se puede bajar
    pub cuadros: Vec<(Caja, Cuadro, f32)>, // y cuánto está corrido lo escrito
    /// Los mensajes que se pueden copiar, y dónde quedó su texto.
    pub textos: Vec<(usize, Caja)>,
    recorte: Option<Caja>,
    /// Los aros que giran, y hasta dónde se ven: se dibujan aparte, encima de lo demás.
    pub aros: Vec<(Caja, Option<Caja>)>,
    /// A dónde se llegó con la tecla Tab.
    pub enfocado: Option<Toca>,
    /// Todo lo que se puede tocar, aunque ahora no se vea, en el orden en que se lee.
    pub todas: Vec<(Caja, Toca)>,
}

/// Lo que se escribe en un cuadro y cómo se ve.
pub struct Escrito<'a> {
    pub cual: Cuadro,
    pub campo: &'a crate::modelos::campo::Campo,
    pub pista: &'a str,
    pub foco: bool,
    pub cursor: bool,
}

pub const TITULO: Letra = Letra::nueva(13, 700);
pub const FUERTE: Letra = Letra::nueva(13, 600);
pub const CHICA: Letra = Letra::nueva(12, 400);
pub const CHICA_FUERTE: Letra = Letra::nueva(12, 600);
pub const MINI: Letra = Letra::nueva(11, 400);
/// Lo que se escribe en un cuadro.
pub const LETRA_CUADRO: Letra = Letra::nueva(13, 500);
pub const EQUIS: &str = "M5.33 5.33L18.67 18.67M18.67 5.33L5.33 18.67";

/// Un botón de texto con fondo.
#[derive(Clone, Copy, PartialEq)]
pub enum Tono {
    Acento,
    Suave,
}

impl<'a> Pluma<'a> {
    pub fn nueva(d: &'a Dibujante, a: Paleta, sobre: Option<Toca>, escala: f32) -> Pluma<'a> {
        let acento_texto = a.ambiente.acento_texto();
        Pluma { d, a, acento_texto, sobre_acento: Color::TINTA, sobre, escala, mide: false, zonas: vec![], listas: vec![], cuadros: vec![], textos: vec![], recorte: None, aros: vec![], enfocado: None, todas: vec![] }
    }

    /// Cuánto ocupa algo, sin pintarlo.
    pub fn medir(&mut self, f: impl FnOnce(&mut Pluma)) {
        let antes = std::mem::replace(&mut self.mide, true);
        f(self);
        self.mide = antes;
    }

    pub fn zona(&mut self, c: Caja, t: Toca) {
        if self.mide {
            return;
        }
        self.todas.push((c, t));
        let c = match self.recorte {
            Some(r) => {
                let (x, y) = (c.x.max(r.x), c.y.max(r.y));
                Caja { x, y, w: (c.x + c.w).min(r.x + r.w) - x, h: (c.y + c.h).min(r.y + r.h) - y }
            }
            None => c,
        };
        if c.w > 0.0 && c.h > 0.0 {
            self.zonas.push((c, t));
        }
    }
    /// El contorno de lo que se elige con el teclado.
    pub fn contorno_de_foco(&self, t: Toca, c: &Caja, radio: f32) {
        if !self.mide && self.enfocado == Some(t) {
            self.d.canto(&self.calza(c).crecida(4.0), radio + 4.0, 2.0, &[(0.0, self.a.acento), (1.0, self.a.acento)]);
        }
    }
    pub fn encima(&self, t: &Toca) -> bool {
        self.sobre.as_ref() == Some(t)
    }

    /// Alto de una línea de texto, redondeado como lo hace una página web.
    pub fn alto(&self, l: Letra) -> f32 {
        let t = l.tam as f32 / 10.0 * self.escala;
        ((1.079 * t).round() + (0.251 * t).round()) / self.escala
    }
    pub fn ancho(&self, t: &str, l: Letra) -> f32 {
        self.d.medir(t, l, 2000.0).0
    }

    /// Una línea que parte en (x, y). Devuelve su alto.
    pub fn linea(&self, t: &str, l: Letra, x: f32, y: f32, w: f32, color: Color) -> f32 {
        let h = self.alto(l);
        if !self.mide && !t.is_empty() {
            self.d.texto(t, l, &Caja { x, y: y - 2.0, w: w + 0.5, h: h + 4.0 }, color);
        }
        h
    }
    /// Una línea al medio del alto de la caja.
    pub fn texto(&self, t: &str, l: Letra, c: &Caja, color: Color) {
        if !self.mide {
            self.d.texto(t, l, c, color);
        }
    }
    /// Desde y hasta dónde se ve, de arriba abajo. None: quedó afuera de su lista.
    pub fn a_la_vista(&self, y: f32, h: f32) -> Option<(f32, f32)> {
        let (a, b) = self.recorte.map_or((y, y + h), |c| (y.max(c.y), (y + h).min(c.y + c.h)));
        (a < b).then_some((a, b))
    }
    /// Varias líneas. Devuelve el alto.
    #[allow(clippy::too_many_arguments)]
    pub fn parrafo(&self, t: &str, l: Letra, x: f32, y: f32, w: f32, linea: f32, lineas: usize, color: Color) -> f32 {
        let h = self.d.alto_parrafo(t, l, w, linea, lineas);
        // En una lista, lo que quedó afuera no se dibuja.
        if !self.mide && self.a_la_vista(y, h).is_some() {
            self.d.parrafo(t, l, &Caja { x, y, w, h }, linea, lineas, color);
        }
        h
    }

    pub fn aro(&mut self, c: &Caja) {
        if !self.mide {
            self.aros.push((*c, self.recorte));
        }
    }

    /// Un borde fino ocupa píxeles enteros.
    pub fn fino(&self) -> f32 {
        self.escala.floor().max(1.0) / self.escala
    }
    /// Una raya de lado a lado, siempre del grueso de un borde.
    pub fn separador(&self, x: f32, y: f32, w: f32) {
        if !self.mide {
            let y = (y * self.escala).round() / self.escala;
            self.d.redondeado(&Caja { x, y, w, h: self.fino() }, 0.0, self.a.borde);
        }
    }
    /// La caja, con sus cantos justo entre dos píxeles: así se ven nítidos.
    pub fn calza(&self, c: &Caja) -> Caja {
        let r = |v: f32| (v * self.escala).round() / self.escala;
        let (x, y) = (r(c.x), r(c.y));
        Caja { x, y, w: r(c.x + c.w) - x, h: r(c.y + c.h) - y }
    }

    pub fn fondo(&self, c: &Caja, radio: f32, color: Color) {
        if !self.mide {
            self.d.redondeado(&self.calza(c), radio, color);
        }
    }
    /// Gota de vidrio.
    pub fn gota(&self, c: &Caja, radio: f32, fuerte: bool) {
        if !self.mide {
            let c = &self.calza(c);
            self.d.redondeado(c, radio, if fuerte { self.a.gota_fuerte } else { self.a.gota });
            self.a.brillo_de_gota(self.d, c, radio);
        }
    }
    /// La misma, con un borde de 1 px alrededor.
    pub fn gota_con_borde(&self, c: &Caja, radio: f32, fuerte: bool, borde: Color) {
        if !self.mide {
            let (c, fino) = (&self.calza(c), self.fino());
            self.d.redondeado(c, radio, if fuerte { self.a.gota_fuerte } else { self.a.gota });
            self.a.brillo_de_gota(self.d, &c.crecida(-fino), radio - fino);
            self.d.canto(c, radio, fino, &[(0.0, borde), (1.0, borde)]);
        }
    }
    /// Relleno con el color de acento.
    pub fn lleno(&self, c: &Caja, radio: f32, encima: bool) {
        self.lleno_desde(c, radio, encima, 0.0);
    }
    /// margen: lo que ocupa su borde, por dentro del cual va la luz.
    pub fn lleno_desde(&self, c: &Caja, radio: f32, encima: bool, margen: f32) {
        if self.mide {
            return;
        }
        let c = &self.calza(c);
        self.d.redondeado(c, radio, if encima { self.a.acento_fuerte } else { self.a.acento });
        let (c, radio) = (&c.crecida(-margen), radio - margen);
        if self.a.vidrio {
            let brillo = Color::BLANCO.con(0.28);
            self.d.degradado(c, radio, &[(0.0, brillo), (0.55, brillo.con(0.0))]);
            let canto = Color::BLANCO.con(0.45);
            self.d.canto(c, radio, 1.0, &[(0.0, canto), (radio * 0.7 / c.h, canto.con(0.0))]);
        }
    }

    pub fn icono(&self, t: &[&str], grosor: f32, c: &Caja, color: Color) {
        if !self.mide {
            self.d.icono_de(t, grosor, c, color);
        }
    }

    /// Ícono redondo que solo muestra fondo al pasar el mouse.
    #[allow(clippy::too_many_arguments)]
    pub fn boton_icono(&mut self, t: Toca, c: Caja, radio: f32, trazos: &[&str], tam: f32, grosor: f32, color: Color) {
        let encima = self.encima(&t);
        if encima {
            self.fondo(&c, radio, self.a.gota_fuerte);
        }
        let color = if encima && color.r == self.a.suave.r { self.a.texto } else { color };
        self.icono(trazos, grosor, &al_medio(&c, tam), color);
        self.zona(c, t);
    }

    pub fn boton(&mut self, t: Toca, texto: &str, c: Caja, radio: f32, tono: Tono, l: Letra) {
        let encima = self.encima(&t);
        match tono {
            Tono::Acento => self.lleno(&c, radio, encima),
            Tono::Suave => self.fondo(&c, radio, self.a.gota_fuerte),
        }
        let color = if tono == Tono::Acento { self.sobre_acento } else { self.a.texto };
        self.texto(texto, l.al(Hacia::Centro), &c, color);
        self.zona(c, t);
    }

    /// Texto que se toca, con su orilla derecha en `x`. Devuelve dónde empieza.
    pub fn enlace(&mut self, t: Toca, texto: &str, x: f32, y: f32) -> f32 {
        let w = self.ancho(texto, CHICA_FUERTE) + 8.0;
        let c = Caja { x: x - w, y, w, h: self.alto(CHICA_FUERTE) + 12.0 };
        self.enlace_en(t, texto, c, 4.0);
        c.x
    }
    pub fn enlace_en(&mut self, t: Toca, texto: &str, c: Caja, margen: f32) {
        self.texto(texto, CHICA_FUERTE, &Caja { x: c.x + margen, w: c.w - margen + 1.0, ..c }, self.acento_texto);
        if self.encima(&t) {
            let raya = Caja { x: c.x + margen, y: c.y + c.h / 2.0 + 7.0, w: c.w - 2.0 * margen, h: 1.0 };
            self.fondo(&raya, 0.0, self.acento_texto);
        }
        self.zona(c, t);
    }

    /// Raya de color a la izquierda, que sigue las esquinas redondas de 12 px.
    pub fn raya(&self, c: &Caja) {
        if !self.mide {
            let (h, abajo) = (c.h - 12.0, c.h);
            let t = format!("M12 0A12 12 0 0 0 0 12V{h}A12 12 0 0 0 12 {abajo}A9 12 0 0 1 3 {h}V12A9 12 0 0 1 12 0Z");
            self.d.forma(&t, c.x, c.y, self.a.acento);
        }
    }

    /// Cuadro para escribir, con su botón al final.
    pub fn cuadro(&mut self, e: &Escrito, x: f32, y: f32, w: f32, enviar: Option<(Toca, &[&str])>) -> f32 {
        self.cuadro_de(40.0, e, x, y, w, enviar)
    }
    /// alto: sin contar su borde. El botón mide 8 px menos.
    pub fn cuadro_de(&mut self, alto: f32, e: &Escrito, x: f32, y: f32, w: f32, enviar: Option<(Toca, &[&str])>) -> f32 {
        let (fino, lado) = (self.fino(), alto - 8.0);
        let alto = alto + 2.0 * fino;
        let c = Caja { x, y, w, h: alto };
        let borde = if e.foco { self.a.acento } else { self.a.borde };
        self.gota_con_borde(&c, 12.0, false, borde);
        let hasta = fino + if enviar.is_some() { 4.0 + lado + 6.0 } else { 4.0 };
        // El campo lleva 2 px de aire propio a cada lado.
        let dentro = Caja { x: x + fino + 14.0, y, w: w - fino - 16.0 - hasta, h: alto };
        self.zona(Caja { w: w - hasta + 6.0, ..c }, Toca::Cuadro(e.cual));
        self.escrito(e, dentro);
        if let Some((t, icono)) = enviar {
            let b = Caja { x: x + w - lado - 4.0 - fino, y: y + fino + 4.0, w: lado, h: lado };
            self.lleno(&b, 9.0, self.encima(&t));
            self.icono(icono, 2.2, &al_medio(&b, 16.0), self.sobre_acento);
            self.zona(b, t);
        }
        alto
    }

    /// Una línea de texto que se edita, con su cursor, al medio de esa caja.
    pub fn escrito(&mut self, e: &Escrito, dentro: Caja) {
        let (y, alto) = (dentro.y, dentro.h);
        let l = letra_de(e.cual);
        let escrito = e.campo.texto();
        // Lo escrito se corre para que el cursor siempre se vea.
        let en = |p: &Pluma, i: usize| p.ancho(&e.campo.hasta(i), l);
        let cursor = en(self, e.campo.cursor());
        let corre = if e.foco { (cursor - dentro.w + 2.0).max(0.0) } else { 0.0 };
        if !self.mide {
            self.cuadros.push((dentro, e.cual, corre));
            let d = self.d;
            d.recortado(&Caja { x: dentro.x - 1.0, w: dentro.w + 2.0, ..dentro }, || {
                let r = e.campo.elegido();
                if e.foco && !r.is_empty() {
                    let (a, b) = (en(self, r.start), en(self, r.end));
                    d.redondeado(&Caja { x: dentro.x + a - corre, y: y + alto / 2.0 - 9.0, w: b - a, h: 18.0 }, 2.0, self.a.acento.con(0.45));
                }
                if escrito.is_empty() {
                    // Los de la Configuración llevan el gris de siempre.
                    let gris = matches!(e.cual, Cuadro::Codigo | Cuadro::Pagina);
                    d.texto(e.pista, l, &dentro, if gris { Color::rgb(0x757575) } else { self.a.suave });
                } else {
                    d.texto(&escrito, l, &Caja { x: dentro.x - corre, w: dentro.w + corre + if e.foco { 4000.0 } else { 0.0 }, ..dentro }, self.a.texto);
                }
                if e.foco && e.cursor {
                    d.redondeado(&Caja { x: dentro.x + cursor - corre, y: y + alto / 2.0 - 8.5, w: 1.0, h: 17.0 }, 0.0, self.a.texto);
                }
            });
        }
    }

    /// Algo que se desliza si pasa de `max`. dibuja(y, ancho) devuelve su alto.
    #[allow(clippy::too_many_arguments)]
    pub fn deslizable(&mut self, cual: Lista, x: f32, y: f32, w: f32, max: f32, baja: f32, barra: Color, dibuja: &dyn Fn(&mut Pluma, f32, f32) -> f32) -> f32 {
        let mut total = 0.0;
        self.medir(|p| total = dibuja(p, 0.0, w));
        if total <= max + 0.5 {
            return dibuja(self, y, w);
        }
        self.medir(|p| total = dibuja(p, 0.0, w - 6.0));
        if self.mide {
            return max;
        }
        let c = Caja { x, y, w, h: max };
        let baja = baja.clamp(0.0, total - max);
        let antes = self.recorte.replace(c);
        self.listas.push((c, cual, total - max));
        let d = self.d;
        d.recortado(&c, || {
            dibuja(self, y - baja, w - 6.0);
        });
        self.recorte = antes;
        let h = (max * max / total).max(18.0);
        self.fondo(&Caja { x: x + w - 6.0, y: y + (max - h) * baja / (total - max), w: 6.0, h }, 3.0, barra);
        max
    }
}

pub fn letra_de(c: Cuadro) -> Letra {
    if c == Cuadro::NombrePagina { FUERTE } else { LETRA_CUADRO }
}

/// En qué letra cae el mouse, a x px de donde parte lo escrito.
pub fn letra_en(d: &Dibujante, cual: Cuadro, campo: &crate::modelos::campo::Campo, x: f32) -> usize {
    let en = |i: usize| d.medir(&campo.hasta(i), letra_de(cual), 1e5).0;
    // La primera cuyo medio queda a la derecha del mouse.
    let (mut a, mut b) = (0, campo.largo());
    while a < b {
        let i = (a + b) / 2;
        if (en(i) + en(i + 1)) / 2.0 < x { a = i + 1 } else { b = i }
    }
    a
}

pub fn al_medio(c: &Caja, lado: f32) -> Caja {
    Caja { x: c.x + (c.w - lado) / 2.0, y: c.y + (c.h - lado) / 2.0, w: lado, h: lado }
}
