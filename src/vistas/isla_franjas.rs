//! Lo que baja solo en la isla: avisos, anotar una tarea, lo que Claude pide y los
//! recordatorios. Cada una devuelve su alto.
use super::isla::{Datos, EnAviso, GRANDE_W};
use super::isla_claude::{FLECHA_ARRIBA, flor};
use super::lienzo::{Hacia, Letra};
use super::mascota::{self, Postura};
use super::pluma::*;
use crate::modelos::config::Color;
use crate::modelos::isla::*;
use crate::modelos::medidas::Caja;
use crate::modelos::solicitudes::Tipo;

const GUARDAR: &[&str] = &["M20 5v6a3 3 0 0 1-3 3H5M9 10l-4 4 4 4"];
const BAJAR: &[&str] = &["M12 4v11M7 10.5l5 5 5-5M5 20h14"];
const DESPERTADOR: &[&str] = &["M4 13a8 8 0 1 0 16 0a8 8 0 1 0 -16 0", "M12 9v4l2.5 2M5 3.5 2.5 6M19 3.5 21.5 6"];
const B: Letra = Letra::nueva(14, 700);
const BOTON: Letra = Letra::nueva(12, 700);

pub fn toast(p: &mut Pluma, x: &Datos, izq: f32, y: f32, postura: Option<&Postura>) -> f32 {
    let t = &x.toast;
    let responder = if t.responder { p.ancho("Responder", CHICA_FUERTE) + 26.0 } else { 0.0 };
    let w = GRANDE_W - 20.0 - if t.responder { responder + 12.0 } else { 0.0 };
    let ver = p.ancho("Ver", CHICA_FUERTE) + 24.0;
    let tw = w - 24.0 - 40.0 - 24.0 - ver;
    let h1 = p.alto(B);
    let mut hd = 0.0;
    p.medir(|p| hd = p.parrafo(&t.detalle, CHICA, 0.0, 0.0, tw, 16.2, 2, p.a.suave));
    let mascota_h = 40.0 * 19.0 / 18.0;
    let texto = h1 + if t.detalle.is_empty() { 0.0 } else { 2.0 + hd };
    let c = Caja { x: izq + 10.0, y: y + 2.0, w, h: 20.0 + texto.max(mascota_h) };
    p.gota(&c, 16.0, p.encima(&Toca::Toast));
    p.zona(c, Toca::Toast);
    if let Some(postura) = postura {
        mascota::dibujar(p.d, &p.a, postura, &Caja { x: c.x + 10.0, y: c.y + (c.h - mascota_h) / 2.0, w: 40.0, h: mascota_h });
    }
    let (tx, ty) = (c.x + 62.0, c.y + (c.h - texto) / 2.0);
    p.linea(&t.titulo, B, tx, ty, tw, p.a.texto);
    p.parrafo(&t.detalle, CHICA, tx, ty + h1 + 2.0, tw, 16.2, 2, p.a.suave);
    let hv = p.alto(CHICA_FUERTE) + 10.0;
    let v = Caja { x: c.x + c.w - 14.0 - ver, y: c.y + (c.h - hv) / 2.0, w: ver, h: hv };
    p.lleno(&v, 13.0f32.min(hv / 2.0), false);
    p.texto("Ver", CHICA_FUERTE.al(Hacia::Centro), &v, p.sobre_acento);
    let alto = c.h + 12.0;
    if t.responder {
        p.boton(Toca::Responder, "Responder", Caja { x: c.x + c.w + 10.0, y: y + (alto - 42.0) / 2.0, w: responder, h: 34.0 }, 17.0, Tono::Suave, CHICA_FUERTE);
    }
    alto
}

pub fn anotar(p: &mut Pluma, x: &Datos, izq: f32, y: f32) -> f32 {
    let e = Escrito { cual: Cuadro::Anotar, campo: &x.campos[&Cuadro::Anotar], pista: "Anota algo… mañana a las 18:00", foco: x.foco == Some(Cuadro::Anotar), cursor: x.cursor };
    let alto = p.cuadro(&e, izq + 14.0, y + 4.0, GRANDE_W - 28.0, Some((Toca::Guardar, GUARDAR)));
    let y = y + 4.0 + alto;
    let pie = Caja { x: izq + 18.0, y, w: GRANDE_W - 32.0, h: 38.0 };
    let ye = pie.y + (34.0 - p.alto(CHICA_FUERTE) - 12.0) / 2.0;
    let hasta = p.enlace(Toca::VerPendientes, "Ver pendientes", izq + GRANDE_W - 14.0, ye);
    let (l, color) = if x.anotado { (CHICA_FUERTE, p.a.texto) } else { (CHICA, p.a.suave) };
    p.texto(&x.pista_anotar, l, &Caja { h: 34.0, w: hasta - 12.0 - pie.x, ..pie }, color);
    42.0 + alto
}

