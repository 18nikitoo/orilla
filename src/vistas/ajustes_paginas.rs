//! Las secciones de la Configuración, salvo la de Claude. Cada una devuelve su alto.
use super::ajustes::{Datos, ENTRE_GRUPOS, Fila, Final, ROJO, ancho_boton, boton, boton_fuerte, caja_de_texto, chico, en, encabezado, filas, interruptor, segmentado};
use super::barra::{icono, inicial};
use super::lienzo::{Hacia, Letra};
use super::mascota::{self, Estado, Postura};
use super::pluma::{CHICA, FUERTE, Pluma};
use crate::modelos::ajustes::{Cambia, EnAjustes, Grupo, NOMBRES};
use crate::modelos::config::Color;
use crate::modelos::isla::{Cuadro, Toca};
use crate::modelos::medidas::Caja;
use crate::modelos::paisaje::{Ambiente, PAISAJES};

pub fn apariencia(p: &mut Pluma, d: &Datos, x: f32, y0: f32, w: f32) -> f32 {
    let texto = if d.config.fondo_orilla { "Cambia de una vez el fondo, el color y el vidrio." } else { "Cambia de una vez el color y el vidrio. Tu fondo de pantalla sigue igual." };
    let mut y = encabezado(p, "Aspecto", texto, x, y0, w);
    y += aspectos(p, d, x, y, w) + ENTRE_GRUPOS;
    y = encabezado(p, "Tamaño", "Cambia el tamaño de la barra, el menú y los controles laterales.", x, y, w);
    y += segmentado(p, d, Grupo::Tamano, x, y, w) + ENTRE_GRUPOS;
    y = encabezado(p, "Tema", "", x, y, w);
    y += segmentado(p, d, Grupo::Tema, x, y, w) + ENTRE_GRUPOS;
    y = encabezado(p, "Fondo de pantalla", "", x, y, w);
    y += fondo(p, d, x, y, w);
    if d.fondo_error {
        y += 10.0;
        y += chico(p, "No se pudo cambiar el fondo. Inténtalo otra vez.", x, y, w, ROJO);
    }
    y = encabezado(p, "Efectos", "", x, y + ENTRE_GRUPOS, w);
    y += filas(p, d, &[Fila::interruptor(Cambia::Vidrio, "Efecto vidrio", "Desenfoca lo que hay detrás. La imagen no se guarda ni sale de tu equipo. Apágalo para gastar menos batería.")], x, y, w);
    y = encabezado(p, "Color de acento", "", x, y + ENTRE_GRUPOS, w);
    acentos(p, d, x, y, w);
    y + 70.0 - y0
}

/// Una tarjeta por aspecto, con su fondo como se ve ahora: de noche o de día.
fn aspectos(p: &mut Pluma, d: &Datos, x: f32, y: f32, w: f32) -> f32 {
    const JUNTO: f32 = 10.0;
    const PIE: f32 = 34.0;
    let ancho = (w - 2.0 * JUNTO) / 3.0;
    let foto = (ancho * 9.0 / 16.0).round();
    for (i, paisaje) in PAISAJES.iter().enumerate() {
        let lugar = Caja { x: x + (ancho + JUNTO) * (i % 3) as f32, y: y + (foto + PIE + JUNTO) * (i / 3) as f32, w: ancho, h: foto + PIE };
        let c = p.calza(&lugar);
        let (elegido, t) = (d.elegida(Grupo::Aspecto) == i, en(EnAjustes::Elige(Grupo::Aspecto, i)));
        p.fondo(&c, 14.0, if p.encima(&t) { p.a.gota_fuerte } else { p.a.gota });
        if !p.mide {
            if let Some((noche, dia)) = d.fondos.get(i) {
                let q = Caja { h: foto, ..c };
                let forma = format!("M{} {}h{}a14 14 0 0 1 14 14v{}h{}v{}a14 14 0 0 1 14 -14Z", q.x + 14.0, q.y, q.w - 28.0, q.h - 14.0, -q.w, 14.0 - q.h);
                p.d.con_forma(&forma, 1.0, || p.d.imagen_pixelada(if p.a.oscuro { noche } else { dia }, &q));
            }
            let (grosor, color) = if elegido { (2.0, p.a.acento) } else { (p.fino(), p.a.borde) };
            p.d.canto(&c, 14.0, grosor, &[(0.0, color), (1.0, color)]);
            p.d.redondeado(&Caja { x: c.x + 12.0, y: c.y + foto + (PIE - 12.0) / 2.0, w: 12.0, h: 12.0 }, 6.0, Ambiente::nuevo(i, p.a.oscuro).acento());
        }
        p.texto(paisaje.nombre, Letra::nueva(12, if elegido { 600 } else { 500 }), &Caja { x: c.x + 32.0, y: c.y + foto, w: c.w - 40.0, h: PIE }, p.a.texto);
        p.contorno_de_foco(t, &c, 14.0);
        p.zona(c, t);
    }
    2.0 * (foto + PIE) + JUNTO
}

