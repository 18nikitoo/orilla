//! El panel de pendientes: las tareas por fecha y las notas.
use super::lienzo::{Hacia, Letra};
use super::panel::{Datos, MAS, ancho_enlace, aviso, boton, casilla, en, enlace, letra_tarea, nada, titulo};
use super::pluma::{CHICA, CHICA_FUERTE, FUERTE, LETRA_CUADRO, MINI, Pluma, TITULO};
use crate::modelos::isla::{Cuadro, Lista, Toca};
use crate::modelos::medidas::Caja;
use crate::modelos::paneles::{EnPanel, Ficha, Pestana};
use crate::modelos::pendientes::{Tarea, grupos};

const W: f32 = 340.0;
/// De arriba hasta donde parte la pestaña, y el aire de abajo.
const ARRIBA: f32 = 16.0 + 32.0 + 12.0 + 38.0 + 12.0;
const ABAJO: f32 = 14.0;
const AVISO: f32 = 36.0;
const LINEA: f32 = 18.2;
/// Hechas a la vista sin desplegar.
const HECHAS: usize = 3;
pub const LINEA_NOTA: f32 = 20.8;
/// Del borde del cuadro de la nota a lo escrito.
pub const AIRE_NOTA: (f32, f32) = (14.0, 12.0);

pub fn alto(p: &mut Pluma, x: &Datos) -> f32 {
    let mut h = 0.0;
    p.medir(|p| {
        h = match x.pestana {
            Pestana::Tareas => hasta_lista(p, x) + if x.tareas.is_empty() { vacio(p, x, &Caja { x: 0.0, y: 0.0, w: W, h: 0.0 }) } else { tareas(p, x, 0.0, 0.0) },
            Pestana::Notas if x.en_nota => 340.0,
            Pestana::Notas => 42.0 + if x.notas.is_empty() { vacio(p, x, &Caja { x: 0.0, y: 0.0, w: W, h: 0.0 }) } else { notas(p, x, 0.0, 0.0) },
        }
    });
    ARRIBA + h + ABAJO + if x.aviso.is_some() { 12.0 + AVISO } else { 0.0 }
}

/// El cuadro para anotar, y lo que se entendió.
fn hasta_lista(p: &Pluma, x: &Datos) -> f32 {
    40.0 + 2.0 * p.fino() + 10.0 + if x.pista.is_empty() { 0.0 } else { 22.0 }
}

pub fn dibujar(p: &mut Pluma, x: &Datos, c: &Caja) {
    let (izq, y) = (c.x + 16.0, c.y + 16.0);
    let faltan = x.tareas.iter().filter(|t| t.hecha.is_none()).count();
    titulo(p, "Pendientes", &Caja { x: izq, y, w: 200.0, h: 32.0 });
    if faltan > 0 {
        p.texto(&format!("{faltan} por hacer"), CHICA_FUERTE.al(Hacia::Derecha), &Caja { x: izq + W - 140.0, y, w: 140.0, h: 32.0 }, p.acento_texto);
    }
    pestanas(p, x, &Caja { x: izq, y: y + 44.0, w: W, h: 38.0 });
    let mut resto = Caja { x: izq, y: c.y + ARRIBA, w: W, h: c.h - ARRIBA - ABAJO };
    if x.aviso.is_some() {
        resto.h -= 12.0 + AVISO;
        aviso(p, x, &Caja { x: izq, y: c.y + c.h - ABAJO - AVISO, w: W, h: AVISO }, 14.0);
    }
    let barra = p.a.gota_fuerte;
    match x.pestana {
        Pestana::Tareas => {
            let h = p.cuadro(&x.escrito(Cuadro::Tarea, "Anota algo… mañana a las 18:00"), izq, resto.y, W, Some((en(EnPanel::Agregar), &[MAS])));
            p.linea(&x.pista, CHICA, izq + 12.0, resto.y + h + 6.0, W - 12.0, p.a.suave);
            let baja = hasta_lista(p, x);
            let l = Caja { y: resto.y + baja, h: resto.h - baja, ..resto };
            if x.tareas.is_empty() {
                vacio(p, x, &l);
            } else {
                p.deslizable(Lista::Panel, izq, l.y, W + 8.0, l.h, x.baja, barra, &|p, y, _| tareas(p, x, izq, y));
            }
        }
        Pestana::Notas if x.en_nota => editor(p, x, &resto),
        Pestana::Notas => {
            boton(p, EnPanel::NotaNueva, "Nueva nota", Caja { h: 32.0, ..resto });
            let l = Caja { y: resto.y + 42.0, h: resto.h - 42.0, ..resto };
            if x.notas.is_empty() {
                vacio(p, x, &l);
            } else {
                p.deslizable(Lista::Panel, izq, l.y, W + 8.0, l.h, x.baja, barra, &|p, y, _| notas(p, x, izq, y));
            }
        }
    }
}

