//! Efecto vidrio: lo que hay detrás de la pieza, desenfocado en el centro y
//! agrandado en los bordes como una lente, con un tinte y una luz encima.
use crate::modelos::config::Color;
use crate::modelos::medidas::{AIRE, ESQUINA, Lado, PANEL_W, PIEZA_H, UNION, ZONA_H, ZONA_W};
use crate::modelos::paisaje::Ambiente;
use crate::servicios::pantalla::Imagen;

const FUNDIDO: f32 = 11.0; // del centro hacia la lente
const AUMENTO: f32 = 1.07; // cuánto agranda la lente
const _: () = assert!(ESQUINA > FUNDIDO);

type Punto = [f32; 3];

/// Cuánto cubre la pieza cada píxel, de 0 a 1.
pub struct Molde {
    pub cubre: Vec<f32>,
    pub ancho: usize,
    pub lado: Lado,
    pub escala: f32,
}

fn mezclar(a: Punto, b: Punto, t: f32) -> Punto {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn pesos(sigma: f32) -> Vec<f32> {
    let n = (sigma * 3.0).ceil() as i32;
    let p: Vec<f32> = (-n..=n).map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp()).collect();
    let suma: f32 = p.iter().sum();
    p.into_iter().map(|v| v / suma).collect()
}

fn desenfocar(img: &Imagen, sigma: f32) -> Imagen {
    let (w, h, p) = (img.ancho, img.alto, pesos(sigma));
    let radio = (p.len() / 2) as isize;
    // En los bordes se repite el último punto.
    let pasada = |origen: &[Punto], a_lo_ancho: bool| -> Vec<Punto> {
        (0..w * h).map(|i| {
            let (x, y) = ((i % w) as isize, (i / w) as isize);
            let mut suma = [0.0; 3];
            for (k, peso) in p.iter().enumerate() {
                let d = k as isize - radio;
                let j = if a_lo_ancho { y as usize * w + (x + d).clamp(0, w as isize - 1) as usize } else { (y + d).clamp(0, h as isize - 1) as usize * w + x as usize };
                for c in 0..3 {
                    suma[c] += origen[j][c] * peso;
                }
            }
            suma
        }).collect()
    };
    let puntos = pasada(&pasada(&img.puntos, true), false);
    Imagen { ancho: w, alto: h, puntos }
}

/// Como el filtro blur() de CSS. sigma: en puntos de la imagen.
pub fn desenfocada(img: &Imagen, sigma: f32) -> Imagen {
    desenfocar(img, sigma.max(0.1))
}

fn punto(c: Color) -> Punto {
    [c.r * 255.0, c.g * 255.0, c.b * 255.0]
}

/// El fondo de pantalla desenfocado, cubriendo w x h píxeles, con un velo encima para que lo
/// de adelante se lea. sobra: cuánto se pasa la imagen por cada lado, en píxeles.
pub fn telon(img: &Imagen, w: usize, h: usize, sobra: f32, a: Ambiente) -> Vec<u32> {
    let (velo, cuanto) = if a.oscuro { (0x140E0C, 0.5) } else { (0xFAF5EE, 0.72) };
    let velo = punto(a.tenir(Color::rgb(velo)));
    let puntos: Vec<Punto> = img.puntos.iter().map(|p| mezclar(avivar(*p, 1.2, 1.0), velo, cuanto)).collect();
    let (tw, th) = (w as f32 + 2.0 * sobra, h as f32 + 2.0 * sobra);
    let k = (tw / img.ancho as f32).max(th / img.alto as f32); // la cubre entera, centrada
    // Entre qué puntos de la imagen cae cada píxel, y cuánto pesa el segundo.
    let entre_cuales = |n: usize, total: f32, puntos: usize| -> Vec<(usize, usize, f32)> {
        let corre = (total - puntos as f32 * k) / 2.0;
        (0..n).map(|i| {
            let p = ((i as f32 + 0.5 + sobra - corre) / k - 0.5).clamp(0.0, puntos as f32 - 1.0);
            (p as usize, (p as usize + 1).min(puntos - 1), p.fract())
        }).collect()
    };
    let (columnas, filas) = (entre_cuales(w, tw, img.ancho), entre_cuales(h, th, img.alto));
    let mut salida = vec![0u32; w * h];
    let parte = h.div_ceil(4).max(1);
    std::thread::scope(|s| {
        for (trozo, filas) in salida.chunks_mut(parte * w).zip(filas.chunks(parte)) {
            let (puntos, columnas) = (&puntos, &columnas);
            s.spawn(move || {
                let mut fila = vec![[0.0f32; 3]; img.ancho];
                for (linea, (a, b, t)) in trozo.chunks_exact_mut(w).zip(filas) {
                    for (x, f) in fila.iter_mut().enumerate() {
                        *f = mezclar(puntos[a * img.ancho + x], puntos[b * img.ancho + x], *t);
                    }
                    for (p, (a, b, t)) in linea.iter_mut().zip(columnas) {
                        let c = mezclar(fila[*a], fila[*b], *t).map(|v| (v + 0.5) as u32);
                        *p = 255 << 24 | c[0] << 16 | c[1] << 8 | c[2];
                    }
                }
            });
        }
    });
    salida
}