fn fondo(p: &mut Pluma, d: &Datos, x: f32, y: f32, w: f32) -> f32 {
    let puesto = d.config.fondo_orilla;
    let texto = if puesto { "De noche con el tema oscuro, de día con el claro." } else { "De noche con el tema oscuro, de día con el claro. Guardamos tu fondo actual." };
    p.gota(&Caja { x, y, w, h: 114.0 }, 14.0, false);
    let c = p.calza(&Caja { x: x + 12.0, y: y + 12.0, w: 160.0, h: 90.0 });
    if let Some((noche, dia)) = d.fondos.get(d.config.paisaje).filter(|_| !p.mide) {
        let forma = format!("M{} {}h142a9 9 0 0 1 9 9v72a9 9 0 0 1-9 9h-142a9 9 0 0 1-9-9v-72a9 9 0 0 1 9-9Z", c.x + 9.0, c.y);
        p.d.con_forma(&forma, 1.0, || {
            // Llenan su mitad, y se ve sobre todo el lado izquierdo, donde está la mascota.
            for (i, f) in [noche, dia].into_iter().enumerate() {
                let q = Caja { x: c.x + 80.0 * i as f32, w: 80.0, ..c };
                p.d.recortado(&q, || p.d.imagen_pixelada(f, &Caja { x: q.x - 0.2 * 80.0, w: 160.0, ..q }));
            }
        });
    }
    let nombre = if puesto { "Volver al mío" } else { "Usar este" };
    let bw = ancho_boton(p, nombre, 14.0);
    let (tx, tw) = (x + 186.0, w - 186.0 - 14.0 - bw - 12.0);
    let linea = 12.0 * 1.4;
    let alto = p.alto(FUERTE) + 3.0 + p.d.alto_parrafo(texto, CHICA, tw, linea, 9);
    let ty = y + (114.0 - alto) / 2.0;
    let h = p.linea(PAISAJES[d.config.paisaje].lugar, FUERTE, tx, ty, tw, p.a.texto);
    p.parrafo(texto, CHICA, tx, ty + h + 3.0, tw, linea, 9, p.a.suave);
    boton(p, EnAjustes::Fondo, nombre, Caja { x: x + w - 12.0 - bw, y: y + 40.0, w: bw, h: 34.0 });
    114.0
}

