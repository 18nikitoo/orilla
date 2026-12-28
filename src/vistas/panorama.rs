//! Windows + Tab: escritorios en el borde izquierdo y las ventanas grandes a la derecha.
use super::lienzo::{Dibujante, Foto, Hacia, Letra};
use super::pluma::{Pluma, al_medio};
use super::selector::{Tarjeta, cara};
use crate::modelos::campo::Campo;
use crate::modelos::config::Color;
use crate::modelos::medidas::Caja;
use crate::modelos::panorama::{Letras, MINI_H, PANEL_W, Parte, Plano};

const TITULO: Letra = Letra::nueva(15, 700);
const NOMBRE: Letra = Letra::nueva(12, 600);
const NUEVO: Letra = Letra::nueva(13, 600);
const MAS: Letra = Letra::nueva(18, 400);
const VENTANA: Letra = Letra::nueva(14, 600);
const BUSCAR: Letra = Letra::nueva(15, 600);
const CERRAR: Letra = Letra::nueva(12, 600);
const QUITAR: Letra = Letra::nueva(11, 600);
const UNION: f32 = 18.0;
const ESQUINA: f32 = 26.0;

/// Una ventana, y dónde está.
pub struct Abierta {
    pub t: Tarjeta,
    pub minimizada: bool,
    /// Qué parte de su pantalla ocupa.
    pub zona: Option<[f32; 4]>,
    /// Ancho dividido por alto. 0: no se sabe.
    pub forma: f32,
    pub escritorio: usize,
    /// Por lo que se encuentra al buscar.
    pub busca: String,
}

/// Lo que se está mostrando.
#[derive(Default)]
pub struct Datos {
    pub escritorios: Vec<String>,
    pub actual: usize,
    pub mirando: usize,
    /// La que estaba en uso al abrir.
    pub frente: isize,
    pub ventanas: Vec<Abierta>,
    /// Las que se ven a la derecha, en orden.
    pub lista: Vec<usize>,
    pub elegida: usize,
    pub campo: Campo,
}

/// Cómo va cada movimiento, de 0 a 1, y dónde está el mouse.
pub struct Momento<'a> {
    pub panel: f32,
    pub crece: f32,
    pub buscar: f32,
    pub sobre: Option<Parte>,
    /// Qué tan a la vista está el botón que aparece bajo el mouse.
    pub boton: f32,
    /// Dónde está el teclado, si no es la búsqueda.
    pub foco: Option<Parte>,
    pub cursor: bool,
    /// El fondo de pantalla, con su ancho y su alto.
    pub fondo: Option<&'a (Foto, f32, f32)>,
}

/// Los colores que solo se usan aquí.
struct Tonos {
    ventana: Color,
    solido: Color,
    borde_fuerte: Color,
}

pub fn letras(p: &Pluma) -> Letras {
    let boton = |t: &str, l: Letra, x: f32, y: f32| (p.ancho(t, l) + 2.0 * x, p.alto(l) + 2.0 * y);
    Letras { titulo: p.alto(TITULO), nombre: p.alto(NOMBRE), nuevo: p.alto(NUEVO) + 20.0, cerrar: boton("Cerrar", CERRAR, 11.0, 5.0), quitar: boton("Quitar", QUITAR, 9.0, 3.0) }
}

