//! Páginas de controles, apps de fondo y calendario.
use super::barra::icono;
use super::isla::{Datos, Tile};
use super::lienzo::{Hacia, Letra};
use super::pluma::*;
use crate::modelos::calendario;
use crate::modelos::config::Color;
use crate::modelos::isla::*;
use crate::modelos::limite::DIA;
use crate::modelos::medidas::Caja;
use crate::modelos::temporizador::{Estado, MINUTOS};

const WIFI: &[&str] = &["M2 8.5a15 15 0 0 1 20 0", "M5 12a10 10 0 0 1 14 0", "M8.5 15.5a5 5 0 0 1 7 0", "M11 19a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"];
const BLUETOOTH: &[&str] = &["m7 7 10 10-5 5V2l5 5L7 17"];
const PANTALLA: &str = "M5.5 4H18.5A3 3 0 0 1 21.5 7V17A3 3 0 0 1 18.5 20H5.5A3 3 0 0 1 2.5 17V7A3 3 0 0 1 5.5 4Z";
const MODO_BARRA: &str = "M8 14H16A1.5 1.5 0 0 1 16 17H8A1.5 1.5 0 0 1 8 14Z";
const MODO_ISLA: &str = "M8 4h8v1.5a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2z";
const SIGUE: &str = "m9 5 7 7-7 7";
const LUNA: &[&str] = &["M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z"];
const SOL: &[&str] = &["M8 12a4 4 0 1 0 8 0a4 4 0 1 0 -8 0", "M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"];
const CUATRO: &[&str] = &[
    "M5.5 3.5H8.5A2 2 0 0 1 10.5 5.5V8.5A2 2 0 0 1 8.5 10.5H5.5A2 2 0 0 1 3.5 8.5V5.5A2 2 0 0 1 5.5 3.5Z", "M15.5 3.5H18.5A2 2 0 0 1 20.5 5.5V8.5A2 2 0 0 1 18.5 10.5H15.5A2 2 0 0 1 13.5 8.5V5.5A2 2 0 0 1 15.5 3.5Z",
    "M5.5 13.5H8.5A2 2 0 0 1 10.5 15.5V18.5A2 2 0 0 1 8.5 20.5H5.5A2 2 0 0 1 3.5 18.5V15.5A2 2 0 0 1 5.5 13.5Z", "M15.5 13.5H18.5A2 2 0 0 1 20.5 15.5V18.5A2 2 0 0 1 18.5 20.5H15.5A2 2 0 0 1 13.5 18.5V15.5A2 2 0 0 1 15.5 13.5Z",
];
const CAMPANA: &[&str] = &["M6 9a6 6 0 0 1 12 0c0 6 2.5 7.5 2.5 7.5h-17S6 15 6 9", "M10.2 20.5a2 2 0 0 0 3.6 0"];
const PENDIENTES: &[&str] = &["m3.5 6.5 1.8 1.8 3-3.6M3.5 16.5l1.8 1.8 3-3.6M12.5 7h8M12.5 17h8"];
const TUERCA: &[&str] = &["M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z", "M9 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0"];
const VUELTA: &[&str] = &["M21 12a9 9 0 1 1-2.8-6.5L21 8", "M21 3v5h-5"];
const PARLANTE: &str = "M4 9.5v5h3.5L12 18.5v-13L7.5 9.5z";
const ONDAS: &str = "M15.5 9a4.2 4.2 0 0 1 0 6M18.3 6.5a8 8 0 0 1 0 11";
const MUDO: &str = "m16 9.5 5 5m0-5-5 5";
const ATRAS: &str = "m15 5-7 7 7 7";
const GRANDE: &str = "M14 4h6v6M20 4l-7 7M10 20H4v-6M4 20l7-7";
const DE_NUEVO: &[&str] = &["M3 12a9 9 0 1 0 3-6.7L3 8", "M3 3v5h5"];