/// Ícono a la izquierda, título y detalle. Devuelve el alto y dónde terminan los textos.
fn arriba(p: &mut Pluma, izq: f32, y: f32, tw: f32, titulo: &str, detalle: &str, lineas: usize) -> f32 {
    let (mut ht, mut hd) = (0.0, 0.0);
    p.medir(|p| {
        ht = p.parrafo(titulo, B, 0.0, 0.0, tw, p.alto(B), 2, p.a.texto);
        hd = if detalle.is_empty() { 0.0 } else { p.parrafo(detalle, CHICA, 0.0, 0.0, tw, 16.2, lineas, p.a.suave) };
    });
    let textos = ht + 2.0 + hd;
    let h = textos.max(38.0);
    p.fondo(&Caja { x: izq + 14.0, y: y + 6.0 + (h - 38.0) / 2.0, w: 38.0, h: 38.0 }, 12.0, p.a.ambiente.acento().con(0.18));
    let ty = y + 6.0 + (h - textos) / 2.0;
    p.parrafo(titulo, B, izq + 64.0, ty, tw, p.alto(B), 2, p.a.texto);
    p.parrafo(detalle, CHICA, izq + 64.0, ty + ht + 2.0, tw, 16.2, lineas, p.a.suave);
    h + 6.0
}

fn con_mayuscula(t: &str) -> String {
    let mut letras = t.chars();
    letras.next().map_or(String::new(), |l| l.to_uppercase().chain(letras).collect())
}

fn botones(p: &mut Pluma, l: &[(Toca, &str, Tono)], izq: f32, y: f32) -> f32 {
    let w = (GRANDE_W - 28.0 - 8.0 * (l.len() as f32 - 1.0)) / l.len() as f32;
    for (i, (t, nombre, tono)) in l.iter().enumerate() {
        p.boton(*t, nombre, Caja { x: izq + 14.0 + i as f32 * (w + 8.0), y: y + 12.0, w, h: 32.0 }, 16.0, *tono, BOTON);
    }
    58.0
}

pub fn recordatorio(p: &mut Pluma, x: &Datos, izq: f32, y: f32) -> f32 {
    let r = &x.recuerda;
    let h = arriba(p, izq, y, GRANDE_W - 64.0 - 18.0, &r.titulo, &con_mayuscula(&r.detalle), 2);
    let medio = y + 6.0 + (h - 6.0) / 2.0;
    if matches!(r.clase, EnAviso::Tarea | EnAviso::Resumen) {
        p.icono(DESPERTADOR, 2.2, &Caja { x: izq + 24.0, y: medio - 9.0, w: 18.0, h: 18.0 }, p.acento_texto);
    } else {
        p.icono(BAJAR, 2.2, &Caja { x: izq + 23.0, y: medio - 10.0, w: 20.0, h: 20.0 }, p.acento_texto);
    }
    let de = |r| Toca::Recuerda(r);
    let l: &[(Toca, &str, Tono)] = match r.clase {
        EnAviso::Tarea => &[(de(Recuerda::Hecha), "Hecha", Tono::Acento), (de(Recuerda::Diez), "En 10 minutos", Tono::Suave), (de(Recuerda::Manana), "Mañana", Tono::Suave)],
        EnAviso::Resumen => &[(de(Recuerda::Ver), "Ver", Tono::Acento), (de(Recuerda::Luego), "Después", Tono::Suave)],
        EnAviso::Version(si) => &[(de(Recuerda::Actualizar), si, Tono::Acento), (de(Recuerda::Luego), "Después", Tono::Suave)],
        EnAviso::Instala => return h + 14.0,
        EnAviso::Baja(n) => {
            let c = Caja { x: izq + 14.0, y: y + h + 12.0, w: GRANDE_W - 28.0, h: 6.0 };
            p.fondo(&c, 3.0, p.a.gota);
            if n > 0 {
                p.fondo(&Caja { w: (c.w * n as f32 / 100.0).max(6.0), ..c }, 3.0, p.a.acento);
            }
            return h + 34.0;
        }
    };
    h + botones(p, l, izq, y + h)
}

