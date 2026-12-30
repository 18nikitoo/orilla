//! Página de Claude: preguntar, chats abiertos y avisos. Y la de proyectos.
use super::isla::Datos;
use super::lienzo::{Hacia, Letra};
use super::pluma::*;
use crate::modelos::calendario;
use crate::modelos::charlas::{Clase, Haciendo};
use crate::modelos::config::Color;
use crate::modelos::isla::*;
use crate::modelos::medidas::Caja;
use crate::servicios::equipo::a_local;

pub const FLECHA_ARRIBA: &[&str] = &["M12 19V5M5 12l7-7 7 7"];
/// Lo que se puede hacer con el texto copiado, y lo que se le pide a Claude.
pub const PIDE: [(&str, &str); 4] = [
    ("Explicar", "Explícame este texto en palabras simples."),
    ("Resumir", "Resume este texto en pocas frases."),
    ("Corregir", "Corrige la ortografía y la redacción de este texto. Responde solo con el texto corregido."),
    ("Traducir", "Traduce este texto al español. Si ya está en español, tradúcelo al inglés. Responde solo con la traducción."),
];
const LISTO: &[&str] = &["M20 6 9 17l-5-5"];
const PERMISO: &[&str] = &["M12 3 4 6v6c0 4.5 3.4 8 8 9 4.6-1 8-4.5 8-9V6z", "M12 8v5M12 16.5v.5"];
const ESPERANDO: &[&str] = &["M21 12a8 8 0 0 1-11.6 7.1L4 20l1-4.6A8 8 0 1 1 21 12z"];

/// La flor con su centro claro, en una caja cuadrada.
pub fn flor(p: &Pluma, c: &Caja, color: Color) {
    if !p.mide {
        let a = crate::vistas::paleta::Paleta { acento: color, ..p.a };
        a.flor(p.d, c);
        let r = c.w * 3.0 / 28.0;
        p.d.redondeado(&Caja { x: c.x + c.w / 2.0 - r, y: c.y + c.h / 2.0 - r, w: 2.0 * r, h: 2.0 * r }, r, Color::rgb(0xFBE3D6));
    }
}