fn acentos(p: &mut Pluma, d: &Datos, x: f32, y: f32, w: f32) {
    let ancho = (w - 24.0) / 4.0;
    for (i, (valor, nombre)) in Grupo::Acento.opciones().iter().enumerate() {
        let c = p.calza(&Caja { x: x + (ancho + 8.0) * i as f32, y, w: ancho, h: 70.0 });
        let (elegido, t) = (d.elegida(Grupo::Acento) == i, en(EnAjustes::Elige(Grupo::Acento, i)));
        let l = Letra::nueva(12, if elegido { 600 } else { 500 });
        let alto = 22.0 + 8.0 + p.alto(l);
        let arriba = c.y + (c.h - alto) / 2.0;
        p.fondo(&c, 14.0, p.a.gota);
        if !p.mide {
            let (grosor, color) = if elegido { (2.0, p.a.acento) } else { (p.fino(), p.a.borde) };
            p.d.canto(&c, 14.0, grosor, &[(0.0, color), (1.0, color)]);
            let color = if i == 0 { p.a.ambiente.acento() } else { Color::rgb(u32::from_str_radix(&valor[1..], 16).unwrap_or(0)) };
            p.d.redondeado(&Caja { x: c.x + (c.w - 22.0) / 2.0, y: arriba, w: 22.0, h: 22.0 }, 11.0, color);
        }
        let nombre = if i == 0 { PAISAJES[d.config.paisaje].color } else { nombre };
        p.linea(nombre, l.al(Hacia::Centro), c.x, arriba + 30.0, c.w, p.a.texto);
        p.contorno_de_foco(t, &c, 14.0);
        p.zona(c, t);
    }
}

pub fn piezas(p: &mut Pluma, d: &Datos, x: f32, y0: f32, w: f32) -> f32 {
    let mut y = encabezado(p, "Piezas de Orilla", "Elige qué aparece en los bordes de tu pantalla.", x, y0, w);
    y += filas(p, d, &[
        Fila::interruptor(Cambia::PiezaIsla, "Menú superior", "Hora, batería, Wi-Fi y Claude"),
        Fila::interruptor(Cambia::PiezaVolumen, "Volumen", "Borde izquierdo"),
        Fila::interruptor(Cambia::PiezaBrillo, "Brillo", "Borde derecho"),
        Fila::interruptor(Cambia::PiezaBarra, "Barra de abajo", "Tus apps y el menú de Inicio"),
    ], x, y, w) + ENTRE_GRUPOS;
    y = encabezado(p, "Modo de la isla", "Inteligente: se asoma arriba y se esconde cuando una ventana la tapa.", x, y, w);
    y += segmentado(p, d, Grupo::Isla, x, y, w) + 10.0;
    y += filas(p, d, &[Fila::interruptor(Cambia::HoraViaja, "Bajar la hora a la barra", "Cuando una ventana tapa el menú superior. Vuelve a subir al quedar libre.")], x, y, w) + ENTRE_GRUPOS;
    y = encabezado(p, "Modo de la barra", "También se cambia tocando la mascota de la barra.", x, y, w);
    y += segmentado(p, d, Grupo::Barra, x, y, w) + ENTRE_GRUPOS;
    y = encabezado(p, "Windows", "", x, y, w);
    let mut l = vec![];
    if d.arranque.is_some() {
        l.push(Fila::interruptor(Cambia::Arranque, "Abrir al iniciar Windows", "Orilla aparece sola al prender el equipo"));
    }
    l.push(Fila::interruptor(Cambia::SinBarraWindows, "Ocultar la barra de Windows", "Vuelve sola al cerrar Orilla"));
    l.push(Fila::interruptor(Cambia::Selector, "Alt + Tab de Orilla", "Tus ventanas en miniatura, desde el menú superior. No guarda lo que escribes ni las imágenes."));
    l.push(Fila::interruptor(Cambia::Panorama, "Windows + Tab de Orilla", "Todas tus ventanas y escritorios en pantalla completa"));
    l.push(Fila::interruptor(Cambia::MenuEscritorio, "Clic derecho de Orilla", "El menú del escritorio. Con Mayús, o sobre un ícono, sale el de Windows."));
    l.push(Fila::nueva("Configuración de Windows", "Wi-Fi, pantalla, cuentas y más", Final::Afuera(EnAjustes::Windows)));
    y += filas(p, d, &l, x, y, w);
    y - y0
}