fn tomar(img: &Imagen, x: f32, y: f32) -> Punto {
    let (x, y) = (x.clamp(0.0, img.ancho as f32 - 1.0), y.clamp(0.0, img.alto as f32 - 1.0));
    let (x0, y0) = (x as usize, y as usize);
    let (x1, y1) = ((x0 + 1).min(img.ancho - 1), (y0 + 1).min(img.alto - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let p = |x: usize, y: usize| img.puntos[y * img.ancho + x];
    mezclar(mezclar(p(x0, y0), p(x1, y0), fx), mezclar(p(x0, y1), p(x1, y1), fx), fy)
}

/// Como los filtros saturate() y brightness() de CSS.
fn avivar(p: Punto, saturacion: f32, luz: f32) -> Punto {
    let gris = p[0] * 0.213 + p[1] * 0.715 + p[2] * 0.072;
    p.map(|v| ((gris + (v - gris) * saturacion).clamp(0.0, 255.0) * luz).clamp(0.0, 255.0))
}

fn entre(v: f32, desde: f32, hasta: f32) -> f32 {
    ((v - desde) / (hasta - desde)).clamp(0.0, 1.0)
}

/// Opacidad de la luz blanca a esa altura (0 arriba, 1 abajo).
fn luz(t: f32, oscuro: bool) -> f32 {
    let pasos = if oscuro { [(0.0, 0.13), (0.34, 0.02), (0.7, 0.0), (1.0, 0.06)] } else { [(0.0, 0.55), (0.4, 0.08), (0.7, 0.0), (1.0, 0.35)] };
    let i = pasos.windows(2).position(|p| t <= p[1].0).unwrap_or(2);
    let ((a, va), (b, vb)) = (pasos[i], pasos[i + 1]);
    va + (vb - va) * entre(t, a, b)
}

pub fn pintar(img: &Imagen, molde: &Molde, a: Ambiente) -> Vec<u32> {
    let oscuro = a.oscuro;
    let e = molde.escala;
    let por_px = img.ancho as f32 / ZONA_W; // puntos de la imagen por px de diseño
    let lente = desenfocar(img, 3.0 * por_px);
    let centro = desenfocar(img, 9.0 * por_px);
    // Más tinte cuanto más se parece el fondo al texto, para que siempre se lea.
    let (oscuros, claros) = img.tonos();
    let (tinte, cuanto) = (punto(a.tinte()), if oscuro { 0.46 + 0.34 * claros } else { 0.82 - 0.36 * oscuros });
    let izquierda = molde.lado == Lado::Izquierda;
    let ancho = molde.ancho as f32 / e;
    let (corrido, ancla) = if izquierda { (0.0, 0.0) } else { (ZONA_W - ancho, ZONA_W) };
    let arriba = (ZONA_H - PIEZA_H) / 2.0;

    let mut capas = Vec::with_capacity(molde.cubre.len());
    for (i, &cubre) in molde.cubre.iter().enumerate() {
        if cubre == 0.0 {
            capas.push([0.0; 4]);
            continue;
        }
        let (px, py) = (((i % molde.ancho) as f32 + 0.5) / e, ((i / molde.ancho) as f32 + 0.5) / e - AIRE);
        let (x, y) = (px + corrido, py + arriba); // en la zona leída
        let (lx, ly) = (ancla + (x - ancla) / AUMENTO, ZONA_H / 2.0 + (y - ZONA_H / 2.0) / AUMENTO);
        let borde = avivar(tomar(&lente, lx * por_px - 0.5, ly * por_px - 0.5), 1.6, if oscuro { 1.1 } else { 0.93 });
        let medio = avivar(tomar(&centro, x * por_px - 0.5, y * por_px - 0.5), 1.7, 1.0);
        let afuera = if izquierda { PANEL_W - px } else { px - (ancho - PANEL_W) };
        let m = entre(afuera, 0.0, FUNDIDO) * entre(py, UNION, UNION + FUNDIDO) * entre(PIEZA_H - py, UNION, UNION + FUNDIDO);
        let c = mezclar(mezclar(mezclar(borde, medio, m), tinte, cuanto), [255.0; 3], luz(py / PIEZA_H, oscuro));
        capas.push([c[0] * cubre, c[1] * cubre, c[2] * cubre, cubre]);
    }
    canto(&mut capas, molde, oscuro);
    empacar(&capas)
}

/// Sin vidrio: un solo color.
pub fn liso(molde: &Molde, c: Color) -> Vec<u32> {
    let capas: Vec<_> = molde.cubre.iter().map(|m| { let a = m * c.a; [c.r * 255.0 * a, c.g * 255.0 * a, c.b * 255.0 * a, a] }).collect();
    empacar(&capas)
}

fn empacar(capas: &[[f32; 4]]) -> Vec<u32> {
    let byte = |v: f32| (v + 0.5).clamp(0.0, 255.0) as u32;
    capas.iter().map(|c| byte(c[3] * 255.0) << 24 | byte(c[0]) << 16 | byte(c[1]) << 8 | byte(c[2])).collect()
}

/// Luz fina que sigue la silueta, por fuera.
fn canto(capas: &mut [[f32; 4]], molde: &Molde, oscuro: bool) {
    let luces: &[(f32, f32, f32, f32)] = if oscuro { &[(0.5, 0.0, 255.0, 0.55), (0.0, 0.6, 255.0, 0.28)] } else { &[(0.5, 0.0, 20.0, 0.75)] };
    for &(sigma, baja, tono, fuerza) in luces {
        let halo = halo(capas, molde.ancho, sigma * molde.escala, baja * molde.escala);
        for (c, h) in capas.iter_mut().zip(halo) {
            let a = h * fuerza * (1.0 - c[3]);
            for v in &mut c[..3] {
                *v += tono * a;
            }
            c[3] += a;
        }
    }
}

/// La opacidad de lo pintado, desenfocada y corrida hacia abajo.
fn halo(capas: &[[f32; 4]], ancho: usize, sigma: f32, baja: f32) -> Vec<f32> {
    let alto = capas.len() / ancho;
    let puntos = capas.iter().map(|c| [c[3], 0.0, 0.0]).collect();
    let mut img = Imagen { ancho, alto, puntos };
    if sigma > 0.0 {
        img = desenfocar(&img, sigma);
    }
    (0..capas.len()).map(|i| {
        let y = (i / ancho) as f32 - baja;
        if y < 0.0 { 0.0 } else { tomar(&img, (i % ancho) as f32, y)[0] }
    }).collect()
}

/// Lo que hay detrás de la barra, ya con tinte: de cerca del canto y del centro.
/// Se calcula una vez por lectura, y la píldora puede cambiar de tamaño encima.
pub struct Detras {
    pub ancho: usize,
    pub alto: usize,
    borde: Vec<u32>,
    medio: Vec<u32>,
}

/// Dónde está lo que se pinta dentro de la zona leída, en px de diseño, y el punto que la
/// lente deja quieto.
pub struct Corte {
    pub x: f32,
    pub y: f32,
    pub ancla: (f32, f32),
}

/// img: la zona leída, que toca el borde de la pantalla (el de abajo, o el de arriba si es
/// la isla) y tiene la pieza al centro. ancho y alto: lo más grande que va a ser la pieza,
/// en píxeles.
pub fn detras(img: &Imagen, zona: (f32, f32), ancho: usize, alto: usize, escala: f32, a: Ambiente, arriba: bool) -> Detras {
    let medio = zona.0 / 2.0;
    let y = if arriba { 0.0 } else { zona.1 - 8.0 - alto as f32 / escala };
    let ancla = (medio, if arriba { 0.0 } else { zona.1 - 37.0 }); // el centro de la barra cerrada
    detras_en(img, zona, &Corte { x: medio - ancho as f32 / escala / 2.0, y, ancla }, ancho, alto, escala, a)
}

pub fn detras_en(img: &Imagen, (zona_w, zona_h): (f32, f32), c: &Corte, ancho: usize, alto: usize, escala: f32, a: Ambiente) -> Detras {
    let oscuro = a.oscuro;
    let (px, py) = (img.ancho as f32 / zona_w, img.alto as f32 / zona_h);
    let (oscuros, claros) = img.tonos();
    let (tinte, cuanto) = (punto(a.tinte()), if oscuro { 0.46 + 0.34 * claros } else { 0.82 - 0.36 * oscuros });
    // Solo las columnas que se van a ver, y un poco más para desenfocar.
    let margen = (27.0 * px).ceil() + 2.0;
    let desde = ((c.x * px - margen).max(0.0) as usize).min(img.ancho - 1);
    let hasta = (((c.x + ancho as f32 / escala) * px + margen).ceil() as usize).clamp(desde + 1, img.ancho);
    let puntos = img.puntos.chunks_exact(img.ancho).flat_map(|f| &f[desde..hasta]).copied().collect();
    let corte = Imagen { ancho: hasta - desde, alto: img.alto, puntos };
    let (lente, centro) = std::thread::scope(|s| {
        let l = s.spawn(|| avivada(desenfocar(&corte, 3.0 * px), 1.6, if oscuro { 1.1 } else { 0.93 }, tinte, cuanto));
        let c = avivada(desenfocar(&corte, 9.0 * px), 1.7, 1.0, tinte, cuanto);
        (l.join().unwrap_or_default(), c)
    });
    let capa = |img: &Imagen, aumento: f32| {
        let mut v = vec![0u32; ancho * alto];
        let fila = |j: usize, fila: &mut [u32]| {
            let y = c.y + (j as f32 + 0.5) / escala;
            let y = (c.ancla.1 + (y - c.ancla.1) / aumento) * py - 0.5;
            for (i, v) in fila.iter_mut().enumerate() {
                let x = c.x + (i as f32 + 0.5) / escala;
                let x = (c.ancla.0 + (x - c.ancla.0) / aumento) * px - 0.5 - desde as f32;
                let [r, g, b] = tomar(img, x, y).map(|v| v as u32);
                *v = r << 16 | g << 8 | b;
            }
        };
        let mitad = alto.div_ceil(2).max(1);
        std::thread::scope(|s| v.chunks_mut(mitad * ancho).enumerate().for_each(|(n, parte)| {
            let fila = &fila;
            s.spawn(move || parte.chunks_exact_mut(ancho).enumerate().for_each(|(k, f)| fila(n * mitad + k, f)));
        }));
        v
    };
    let (borde, medio) = std::thread::scope(|s| {
        let b = s.spawn(|| capa(&lente, AUMENTO));
        let m = capa(&centro, 1.0);
        (b.join().unwrap_or_default(), m)
    });
    Detras { ancho, alto, borde, medio }
}

fn avivada(mut img: Imagen, saturacion: f32, brillo: f32, tinte: Punto, cuanto: f32) -> Imagen {
    img.puntos.iter_mut().for_each(|p| *p = mezclar(avivar(*p, saturacion, brillo), tinte, cuanto));
    img
}

/// Cuánto cubre una curva de Gauss ese punto, a `d` del canto (negativo es adentro).
fn sombra(d: f32, sigma: f32) -> f32 {
    let x = d / (sigma * std::f32::consts::SQRT_2);
    // Aproximación de erfc, de sobra para una luz de un píxel.
    let t = 1.0 / (1.0 + 0.47047 * x.abs());
    let e = t * (0.3480242 + t * (-0.0958798 + t * 0.7478556)) * (-x * x).exp();
    if x >= 0.0 { e / 2.0 } else { 1.0 - e / 2.0 }
}

/// Pinta la píldora de vidrio, con su canto iluminado, en un lienzo vacío.
/// x, y, w, h y radio en píxeles, con la píldora centrada sobre `detras`.
pub struct Pildora {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub radio: f32,
    pub escala: f32,
    pub oscuro: bool,
}

impl Pildora {
    /// Distancia al canto: negativa adentro.
    fn canto(&self, x: f32, y: f32) -> f32 {
        let (dx, dy) = ((x - self.x - self.w / 2.0).abs() - self.w / 2.0 + self.radio, (y - self.y - self.h / 2.0).abs() - self.h / 2.0 + self.radio);
        dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - self.radio
    }

    pub fn pintar(&self, fondo: &Detras, salida: &mut [u32], ancho: usize) {
        let alto = salida.len() / ancho;
        let e = self.escala;
        let fundido = FUNDIDO * e;
        let (y0, y1) = ((self.y - 3.0).max(0.0) as usize, ((self.y + self.h + 4.0) as usize).min(alto));
        let (x0, x1) = ((self.x - 3.0).max(0.0) as usize, ((self.x + self.w + 4.0) as usize).min(ancho));
        // De píxel del lienzo a píxel de `fondo`, que está pegado abajo y centrado.
        let corre_x = (fondo.ancho as f32 / 2.0 - self.x - self.w / 2.0).round() as isize;
        let corre_y = fondo.alto as isize - (self.y + self.h).round() as isize;
        for j in y0..y1 {
            let cy = j as f32 + 0.5;
            let my = entre(cy - self.y, 0.0, fundido) * entre(self.y + self.h - cy, 0.0, fundido);
            let blanco = luz(entre(cy, self.y, self.y + self.h), self.oscuro);
            let fj = (j as isize + corre_y).clamp(0, fondo.alto as isize - 1) as usize * fondo.ancho;
            let fila = &mut salida[j * ancho..(j + 1) * ancho];
            let recta = cy - self.y > self.radio && self.y + self.h - cy > self.radio;
            for (i, s) in fila.iter_mut().enumerate().take(x1).skip(x0) {
                let cx = i as f32 + 0.5;
                let al_lado = (cx - self.x).min(self.x + self.w - cx);
                // Lejos del canto no hay que calcular la distancia.
                let adentro = al_lado > if recta { 2.0 } else { self.radio.max(2.0) } && cy - self.y > 2.0 && self.y + self.h - cy > 2.0;
                let cubre = if adentro { 1.0 } else { (0.5 - self.canto(cx, cy)).clamp(0.0, 1.0) };
                let mut c = [0.0f32; 4];
                if cubre > 0.0 {
                    let k = fj + (i as isize + corre_x).clamp(0, fondo.ancho as isize - 1) as usize;
                    let m = my * entre(al_lado, 0.0, fundido);
                    let (b, d) = (fondo.borde[k], fondo.medio[k]);
                    for (n, corre) in [(0, 16), (1, 8), (2, 0)] {
                        let (vb, vd) = (((b >> corre) & 255) as f32, ((d >> corre) & 255) as f32);
                        let v = vb + (vd - vb) * m;
                        c[n] = (v + (255.0 - v) * blanco) * cubre;
                    }
                    c[3] = cubre;
                }
                // Abajo termina limpia: la luz del canto va por los lados.
                if cubre < 1.0 && cy < self.h {
                    let mut luz_fina = |fuerza: f32, tono: f32| {
                        let a = fuerza * (1.0 - c[3]);
                        for v in &mut c[..3] {
                            *v += tono * a;
                        }
                        c[3] += a;
                    };
                    if self.oscuro {
                        luz_fina(sombra(self.canto(cx, cy), 0.5 * e) * 0.55, 255.0);
                        let arriba = self.canto(cx, cy - 0.6 * e);
                        let ya = (0.5 - arriba).clamp(0.0, 1.0);
                        luz_fina((ya + sombra(arriba, 0.5 * e) * 0.55 * (1.0 - ya)) * 0.28, 255.0);
                    } else {
                        luz_fina(sombra(self.canto(cx, cy), 0.5 * e) * 0.75, 20.0);
                    }
                }
                let byte = |v: f32| (v + 0.5) as u32;
                *s = byte(c[3] * 255.0) << 24 | byte(c[0]) << 16 | byte(c[1]) << 8 | byte(c[2]);
            }
        }
    }
}

/// De qué borde de la pantalla cuelga una pieza.
#[derive(Clone, Copy, PartialEq)]
pub enum Borde {
    Arriba,
    /// En qué píxel del lienzo está el borde.
    Derecha(f32),
}

/// La isla y los paneles: cuelgan de un borde, con una curva hacia adentro a cada lado que
/// los une a la pantalla. Todo en píxeles; w (a lo largo del borde) y h (hacia adentro de la
/// pantalla) sin contar esas curvas.
pub struct Colgante {
    pub borde: Borde,
    /// Centro, a lo largo del borde.
    pub medio: f32,
    pub w: f32,
    pub h: f32,
    pub radio: f32,
    pub union: f32,
    pub escala: f32,
    pub oscuro: bool,
    /// Termina limpia, sin luz por el lado de adentro de la pantalla.
    pub limpia: bool,
}

/// Desde cuántos píxeles conviene pintar entre varios hilos.
const DE_A_VARIOS: usize = 250_000;

impl Colgante {
    /// De un píxel a (cuánto sale del centro, a lo largo; cuánto se aleja del borde).
    fn sitio(&self, x: f32, y: f32) -> (f32, f32) {
        match self.borde { Borde::Arriba => (x - self.medio, y), Borde::Derecha(d) => (y - self.medio, d - x) }
    }

    /// Distancia al canto: negativa adentro.
    fn canto(&self, x: f32, y: f32) -> f32 {
        let (a, y) = self.sitio(x, y);
        let y = y.max(0.0);
        let al_lado = a.abs() - self.w / 2.0;
        let (dx, dy) = (al_lado + self.radio, y - self.h + self.radio);
        let cuerpo = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - self.radio;
        if y >= self.union || al_lado < -self.union {
            return cuerpo;
        }
        let ala = if al_lado > self.union { (al_lado - self.union).hypot(y) } else { self.union - (al_lado - self.union).hypot(y - self.union) };
        cuerpo.min(ala)
    }

    /// fondo: centrado en la isla, o del mismo tamaño que el lienzo si cuelga de un lado.
    pub fn pintar(&self, fondo: &Detras, salida: &mut [u32], ancho: usize) {
        let e = self.escala;
        let fundido = FUNDIDO * e;
        let alto = salida.len() / ancho;
        let largo = self.w / 2.0 + self.union;
        let (x0, x1, y0, y1) = match self.borde {
            Borde::Arriba => (self.medio - largo - 3.0, self.medio + largo + 4.0, 0.0, self.h + 4.0),
            Borde::Derecha(d) => (d - self.h - 3.0, d, self.medio - largo - 3.0, self.medio + largo + 4.0),
        };
        let (x0, x1, y0, y1) = (x0.max(0.0) as usize, (x1 as usize).min(ancho), y0.max(0.0) as usize, (y1 as usize).min(alto));
        // La luz va de arriba a abajo de toda la pieza, con sus curvas.
        let (luz0, luz1) = if self.borde == Borde::Arriba { (0.0, self.h) } else { (self.medio - largo, self.medio + largo) };
        let corre_x = if self.borde == Borde::Arriba { (fondo.ancho as f32 / 2.0 - self.medio).round() as isize } else { 0 };
        let pintar_fila = |j: usize, fila: &mut [u32]| {
            let cy = j as f32 + 0.5;
            let blanco = luz(entre(cy, luz0, luz1), self.oscuro);
            let fj = j.min(fondo.alto - 1) * fondo.ancho;
            for (i, s) in fila.iter_mut().enumerate().take(x1).skip(x0) {
                let cx = i as f32 + 0.5;
                let (a, hondo) = self.sitio(cx, cy);
                let (al_lado, falta) = (self.w / 2.0 - a.abs(), self.h - hondo);
                // Lejos del canto no hay que calcular la distancia.
                let lejos = al_lado > 2.0 && falta > self.radio.max(2.0) || al_lado > self.radio.max(2.0) && falta > 2.0;
                let d = if lejos { -9.0 } else { self.canto(cx, cy) };
                let cubre = (0.5 - d).clamp(0.0, 1.0);
                let mut c = [0.0f32; 4];
                if cubre > 0.0 {
                    let k = fj + (i as isize + corre_x).clamp(0, fondo.ancho as isize - 1) as usize;
                    let m = entre(falta, 0.0, fundido) * entre(al_lado, 0.0, fundido);
                    let (b, t) = (fondo.borde[k], fondo.medio[k]);
                    for (n, corre) in [(0, 16), (1, 8), (2, 0)] {
                        let (vb, vt) = (((b >> corre) & 255) as f32, ((t >> corre) & 255) as f32);
                        let v = vb + (vt - vb) * m;
                        c[n] = (v + (255.0 - v) * blanco) * cubre;
                    }
                    c[3] = cubre;
                }
                if cubre < 1.0 && (!self.limpia || hondo < self.h) {
                    let mut luz_fina = |fuerza: f32, tono: f32| {
                        let a = fuerza * (1.0 - c[3]);
                        for v in &mut c[..3] {
                            *v += tono * a;
                        }
                        c[3] += a;
                    };
                    if self.oscuro {
                        luz_fina(sombra(d, 0.5 * e) * 0.55, 255.0);
                        let arriba = self.canto(cx, cy - 0.6 * e);
                        let ya = (0.5 - arriba).clamp(0.0, 1.0);
                        luz_fina((ya + sombra(arriba, 0.5 * e) * 0.55 * (1.0 - ya)) * 0.28, 255.0);
                    } else {
                        luz_fina(sombra(d, 0.5 * e) * 0.75, 20.0);
                    }
                }
                let byte = |v: f32| (v + 0.5) as u32;
                *s = byte(c[3] * 255.0) << 24 | byte(c[0]) << 16 | byte(c[1]) << 8 | byte(c[2]);
            }
        };
        // Las grandes se reparten: así alcanza el tiempo de un cuadro mientras crecen.
        let hilos = if (x1 - x0.min(x1)) * (y1 - y0.min(y1)) > DE_A_VARIOS { 4 } else { 1 };
        let por_hilo = (y1 - y0.min(y1)).div_ceil(hilos).max(1);
        let pintar_parte = &|n: usize, parte: &mut [u32]| parte.chunks_exact_mut(ancho).enumerate().for_each(|(k, f)| pintar_fila(y0 + n * por_hilo + k, f));
        let partes = salida[y0.min(y1) * ancho..y1 * ancho].chunks_mut(por_hilo * ancho).enumerate();
        if hilos == 1 {
            return partes.for_each(|(n, p)| pintar_parte(n, p));
        }
        std::thread::scope(|s| partes.for_each(|(n, p)| { s.spawn(move || pintar_parte(n, p)); }));
    }
}

/// Pone lo dibujado (números, pista, ícono) encima del vidrio.
pub fn encima(base: &[u32], dibujo: &[u32], salida: &mut [u32]) {
    for ((b, d), s) in base.iter().zip(dibujo).zip(salida) {
        let resto = 255 - (d >> 24);
        *s = match resto {
            255 => *b,
            0 => *d,
            _ => (0..4).fold(0, |r, i| {
                let canal = |v: u32| (v >> (i * 8)) & 255;
                r | (canal(*d) + (canal(*b) * resto + 127) / 255).min(255) << (i * 8)
            }),
        };
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::modelos::medidas::LIENZO_W;

    fn lisa(color: Punto) -> Imagen {
        Imagen { ancho: 43, alto: 133, puntos: vec![color; 43 * 133] }
    }

    #[test]
    fn desenfocar_un_color_parejo_no_lo_cambia() {
        let r = desenfocar(&lisa([200.0, 100.0, 50.0]), 4.5);
        assert!(r.puntos.iter().all(|p| (p[0] - 200.0).abs() < 0.1 && (p[2] - 50.0).abs() < 0.1));
    }

    #[test]
    fn el_texto_claro_se_lee_sobre_blanco_y_el_oscuro_sobre_negro() {
        let (ancho, alto) = (LIENZO_W as usize, 256);
        let molde = Molde { cubre: vec![1.0; ancho * alto], ancho, lado: Lado::Izquierda, escala: 1.0 };
        let medio = |v: Vec<u32>| v[128 * ancho + 28] & 255;
        assert!(medio(pintar(&lisa([255.0; 3]), &molde, Ambiente::nuevo(0, true))) < 90);
        assert!(medio(pintar(&lisa([0.0; 3]), &molde, Ambiente::nuevo(0, false))) > 160);
    }

    #[test]
    fn la_pildora_es_opaca_adentro_y_nada_afuera() {
        let img = Imagen { ancho: 550, alto: 42, puntos: vec![[120.0, 90.0, 60.0]; 550 * 42] };
        let t = std::time::Instant::now();
        let d = detras(&img, (1100.0, 84.0), 900, 90, 1.5, Ambiente::nuevo(0, true), false);
        println!("detrás: {:?}", t.elapsed());
        let p = Pildora { x: 50.0, y: 20.0, w: 900.0, h: 90.0, radio: 43.5, escala: 1.5, oscuro: true };
        let mut s = vec![0; 1000 * 130];
        p.pintar(&d, &mut s, 1000);
        println!("píldora: {:?}", t.elapsed());
        assert_eq!((s[0], s[60 * 1000 + 500] >> 24, s[21 * 1000 + 51]), (0, 255, 0));
        assert!(s.iter().all(|p| (p >> 16) & 255 <= p >> 24 && (p & 255) <= p >> 24));
    }

    #[test]
    fn la_isla_cuelga_del_borde_con_sus_curvas() {
        let img = Imagen { ancho: 260, alto: 24, puntos: vec![[120.0, 90.0, 60.0]; 260 * 24] };
        let d = detras(&img, (520.0, 48.0), 420, 54, 1.5, Ambiente::nuevo(0, true), true);
        let c = Colgante { borde: Borde::Arriba, medio: 250.0, w: 366.0, h: 54.0, radio: 27.0, union: 27.0, escala: 1.5, oscuro: true, limpia: true };
        let mut s = vec![0; 500 * 70];
        c.pintar(&d, &mut s, 500);
        let opaco = |x: usize, y: usize| s[y * 500 + x] >> 24;
        // Arriba es más ancha que el cuerpo; abajo termina redonda.
        assert_eq!((opaco(60, 0), opaco(45, 26), opaco(250, 0), opaco(250, 53), opaco(68, 53), opaco(30, 0)), (255, 0, 255, 255, 0, 0));
        assert!(s.iter().all(|p| (p >> 16) & 255 <= p >> 24));
    }

    #[test]
    fn el_panel_cuelga_del_borde_derecho() {
        let img = Imagen { ancho: 188, alto: 150, puntos: vec![[120.0, 90.0, 60.0]; 188 * 150] };
        let d = detras_en(&img, (376.0, 300.0), &Corte { x: 0.0, y: 0.0, ancla: (376.0, 150.0) }, 376, 300, 1.0, Ambiente::nuevo(0, true));
        let c = Colgante { borde: Borde::Derecha(376.0), medio: 150.0, w: 200.0, h: 372.0, radio: 18.0, union: 14.0, escala: 1.0, oscuro: true, limpia: false };
        let mut s = vec![0; 376 * 300];
        c.pintar(&d, &mut s, 376);
        let opaco = |x: usize, y: usize| s[y * 376 + x] >> 24;
        // Esquinas redondas adentro; junto al borde, las curvas que lo unen arriba y abajo.
        assert_eq!((opaco(200, 150), opaco(5, 51), opaco(5, 150), opaco(375, 45), opaco(363, 38), opaco(375, 254), opaco(375, 33), opaco(100, 40)), (255, 0, 255, 255, 0, 255, 0, 0));
    }

    #[test]
    fn encima_respeta_la_opacidad() {
        let mut s = [0; 3];
        encima(&[0xFF102030; 3], &[0, 0xFFAABBCC, 0x80808080], &mut s);
        assert_eq!((s[0], s[1], s[2] >> 24), (0xFF102030, 0xFFAABBCC, 255));
    }
}