pub fn dibujar(p: &Pluma, x: &Datos, l: &Plano, m: &Momento) {
    let oscuro = p.a.oscuro;
    let tenir = |c: u32| p.a.ambiente.tenir(Color::rgb(c));
    let tonos = if oscuro {
        Tonos { ventana: tenir(0x35322E), solido: tenir(0x262421), borde_fuerte: Color::rgb(0xF4F3EE).con(0.35) }
    } else {
        Tonos { ventana: tenir(0xDDD6CB), solido: tenir(0xFAF9F5), borde_fuerte: Color::TINTA.con(0.3) }
    };
    p.d.recortado(&l.zona, || p.d.crecido(0.97 + 0.03 * m.crece, l.centro.0, l.centro.1, 0.0, || {
        for (i, k) in x.lista.iter().enumerate().take(l.ventanas.len()) {
            let c = l.ventanas[i];
            if c.y < l.zona.y + l.zona.h && c.y + c.h > l.zona.y {
                ventana(p, &x.ventanas[*k], &c, l, i == x.elegida && !matches!(m.foco, Some(Parte::Nuevo | Parte::Quitar(_))), &tonos);
                if matches!(m.sobre, Some(Parte::Ventana(n) | Parte::Cerrar(n)) if n == i) {
                    boton(p, "Cerrar", CERRAR, &l.cerrar(i), m.sobre == Some(Parte::Cerrar(i)), m.boton, &tonos);
                }
            }
        }
    }));
    if x.lista.is_empty() {
        let que = if x.campo.vacio() { "No hay ventanas en este escritorio" } else { "Ninguna ventana se llama así" };
        p.texto(que, BUSCAR.al(Hacia::Centro), &l.zona, p.a.suave);
    }
    p.d.transformado(1.0, -PANEL_W * (1.0 - m.panel), 0.0, || panel(p, x, l, m, &tonos));
    if m.buscar > 0.0 {
        buscar(p, &x.campo, &Caja { y: -1.1 * l.buscar.h * (1.0 - m.buscar), ..l.buscar }, m, &tonos);
    }
}

/// Llena la caja, y si sobra se ve desde arriba.
fn foto(d: &Dibujante, (f, w, h): &(Foto, f32, f32), c: &Caja, radio: f32, al_centro: bool) {
    let k = (c.w / w).max(c.h / h);
    let (w, h) = (w * k, h * k);
    d.imagen_en(f, &Caja { x: c.x + (c.w - w) / 2.0, y: if al_centro { c.y + (c.h - h) / 2.0 } else { c.y }, w, h }, c, radio);
}

fn ventana(p: &Pluma, v: &Abierta, c: &Caja, l: &Plano, elegida: bool, tonos: &Tonos) {
    let vista = p.calza(&Caja { h: l.alto, ..*c });
    if elegida {
        p.d.canto(&vista.crecida(7.0), 21.0, 4.0, &[(0.0, p.a.acento), (1.0, p.a.acento)]);
    }
    p.d.redondeado(&vista, 14.0, tonos.ventana);
    match &v.t.foto {
        Some(f) => foto(p.d, f, &vista, 14.0, false),
        None => cara(p, &v.t, &al_medio(&vista, 56.0), 6.0, 30, p.a.texto),
    }
    // Ícono y título, juntos al medio.
    let pie = Caja { x: c.x + 4.0, y: c.y + l.alto + 8.0, w: c.w - 8.0, h: 28.0 };
    let texto = p.ancho(&v.t.titulo, VENTANA).min(pie.w - 30.0).max(0.0);
    let x = pie.x + (pie.w - 30.0 - texto) / 2.0;
    cara(p, &v.t, &p.calza(&Caja { x, y: pie.y + 3.0, w: 22.0, h: 22.0 }), 6.0, 14, p.a.texto);
    p.texto(&v.t.titulo, VENTANA, &Caja { x: x + 30.0, w: texto + 0.5, ..pie }, p.a.texto);
}

fn boton(p: &Pluma, texto: &str, l: Letra, c: &Caja, encima: bool, opacidad: f32, tonos: &Tonos) {
    p.d.con_opacidad(opacidad, || {
        p.fondo(c, c.h / 2.0, if encima { p.a.acento } else { tonos.solido });
        p.texto(texto, l.al(Hacia::Centro), c, if encima { p.sobre_acento } else { p.a.texto });
    });
}

/// Con el teclado encima.
fn enfocado(p: &Pluma, c: &Caja, radio: f32) {
    p.d.canto(&c.crecida(4.0), radio + 4.0, 2.0, &[(0.0, p.a.acento), (1.0, p.a.acento)]);
}