pub fn claude(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    // Cabecera
    let t = Caja { x: izq, y, w: 40.0, h: 40.0 };
    p.gota(&t, 12.0, false);
    flor(p, &t.crecida(-6.0), p.a.acento);
    let l = Letra::nueva(15, 700);
    p.texto("Claude", l, &Caja { x: izq + 52.0, y, w: 100.0, h: 40.0 }, p.a.texto);
    let conectado = x.sesion || x.conectado;
    let (chip, lc) = (if conectado { "Conectado" } else { "Sin conectar" }, Letra::nueva(11, 600));
    let ch = p.alto(lc) + 6.0;
    let c = Caja { x: izq + 52.0 + p.ancho("Claude", l) + 12.0, y: y + 20.0 - ch / 2.0, w: p.ancho(chip, lc) + 16.0, h: ch };
    p.fondo(&c, ch / 2.0, if conectado { p.a.ambiente.acento().con(0.18) } else { p.a.gota });
    p.texto(chip, lc.al(Hacia::Centro), &c, if conectado { p.acento_texto } else { p.a.suave });
    let mut der = izq + w;
    let ye = y + 20.0 - (p.alto(CHICA_FUERTE) + 12.0) / 2.0;
    if x.hay_avisos && !x.rapido {
        der = p.enlace(Toca::Limpiar, "Limpiar", der, ye) - 12.0;
    }
    der = p.enlace(Toca::Proyectos, "Proyectos", der, ye) - 12.0;
    p.enlace(Toca::Agentes, "Agentes", der, ye);
    let mut y = y + 40.0;

    if let Some((titulo, vista)) = &x.contexto {
        y += 10.0;
        let tw = w - 3.0 - 12.0 - 8.0 - 28.0 - 6.0;
        let ht = p.alto(CHICA_FUERTE);
        let mut hv = 0.0;
        p.medir(|p| hv = p.parrafo(vista, CHICA, 0.0, 0.0, tw, 16.8, 2, p.a.suave));
        let c = Caja { x: izq, y, w, h: 16.0 + (ht + 2.0 + hv).max(28.0) };
        p.gota(&c, 12.0, false);
        p.raya(&c);
        p.linea(titulo, CHICA_FUERTE, izq + 15.0, y + 8.0, tw, p.a.texto);
        p.parrafo(vista, CHICA, izq + 15.0, y + 10.0 + ht, tw, 16.8, 2, p.a.suave);
        p.boton_icono(Toca::QuitarContexto, Caja { x: izq + w - 34.0, y: y + 8.0, w: 28.0, h: 28.0 }, 8.0, &[EQUIS], 14.0, 2.67, p.a.suave);
        y += c.h;
    }
    if let Some(nombre) = &x.destino {
        y += 10.0;
        let c = Caja { x: izq, y, w, h: 28.0 };
        p.fondo(&c, 12.0, p.a.gota);
        p.raya(&c);
        p.texto("Para", CHICA, &Caja { x: izq + 15.0, w: 40.0, ..c }, p.a.suave);
        let nx = izq + 15.0 + p.ancho("Para", CHICA) + 8.0;
        let hasta = p.enlace(Toca::QuitarDestino, "Quitar", izq + w - 2.0, y);
        p.texto(nombre, Letra::nueva(12, 700), &Caja { x: nx, w: hasta - 8.0 - nx, ..c }, p.a.texto);
        y += 28.0;
    }
    y += 10.0;
    let e = Escrito { cual: Cuadro::Claude, campo: &x.campos[&Cuadro::Claude], pista: &x.pista, foco: x.foco == Some(Cuadro::Claude), cursor: x.cursor };
    y += p.cuadro(&e, izq, y, w, Some((Toca::Enviar, FLECHA_ARRIBA)));
    if x.contexto.is_some() {
        y += 10.0;
        let mut bx = izq;
        for (i, (nombre, _)) in PIDE.iter().enumerate() {
            let bw = p.ancho(nombre, CHICA_FUERTE) + 24.0;
            let c = Caja { x: bx, y, w: bw, h: 30.0 };
            p.gota(&c, 15.0, p.encima(&Toca::Pide(i)));
            p.texto(nombre, CHICA_FUERTE.al(Hacia::Centro), &c, p.a.texto);
            p.zona(c, Toca::Pide(i));
            bx += bw + 6.0;
        }
        y += 30.0;
    }
    if x.respuesta.is_some() {
        y += 10.0;
        y += respuesta(p, x, izq, y, w);
    } else if !x.rapido {
        if !x.chats.is_empty() {
            y += 10.0;
            y += p.deslizable(Lista::Chats, izq, y, w, 210.0, x.baja(Lista::Chats), p.a.gota_fuerte, &|p, y, w| chats(p, x, izq, y, w));
        }
        y += 10.0;
        y += p.deslizable(Lista::Avisos, izq, y, w, 240.0, x.baja(Lista::Avisos), p.a.gota_fuerte, &|p, y, w| avisos(p, x, izq, y, w));
        if !x.hay_avisos && x.chats.is_empty() {
            y += 10.0;
            y += vacio(p, x, izq, y, w);
        }
    }
    y + nota(p, &x.nota, izq, y + 10.0, w, 10.0)
}

fn nota(p: &mut Pluma, t: &str, izq: f32, y: f32, w: f32, hueco: f32) -> f32 {
    if t.is_empty() { 0.0 } else { hueco + p.parrafo(t, CHICA, izq, y, w, p.alto(CHICA), 4, p.a.suave) }
}