pub fn controles(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    let ancho = (w - 10.0) / 2.0;
    let modo = |m| Tile { hay: true, detalle: nombre_modo(m).into(), ..Default::default() };
    let tiles = [
        ("Wi-Fi", x.radios[0].clone(), Toca::Radio(Radio::Wifi), Some(Toca::IrWindows(Radio::Wifi))),
        ("Modo de la barra", modo(x.barra), Toca::ModoBarra, None),
        ("Bluetooth", x.radios[1].clone(), Toca::Radio(Radio::Bluetooth), Some(Toca::IrWindows(Radio::Bluetooth))),
        ("Modo de la isla", modo(x.isla), Toca::ModoIsla, None),
    ];
    for (i, (nombre, t, toca, ir)) in tiles.into_iter().enumerate() {
        let c = Caja { x: izq + (i % 2) as f32 * (ancho + 10.0), y: y + (i / 2) as f32 * 66.0, w: ancho, h: 56.0 };
        tile(p, nombre, &t, &c, toca, ir, x);
    }
    let mut y = y + 122.0 + 14.0;
    redondos(p, x, izq, y, w);
    y += 46.0 + 14.0;
    if x.reinicio {
        y += reinicio(p, izq, y, w) + 14.0;
    }
    volumen(p, x, izq, y, w);
    y += 28.0;
    if let Some(b) = x.brillo {
        y += 6.0;
        p.icono(SOL, 2.0, &Caja { x: izq, y: y + 4.0, w: 20.0, h: 20.0 }, p.a.texto);
        nivel(p, "Brillo", Nivel::Brillo, b, false, izq, y, w);
        y += 28.0;
    }
    y
}

fn tile(p: &mut Pluma, nombre: &str, t: &Tile, c: &Caja, toca: Toca, ir: Option<Toca>, x: &Datos) {
    let encima = p.encima(&toca) && t.hay;
    let d = p.d;
    let flecha = ir.is_some();
    if t.hay {
        p.zona(*c, toca);
    }
    d.con_opacidad(if t.hay || p.mide { 1.0 } else { 0.5 }, || {
        let color = if t.encendido { p.sobre_acento } else { p.a.texto };
        if t.encendido {
            p.lleno_desde(c, 28.0, encima, p.fino());
        } else {
            p.gota_con_borde(c, 28.0, encima, p.a.borde);
        }
        let r = Caja { x: c.x + 9.0, y: c.y + 8.0, w: 40.0, h: 40.0 };
        p.fondo(&r, 20.0, if t.encendido { Color::TINTA.con(0.14) } else { p.a.gota_fuerte });
        // Mientras cambia, el ícono late.
        let late = if t.ocupado { 0.675 + 0.325 * (x.ms as f32 % 1000.0 / 1000.0 * std::f32::consts::TAU).cos() } else { 1.0 };
        let i = al_medio(&r, 20.0);
        let tinta = color.con(color.a * late);
        match nombre {
            "Wi-Fi" => p.icono(WIFI, 2.0, &i, tinta),
            "Bluetooth" => p.icono(BLUETOOTH, 2.0, &i, tinta),
            _ => {
                let adentro = if nombre == "Modo de la barra" { MODO_BARRA } else { MODO_ISLA };
                p.icono(&[PANTALLA, adentro], 2.0, &i, tinta);
                relleno(p, adentro, &i, tinta);
            }
        }
        let tx = c.x + 59.0;
        let tw = c.x + c.w - 1.0 - if flecha { 34.0 } else { 12.0 } - tx;
        let detalle = Letra::nueva(12, 500);
        let ty = c.y + (c.h - p.alto(TITULO) - 1.0 - p.alto(detalle)) / 2.0;
        let h = p.linea(nombre, TITULO, tx, ty, tw, color);
        p.linea(&t.detalle, detalle, tx, ty + h + 1.0, tw, color.con(0.85));
    });
    if let Some(ir) = ir {
        let b = Caja { x: c.x + c.w - 38.0, y: c.y + 12.0, w: 32.0, h: 32.0 };
        if p.encima(&ir) {
            p.fondo(&b, 16.0, p.a.gota_fuerte);
        }
        p.icono(&[SIGUE], 2.2, &al_medio(&b, 14.0), if t.encendido { p.sobre_acento } else { p.a.texto });
        p.zona(b, ir);
    }
}

fn relleno(p: &Pluma, trazo: &str, c: &Caja, color: Color) {
    if !p.mide {
        p.d.transformado(c.w / 24.0, c.x, c.y, || p.d.forma(trazo, 0.0, 0.0, color));
    }
}