fn panel(p: &Pluma, x: &Datos, l: &Plano, m: &Momento, tonos: &Tonos) {
    let (d, a) = (p.d, &p.a);
    let c = p.calza(&l.panel);
    let (u, q, r) = (UNION, ESQUINA, c.w);
    let (y0, y1) = (c.y, c.y + c.h);
    let forma = format!("M0 {}A{u} {u} 0 0 0 {u} {y0}H{}A{q} {q} 0 0 1 {r} {}V{}A{q} {q} 0 0 1 {} {y1}H{u}A{u} {u} 0 0 0 0 {}Z", y0 - u, r - q, y0 + q, y1 - q, r - q, y1 + u);
    if a.vidrio {
        let (arriba, abajo) = if a.oscuro { (a.ambiente.tenir(Color::rgb(0x3E3A35).con(0.74)), a.ambiente.tenir(Color::rgb(0x1E1C19).con(0.7))) } else { (Color::BLANCO.con(0.86), Color::BLANCO.con(0.6)) };
        d.forma_degradada(&forma, &Caja { x: 0.0, y: y0 - u, w: r, h: c.h + 2.0 * u }, &[(0.0, arriba), (0.34, abajo)]);
    } else {
        d.forma(&forma, 0.0, 0.0, a.panel);
    }
    p.linea("Escritorios", TITULO, l.titulo.x, l.titulo.y, l.titulo.w, a.texto);
    let buscando = !x.campo.vacio();
    d.recortado(&l.lista, || {
        for (i, c) in l.escritorios.iter().enumerate() {
            let elegido = i == x.mirando && !buscando;
            let encima = matches!(m.sobre, Some(Parte::Escritorio(n) | Parte::Quitar(n)) if n == i);
            escritorio(p, x, i, c, m, (elegido, encima), tonos);
            if encima && x.escritorios.len() > 1 || m.foco == Some(Parte::Quitar(i)) {
                let toca = m.sobre == Some(Parte::Quitar(i));
                boton(p, "Quitar", QUITAR, &l.quitar(i), toca, if encima { m.boton } else { 1.0 }, tonos);
                if m.foco == Some(Parte::Quitar(i)) {
                    enfocado(p, &l.quitar(i), l.quitar(i).h / 2.0);
                }
            }
        }
    });
    let c = &l.nuevo;
    p.fondo(c, 12.0, if m.sobre == Some(Parte::Nuevo) { a.gota_fuerte } else { a.gota });
    let (mas, texto) = (p.ancho("+", MAS), p.ancho("Nuevo", NUEVO));
    let x0 = c.x + (c.w - mas - 8.0 - texto) / 2.0;
    p.texto("+", MAS, &Caja { x: x0, w: mas + 1.0, ..*c }, a.texto);
    p.texto("Nuevo", NUEVO, &Caja { x: x0 + mas + 8.0, w: texto + 1.0, ..*c }, a.texto);
    if m.foco == Some(Parte::Nuevo) {
        enfocado(p, c, 12.0);
    }
}