fn pestanas(p: &mut Pluma, x: &Datos, c: &Caja) {
    p.gota(c, 12.0, false);
    let w = (c.w - 12.0) / 2.0;
    for (i, (cual, nombre)) in [(Pestana::Tareas, "Tareas"), (Pestana::Notas, "Notas")].into_iter().enumerate() {
        let b = Caja { x: c.x + 4.0 + i as f32 * (w + 4.0), y: c.y + 4.0, w, h: 30.0 };
        let t = en(EnPanel::Pestana(cual));
        let color = if x.pestana == cual {
            p.lleno(&b, 9.0, false);
            p.sobre_acento
        } else if p.encima(&t) {
            p.a.texto
        } else {
            p.a.suave
        };
        p.texto(nombre, FUERTE.al(Hacia::Centro), &b, color);
        p.zona(b, t);
    }
}

fn vacio(p: &Pluma, x: &Datos, c: &Caja) -> f32 {
    if x.pestana == Pestana::Tareas {
        nada(p, "Nada pendiente", "Escribe algo arriba. Si pones una hora, Orilla te avisa.", c)
    } else {
        nada(p, "Sin notas", "Guarda ideas, textos o lo que quieras recordar. Quedan solo en tu equipo.", c)
    }
}

// --- Tareas ---

fn tareas(p: &mut Pluma, x: &Datos, izq: f32, y: f32) -> f32 {
    let mut van = y;
    let g = grupos(&x.tareas, x.ahora);
    for (cual, (nombre, filas)) in ["Hoy", "Después", "Sin fecha", "Hechas"].into_iter().zip(&g).enumerate() {
        if filas.is_empty() {
            continue;
        }
        if van > y {
            van += 14.0;
        }
        let hechas = cual == 3;
        let h = if hechas { 24.0 } else { 22.0 };
        p.texto(nombre, CHICA_FUERTE, &Caja { x: izq, y: van, w: 160.0, h }, p.a.suave);
        if hechas {
            let w = ancho_enlace(p, "Borrar hechas");
            enlace(p, EnPanel::BorrarHechas, "Borrar hechas", izq + W - w, van);
        }
        van += h;
        let ver = if hechas && !x.todas_las_hechas { HECHAS } else { usize::MAX };
        for i in filas.iter().take(ver) {
            van += 6.0 + fila(p, x, *i, izq, van + 6.0);
        }
        if hechas && filas.len() > HECHAS {
            let texto = if x.todas_las_hechas { "Ver menos".into() } else { format!("Ver {} más", filas.len() - HECHAS) };
            enlace(p, EnPanel::VerHechas, &texto, izq, van + 6.0);
            van += 30.0;
        }
    }
    van - y
}

fn fila(p: &mut Pluma, x: &Datos, i: usize, izq: f32, y: f32) -> f32 {
    let t = &x.tareas[i];
    let (marca, texto, resto) = (en(EnPanel::Casilla(i)), en(EnPanel::Texto(i)), en(EnPanel::Fila(i)));
    let encima = [marca, texto, resto].iter().any(|t| p.encima(t));
    if x.edita(t) {
        return edicion(p, x, t, izq, y, encima, resto);
    }
    let hecha = t.hecha.is_some();
    let fecha = t.corta(x.ahora);
    let lf = Letra::nueva(12, if t.tarde(x.ahora) { 700 } else { 400 });
    let wf = if fecha.is_empty() { 0.0 } else { p.ancho(&fecha, lf) } + 14.0;
    let wt = W - 40.0 - wf;
    let (l, color) = letra_tarea(p, hecha);
    let ht = p.d.alto_parrafo(&t.texto, l, wt - 6.0, LINEA, 99);
    let h = (22.0 + ht).max(42.0);
    if p.mide {
        return h;
    }
    let c = Caja { x: izq, y, w: W, h };
    p.gota(&c, 14.0, encima);
    p.zona(c, resto);
    casilla(p, i, hecha, Caja { w: 40.0, ..c }, (izq + 21.0, y + h / 2.0));
    p.parrafo(&t.texto, l, izq + 40.0, y + (h - ht) / 2.0, wt - 6.0, LINEA, 99, color);
    if !hecha {
        p.zona(Caja { x: izq + 40.0, w: wt, ..c }, texto);
    }
    p.texto(&fecha, lf, &Caja { x: izq + W - wf, w: wf, ..c }, p.acento_texto);
    h
}