fn respuesta(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    let Some(r) = &x.respuesta else { return 0.0 };
    let l = Letra::nueva(13, 400);
    let hp = p.alto(CHICA_FUERTE);
    let texto = |p: &mut Pluma, y: f32, w: f32| p.parrafo(&r.texto, l, izq + 14.0, y, w, 19.5, 5000, p.a.texto);
    let mut ht = 0.0;
    p.medir(|p| ht = p.deslizable(Lista::Respuesta, izq + 14.0, 0.0, w - 28.0, 170.0, 0.0, p.a.gota_fuerte, &texto));
    let pie = hp + 12.0;
    let h = 12.0 + hp + 8.0 + ht + 8.0 + pie + 8.0;
    p.gota(&Caja { x: izq, y, w, h }, 14.0, false);
    p.linea(&r.pregunta, CHICA_FUERTE, izq + 14.0, y + 12.0, w - 28.0, p.a.suave);
    p.deslizable(Lista::Respuesta, izq + 14.0, y + 20.0 + hp, w - 28.0, 170.0, x.baja(Lista::Respuesta), p.a.gota_fuerte, &texto);
    let (mut der, yp) = (izq + w - 14.0, y + h - 8.0 - pie);
    der = p.enlace(Toca::CerrarRespuesta, "Cerrar", der, yp) - 14.0;
    if !r.pensando && !r.fallo {
        der = p.enlace(Toca::Copiar, "Copiar", der, yp) - 14.0;
    }
    if r.falta_sesion {
        der = p.enlace(Toca::Sesion, "Iniciar sesión", der, yp) - 14.0;
    }
    if r.pensando {
        p.enlace(Toca::Detener, "Detener", der, yp);
    }
    h
}

fn chats(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    let (h1, h2) = (p.alto(FUERTE), p.alto(CHICA));
    let alto = 2.0 * p.fino() + 18.0 + h1 + 1.0 + h2;
    for (i, c) in x.chats.iter().enumerate() {
        let f = Caja { x: izq, y: y + i as f32 * (alto + 6.0), w, h: alto };
        let encima = p.encima(&Toca::Chat(i)) || p.encima(&Toca::ChatMas(i));
        p.gota_con_borde(&f, 14.0, encima, if c.elegido { p.a.acento } else { p.a.borde.con(0.0) });
        p.zona(f, Toca::Chat(i));
        let ye = f.y + (alto - h2 - 12.0) / 2.0;
        let hasta = p.enlace(Toca::ChatMas(i), c.boton, izq + w - 9.0, ye) - 6.0;
        let late = 0.675 + 0.325 * (x.ms.rem_euclid(1400) as f32 / 1400.0 * std::f32::consts::TAU).cos();
        let color = match c.estado { Haciendo::Listo => Color::rgb(0x34C759), Haciendo::Trabajando => p.a.acento.con(late), Haciendo::Pide => Color::rgb(0xE5B34D) };
        p.fondo(&Caja { x: izq + 14.0, y: f.y + 10.0 + h1 / 2.0 - 4.5, w: 9.0, h: 9.0 }, 4.5, color);
        let tx = izq + 34.0;
        p.linea(&c.nombre, FUERTE, tx, f.y + 10.0, hasta - tx, p.a.texto);
        p.linea(&c.detalle, CHICA, tx, f.y + 11.0 + h1, hasta - tx, p.a.suave);
    }
    (x.chats.len() as f32 * (alto + 6.0) - 6.0).max(0.0)
}

fn avisos(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    let (h1, h2, h3) = (p.alto(FUERTE), p.alto(CHICA), p.alto(MINI));
    let alto = 20.0 + h1 + 2.0 + h2 + 2.0 + h3;
    for (i, a) in x.avisos.iter().enumerate() {
        let f = Caja { x: izq, y: y + i as f32 * (alto + 6.0), w, h: alto };
        p.gota(&f, 14.0, false);
        p.zona(f, Toca::Aviso(a.id));
        let c = Caja { x: izq + 10.0, y: f.y + alto / 2.0 - 16.0, w: 32.0, h: 32.0 };
        let (fondo, color, icono, grosor) = match a.clase {
            Clase::Listo => (p.a.ambiente.acento().con(0.18), p.acento_texto, LISTO, 2.4),
            Clase::Permiso => (p.a.acento, p.sobre_acento, PERMISO, 2.2),
            Clase::Esperando => (p.a.gota_fuerte, p.a.texto, ESPERANDO, 2.2),
        };
        p.fondo(&c, 10.0, fondo);
        p.icono(icono, grosor, &al_medio(&c, 16.0), color);
        let (tx, tw) = (izq + 52.0, w - 52.0 - 48.0);
        let mut ty = f.y + 10.0;
        ty += p.linea(&a.titulo, FUERTE, tx, ty, tw, p.a.texto) + 2.0;
        ty += p.linea(&a.detalle, CHICA, tx, ty, tw, p.a.suave) + 2.0;
        p.linea(&a.meta, MINI, tx, ty, tw, p.a.suave);
        p.boton_icono(Toca::QuitarAviso(a.id), Caja { x: izq + w - 38.0, y: f.y + alto / 2.0 - 14.0, w: 28.0, h: 28.0 }, 8.0, &[EQUIS], 14.0, 2.67, p.a.suave);
    }
    (x.avisos.len() as f32 * (alto + 6.0) - 6.0).max(0.0)
}