fn redondos(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) {
    let botones: [(Toca, &[&str], u32); 6] = [
        (Toca::Tema, if p.a.oscuro { LUNA } else { SOL }, 0), (Toca::AbrirFondo, CUATRO, 0), (Toca::Notificaciones, CAMPANA, x.notificaciones),
        (Toca::Pendientes, PENDIENTES, x.pendientes), (Toca::Ajustes, TUERCA, 0), (Toca::Reiniciar, VUELTA, 0),
    ];
    let paso = (w - 20.0 - 46.0) / 5.0;
    for (i, (t, icono, cuenta)) in botones.into_iter().enumerate() {
        let c = Caja { x: izq + 10.0 + i as f32 * paso, y, w: 46.0, h: 46.0 };
        let encima = p.encima(&t);
        p.gota_con_borde(&c, 23.0, encima || (t == Toca::Reiniciar && x.reinicio), p.a.borde);
        let giro = match t { Toca::Ajustes => 45.0, Toca::Reiniciar => 90.0, _ => 0.0 };
        if encima && giro > 0.0 && !p.mide {
            let m = al_medio(&c, 20.0);
            p.d.girado(giro * x.giro, c.x + 23.0, c.y + 23.0, || p.icono(icono, 2.0, &m, p.a.texto));
        } else {
            p.icono(icono, 2.0, &al_medio(&c, 20.0), p.a.texto);
        }
        if cuenta > 0 {
            let l = Letra::nueva(11, 700).al(Hacia::Centro);
            let texto = if cuenta > 99 { "99+".into() } else { cuenta.to_string() };
            let w = (p.ancho(&texto, l) + 10.0).max(18.0);
            let b = Caja { x: c.x + 46.0 - 1.0 + 3.0 - w, y: y + 1.0 - 3.0, w, h: 18.0 };
            p.fondo(&b, 9.0, p.a.acento);
            p.texto(&texto, l, &b, p.sobre_acento);
        }
        p.zona(c, t);
    }
}

fn reinicio(p: &mut Pluma, izq: f32, y: f32, w: f32) -> f32 {
    let texto = "Reiniciar no cambia nada tuyo. El diseño original borra tamaño, colores y modos que elegiste.";
    let h_titulo = 13.0 * 1.45;
    let mut h_texto = 0.0;
    p.medir(|p| h_texto = p.parrafo(texto, CHICA, 0.0, 0.0, w - 28.0, 17.4, 9, p.a.suave));
    let h = 12.0 + h_titulo + h_texto + 10.0 + 32.0 + 12.0;
    p.gota(&Caja { x: izq, y, w, h }, 16.0, false);
    p.parrafo("¿Orilla se trabó?", TITULO, izq + 14.0, y + 12.0, w - 28.0, h_titulo, 1, p.a.texto);
    p.parrafo(texto, CHICA, izq + 14.0, y + 12.0 + h_titulo, w - 28.0, 17.4, 9, p.a.suave);
    let l = Letra::nueva(12, 700);
    let mut bx = izq + 14.0;
    for (t, nombre, tono) in [(Toca::ReiniciarSi, "Reiniciar", Tono::Acento), (Toca::Restablecer, "Diseño original", Tono::Suave)] {
        let bw = p.ancho(nombre, l) + 32.0;
        p.boton(t, nombre, Caja { x: bx, y: y + h - 44.0, w: bw, h: 32.0 }, 16.0, tono, l);
        bx += bw + 8.0;
    }
    h
}

pub fn parlante(p: &Pluma, c: &Caja, mudo: bool, color: Color) {
    p.icono(&[PARLANTE, if mudo { MUDO } else { ONDAS }], 2.0, c, color);
    relleno(p, PARLANTE, c, color);
}

/// Fila del volumen: también está en Música.
pub fn volumen(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) {
    let (v, silencio) = x.volumen;
    let b = Caja { x: izq - 4.0, y, w: 28.0, h: 28.0 };
    if p.encima(&Toca::Silencio) {
        p.fondo(&b, 14.0, p.a.gota_fuerte);
    }
    parlante(p, &al_medio(&b, 20.0), silencio || v == 0, p.a.texto);
    p.zona(b, Toca::Silencio);
    nivel(p, "Volumen", Nivel::Volumen, v, silencio, izq, y, w);
}

#[allow(clippy::too_many_arguments)]
fn nivel(p: &mut Pluma, nombre: &str, cual: Nivel, v: i32, mudo: bool, izq: f32, y: f32, w: f32) {
    p.texto(nombre, FUERTE, &Caja { x: izq + 30.0, y, w: 62.0, h: 28.0 }, p.a.texto);
    let pista = Caja { x: izq + 92.0, y: y + 2.0, w: w - 134.0, h: 24.0 };
    deslizador(p, Toca::Nivel(cual), &pista, v as f32 / 100.0, 10.0, 16.0, true, Color::BLANCO);
    let l = Letra::nueva(12, 600).cifras().al(Hacia::Derecha);
    p.texto(&if mudo { "Mudo".into() } else { format!("{v}%") }, l, &Caja { x: izq + w - 44.0, y, w: 44.0, h: 28.0 }, p.a.texto);
}

