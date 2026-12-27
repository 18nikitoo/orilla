//! Menú de Inicio: la barra se agranda hacia arriba y se convierte en el menú.
use super::barra::{Dibujo, LUPA, icono, inicial};
use super::lienzo::{Dibujante, Hacia, Letra};
use super::paleta::Paleta;
use crate::modelos::config::Color;
use crate::modelos::medidas::Caja;
use crate::modelos::plano::{Parte, PlanoMenu};

const TITULO: Letra = Letra::nueva(13, 600);
const BUSCAR: Letra = Letra::nueva(14, 500);
const NOMBRE: Letra = Letra::nueva(12, 500).al(Hacia::Centro);
const FILA: Letra = Letra::nueva(13, 500);
const FIJAR: Letra = Letra::nueva(11, 600).al(Hacia::Centro);

pub struct Menu<'a> {
    pub plano: &'a PlanoMenu,
    pub fijadas: Vec<(Option<&'a Dibujo>, &'a str)>,
    /// Nombre, y si se puede fijar desde aquí.
    pub filas: Vec<(&'a str, bool)>,
    pub busqueda: &'a str,
    pub foco: bool,
    pub cursor: bool, // a la vista, porque pestañea
    pub sobre: Option<Parte>,
    pub encendido: bool,
    /// La fila recién fijada y lo que dice su botón.
    pub aviso: Option<(usize, &'a str)>,
    pub persona: &'a str,
}

pub fn ancho_fijar(d: &Dibujante, texto: &str) -> f32 {
    d.medir(texto, FIJAR, 200.0).0 + 20.0
}

pub fn dibujar(d: &Dibujante, a: &Paleta, m: &Menu, panel: &Caja) {
    let p = m.plano;
    let b = &p.buscador;
    d.redondeado(b, 14.0, a.gota);
    a.brillo_de_gota(d, b, 14.0);
    let borde = if m.foco { a.acento } else { a.borde };
    d.canto(b, 14.0, 1.0, &[(0.0, borde), (1.0, borde)]);
    d.icono(LUPA, &Caja { x: b.x + 15.0, y: b.y + 13.0, w: 18.0, h: 18.0 }, a.suave);
    let campo = Caja { x: b.x + 43.0, y: b.y, w: b.w - 58.0, h: b.h };
    let largo = d.medir(m.busqueda, BUSCAR, 5000.0).0;
    let corrido = (largo - campo.w + 4.0).max(0.0); // siempre se ve lo último que se escribió
    d.recortado(&campo, || {
        if m.busqueda.is_empty() {
            d.texto("Buscar apps", BUSCAR, &campo, a.suave);
        } else {
            d.texto(m.busqueda, BUSCAR, &Caja { x: campo.x - corrido, w: largo + 20.0, ..campo }, a.texto);
        }
        if m.foco && m.cursor {
            d.redondeado(&Caja { x: campo.x + largo - corrido, y: b.y + 13.0, w: 1.0, h: 18.0 }, 0.0, a.texto);
        }
    });

    if p.titulo_fijadas.h > 0.0 {
        d.texto("Fijadas", TITULO, &titulo(&p.titulo_fijadas), a.suave);
        d.recortado(&p.rejilla, || {
            for (i, (dibujo, nombre)) in m.fijadas.iter().enumerate() {
                let c = p.fija(i);
                if p.a_la_vista(&c, &p.rejilla) {
                    fija(d, a, &c, *dibujo, nombre, m.sobre == Some(Parte::Fija(i)));
                }
            }
        });
        barrita(d, a, p, &p.rejilla);
    }

    d.texto(if m.busqueda.trim().is_empty() { "Todas las apps" } else { "Resultados" }, TITULO, &titulo(&p.titulo_todas), a.suave);
    if m.filas.is_empty() {
        d.texto("Sin resultados", Letra::nueva(13, 400), &Caja { x: p.lista.x + 4.0, y: p.lista.y + 8.0, w: 300.0, h: 17.0 }, a.suave);
    }
    d.recortado(&p.lista, || {
        for (i, (nombre, se_fija)) in m.filas.iter().enumerate() {
            let c = p.fila(i);
            if !p.a_la_vista(&c, &p.lista) {
                continue;
            }
            let encima = matches!(m.sobre, Some(Parte::Fila(j) | Parte::Fijar(j)) if j == i);
            if m.sobre == Some(Parte::Fila(i)) {
                d.redondeado(&c, 10.0, a.gota_fuerte);
            }
            inicial(d, nombre.trim().chars().next().unwrap_or('?'), &Caja { x: c.x + 8.0, y: c.y + 7.0, w: 26.0, h: 26.0 }, 8.0, a.gota, a.acento, 13);
            d.texto(nombre, FILA, &Caja { x: c.x + 44.0, y: c.y, w: c.w - 52.0, h: c.h }, a.texto);
            if encima && *se_fija {
                let texto = m.aviso.filter(|v| v.0 == i).map_or("Fijar", |v| v.1);
                let boton = p.fijar(i, ancho_fijar(d, texto));
                d.redondeado(&boton, 13.0, a.acento);
                d.texto(texto, FIJAR, &boton, Color::TINTA);
            }
        }
    });
    barrita(d, a, p, &p.lista);

    d.redondeado(&Caja { x: panel.x + 1.0, y: p.raya, w: panel.w - 2.0, h: 1.0 }, 0.0, a.borde);
    inicial(d, m.persona.chars().next().unwrap_or('?'), &p.avatar, 16.0, a.acento, Color::TINTA, 14);
    d.texto(m.persona, Letra::nueva(14, 600), &Caja { x: p.avatar.x + 42.0, y: p.avatar.y, w: 300.0, h: 32.0 }, a.texto);
    if m.encendido || m.sobre == Some(Parte::Encendido) {
        d.redondeado(&p.encendido, 20.0, a.gota_fuerte);
    }
    d.icono(&["M12 3v9", "M6.3 6.3a8 8 0 1 0 11.4 0"], &p.encendido.crecida(-11.0), a.texto);
}

fn titulo(c: &Caja) -> Caja {
    Caja { x: c.x + 4.0, ..*c }
}

fn barrita(d: &Dibujante, a: &Paleta, p: &PlanoMenu, de: &Caja) {
    if let Some(c) = p.barrita(de) {
        d.redondeado(&c, 3.0, a.gota_fuerte);
    }
}

/// Ícono de 34 con el nombre debajo.
fn fija(d: &Dibujante, a: &Paleta, c: &Caja, dibujo: Option<&Dibujo>, nombre: &str, encima: bool) {
    if encima {
        d.redondeado(c, 14.0, a.gota_fuerte);
    }
    let i = Caja { x: c.x + (c.w - 34.0) / 2.0, y: c.y + 10.0, w: 34.0, h: 34.0 };
    match dibujo {
        Some(dibujo) => icono(d, a, dibujo, &i, 8.0),
        None => inicial(d, nombre.chars().next().unwrap_or('?'), &i, 9.0, a.gota_fuerte, a.texto, 15),
    }
    d.texto(nombre, NOMBRE, &Caja { x: c.x, y: c.y + 52.0, w: c.w, h: 16.0 }, a.texto);
}
