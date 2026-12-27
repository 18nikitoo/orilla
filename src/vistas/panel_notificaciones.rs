//! El panel de notificaciones: juntas por app, con la más nueva a la vista.
use super::lienzo::{Hacia, Letra};
use super::mascota::{self, Estado, Postura};
use super::panel::{Datos, ancho_enlace, boton, en, enlace, titulo};
use super::pluma::{CHICA, CHICA_FUERTE, EQUIS, FUERTE, MINI, Pluma, TITULO, al_medio};
use crate::modelos::isla::Lista;
use crate::modelos::medidas::Caja;
use crate::modelos::notificacion::{Grupo, Notificacion, cuando};
use crate::modelos::paneles::EnPanel;

/// Lo que ocupa todo lo que no es la lista.
const FIJO: f32 = 16.0 + 32.0 + 12.0 + 14.0;
const LINEA: f32 = 16.8;

pub fn alto(p: &mut Pluma, x: &Datos) -> f32 {
    let mut h = 0.0;
    p.medir(|p| h = lista(p, x, 0.0, 0.0, 348.0));
    FIJO + h
}

pub fn dibujar(p: &mut Pluma, x: &Datos, c: &Caja) {
    let (izq, y) = (c.x + 16.0, c.y + 16.0);
    titulo(p, "Notificaciones", &Caja { x: izq, y, w: 200.0, h: 32.0 });
    let resto = Caja { x: izq, y: y + 44.0, w: c.w - 24.0, h: c.h - FIJO };
    if x.grupos.is_empty() {
        return nada(p, x, &resto);
    }
    let w = p.ancho("Borrar todo", CHICA_FUERTE) + 28.0;
    boton(p, EnPanel::BorrarTodo, "Borrar todo", Caja { x: c.x + c.w - 16.0 - w, y, w, h: 32.0 });
    let barra = p.a.gota_fuerte;
    p.deslizable(Lista::Panel, izq, resto.y, resto.w, resto.h, x.baja, barra, &|p, y, w| lista(p, x, izq, y, w));
}

fn nada(p: &mut Pluma, x: &Datos, c: &Caja) {
    let (nombre, texto) = if x.permiso {
        ("Nada nuevo", "Cuando una app te avise algo, aparece aquí.")
    } else {
        ("Falta tu permiso", "Windows no deja que Orilla vea tus notificaciones. Puedes activarlo en Privacidad, Notificaciones.")
    };
    let (w, t, l) = (c.w - 56.0, TITULO.al(Hacia::Centro), CHICA.al(Hacia::Centro));
    let hp = p.d.alto_parrafo(texto, l, w, 18.0, 9);
    let figura = 64.0 * 19.0 / 18.0;
    let alto = figura + 6.0 + p.alto(t) + 6.0 + hp + 6.0 + if x.permiso { 0.0 } else { 6.0 + 32.0 };
    let mut y = c.y + (c.h - alto) / 2.0;
    mascota::dibujar(p.d, &p.a, &Postura::de(Estado::Durmiendo, x.ms), &Caja { x: c.x + (c.w - 64.0) / 2.0, y, w: 64.0, h: figura });
    y += figura + 6.0;
    y += p.linea(nombre, t, c.x + 28.0, y, w, p.a.texto) + 6.0;
    y += p.parrafo(texto, l, c.x + 28.0, y, w, 18.0, 9, p.a.suave) + 12.0;
    if !x.permiso {
        let texto = "Abrir Configuración de Windows";
        let w = p.ancho(texto, CHICA_FUERTE) + 28.0;
        boton(p, EnPanel::Permiso, texto, Caja { x: c.x + (c.w - w) / 2.0, y, w, h: 32.0 });
    }
}

fn lista(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    let mut van = y;
    for (i, g) in x.grupos.iter().enumerate() {
        if i > 0 {
            van += 16.0;
        }
        van += grupo(p, x, i, g, izq, van, w - 8.0);
    }
    van - y
}

fn grupo(p: &mut Pluma, x: &Datos, i: usize, g: &Grupo, izq: f32, y: f32, w: f32) -> f32 {
    let caja = Caja { x: izq, y: y + 2.0, w: 20.0, h: 20.0 };
    match x.iconos.get(&g.app).and_then(Option::as_ref) {
        Some(i) if !p.mide => p.d.imagen(&i.foto, &caja, 0.0),
        _ => p.texto(&g.nombre.chars().next().unwrap_or('?').to_string(), Letra::nueva(12, 700).al(Hacia::Centro), &caja, p.acento_texto),
    }
    let borrar = ancho_enlace(p, "Borrar");
    p.texto(&g.nombre, FUERTE, &Caja { x: izq + 28.0, y, w: w - 36.0 - borrar, h: 24.0 }, p.a.texto);
    enlace(p, EnPanel::BorrarGrupo(i), "Borrar", izq + w - borrar, y);
    let mut h = 24.0;
    let todas = x.desplegados.contains(&g.app);
    for a in g.avisos.iter().take(if todas { usize::MAX } else { 1 }) {
        h += 6.0 + tarjeta(p, x, g, a, izq, y + h + 6.0, w);
    }
    if g.avisos.len() > 1 {
        let texto = if todas { "Ver menos".into() } else { format!("Ver {} más", g.avisos.len() - 1) };
        enlace(p, EnPanel::Desplegar(i), &texto, izq, y + h + 6.0);
        h += 30.0;
    }
    h
}

fn tarjeta(p: &mut Pluma, x: &Datos, g: &Grupo, a: &Notificacion, izq: f32, y: f32, w: f32) -> f32 {
    let dentro = w - 54.0;
    let titulo = if a.titulo.is_empty() { &g.nombre } else { &a.titulo };
    let texto = a.texto.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n");
    let (hora, linea) = (p.alto(MINI), p.alto(TITULO));
    let ht = p.d.alto_parrafo(titulo, TITULO, dentro, linea, 99);
    let hx = if texto.is_empty() { 0.0 } else { 3.0 + p.d.alto_parrafo(&texto, CHICA, dentro, LINEA, 4) };
    let h = 11.0 + hora + 3.0 + ht + hx + 12.0;
    if p.mide {
        return h;
    }
    let (abrir, quitar) = (en(EnPanel::Abrir(a.id)), en(EnPanel::Descartar(a.id)));
    let encima = p.encima(&abrir) || p.encima(&quitar);
    let c = Caja { x: izq, y, w, h };
    p.gota(&c, 16.0, encima);
    p.zona(c, abrir);
    let (tx, mut ty) = (izq + 14.0, y + 11.0);
    p.linea(&cuando(a.fecha, x.ahora), MINI, tx, ty, dentro, p.a.suave);
    ty += hora + 3.0;
    p.parrafo(titulo, TITULO, tx, ty, dentro, linea, 99, p.a.texto);
    if hx > 0.0 {
        p.parrafo(&texto, CHICA, tx, ty + ht + 3.0, dentro, LINEA, 4, p.a.suave);
    }
    let b = Caja { x: izq + w - 33.0, y: y + 7.0, w: 26.0, h: 26.0 };
    if encima {
        if p.encima(&quitar) {
            p.fondo(&b, 13.0, p.a.gota_fuerte);
        }
        p.icono(&[EQUIS], 2.67, &al_medio(&b, 14.0), p.a.texto);
    }
    p.zona(b, quitar);
    h
}