/// c: lo que se puede tocar. La bolita solo se ve con el mouse encima.
#[allow(clippy::too_many_arguments)]
pub fn deslizador(p: &mut Pluma, t: Toca, c: &Caja, lleno: f32, alto: f32, bola: f32, vivo: bool, color: Color) {
    let via = Caja { y: c.y + (c.h - alto) / 2.0, h: alto, ..*c };
    p.fondo(&via, alto / 2.0, p.a.gota_fuerte);
    if lleno > 0.0 && !p.mide {
        // Lo lleno tapa lo de atrás: no se suman las transparencias.
        p.d.recortado(&Caja { w: via.w * lleno.min(1.0), ..via }, || p.d.redondeado(&via, alto / 2.0, p.a.acento));
    }
    if vivo {
        if p.encima(&t) {
            let bx = c.x + (c.w - bola) * lleno.clamp(0.0, 1.0);
            let b = Caja { x: bx, y: c.y + (c.h - bola) / 2.0, w: bola, h: bola };
            p.fondo(&b, bola / 2.0, color);
        }
        p.zona(*c, t);
    }
}

pub fn fondo(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    p.boton_icono(Toca::Volver, Caja { x: izq - 6.0, y, w: 28.0, h: 28.0 }, 14.0, &[ATRAS], 16.0, 2.2, p.a.suave);
    p.texto("Apps de fondo", Letra::nueva(14, 700), &Caja { x: izq + 26.0, y, w: 200.0, h: 28.0 }, p.a.texto);
    let mut y = y + 38.0;
    if x.fondo.is_empty() {
        y += 10.0;
        return y + super::isla_musica::nada(p, "Nada de fondo", "Aquí salen las apps que siguen andando sin ventana.", izq, y, w);
    }
    let lista = |p: &mut Pluma, y: f32, w: f32| {
        let ancho = (w - 24.0) / 5.0;
        let l = MINI.al(Hacia::Centro);
        let alto = 8.0 + 34.0 + 6.0 + p.alto(l) + 8.0;
        for (i, (nombre, dibujo)) in x.fondo.iter().enumerate() {
            let c = Caja { x: izq + (i % 5) as f32 * (ancho + 6.0), y: y + (i / 5) as f32 * (alto + 6.0), w: ancho, h: alto };
            if p.encima(&Toca::App(i)) {
                p.fondo(&c, 14.0, p.a.gota_fuerte);
            }
            let ic = Caja { x: c.x + (ancho - 34.0) / 2.0, y: c.y + 8.0, w: 34.0, h: 34.0 };
            match dibujo {
                _ if p.mide => {}
                Some(dibujo) => icono(p.d, &p.a, dibujo, &ic, 0.0),
                None => super::barra::inicial(p.d, nombre.chars().next().unwrap_or('?'), &ic, 10.0, p.a.gota, p.acento_texto, 15),
            }
            p.linea(nombre, l, c.x + 4.0, c.y + 48.0, ancho - 8.0, p.a.texto);
            p.zona(c, Toca::App(i));
        }
        x.fondo.len().div_ceil(5) as f32 * (alto + 6.0) - 6.0
    };
    y + p.deslizable(Lista::Fondo, izq, y, w, 260.0, x.baja(Lista::Fondo), p.a.gota_fuerte, &lista)
}