fn vacio(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    let texto = match (x.sesion, x.conectado) {
        (false, _) => "Conecta tu cuenta de Claude en Configuración para hacerle preguntas desde aquí.",
        (_, true) => "Aquí llegarán los avisos de Claude Code: cuando termine una tarea, necesite tu permiso o espere tu respuesta.",
        _ => "Ya puedes preguntarle a Claude. Si activas los avisos, también te contaré cuando Claude Code termine o te necesite.",
    };
    let mut ht = 0.0;
    p.medir(|p| ht = p.parrafo(texto, CHICA, 0.0, 0.0, w - 24.0, 17.4, 9, p.a.suave));
    let falta = !(x.sesion && x.conectado);
    let hl = p.alto(CHICA_FUERTE);
    let h = 24.0 + ht + 8.0 + if falta { hl } else { 0.0 };
    p.gota(&Caja { x: izq, y, w, h }, 14.0, false);
    p.parrafo(texto, CHICA, izq + 12.0, y + 12.0, w - 24.0, 17.4, 9, p.a.suave);
    if falta {
        let t = if x.sesion { "Activar avisos" } else { "Conectar en Configuración" };
        let tw = p.ancho(t, CHICA_FUERTE);
        p.enlace_en(Toca::Configurar, t, Caja { x: izq + 12.0, y: y + 20.0 + ht, w: tw, h: hl }, 0.0);
    }
    h
}

pub fn proyectos(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    let e = Escrito { cual: Cuadro::Proyectos, campo: &x.campos[&Cuadro::Proyectos], pista: "Abrir Claude Code en…", foco: x.foco == Some(Cuadro::Proyectos), cursor: x.cursor };
    let mut y = y + p.cuadro(&e, izq, y, w, None);
    if !x.proyectos.is_empty() {
        y += 8.0;
        let lista = |p: &mut Pluma, y: f32, w: f32| {
            let (h1, h2) = (p.alto(FUERTE), p.alto(MINI));
            let alto = alto_proyecto(p);
            for (i, q) in x.proyectos.iter().enumerate() {
                let f = Caja { x: izq, y: y + i as f32 * (alto + 2.0), w, h: alto };
                if i == x.elegido {
                    p.fondo(&f, 10.0, p.a.gota_fuerte);
                }
                let hace = calendario::hace_dias(x.ahora - a_local(q.fecha));
                let ancho = p.ancho(&hace, MINI);
                p.linea(&hace, MINI, izq + w - 12.0 - ancho, f.y + 7.0 + h1 - h2 - 0.5, ancho + 1.0, p.a.suave);
                p.linea(&q.nombre, FUERTE, izq + 12.0, f.y + 7.0, w - 36.0 - ancho, p.a.texto);
                p.linea(&q.corta, MINI, izq + 12.0, f.y + 8.0 + h1, w - 24.0, p.a.suave);
                p.zona(f, Toca::Proyecto(i));
            }
            x.proyectos.len() as f32 * (alto + 2.0) - 2.0
        };
        y += p.deslizable(Lista::Proyectos, izq, y, w, 270.0, x.baja(Lista::Proyectos), p.a.gota_fuerte, &lista);
    }
    y + nota(p, &x.nota_proyectos, izq, y + 8.0, w, 8.0)
}

pub fn alto_proyecto(p: &Pluma) -> f32 {
    15.0 + p.alto(FUERTE) + p.alto(MINI)
}
