//! La sección Claude de la Configuración: la cuenta, y qué pasa con Claude Code.
use super::ajustes::{Datos, ENTRE_GRUPOS, Fila, Final, ROJO, ancho_boton, boton, boton_fuerte, caja_de_texto, chico, encabezado, filas};
use super::lienzo::{Hacia, Letra, Tramo};
use super::pluma::{CHICA, Pluma};
use crate::modelos::ajustes::{Cambia, EnAjustes, Fase};
use crate::modelos::config::Color;
use crate::modelos::isla::{Cuadro, Lista};
use crate::modelos::medidas::Caja;

const CODIGO: Letra = Letra::nueva(11, 400).codigo();
const LINEA_CODIGO: f32 = 11.0 * 1.45;
const BARRITA: f32 = 8.0;

pub fn claude(p: &mut Pluma, d: &Datos, x: f32, y0: f32, w: f32) -> f32 {
    let mut y = y0 + cuenta(p, d, x, y0, w) + ENTRE_GRUPOS;
    y = encabezado(p, "En tu escritorio", "", x, y, w);
    let mut l = vec![
        Fila::nueva("Chat de claude.ai", "Abre la web de Claude en tu navegador", Final::Boton(EnAjustes::Chat, "Abrir")),
        Fila::interruptor(Cambia::Avisos, "Avisos de Claude Code", if d.avisos { "Conectado: Orilla recibe los avisos de Claude Code" } else { "Cuando termine, pida permiso o espere tu respuesta" }),
    ];
    if d.avisos {
        l.push(Fila::interruptor(Cambia::Responder, "Responder desde Orilla", "Aprueba permisos, contesta preguntas y escríbele a un chat sin abrirlo"));
    }
    l.push(Fila::interruptor(Cambia::Trabajando, "Mostrar \"Trabajando\" en el menú superior", "La mascota camina mientras Claude trabaja"));
    l.push(Fila::interruptor(Cambia::Limite, "Mostrar tu límite en la barra", "Cuánto llevas usado y cuándo se renueva. Leerlo no gasta uso."));
    y += filas(p, d, &l, x, y, w);
    if d.confirma_avisos {
        y += 10.0;
        let texto = format!("Para recibir los avisos, Orilla agrega estos <hooks> a tu configuración de Claude Code ({}). No cambia nada más y antes guarda un respaldo ({{settings.json.orilla-respaldo}}). Puedes quitarlos cuando quieras apagando este interruptor.", d.archivo);
        y += confirmar(p, d, &[&texto], 0, "Activar avisos", x, y, w);
    }
    if d.confirma_responder && d.avisos {
        y += 10.0;
        y += confirmar(p, d, &[
            "<Qué cambia:> cuando un chat de la app de Claude te pida permiso, podrás permitirlo desde el menú superior. Orilla nunca permite nada por su cuenta: cada permiso espera tu clic y vale una sola vez.",
            "Para eso agrega estos <hooks> a tu configuración de Claude Code y antes guarda un respaldo. El segundo deja un programa pequeño esperando en cada chat que termina, hasta 8 horas, por si le escribes. Claude ve que el mensaje vino desde Orilla.",
        ], 1, "Activar", x, y, w);
    }
    if d.avisos {
        y += 6.0;
        y += chico(p, "¿Te llegan dos avisos? Los de abajo a la derecha son de la app de Claude. Apágalos ahí, en Configuración, Notificaciones.", x, y, w, p.a.suave);
    }
    if !d.error_avisos.is_empty() {
        y += 10.0;
        y += chico(p, &d.error_avisos, x, y, w, ROJO);
    }
    y - y0
}

const ESPERA: &str = "Entra con tu cuenta en el navegador y autoriza a Claude Code. Al terminar, esto cambia solo.";

/// Lo que dice la tarjeta: en qué va, y qué hacer.
fn dice(d: &Datos) -> (&'static str, &'static str) {
    match d.fase {
        Fase::Esperando | Fase::Malo => ("Esperando…", ESPERA),
        Fase::Revisando => ("Revisando…", "Comprobando el código con Claude."),
        Fase::Consola => ("Esperando…", "Sigue los pasos en la ventana que se abrió. Al terminar, esto cambia solo."),
        Fase::Error => ("Sin conectar", "No se pudo iniciar sesión. Inténtalo de nuevo."),
        Fase::Quieta if d.sesion => ("Conectada", "Ya puedes preguntarle a Claude desde el menú superior. Usa tu plan de Claude, sin clave de API."),
        Fase::Quieta if d.instalado => ("Sin conectar", "Inicia sesión con tu cuenta en la página oficial de Claude, sin clave de API. Orilla nunca ve tu contraseña."),
        Fase::Quieta => ("Falta Claude Code", "Para conectar tu cuenta necesitas tener Claude Code instalado en este equipo."),
    }
}