/// El texto pasa a ser un cuadro, con lo que se puede hacer debajo.
fn edicion(p: &mut Pluma, x: &Datos, t: &Tarea, izq: f32, y: f32, encima: bool, resto: Toca) -> f32 {
    let c = Caja { x: izq, y, w: W, h: 77.3 };
    if p.mide {
        return c.h;
    }
    p.gota(&c, 14.0, encima);
    let borde = p.calza(&c);
    p.d.canto(&borde, 14.0, 1.5, &[(0.0, p.a.acento), (1.0, p.a.acento)]);
    p.zona(c, resto);
    p.zona(Caja { h: 34.0, ..c }, Toca::Cuadro(Cuadro::Editar));
    p.escrito(&x.escrito(Cuadro::Editar, ""), Caja { x: izq + 14.0, y: y + 10.0, w: W - 28.0, h: 19.3 });
    let (mut bx, by) = (izq + 12.0, y + 39.3);
    let quitar = p.ancho("Eliminar", CHICA_FUERTE) + 22.0;
    let fichas: Vec<(Ficha, &str)> = if x.a_claude {
        x.chats.iter().take(3).enumerate().map(|(i, c)| (Ficha::Chat(i), c.1.as_str())).collect()
    } else {
        let mut f = vec![(Ficha::Hoy, "Hoy"), (Ficha::Manana, "Mañana")];
        if t.fecha.is_some() {
            f.push((Ficha::SinFecha, "Sin fecha"));
        }
        if !x.chats.is_empty() {
            f.push((Ficha::AClaude, "A Claude"));
        }
        f
    };
    // Los nombres de los chats se achican hasta que quepan.
    let anchos: Vec<f32> = fichas.iter().map(|f| p.ancho(f.1, CHICA_FUERTE)).collect();
    let cabe = W - 24.0 + 6.0 - 28.0 * fichas.len() as f32;
    let achica = (cabe / anchos.iter().sum::<f32>()).min(1.0);
    for ((f, nombre), w) in fichas.into_iter().zip(anchos) {
        let b = Caja { x: bx, y: by, w: w * achica + 22.0, h: 28.0 };
        p.fondo(&b, 14.0, p.a.gota_fuerte);
        ficha(p, f, nombre, &b, false);
        bx += b.w + 6.0;
    }
    if !x.a_claude {
        ficha(p, Ficha::Eliminar, "Eliminar", &Caja { x: izq + W - 12.0 - quitar, y: by, w: quitar, h: 28.0 }, true);
    }
    c.h
}

fn ficha(p: &mut Pluma, f: Ficha, nombre: &str, b: &Caja, aparte: bool) {
    let t = en(EnPanel::Ficha(f));
    let color = if aparte { p.acento_texto } else { p.a.texto };
    p.texto(nombre, CHICA_FUERTE, &Caja { x: b.x + 11.0, w: b.w - 21.0, ..*b }, color);
    if p.encima(&t) {
        p.fondo(&Caja { x: b.x + 11.0, y: b.y + 21.0, w: b.w - 22.0, h: 1.0 }, 0.0, color);
    }
    p.zona(*b, t);
}

// --- Notas ---