pub fn sonidos(p: &mut Pluma, d: &Datos, x: f32, y0: f32, w: f32) -> f32 {
    let mut y = y0;
    for (g, titulo, ayuda) in [
        (Grupo::Suenan, "Cuándo suenan", "“Solo avisos” deja los de Claude, los recordatorios y el temporizador."),
        (Grupo::Estilo, "Estilo", "Toca uno para escucharlo."),
        (Grupo::Fuerza, "Volumen", "También depende del volumen de Windows."),
    ] {
        y = encabezado(p, titulo, ayuda, x, y, w);
        y += segmentado(p, d, g, x, y, w) + ENTRE_GRUPOS;
    }
    y - ENTRE_GRUPOS - y0
}

pub fn paginas(p: &mut Pluma, d: &Datos, x: f32, y0: f32, w: f32) -> f32 {
    let mut y = encabezado(p, "Las que más usas, a un clic", "Quedan en la barra de abajo y en Inicio. Se abren en tu navegador.", x, y0, w);
    let nombre = if d.agregando { "Buscando…" } else { "Agregar" };
    let bw = ancho_boton(p, nombre, 16.0).max(96.0);
    caja_de_texto(p, &d.escrito(Cuadro::Pagina, "youtube.com"), 14.0, Caja { x, y, w: w - bw - 8.0, h: 38.0 });
    boton_fuerte(p, EnAjustes::AgregarPagina, nombre, Caja { x: x + w - bw, y, w: bw, h: 38.0 }, d.agregando);
    y += 38.0;
    if !d.error_paginas.is_empty() {
        y += 10.0;
        y += chico(p, &d.error_paginas, x, y, w, ROJO);
    }
    if d.paginas.is_empty() {
        return y - y0;
    }
    y = encabezado(p, "Guardadas", "Toca un nombre para cambiarlo. El interruptor la muestra en la barra.", x, y + ENTRE_GRUPOS, w);
    let h = 58.0;
    p.gota(&Caja { x, y, w, h: h * d.paginas.len() as f32 }, 14.0, false);
    for i in 0..d.paginas.len() {
        pagina(p, d, i, Caja { x, y, w, h });
        y += h;
    }
    y - y0
}

fn pagina(p: &mut Pluma, d: &Datos, i: usize, c: Caja) {
    let (x, fino) = (&d.paginas[i], p.fino());
    let raya = if i > 0 { fino } else { 0.0 };
    if i > 0 {
        p.separador(c.x, c.y, c.w);
    }
    let medio = c.y + raya + (c.h - raya) / 2.0;
    let q = Caja { x: c.x + 12.0, y: medio - 16.0, w: 32.0, h: 32.0 };
    if !p.mide {
        match &x.dibujo {
            Some(f) => icono(p.d, &p.a, f, &q, 8.0),
            None => inicial(p.d, x.ficha.nombre.chars().next().unwrap_or('?'), &q, 8.0, p.a.gota_fuerte, p.a.texto, 16),
        }
    }
    let bw = ancho_boton(p, "Eliminar", 14.0);
    let tx = q.x + 44.0;
    let tw = c.x + c.w - 16.0 - 40.0 - 12.0 - bw - 12.0 - tx;
    let (hn, hu) = (p.alto(FUERTE) + 4.0, p.alto(CHICA));
    let ty = medio - (hn + hu) / 2.0;
    let (campo, t) = (Caja { x: tx - 6.0, y: ty, w: tw, h: hn }, en(EnAjustes::NombrePagina(i)));
    let escribe = d.nombrando == Some(i);
    if escribe || p.encima(&t) {
        p.fondo(&campo, 6.0, p.a.gota_fuerte);
    }
    let dentro = Caja { x: tx, w: tw - 12.0, ..campo };
    if escribe {
        p.zona(campo, Toca::Cuadro(Cuadro::NombrePagina));
        p.escrito(&d.escrito(Cuadro::NombrePagina, ""), dentro);
    } else {
        p.texto(&x.ficha.nombre, FUERTE, &dentro, p.a.texto);
        p.contorno_de_foco(t, &campo, 6.0);
        p.zona(campo, t);
    }
    p.linea(&x.url, CHICA, tx, ty + hn, tw, p.a.suave);
    let sx = c.x + c.w - 16.0 - 40.0;
    boton(p, EnAjustes::QuitarPagina(i), "Eliminar", Caja { x: sx - 12.0 - bw, y: medio - 16.0, w: bw, h: 32.0 });
    interruptor(p, d, Cambia::Pagina(i), sx, medio - 11.0);
    p.zona(Caja { x: sx - 6.0, w: 52.0, ..c }, en(EnAjustes::Cambia(Cambia::Pagina(i))));
}