fn cuenta(p: &mut Pluma, d: &Datos, x: f32, y: f32, w: f32) -> f32 {
    let (chip, texto) = dice(d);
    let (titulo, curso) = (Letra::nueva(16, 700), d.fase.en_curso());
    let (tx, tw, linea) = (x + 18.0 + 72.0, w - 36.0 - 72.0, 12.0 * 1.45);
    let alto_texto = p.alto(titulo) + 4.0 + p.d.alto_parrafo(texto, CHICA, tw, linea, 9);
    let alto = alto_texto.max(56.0);
    let entrar = !d.sesion || d.fase != Fase::Quieta;
    let alto_chip = p.alto(CHIP) + 8.0;
    let botones = if entrar { 38.0 } else { alto_chip };
    let ayuda = match (curso, d.con_codigo) {
        (false, _) => 0.0,
        (true, false) => 14.0 + p.alto(ENLACE),
        (true, true) => 14.0 + 38.0 + 2.0 * p.fino(),
    } + if curso && (d.codigo_malo || d.fase == Fase::Malo) { 8.0 + p.alto(CHICA) } else { 0.0 };
    let total = 36.0 + alto + 14.0 + botones + ayuda;
    p.gota(&Caja { x, y, w, h: total }, 18.0, false);
    if p.mide {
        return total;
    }

    let logo = Caja { x: x + 18.0, y: y + 18.0 + (alto - 56.0) / 2.0, w: 56.0, h: 56.0 };
    p.fondo(&logo, 16.0, p.a.acento);
    p.a.flor_de(p.d, &super::pluma::al_medio(&logo, 34.0), p.sobre_acento);
    let ty = y + 18.0 + (alto - alto_texto) / 2.0;
    let h = p.linea("Tu cuenta de Claude", titulo, tx, ty, tw, p.a.texto);
    p.parrafo(texto, CHICA, tx, ty + h + 4.0, tw, linea, 9, p.a.suave);

    let mut y = y + 18.0 + alto + 14.0;
    let conectada = d.sesion && d.fase == Fase::Quieta;
    let c = Caja { x: x + 18.0, y: y + (botones - alto_chip) / 2.0, w: p.ancho(chip, CHIP) + 20.0, h: alto_chip };
    p.fondo(&c, alto_chip / 2.0, if conectada { p.a.acento } else { p.a.gota_fuerte });
    p.texto(chip, CHIP.al(Hacia::Centro), &c, if conectada { p.sobre_acento } else { p.a.suave });
    if entrar {
        let nombre = if curso { "Abrir la página otra vez" } else { "Iniciar sesión" };
        let bw = ancho_boton(p, nombre, 16.0);
        let b = Caja { x: x + w - 18.0 - bw, y, w: bw, h: 38.0 };
        if curso {
            boton(p, EnAjustes::Sesion, nombre, b);
            let cw = ancho_boton(p, "Cancelar", 16.0);
            boton(p, EnAjustes::CancelarSesion, "Cancelar", Caja { x: b.x - 8.0 - cw, w: cw, ..b });
        } else {
            boton_fuerte(p, EnAjustes::Sesion, nombre, b, !d.instalado);
        }
    }
    if curso {
        y += botones + 14.0;
        if d.con_codigo {
            let bw = ancho_boton(p, "Listo", 16.0);
            // Los 38 px son por dentro de su borde.
            let alto = 38.0 + 2.0 * p.fino();
            caja_de_texto(p, &d.escrito(Cuadro::Codigo, "Pega aquí el código"), 12.0, Caja { x: x + 18.0, y, w: w - 36.0 - bw - 8.0, h: alto });
            boton_fuerte(p, EnAjustes::EntregarCodigo, "Listo", Caja { x: x + w - 18.0 - bw, y, w: bw, h: 38.0 }, false);
            y += alto;
        } else {
            let (t, e) = ("La página me dio un código", EnAjustes::TengoCodigo);
            let c = Caja { x: x + 18.0, y, w: p.ancho(t, ENLACE), h: p.alto(ENLACE) };
            p.linea(t, ENLACE, c.x, y, c.w + 1.0, p.a.acento);
            p.contorno_de_foco(super::ajustes::en(e), &c, 0.0);
            p.zona(c.crecida(4.0), super::ajustes::en(e));
            y += c.h;
        }
        if d.codigo_malo || d.fase == Fase::Malo {
            chico(p, "Ese código no sirvió. Cópialo completo y pégalo otra vez.", x + 18.0, y + 8.0, w - 36.0, ROJO);
        }
    }
    total
}

const CHIP: Letra = Letra::nueva(11, 600);
const ENLACE: Letra = Letra::nueva(12, 600);

/// "esto <va fuerte> y {esto es código}": el texto sin las marcas, y dónde estaban.
fn con_marcas(t: &str, color: Color) -> (String, Vec<Tramo>) {
    let (mut limpio, mut tramos, mut largo, mut desde) = (String::new(), vec![], 0, 0);
    for c in t.chars() {
        match c {
            '<' | '{' => desde = largo,
            '>' | '}' => tramos.push(Tramo { desde, largo: largo - desde, color, codigo: c == '}' }),
            _ => {
                limpio.push(c);
                largo += c.len_utf16();
            }
        }
    }
    (limpio, tramos)
}

