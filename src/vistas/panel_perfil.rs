//! Crear o cambiar un agente: su nombre, su prompt, cuánto se esfuerza, qué hace sin preguntar y con quién trabaja.
use super::lienzo::Hacia;
use super::panel::{Datos, Edita, ancho_enlace, en, enlace, hoja};
use super::panel_agentes::{ABAJO, ARRIBA, W, volver};
use super::pluma::*;
use crate::modelos::isla::{Cuadro, Toca};
use crate::modelos::medidas::Caja;
use crate::modelos::paneles::EnPanel;
use crate::modelos::perfiles::Esfuerzo;

/// Con el prompt a sus anchas. Si no cabe en la pantalla, se achica el prompt.
pub const ALTO: f32 = 700.0;
const ROTULO: f32 = 24.0;

fn rotulo(p: &Pluma, texto: &str, izq: f32, y: f32) {
    p.texto(texto, CHICA_FUERTE, &Caja { x: izq, y, w: 200.0, h: 18.0 }, p.a.suave);
}

pub fn dibujar(p: &mut Pluma, x: &Datos, e: &Edita, c: &Caja) {
    let izq = c.x + 16.0;
    volver(p, EnPanel::DejarPerfil, if e.id.is_some() { "Editar agente" } else { "Nuevo agente" }, izq, c.y + 16.0, 220.0);
    if e.id.is_some() {
        let texto = if e.borra { "¿Seguro? Eliminar" } else { "Eliminar" };
        let w = ancho_enlace(p, texto);
        enlace(p, EnPanel::EliminarPerfil, texto, izq + W - w + 6.0, c.y + 20.0);
    }
    let mut y = c.y + ARRIBA;
    rotulo(p, "Nombre", izq, y);
    y += ROTULO;
    y += p.cuadro_de(36.0, &x.escrito(Cuadro::NombreAgente, "Por ejemplo: Revisor"), izq, y, W, None) + 14.0;

    // De abajo hacia arriba: lo que sobra es del prompt.
    let falta = if e.falta.is_empty() { 0.0 } else { 22.0 };
    let guardar = Caja { x: izq, y: c.y + c.h - ABAJO - 38.0, w: W, h: 38.0 };
    p.boton(en(EnPanel::GuardarPerfil), if e.id.is_some() { "Guardar cambios" } else { "Crear agente" }, guardar, 19.0, Tono::Acento, TITULO);
    if falta > 0.0 {
        p.texto(&e.falta, CHICA_FUERTE.al(Hacia::Centro), &Caja { x: izq, y: guardar.y - 27.0, w: W, h: 20.0 }, p.a.texto);
    }
    let mut l = vec![
        (EnPanel::BuscarSolo, e.busca, "Buscar en internet sin preguntar", "Abrir una página o usar comandos sí lo pide"),
        (EnPanel::GuardarSolo, e.guarda, "Guardar archivos sin preguntar", if e.solo { "Solo dentro de su carpeta" } else { "En su carpeta. Los documentos centrales sí lo piden" }),
    ];
    if !x.companeros(e.id).is_empty() {
        l.push((EnPanel::Acompanado, !e.solo, "Trabajar con tus otros agentes", "Comparten carpeta y se consultan entre ellos"));
    }
    let yi = guardar.y - falta - 10.0 - 42.0 * l.len() as f32;
    for (i, (que, si, nombre, detalle)) in l.into_iter().enumerate() {
        interruptor(p, que, si, (nombre, detalle), &Caja { x: izq, y: yi + 42.0 * i as f32, w: W, h: 38.0 });
    }
    let ye = yi - 14.0 - (ROTULO + 34.0 + 7.0 + 16.0);
    rotulo(p, "Esfuerzo", izq, ye);
    esfuerzo(p, e.esfuerzo, &Caja { x: izq, y: ye + ROTULO, w: W, h: 34.0 });
    p.linea(e.esfuerzo.explica(), CHICA, izq + 2.0, ye + ROTULO + 34.0 + 7.0, W - 4.0, p.a.suave);

    rotulo(p, "Prompt", izq, y);
    let w = ancho_enlace(p, "Elegir archivo");
    enlace(p, EnPanel::ElegirArchivo, "Elegir archivo", izq + W - w + 6.0, y - 3.0);
    y += ROTULO;
    let caja = Caja { x: izq, y, w: W, h: (ye - 14.0 - y).max(60.0) };
    let q = x.escrito(Cuadro::Prompt, "Pega aquí quién es, qué hace y cómo debe trabajar.");
    p.gota_con_borde(&caja, 14.0, false, if q.foco { p.a.acento } else { p.a.borde });
    p.zona(caja, Toca::Cuadro(Cuadro::Prompt));
    hoja(p, x, &q, &caja.crecida(-p.fino()));
}

fn esfuerzo(p: &mut Pluma, elegido: Esfuerzo, c: &Caja) {
    p.fondo(c, 12.0, p.a.gota);
    let w = (c.w - 6.0) / Esfuerzo::TODOS.len() as f32;
    for (i, e) in Esfuerzo::TODOS.into_iter().enumerate() {
        let t = en(EnPanel::Esfuerzo(e));
        let b = Caja { x: c.x + 3.0 + i as f32 * w, y: c.y + 3.0, w, h: c.h - 6.0 };
        if e == elegido {
            p.lleno(&b, 9.0, false);
        } else if p.encima(&t) {
            p.fondo(&b, 9.0, p.a.gota_fuerte);
        }
        p.texto(e.nombre(), CHICA_FUERTE.al(Hacia::Centro), &b, if e == elegido { p.sobre_acento } else { p.a.texto });
        p.zona(b, t);
    }
}

fn interruptor(p: &mut Pluma, que: EnPanel, si: bool, (nombre, detalle): (&str, &str), c: &Caja) {
    let t = en(que);
    let (h1, h2) = (p.alto(CHICA_FUERTE), p.alto(MINI));
    let y = c.y + (c.h - h1 - h2 - 1.0) / 2.0;
    p.linea(nombre, CHICA_FUERTE, c.x, y, c.w - 56.0, p.a.texto);
    p.linea(detalle, MINI, c.x, y + h1 + 1.0, c.w - 56.0, p.a.suave);
    let b = p.calza(&Caja { x: c.x + c.w - 40.0, y: c.y + (c.h - 22.0) / 2.0, w: 40.0, h: 22.0 });
    p.fondo(&b, 11.0, if si { p.a.acento } else { p.a.gota_fuerte });
    p.fondo(&Caja { x: b.x + if si { 21.0 } else { 3.0 }, y: b.y + 3.0, w: 16.0, h: 16.0 }, 8.0, if si { p.sobre_acento } else { p.a.texto });
    p.zona(*c, t);
}