pub fn calendario(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    let mw = w - 164.0 - 15.0;
    let (anio, mes) = x.mes;
    p.texto(&calendario::titulo(anio, mes), TITULO, &Caja { x: izq + 6.0, y, w: mw - 90.0, h: 28.0 }, p.a.texto);
    p.zona(Caja { x: izq, y, w: mw - 84.0, h: 28.0 }, Toca::Hoy);
    let flechas = [(Toca::CalendarioGrande, GRANDE, 2.4), (Toca::Mes(-1), "M15.43 4.29L7.71 12L15.43 19.71", 3.43), (Toca::Mes(1), "M8.57 4.29L16.29 12L8.57 19.71", 3.43)];
    for (i, (t, trazo, grosor)) in flechas.into_iter().enumerate() {
        p.boton_icono(t, Caja { x: izq + mw - 84.0 + i as f32 * 28.0, y, w: 28.0, h: 28.0 }, 14.0, &[trazo], 14.0, grosor, p.a.suave);
    }
    let col = mw / 7.0;
    let l = Letra::nueva(11, 600).cifras().al(Hacia::Centro);
    let ys = y + 32.0;
    for (i, letra) in ["L", "M", "M", "J", "V", "S", "D"].into_iter().enumerate() {
        p.linea(letra, l, izq + i as f32 * col, ys, col, p.a.suave);
    }
    let yd = ys + p.alto(l) + 2.0;
    let parte = calendario::cuadricula(anio, mes);
    let hoy = x.ahora.div_euclid(DIA);
    for i in 0..42 {
        let dia = parte + i;
        let (_, m, n) = calendario::civil(dia);
        if m != mes {
            continue;
        }
        let c = Caja { x: izq + (i % 7) as f32 * col + (col - 26.0) / 2.0, y: yd + (i / 7) as f32 * 26.0, w: 26.0, h: 26.0 };
        let (peso, color) = if dia == hoy {
            p.lleno(&c, 9.0, false);
            (700, p.sobre_acento)
        } else {
            (500, if i % 7 > 4 { p.a.suave } else { p.a.texto })
        };
        p.texto(&n.to_string(), Letra::nueva(12, peso).cifras().al(Hacia::Centro), &c, color);
    }
    let alto = yd + 156.0 - y;
    p.fondo(&Caja { x: izq + mw + 14.0, y, w: 1.0, h: alto }, 0.0, p.a.borde);
    tiempo(p, x, &Caja { x: izq + w - 150.0, y, w: 150.0, h: alto });
    y + alto
}

fn tiempo(p: &mut Pluma, x: &Datos, c: &Caja) {
    let t = &x.tiempo;
    let l = MINI.al(Hacia::Centro);
    let mut y = c.y + (c.h - (p.alto(l) + 8.0 + 38.0 + 8.0 + 36.0 + 8.0 + 2.0 + 26.0)) / 2.0;
    let arriba = match t.estado {
        Estado::Corriendo => format!("termina a las {}", calendario::hora(x.ahora + (t.fin - x.ms).div_euclid(60_000))),
        Estado::Pausado => "en pausa".into(),
        Estado::Quieto => "Concéntrate un rato".into(),
    };
    y += p.linea(&arriba, l, c.x, y, c.w, p.a.suave) + 8.0;
    let color = p.a.texto.con(if t.estado == Estado::Pausado { 0.55 } else { 1.0 });
    p.texto(&t.cuenta(x.ms), Letra::nueva(38, 700).cifras().al(Hacia::Centro), &Caja { x: c.x, y: y - 10.0, w: c.w, h: 58.0 }, color);
    y += 46.0;
    let activo = t.estado != Estado::Quieto;
    let texto = match t.estado { Estado::Quieto => "Empezar", Estado::Corriendo => "Pausar", Estado::Pausado => "Seguir" };
    let w = p.ancho(texto, TITULO) + 40.0;
    let bx = c.x + (c.w - w - if activo { 42.0 } else { 0.0 }) / 2.0;
    p.boton(Toca::Tiempo, texto, Caja { x: bx, y, w, h: 36.0 }, 18.0, Tono::Acento, TITULO);
    if activo {
        let b = Caja { x: bx + w + 6.0, y, w: 36.0, h: 36.0 };
        p.fondo(&b, 18.0, if p.encima(&Toca::TiempoReiniciar) { p.a.gota_fuerte } else { p.a.gota });
        p.icono(DE_NUEVO, 2.2, &al_medio(&b, 16.0), p.a.texto);
        p.zona(b, Toca::TiempoReiniciar);
    }
    y += 46.0;
    let anchos = MINUTOS.map(|m| p.ancho(&m.to_string(), CHICA_FUERTE) + 14.0);
    let mut mx = c.x + (c.w - anchos.iter().sum::<f32>() - 9.0) / 2.0;
    for (m, w) in MINUTOS.into_iter().zip(anchos) {
        let b = Caja { x: mx, y, w, h: 26.0 };
        let esta = m * 60_000 == t.duracion;
        let opacidad = if activo { 0.45 } else { 1.0 };
        let fondo = if esta { p.a.gota_fuerte } else { p.a.gota };
        if esta || (!activo && p.encima(&Toca::Minutos(m))) {
            p.fondo(&b, 9.0, fondo.con(fondo.a * opacidad));
        }
        p.texto(&m.to_string(), CHICA_FUERTE.al(Hacia::Centro), &b, if esta { p.a.texto } else { p.a.suave }.con(opacidad));
        if !activo {
            p.zona(b, Toca::Minutos(m));
        }
        mx += w + 3.0;
    }
}