pub fn atajos(p: &mut Pluma, d: &Datos, x: f32, y0: f32, w: f32) -> f32 {
    let ayuda = if d.grabando.is_some() { "Escape cancela. Retroceso deja la acción sin atajo." } else { "Toca una combinación para cambiarla." };
    let mut y = encabezado(p, "Funcionan desde cualquier app", ayuda, x, y0, w);
    let l: Vec<Fila> = d.atajos.iter().zip(NOMBRES).map(|((a, teclas, activo), (titulo, texto))| {
        let mal = !teclas.is_empty() && !activo && d.grabando.is_none();
        Fila { mal, ..Fila::nueva(titulo, if mal { "Otra app está usando estas teclas. Elige otras." } else { texto }, Final::Teclas(*a, teclas)) }
    }).collect();
    y += filas(p, d, &l, x, y, w) + 10.0;
    if !d.error_atajos.is_empty() {
        y += chico(p, &d.error_atajos, x, y, w, ROJO) + 10.0;
    }
    let bw = ancho_boton(p, "Restablecer", 16.0);
    boton(p, EnAjustes::RestablecerAtajos, "Restablecer", Caja { x, y, w: bw, h: 38.0 });
    y + 38.0 - y0
}

/// La mascota de "Acerca de": salta al tocarla.
pub fn postura(salta: bool, ms: u128) -> Postura {
    Postura::de(if salta { Estado::Listo } else { Estado::Quieta }, ms)
}

pub fn acerca(p: &mut Pluma, d: &Datos, x: f32, y0: f32, w: f32) -> f32 {
    let mut y = y0 + 40.0;
    let c = p.calza(&Caja { x: x + (w - 120.0) / 2.0, y, w: 120.0, h: 120.0 });
    p.fondo(&c, 28.0, p.a.gota);
    if !p.mide {
        let quien = postura(d.salta, d.ms);
        mascota::dibujar(p.d, &p.a, &quien, &Caja { x: c.x + 15.0, y: c.y + 12.5, w: 90.0, h: 95.0 });
    }
    p.zona(c, en(EnAjustes::Mascota));
    y += 120.0 + 14.0;
    y += p.linea("Orilla", Letra::nueva(22, 700).al(Hacia::Centro), x, y, w, p.a.texto) + 8.0;
    let version = format!("Versión {}", env!("CARGO_PKG_VERSION"));
    for t in ["Escritorio para Windows pensado para quienes trabajan con Claude.", "Tócala para verla saltar.", &version] {
        y += p.linea(t, Letra::nueva(13, 400).al(Hacia::Centro), x, y, w, p.a.suave) + 8.0;
    }
    y -= 8.0;
    if d.se_actualiza {
        y += ENTRE_GRUPOS;
        let (texto, nombre) = (d.version.texto(), if d.version.lista().is_some() { "Actualizar" } else { "Buscar actualizaciones" });
        y += filas(p, d, &[
            Fila::nueva("Actualizaciones", &texto, Final::Boton(EnAjustes::Actualizar, nombre)),
            Fila::interruptor(Cambia::Versiones, "Avisarme de versiones nuevas", "Orilla le pregunta a GitHub cuál es la última. No envía datos tuyos ni instala nada sin que lo pidas."),
        ], x, y, w);
    }
    y - y0
}