/// Antes de tocar la configuración de Claude Code se muestra qué se le agrega.
#[allow(clippy::too_many_arguments)]
fn confirmar(p: &mut Pluma, d: &Datos, parrafos: &[&str], cual: usize, nombre: &str, x: f32, y: f32, w: f32) -> f32 {
    let (fino, linea) = (p.fino(), 18.0);
    let (dx, dw) = (x + 14.0 + fino, w - 28.0 - 2.0 * fino);
    let textos: Vec<_> = parrafos.iter().map(|t| con_marcas(t, p.a.texto)).collect();
    let nada = Color::TINTA.con(0.0);
    let altos: Vec<f32> = textos.iter().map(|(t, m)| p.d.parrafo_con(t, CHICA, &Caja { x: 0.0, y: 0.0, w: dw, h: 0.0 }, linea, nada, m)).collect();
    let vista = if cual == 0 { &d.vista_avisos } else { &d.vista_responder };
    let lineas = vista.lines().count() as f32;
    let largo = vista.lines().map(|l| l.chars().count()).max().unwrap_or(0) as f32 * p.ancho("0", CODIGO) + 20.0;
    let alto_vista = (lineas * LINEA_CODIGO + 20.0).min(170.0);
    let total = 28.0 + 2.0 * fino + altos.iter().map(|h| h + 10.0).sum::<f32>() + alto_vista + 10.0 + 38.0;
    let c = p.calza(&Caja { x, y, w, h: total });
    p.fondo(&c, 14.0, p.a.gota);
    if p.mide {
        return total;
    }
    p.d.canto(&c, 14.0, fino, &[(0.0, p.a.acento), (1.0, p.a.acento)]);
    let mut y = y + 14.0 + fino;
    for ((t, m), h) in textos.iter().zip(altos) {
        p.d.parrafo_con(t, CHICA, &Caja { x: dx, y, w: dw, h }, linea, p.a.suave, m);
        y += h + 10.0;
    }

    let v = p.calza(&Caja { x: dx, y, w: dw, h: alto_vista });
    p.fondo(&v, 10.0, p.a.panel);
    // Cada barra ocupa lugar solo si hace falta.
    let alta = lineas * LINEA_CODIGO + 20.0;
    let al_lado = if alta > v.h + 0.5 { BARRITA } else { 0.0 };
    let abajo = if largo > v.w - al_lado { BARRITA } else { 0.0 };
    let topes = ((alta - (v.h - abajo)).max(0.0), (largo - (v.w - al_lado)).max(0.0));
    let (baja, corre) = (d.baja_vista[cual].0.min(topes.0), d.baja_vista[cual].1.min(topes.1));
    let mut anota = d.tope_vista.get();
    anota[cual] = topes.1;
    d.tope_vista.set(anota);
    let dentro = Caja { w: v.w - al_lado, h: v.h - abajo, ..v };
    p.listas.push((v, if cual == 0 { Lista::VistaAvisos } else { Lista::VistaResponder }, topes.0));
    let (pluma, texto) = (&*p, p.a.texto);
    pluma.d.recortado(&dentro, || {
        for (i, l) in vista.lines().enumerate() {
            let ly = v.y + 10.0 - baja + LINEA_CODIGO * i as f32;
            if ly > dentro.y - LINEA_CODIGO && ly < dentro.y + dentro.h {
                pluma.d.parrafo(l, CODIGO, &Caja { x: v.x + 10.0 - corre, y: ly, w: 4000.0, h: LINEA_CODIGO }, LINEA_CODIGO, 1, texto);
            }
        }
    });
    if topes.0 > 0.0 {
        let h = dentro.h * dentro.h / (dentro.h + topes.0);
        p.fondo(&Caja { x: v.x + v.w - BARRITA, y: v.y + (dentro.h - h) * baja / topes.0, w: BARRITA, h }, 4.0, p.a.gota_fuerte);
    }
    if topes.1 > 0.0 {
        let bw = dentro.w * dentro.w / (dentro.w + topes.1);
        p.fondo(&Caja { x: v.x + (dentro.w - bw) * corre / topes.1, y: v.y + v.h - BARRITA, w: bw, h: BARRITA }, 4.0, p.a.gota_fuerte);
    }
    y += alto_vista + 10.0;

    let hace = |si| if cual == 0 { EnAjustes::ActivarAvisos(si) } else { EnAjustes::ActivarResponder(si) };
    let bw = ancho_boton(p, nombre, 16.0);
    let b = Caja { x: dx + dw - bw, y, w: bw, h: 38.0 };
    let cw = ancho_boton(p, "Cancelar", 16.0);
    boton(p, hace(false), "Cancelar", Caja { x: b.x - 8.0 - cw, w: cw, ..b });
    boton_fuerte(p, hace(true), nombre, b, false);
    total
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn separa_lo_que_va_marcado() {
        let (t, m) = con_marcas("Ñu <dos> y {tres}.", Color::TINTA);
        assert_eq!(t, "Ñu dos y tres.");
        assert_eq!(m.iter().map(|m| (m.desde, m.largo, m.codigo)).collect::<Vec<_>>(), [(3, 3, false), (9, 4, true)]);
    }
}