fn escritorio(p: &Pluma, x: &Datos, i: usize, c: &Caja, m: &Momento, (elegido, encima): (bool, bool), tonos: &Tonos) {
    let (d, a) = (p.d, &p.a);
    let mini = p.calza(&Caja { h: MINI_H, ..*c });
    let borde = if elegido { Some(a.acento) } else if encima { Some(tonos.borde_fuerte) } else { None };
    if let Some(color) = borde {
        d.canto(&mini.crecida(2.0), 14.0, 2.0, &[(0.0, color), (1.0, color)]);
    }
    match m.fondo {
        Some(f) => foto(d, f, &mini, 12.0, true),
        None => d.redondeado(&mini, 12.0, a.gota),
    }
    let r = 12.0;
    let (l, t, w, h) = (mini.x, mini.y, mini.w, mini.h);
    let suyas: Vec<_> = x.ventanas.iter().filter(|v| v.escritorio == i && !v.minimizada).filter_map(|v| Some((v, v.zona?))).collect();
    if !suyas.is_empty() {
        let forma = format!("M{} {t}H{}A{r} {r} 0 0 1 {} {}V{}A{r} {r} 0 0 1 {} {}H{}A{r} {r} 0 0 1 {l} {}V{}A{r} {r} 0 0 1 {} {t}Z", l + r, l + w - r, l + w, t + r, t + h - r, l + w - r, t + h, l + r, t + h - r, t + r, l + r);
        d.con_forma(&forma, 1.0, || {
            // Llegan de la más reciente a la más antigua: esa va encima.
            for (v, z) in suyas.iter().rev() {
                let e = Caja { x: l + z[0] * w, y: t + z[1] * h, w: z[2] * w, h: z[3] * h };
                d.redondeado(&e, 4.0, tonos.ventana);
                match &v.t.foto {
                    Some(f) => foto(d, f, &e, 4.0, false),
                    None => cara(p, &v.t, &al_medio(&e, 16.0), 6.0, 10, a.suave),
                }
            }
        });
    }
    if m.foco == Some(Parte::Escritorio(i)) {
        enfocado(p, c, 0.0);
    }
    let color = if elegido || encima { a.texto } else { a.suave };
    let pie = Caja { y: c.y + MINI_H + 6.0, h: c.h - MINI_H - 6.0, ..*c };
    let punto = if i == x.actual && x.escritorios.len() > 1 { 12.0 } else { 0.0 };
    let texto = p.ancho(&x.escritorios[i], NOMBRE).min(pie.w - punto);
    let x0 = pie.x + (pie.w - punto - texto) / 2.0;
    if punto > 0.0 {
        d.redondeado(&Caja { x: x0, y: pie.y + pie.h / 2.0 - 3.0, w: 6.0, h: 6.0 }, 3.0, a.acento);
    }
    p.texto(&x.escritorios[i], NOMBRE, &Caja { x: x0 + punto, w: texto + 0.5, ..pie }, color);
}

/// Se ve recién al escribir.
fn buscar(p: &Pluma, campo: &Campo, c: &Caja, m: &Momento, tonos: &Tonos) {
    let (l, r, t, b, u, q) = (c.x, c.x + c.w, c.y, c.y + c.h, UNION, 20.0);
    let forma = format!("M{} {t}H{}A{u} {u} 0 0 0 {r} {}V{}A{q} {q} 0 0 1 {} {b}H{}A{q} {q} 0 0 1 {l} {}V{}A{u} {u} 0 0 0 {} {t}Z", l - u, r + u, t + u, b - q, r - q, l + q, b - q, t + u, l - u);
    p.d.forma(&forma, 0.0, 0.0, tonos.solido);
    let dentro = Caja { x: l + 20.0, w: c.w - 40.0, ..*c };
    let en = |i: usize| p.ancho(&campo.hasta(i), BUSCAR);
    let total = en(campo.largo());
    // Al medio mientras quepa. Si no, siempre se ve donde se escribe.
    let x0 = if total <= dentro.w { dentro.x + (dentro.w - total) / 2.0 } else { dentro.x - (en(campo.cursor()) - dentro.w).max(0.0) };
    p.d.recortado(&dentro.crecida(1.0), || {
        let r = campo.elegido();
        if !r.is_empty() {
            p.d.redondeado(&Caja { x: x0 + en(r.start), y: c.y + c.h / 2.0 - 10.0, w: en(r.end) - en(r.start), h: 20.0 }, 0.0, p.a.acento.con(0.45));
        }
        p.texto(&campo.texto(), BUSCAR, &Caja { x: x0, w: total + 10.0, ..dentro }, p.a.texto);
        if m.cursor && m.foco.is_none() {
            p.d.redondeado(&Caja { x: x0 + en(campo.cursor()), y: c.y + c.h / 2.0 - 10.0, w: 1.0, h: 20.0 }, 0.0, p.a.texto);
        }
    });
}