pub fn solicitud(p: &mut Pluma, x: &Datos, izq: f32, y0: f32) -> f32 {
    let Some(q) = &x.pide else { return 0.0 };
    let s = &q.solicitud;
    let despues = p.ancho("Después", CHICA_FUERTE) + 8.0;
    let h = arriba(p, izq, y0, GRANDE_W - 64.0 - 12.0 - despues - 16.0, &q.chat, &q.detalle, 3);
    flor(p, &Caja { x: izq + 21.0, y: y0 + 6.0 + (h - 6.0) / 2.0 - 12.0, w: 24.0, h: 24.0 }, p.acento_texto);
    p.enlace(Toca::Despues, "Después", izq + GRANDE_W - 16.0, y0 + 6.0);
    let mut y = y0 + h;
    let (cx, cw) = (izq + 14.0, GRANDE_W - 28.0);
    let mut hueco = 10.0;
    if !s.contenido.is_empty() {
        y += hueco;
        let l = Letra::nueva(12, 400).codigo();
        let crema = Color::rgb(0xF4F3EE);
        // Se muestra entero: se puede bajar hasta el final.
        let texto = |p: &mut Pluma, y: f32, w: f32| 20.0 + p.parrafo(&s.contenido, l, cx + 12.0, y + 10.0, w - 24.0, 18.0, 5000, crema);
        let mut hc = 0.0;
        p.medir(|p| hc = p.deslizable(Lista::Contenido, cx, 0.0, cw, 190.0, 0.0, crema, &texto));
        p.fondo(&Caja { x: cx, y, w: cw, h: hc }, 12.0, Color::rgb(0x1F1E1D));
        p.deslizable(Lista::Contenido, cx, y, cw, 190.0, x.baja(Lista::Contenido), Color::BLANCO.con(0.25), &texto);
        y += hc;
        hueco = 8.0;
    }
    if !s.puede && s.tipo != Tipo::Plan {
        let porque = match (q.agente, s.tipo == Tipo::Permiso, q.leida) {
            (false, ..) => "No se puede mostrar completo aquí. Ábrelo en Claude para revisarlo.",
            (_, true, false) => "Es muy largo para mostrarlo aquí. Ábrelo completo para revisarlo.",
            (_, true, true) => "Se abrió completo en el Bloc de notas. Léelo y decide.",
            _ => "No se puede mostrar aquí lo que pregunta. Si la omites, sigue por su cuenta.",
        };
        y += hueco + p.parrafo(porque, CHICA, cx, y + hueco, cw, p.alto(CHICA), 3, p.a.suave);
        hueco = 8.0;
    }
    let parte = s.preguntas.get(q.parte).filter(|_| s.tipo == Tipo::Pregunta && s.puede);
    if let Some(parte) = parte {
        let cuantas = s.preguntas.len();
        let t = if cuantas > 1 { format!("{} de {cuantas}. {}", q.parte + 1, parte.texto) } else { parte.texto.clone() };
        y += hueco + p.parrafo(&t, FUERTE, cx + 4.0, y + hueco, cw - 8.0, 18.2, 12, p.a.texto) + 8.0;
        let opciones = |p: &mut Pluma, y: f32, w: f32| {
            let mut oy = y;
            for (i, o) in parte.opciones.iter().enumerate() {
                let tw = w - 28.0;
                let (mut h1, mut h2) = (0.0, 0.0);
                p.medir(|p| {
                    h1 = p.parrafo(&o.nombre, FUERTE, 0.0, 0.0, tw, p.alto(FUERTE), 6, p.a.texto);
                    h2 = if o.detalle.is_empty() { 0.0 } else { 2.0 + p.parrafo(&o.detalle, Letra::nueva(12, 500), 0.0, 0.0, tw, 16.2, 8, p.a.suave) };
                });
                let c = Caja { x: cx, y: oy, w, h: 18.0 + 2.0 * p.fino() + h1 + h2 };
                let d = p.d;
                let opacidad = if q.armando && !p.mide { 0.45 } else { 1.0 };
                d.con_opacidad(opacidad, || {
                    p.gota_con_borde(&c, 12.0, p.encima(&Toca::Opcion(i)), if q.marcadas.contains(&i) { p.a.acento } else { p.a.borde.con(0.0) });
                    p.parrafo(&o.nombre, FUERTE, cx + 14.0, oy + 10.0, tw, p.alto(FUERTE), 6, p.a.texto);
                    p.parrafo(&o.detalle, Letra::nueva(12, 500), cx + 14.0, oy + 12.0 + h1, tw, 16.2, 8, p.a.suave);
                });
                p.zona(c, Toca::Opcion(i));
                oy += c.h + 6.0;
            }
            (oy - 6.0 - y).max(0.0)
        };
        y += p.deslizable(Lista::Opciones, cx, y, cw, 230.0, x.baja(Lista::Opciones), p.a.gota_fuerte, &opciones) + 8.0;
        let e = Escrito { cual: Cuadro::OtraRespuesta, campo: &x.campos[&Cuadro::OtraRespuesta], pista: "Otra respuesta…", foco: x.foco == Some(Cuadro::OtraRespuesta), cursor: x.cursor };
        y += p.cuadro(&e, cx, y, cw, Some((Toca::OtraRespuesta, FLECHA_ARRIBA)));
    }
    let mut l = Vec::new();
    let permiso = s.tipo == Tipo::Permiso;
    if permiso && (s.puede || q.leida) {
        l.push((Toca::Decidir(Decide::Permitir), "Permitir", Tono::Acento));
    } else if permiso && q.agente {
        l.push((Toca::Decidir(Decide::Completo), "Ver completo", Tono::Acento));
    }
    if q.cambio {
        l.push((Toca::Decidir(Decide::Cambios), "Todos los cambios", Tono::Suave));
    }
    if parte.is_some_and(|p| p.varias) {
        l.push((Toca::Decidir(Decide::Listo), "Listo", Tono::Acento));
    }
    if permiso || q.agente {
        l.push((Toca::Decidir(Decide::Negar), if permiso { "No permitir" } else { "Omitir" }, Tono::Suave));
    }
    if !q.agente {
        l.push((Toca::Decidir(Decide::Abrir), "Abrir chat", Tono::Suave));
    }
    let d = p.d;
    let mut hb = 0.0;
    d.con_opacidad(if q.armando && !p.mide { 0.45 } else { 1.0 }, || hb = botones(p, &l, izq, y));
    y + hb - y0
}