fn notas(p: &mut Pluma, x: &Datos, izq: f32, y: f32) -> f32 {
    let mut van = y;
    let (lb, ls) = (p.alto(TITULO), p.alto(CHICA));
    for (i, n) in x.notas.iter().enumerate() {
        if i > 0 {
            van += 6.0;
        }
        let (nombre, resto) = n.lineas();
        let h = 22.0 + lb + if resto.is_empty() { 0.0 } else { 2.0 + ls };
        if !p.mide {
            let t = en(EnPanel::Nota(i));
            let c = Caja { x: izq, y: van, w: W, h };
            p.gota(&c, 14.0, p.encima(&t));
            let fecha = n.fecha(x.ahora);
            let wf = p.ancho(&fecha, MINI);
            p.linea(&nombre, TITULO, izq + 14.0, van + 11.0, W - 38.0 - wf, p.a.texto);
            p.linea(&fecha, MINI, izq + W - 14.0 - wf, van + 11.0 + 1.8, wf + 1.0, p.a.suave);
            p.linea(&resto, CHICA, izq + 14.0, van + 13.0 + lb, W - 28.0, p.a.suave);
            p.zona(c, t);
        }
        van += h;
    }
    van - y
}

fn editor(p: &mut Pluma, x: &Datos, c: &Caja) {
    enlace(p, EnPanel::VolverANotas, "Volver a las notas", c.x, c.y);
    let w = ancho_enlace(p, "Eliminar");
    enlace(p, EnPanel::QuitarNota, "Eliminar", c.x + c.w - w, c.y);
    let caja = Caja { y: c.y + 32.0, h: c.h - 32.0, ..*c };
    let (e, fino) = (x.escrito(Cuadro::Nota, "Escribe aquí. Se guarda solo."), p.fino());
    p.fondo(&caja, 14.0, p.a.gota);
    let borde = if e.foco { p.a.acento } else { p.a.borde };
    let hoja = p.calza(&caja);
    p.d.canto(&hoja, 14.0, fino, &[(0.0, borde), (1.0, borde)]);
    p.zona(caja, Toca::Cuadro(Cuadro::Nota));
    let ver = caja.crecida(-fino);
    let (ax, ay) = AIRE_NOTA;
    let texto = e.campo.texto();
    let d = p.d;
    // Con barra, el texto se angosta para dejarle su lugar.
    let ancho = ver.w - 2.0 * ax;
    let armar = |w: f32| d.tendido_largo(&texto, LETRA_CUADRO, w, LINEA_NOTA);
    let Some(mut t) = armar(ancho) else { return };
    let cabe = t.alto() + 2.0 * ay <= ver.h + 0.5;
    let ancho = if cabe { ancho } else { ancho - 6.0 };
    if !cabe {
        let Some(otro) = armar(ancho) else { return };
        t = otro;
    }
    let total = t.alto() + 2.0 * ay;
    let tope = (total - ver.h).max(0.0);
    let baja = x.baja_nota.clamp(0.0, tope);
    let (x0, y0) = (ver.x + ax, ver.y + ay - baja);
    d.recortado(&ver, || {
        let r = e.campo.elegido();
        if e.foco && !r.is_empty() {
            let (a, b) = (e.campo.a_u16(r.start), e.campo.a_u16(r.end));
            for q in t.trozo(a, b - a) {
                d.redondeado(&Caja { x: x0 + q.x, y: y0 + q.y, ..q }, 0.0, p.a.acento.con(0.45));
            }
        }
        if texto.is_empty() {
            d.parrafo(e.pista, LETRA_CUADRO, &Caja { x: x0, y: y0, w: ancho, h: LINEA_NOTA }, LINEA_NOTA, 1, p.a.suave);
        } else {
            d.poner(&t, x0, y0, p.a.texto);
        }
        if e.foco && e.cursor {
            let (cx, cy) = t.punto(e.campo.a_u16(e.campo.cursor()));
            d.redondeado(&Caja { x: x0 + cx, y: y0 + cy + (LINEA_NOTA - 17.0) / 2.0, w: 1.0, h: 17.0 }, 0.0, p.a.texto);
        }
    });
    p.cuadros.push((Caja { x: ver.x + ax, y: ver.y, w: ancho, h: ver.h }, Cuadro::Nota, baja));
    if tope > 0.0 {
        p.listas.push((ver, Lista::Nota, tope));
        let h = (ver.h * ver.h / total).max(18.0);
        p.fondo(&Caja { x: ver.x + ver.w - 6.0, y: ver.y + (ver.h - h) * baja / tope, w: 6.0, h }, 3.0, p.a.gota_fuerte);
    }
}
