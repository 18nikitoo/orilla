//! El panel de los agentes: el encargo que se escribe, los agentes de la persona, los que
//! esperan, los que trabajan con sus pasos y los que terminaron. También la conversación con
//! uno. Crearlos y cambiarlos se dibuja en panel_perfil.rs.
use super::isla_claude::{FLECHA_ARRIBA, flor};
use super::lienzo::{Hacia, Letra};
use super::borde;
use super::panel::{Datos, MAS, Otro, alto_escrito, ancho_enlace, en, enlace, hoja, nada, titulo};
use super::pluma::*;
use crate::modelos::agentes::{Agente, Estado, Paso, Peticion, lleva, misma};
use crate::modelos::calendario;
use crate::modelos::charlas::{Haciendo, proyecto};
use crate::modelos::config::Color;
use crate::modelos::isla::{Cuadro, Lista, Toca};
use crate::modelos::medidas::Caja;
use crate::modelos::paneles::EnPanel;
use crate::modelos::perfiles::Perfil;
use crate::modelos::solicitudes::Tipo;
use crate::servicios::equipo::a_local;
use crate::vistas::panel_pendientes::{AIRE_NOTA, LINEA_NOTA};

pub const W: f32 = 340.0;
const MARGEN: f32 = 14.0;
/// De arriba hasta el cuadro del encargo, y el aire de abajo.
pub const ARRIBA: f32 = 16.0 + 32.0 + 10.0;
pub const ABAJO: f32 = 16.0;
const PIE: f32 = 42.0; // el proyecto y el botón, bajo lo escrito
const LINEAS: f32 = 7.0; // de encargo a la vista; después se desliza
const PASOS: usize = 3;
/// Lo que se alcanza a mostrar de un permiso en su tarjeta. Si no cabe entero, se revisa aparte.
const RENGLONES: usize = 8;
const CODIGO: f32 = 17.0;
/// Lo que mide cada línea de un mensaje.
pub const RENGLON: f32 = 17.0;

const CARPETA: &[&str] = &["M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"];
const ABAJO_V: &[&str] = &["m6 9 6 6 6-6"];
const COPIAR: &[&str] = &["M11 9h9a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-9a2 2 0 0 1-2-2v-9a2 2 0 0 1 2-2z", "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"];
const ATRAS: &[&str] = &["m15 5-7 7 7 7"];
const LISTO: &[&str] = &["M20 6 9 17l-5-5"];
const ARO: &[&str] = &["M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0"];
const ARCO: &[&str] = &["M12 3.5a8.5 8.5 0 0 1 8.5 8.5"];
const PARAR: &str = "M8.2 7h7.6A1.2 1.2 0 0 1 17 8.2v7.6a1.2 1.2 0 0 1-1.2 1.2H8.2A1.2 1.2 0 0 1 7 15.8V8.2A1.2 1.2 0 0 1 8.2 7Z";
pub const AMBAR: Color = Color::rgb(0xE5B34D);
const VERDE: Color = Color::rgb(0x34C759);
const ROJO: Color = Color::rgb(0xE5484D);
const BOTON: Letra = Letra::nueva(12, 700);

/// Un aro que gira: algo está en marcha. ms: desde cuándo.
pub fn aro_en(d: &super::lienzo::Dibujante, c: &Caja, riel: Color, color: Color, grados: f32) {
    d.icono_de(ARO, 3.2, c, riel);
    d.girado(grados, c.x + c.w / 2.0, c.y + c.h / 2.0, || d.icono_de(ARCO, 3.2, c, color));
}

/// Un punto con su signo: espera, listo o falló.
pub fn signo_en(d: &super::lienzo::Dibujante, c: &Caja, color: Color) {
    d.redondeado(c, c.w / 2.0, color);
    let (x, u) = (c.x + c.w / 2.0, c.w / 18.0);
    d.redondeado(&Caja { x: x - u, y: c.y + 4.2 * u, w: 2.0 * u, h: 5.8 * u }, u, Color::TINTA);
    d.redondeado(&Caja { x: x - 1.1 * u, y: c.y + 11.5 * u, w: 2.2 * u, h: 2.2 * u }, 1.1 * u, Color::TINTA);
}

fn ancho_texto(p: &Pluma) -> f32 {
    W - 2.0 * (AIRE_NOTA.0 + p.fino())
}
/// Lo escrito, a la vista.
fn alto_encargo(p: &Pluma, x: &Datos) -> f32 {
    let h = alto_escrito(p, &x.campos[&Cuadro::Encargo].texto(), ancho_texto(p));
    h.clamp(2.0 * LINEA_NOTA, LINEAS * LINEA_NOTA) + 2.0 * (AIRE_NOTA.1 + p.fino())
}
/// El cuadro y lo que se diga debajo.
fn alto_lanzar(p: &Pluma, x: &Datos) -> f32 {
    alto_encargo(p, x) + PIE + if x.freno.is_empty() { 0.0 } else { 8.0 + alto_freno(p, x) }
}
fn alto_freno(p: &Pluma, x: &Datos) -> f32 {
    p.d.alto_parrafo(&x.freno, CHICA, ancho_freno(p, x), 16.2, 4)
}
fn ancho_freno(p: &Pluma, x: &Datos) -> f32 {
    W - 24.0 - if x.insiste { ancho_enlace(p, "Lanzar igual") + 4.0 } else { 0.0 }
}

/// En una conversación, o con uno de sus agentes; si no, la lista.
fn adentro(x: &Datos) -> bool {
    x.con.is_some() || x.charla.is_some()
}
fn perfil(x: &Datos) -> Option<&Perfil> {
    x.con.and_then(|id| x.perfiles.iter().find(|p| p.id == id))
}
fn conversacion(x: &Datos) -> Option<&Agente> {
    x.charla.and_then(|id| x.agentes.iter().find(|a| a.id == id))
}

fn abajo(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    if x.eligiendo { proyectos(p, x, izq, y, w) } else if adentro(x) { charla(p, x, izq, y, w) } else { lista(p, x, izq, y, w) }
}

pub fn alto(p: &mut Pluma, x: &Datos) -> f32 {
    if x.edita.is_some() {
        return super::panel_perfil::ALTO;
    }
    let mut h = 0.0;
    p.medir(|p| h = alto_lanzar(p, x) + 14.0 + abajo(p, x, 0.0, 0.0, W));
    ARRIBA + h + ABAJO
}

/// El título con la flecha para volver.
pub fn volver(p: &mut Pluma, e: EnPanel, nombre: &str, izq: f32, y: f32, w: f32) {
    let l = Letra::nueva(17, 700);
    let b = Caja { x: izq - 6.0, y: y + 1.0, w: 30.0, h: 30.0 };
    p.boton_icono(en(e), b, 9.0, ATRAS, 18.0, 2.4, p.a.texto);
    p.linea(nombre, l, izq + 29.0, y + (32.0 - p.alto(l)) / 2.0, w - 29.0, p.a.texto);
}

pub fn dibujar(p: &mut Pluma, x: &Datos, c: &Caja) {
    if let Some(e) = &x.edita {
        return super::panel_perfil::dibujar(p, x, e, c);
    }
    let (izq, y) = (c.x + 16.0, c.y + 16.0);
    if adentro(x) {
        let nombre = perfil(x).map(|q| &q.nombre).or(conversacion(x).map(|a| &a.nombre)).cloned().unwrap_or_default();
        let we = if x.con.is_some() { ancho_enlace(p, "Editar") } else { 0.0 };
        volver(p, EnPanel::VolverAAgentes, &nombre, izq, y, W - we - 6.0);
        if let Some(id) = x.con {
            enlace(p, EnPanel::EditarPerfil(id), "Editar", izq + W - we + 6.0, y + 4.0);
        }
    } else {
        flor(p, &Caja { x: izq, y: y + 6.0, w: 20.0, h: 20.0 }, p.a.acento);
        titulo(p, "Agentes", &Caja { x: izq + 29.0, y, w: 200.0, h: 32.0 });
        if x.hoy > 0 {
            p.texto(&format!("{} hoy", x.hoy), CHICA_FUERTE.al(Hacia::Derecha), &Caja { x: izq + W - 140.0, y, w: 140.0, h: 32.0 }, p.acento_texto);
        }
    }
    lanzar(p, x, izq, c.y + ARRIBA);
    let baja = ARRIBA + alto_lanzar(p, x) + 14.0;
    let barra = p.a.gota_fuerte;
    p.deslizable(Lista::Panel, izq, c.y + baja, W + 8.0, c.h - baja - ABAJO, x.baja, barra, &|p, y, w| abajo(p, x, izq, y, w.min(W)));
}

// --- El encargo ---

fn lanzar(p: &mut Pluma, x: &Datos, izq: f32, y: f32) {
    let ht = alto_encargo(p, x);
    let c = Caja { x: izq, y, w: W, h: ht + PIE };
    let pista = match (perfil(x), conversacion(x)) {
        (Some(q), Some(a)) if a.conversa() => format!("Respóndele a {}…", q.nombre),
        (Some(q), _) => format!("Escríbele a {}…", q.nombre),
        (_, Some(_)) => "¿Qué más quieres que haga?".into(),
        _ => "¿Qué quieres que haga Claude?".into(),
    };
    let e = x.escrito(Cuadro::Encargo, &pista);
    p.gota_con_borde(&c, 14.0, false, if e.foco { p.a.acento } else { p.a.borde });
    p.zona(c, Toca::Cuadro(Cuadro::Encargo));
    hoja(p, x, &e, &Caja { h: ht, ..c }.crecida(-p.fino()));
    // Dónde trabaja
    let yb = y + ht;
    // Una conversación ya empezada no se cambia de carpeta.
    let (nombre, fija) = match (conversacion(x), perfil(x), &x.proyecto) {
        (Some(a), Some(q), _) if x.junto(q).is_some_and(|e| misma(e, &a.ruta)) => ("Equipo".into(), true),
        (Some(a), ..) => (proyecto(&a.ruta), true),
        (_, Some(q), _) if x.junto(q).is_some() => ("Equipo".into(), false),
        (_, Some(q), _) if q.ruta.is_empty() => ("Su carpeta".into(), false),
        (_, Some(q), _) => (proyecto(&q.ruta), false),
        (.., Some(q)) => (q.nombre.clone(), false),
        _ => ("Elegir proyecto".into(), false),
    };
    let t = en(if fija { EnPanel::AbrirCarpeta } else { EnPanel::ElegirProyecto });
    let wn = p.ancho(&nombre, CHICA_FUERTE).min(118.0);
    let b = Caja { x: izq + 9.0, y: yb + 2.0, w: 10.0 + 14.0 + 7.0 + wn + if fija { 12.0 } else { 7.0 + 12.0 + 9.0 }, h: 30.0 };
    if !fija || p.encima(&t) {
        p.fondo(&b, 15.0, if p.encima(&t) || x.eligiendo { p.a.gota_fuerte } else { p.a.gota });
    }
    let color = if fija && !p.encima(&t) { p.a.suave } else { p.a.texto };
    p.icono(CARPETA, 2.0, &Caja { x: b.x + 10.0, y: b.y + 8.0, w: 14.0, h: 14.0 }, color);
    p.texto(&nombre, CHICA_FUERTE, &Caja { x: b.x + 31.0, w: wn + 1.0, ..b }, color);
    if !fija {
        p.icono(ABAJO_V, 2.4, &Caja { x: b.x + 31.0 + wn + 7.0, y: b.y + 9.0, w: 12.0, h: 12.0 }, p.a.suave);
    }
    p.zona(b, t);
    // El botón y cuánto queda
    let t = en(EnPanel::Lanzar);
    let f = Caja { x: izq + W - 9.0 - 30.0, y: yb + 2.0, w: 30.0, h: 30.0 };
    p.lleno(&f, 9.0, p.encima(&t));
    p.icono(FLECHA_ARRIBA, 2.2, &al_medio(&f, 15.0), p.sobre_acento);
    p.zona(f, t);
    if let Some(q) = x.queda {
        let (desde, hasta) = (b.x + b.w + 8.0, f.x - 9.0);
        let color = if q <= 10 { AMBAR } else { p.a.suave };
        let largo = format!("Te queda {q} % de sesión");
        let texto = if p.ancho(&largo, CHICA) <= hasta - desde { largo } else { format!("Queda {q} %") };
        p.texto(&texto, CHICA.al(Hacia::Derecha), &Caja { x: desde, y: f.y, w: hasta - desde, h: f.h }, color);
    }
    if !x.freno.is_empty() {
        let yf = c.y + c.h + 8.0;
        let h = p.parrafo(&x.freno, CHICA, izq + 12.0, yf, ancho_freno(p, x), 16.2, 4, p.a.texto);
        if x.insiste {
            let w = ancho_enlace(p, "Lanzar igual");
            enlace(p, EnPanel::LanzarIgual, "Lanzar igual", izq + W - 6.0 - w, yf + (h - 24.0) / 2.0);
        }
    }
}

// --- Lo de abajo ---

fn lista(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    let mut van = y;
    let esperan: Vec<&Agente> = x.agentes.iter().filter(|a| a.trabaja() && !a.pide.is_empty()).collect();
    let trabajan: Vec<&Agente> = x.agentes.iter().filter(|a| a.trabaja() && a.pide.is_empty()).collect();
    let listos: Vec<&Agente> = x.agentes.iter().filter(|a| a.por_ver()).collect();
    let otros = |p: &mut Pluma, van: &mut f32, estado: Haciendo| {
        for (i, o) in x.otros.iter().enumerate().filter(|o| o.1.estado == estado) {
            *van += chat(p, i, o, izq, *van, w) + 8.0;
        }
    };
    let hay = |e: Haciendo| x.otros.iter().any(|o| o.estado == e);
    let quieto = esperan.is_empty() && trabajan.is_empty() && listos.is_empty() && !hay(Haciendo::Pide);
    if x.perfiles.is_empty() && quieto {
        let c = Caja { x: izq, y, w, h: 118.0 };
        van += nada(p, "Crea tu primer agente", "Ponle un nombre, adjunta su prompt y elige cuánto se esfuerza. O escribe arriba un encargo suelto para Claude.", &c).max(118.0);
        let b = Caja { x: izq + (w - 150.0) / 2.0, y: van - 8.0, w: 150.0, h: 34.0 };
        p.boton(en(EnPanel::NuevoPerfil), "Nuevo agente", b, 17.0, Tono::Acento, BOTON);
        van += 34.0 + 10.0 + 8.0;
    } else {
        van += seccion(p, "Tus agentes", izq, van, y);
        if x.equipo.is_some() {
            let texto = "Abrir su carpeta";
            enlace(p, EnPanel::AbrirCarpeta, texto, izq + w - ancho_enlace(p, texto), van - 28.0);
        }
        van += propios(p, x, izq, van, w) + 8.0;
    }
    if !esperan.is_empty() || hay(Haciendo::Pide) {
        van += seccion(p, "Te espera", izq, van, y);
        for a in esperan {
            van += espera(p, x, a, izq, van, w) + 8.0;
        }
        otros(p, &mut van, Haciendo::Pide);
    }
    if !trabajan.is_empty() || hay(Haciendo::Trabajando) {
        van += seccion(p, "Trabajando", izq, van, y);
        for a in trabajan {
            van += trabajo(p, x, a, izq, van, w) + 8.0;
        }
        otros(p, &mut van, Haciendo::Trabajando);
    }
    if !listos.is_empty() {
        let yt = van + if van > y { 6.0 } else { 0.0 };
        van += seccion(p, "Listos", izq, van, y);
        if listos.len() > 1 {
            let wl = ancho_enlace(p, "Limpiar");
            enlace(p, EnPanel::LimpiarAgentes, "Limpiar", izq + w - wl, yt - 2.0);
        }
        for a in listos {
            van += listo(p, x, a, izq, van, w) + 8.0;
        }
    }
    van - 8.0 - y
}

/// Los agentes de la persona, uno al lado del otro.
fn propios(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    const H: f32 = 34.0;
    let (mut cx, mut cy) = (izq, y);
    let mut lugar = |ancho: f32| {
        if cx > izq && cx + ancho > izq + w {
            (cx, cy) = (izq, cy + H + 6.0);
        }
        let c = Caja { x: cx, y: cy, w: ancho, h: H };
        cx += ancho + 6.0;
        c
    };
    for q in &x.perfiles {
        let a = x.agentes.iter().find(|a| a.perfil == Some(q.id));
        let nuevo = a.is_some_and(|a| !a.trabaja() && !a.leido);
        let pedidos = x.pedidos.get(&q.id).map(|n| n.to_string());
        let wp = pedidos.as_ref().map_or(0.0, |n| (p.ancho(n, CHICA_FUERTE) + 11.0).max(18.0));
        let wn = p.ancho(&q.nombre, CHICA_FUERTE).min(w - 90.0);
        let c = lugar(6.0 + 22.0 + 8.0 + wn + 13.0 + if pedidos.is_some() { wp + 1.0 } else if nuevo { 11.0 } else { 0.0 });
        let t = en(EnPanel::AbrirPerfil(q.id));
        p.fondo(&c, H / 2.0, if p.encima(&t) { p.a.gota_fuerte } else { p.a.gota });
        let s = p.calza(&Caja { x: c.x + 6.0, y: c.y + 6.0, w: 22.0, h: 22.0 });
        match a {
            Some(a) if a.trabaja() && !a.pide.is_empty() => if !p.mide { signo_en(p.d, &s, AMBAR) },
            Some(a) if a.trabaja() => p.aro(&al_medio(&s, 18.0)),
            _ => inicial(p, q, &s),
        }
        p.texto(&q.nombre, CHICA_FUERTE, &Caja { x: c.x + 36.0, w: wn + 1.0, ..c }, p.a.texto);
        if let Some(n) = pedidos {
            // Lo que le pidieron los demás y todavía no hace.
            let b = Caja { x: c.x + 36.0 + wn + 7.0, y: c.y + (H - 18.0) / 2.0, w: wp, h: 18.0 };
            p.lleno(&b, 9.0, false);
            p.texto(&n, CHICA_FUERTE.al(Hacia::Centro), &b, p.sobre_acento);
        } else if nuevo {
            p.fondo(&Caja { x: c.x + 36.0 + wn + 7.0, y: c.y + (H - 7.0) / 2.0, w: 7.0, h: 7.0 }, 3.5, p.a.acento);
        }
        p.zona(c, t);
    }
    let t = en(EnPanel::NuevoPerfil);
    let c = lugar(12.0 + 13.0 + 7.0 + p.ancho("Nuevo", CHICA_FUERTE) + 14.0);
    if p.encima(&t) {
        p.fondo(&c, H / 2.0, p.a.gota);
    }
    p.icono(&[MAS], 2.6, &Caja { x: c.x + 12.0, y: c.y + (H - 13.0) / 2.0, w: 13.0, h: 13.0 }, p.acento_texto);
    p.texto("Nuevo", CHICA_FUERTE, &Caja { x: c.x + 32.0, w: c.w - 32.0, ..c }, p.acento_texto);
    p.zona(c, t);
    cy + H - y
}

/// Su letra, en un círculo.
pub fn inicial(p: &Pluma, q: &Perfil, c: &Caja) {
    p.fondo(c, c.w / 2.0, p.a.acento.con(0.28));
    p.texto(&q.inicial(), Letra::nueva(12, 700).al(Hacia::Centro), c, p.a.texto);
}

fn seccion(p: &Pluma, nombre: &str, izq: f32, y: f32, primera: f32) -> f32 {
    let aire = if y > primera { 6.0 } else { 0.0 };
    p.texto(nombre, CHICA_FUERTE, &Caja { x: izq, y: y + aire, w: 200.0, h: 20.0 }, p.a.suave);
    aire + 26.0
}

/// El nombre a la izquierda y el tiempo a la derecha, hasta `der`.
fn cabeza(p: &Pluma, nombre: &str, tiempo: &str, tx: f32, der: f32, y: f32) {
    let wt = p.ancho(tiempo, CHICA);
    p.linea(tiempo, CHICA, der - wt, y + 1.0, wt + 1.0, p.a.suave);
    p.linea(nombre, TITULO, tx, y, der - wt - 10.0 - tx, p.a.texto);
}

/// Cuadrado para detenerlo, a la derecha.
fn parar(p: &mut Pluma, a: &Agente, der: f32, y: f32) -> f32 {
    let t = en(EnPanel::DetenerAgente(a.id));
    let b = Caja { x: der - 20.0, y: y - 2.0, w: 24.0, h: 24.0 };
    let encima = p.encima(&t);
    if encima {
        p.fondo(&b, 7.0, p.a.gota_fuerte);
    }
    if !p.mide {
        let m = al_medio(&b, 18.0);
        let color = if encima { p.a.texto } else { p.a.suave };
        p.d.transformado(18.0 / 24.0, m.x, m.y, || p.d.forma(PARAR, 0.0, 0.0, color));
    }
    p.zona(b, t);
    b.x - 5.0
}

/// El fondo de su tarjeta. En la lista, tocarla abre la conversación.
fn abre(p: &mut Pluma, x: &Datos, a: &Agente, c: &Caja) {
    let t = en(EnPanel::VerAgente(a.id));
    p.gota(c, 14.0, !adentro(x) && p.encima(&t));
    if !adentro(x) {
        p.zona(*c, t);
    }
}

fn borde(p: &Pluma, c: &Caja, color: Color) {
    if !p.mide {
        p.d.canto(&p.calza(c), 14.0, p.fino(), &[(0.0, color), (1.0, color)]);
    }
}

// --- Te espera ---

/// Cuántos renglones ocupa lo que pide. None: no cabe entero en la tarjeta.
fn cabe(p: &Pluma, q: &Peticion, w: f32) -> Option<f32> {
    let l = Letra::nueva(12, 400).codigo();
    let h = p.d.alto_parrafo(&q.solicitud.contenido, l, w - 24.0, CODIGO, RENGLONES + 1);
    (q.solicitud.puede && h <= RENGLONES as f32 * CODIGO + 0.5).then_some(h)
}

fn espera(p: &mut Pluma, x: &Datos, a: &Agente, izq: f32, y: f32, w: f32) -> f32 {
    let Some(q) = a.pide.first() else { return 0.0 };
    let s = &q.solicitud;
    let (cx, cw) = (izq + MARGEN, w - 2.0 * MARGEN);
    let (h1, h2) = (p.alto(TITULO), p.alto(CHICA));
    let permiso = s.tipo == Tipo::Permiso;
    let entero = if permiso { cabe(p, q, cw) } else { None };
    let sigue = if a.pide.len() > 1 { format!(" · y {} más", a.pide.len() - 1) } else { String::new() };
    let detalle = match (permiso, s.preguntas.first()) { (false, Some(d)) => d.texto.clone(), _ => format!("{}{sigue}", s.titulo) };
    let lineas = if permiso { 1 } else { 3 };
    let hd = p.d.alto_parrafo(&detalle, CHICA, cw - 28.0, 16.2, lineas).max(h2);
    let mut h = 12.0 + h1 + 2.0 + hd;
    let yc = y + h + 9.0;
    if let Some(hc) = entero {
        h += 9.0 + hc + 16.0;
    }
    let yb = y + h + 11.0;
    h += 11.0 + 30.0;
    let todos = permiso && entero.is_some() && q.es_cambio();
    let yt = y + h + 4.0;
    h += if todos { 4.0 + 24.0 + 6.0 } else { 12.0 };
    if p.mide {
        return h;
    }
    let c = Caja { x: izq, y, w, h };
    abre(p, x, a, &c);
    borde(p, &c, AMBAR.con(0.75));
    let c18 = Caja { x: cx, y: y + 12.0 + (h1 - 18.0) / 2.0, w: 18.0, h: 18.0 };
    signo_en(p.d, &p.calza(&c18), AMBAR);
    let der = parar(p, a, izq + w - MARGEN, y + 12.0);
    cabeza(p, &a.nombre, &lleva(x.t - q.desde), cx + 28.0, der, y + 12.0);
    p.parrafo(&detalle, CHICA, cx + 28.0, y + 14.0 + h1, cw - 28.0, 16.2, lineas, p.a.suave);
    if let Some(hc) = entero {
        p.fondo(&Caja { x: cx, y: yc, w: cw, h: hc + 16.0 }, 10.0, Color::rgb(0x1F1E1D));
        p.parrafo(&s.contenido, Letra::nueva(12, 400).codigo(), cx + 12.0, yc + 8.0, cw - 24.0, CODIGO, RENGLONES, Color::rgb(0xF4F3EE));
    }
    let mut l = vec![match (entero, permiso) {
        (Some(_), _) => (EnPanel::Permitir(q.id), "Permitir", Tono::Acento),
        (_, true) => (EnPanel::Revisar(q.id), "Revisar", Tono::Acento),
        _ => (EnPanel::Revisar(q.id), "Responder", Tono::Acento),
    }];
    if permiso {
        l.push((EnPanel::Negar(q.id), "No permitir", Tono::Suave));
    }
    let bw = (cw - 8.0 * (l.len() as f32 - 1.0)) / l.len() as f32;
    let d = p.d;
    d.con_opacidad(if q.armada(x.t) { 1.0 } else { 0.45 }, || {
        for (i, (t, nombre, tono)) in l.into_iter().enumerate() {
            p.boton(en(t), nombre, Caja { x: cx + i as f32 * (bw + 8.0), y: yb, w: bw, h: 30.0 }, 15.0, tono, BOTON);
        }
        if todos {
            let texto = "No preguntar más por cambios de archivos";
            enlace(p, EnPanel::TodosLosCambios(q.id), texto, izq + (w - ancho_enlace(p, texto)) / 2.0, yt);
        }
    });
    h
}

// --- Trabajando ---

fn trabajo(p: &mut Pluma, x: &Datos, a: &Agente, izq: f32, y: f32, w: f32) -> f32 {
    let (cx, cw) = (izq + MARGEN, w - 2.0 * MARGEN);
    let (h1, h2) = (p.alto(TITULO), p.alto(CHICA));
    let desde = a.pasos.len().saturating_sub(PASOS);
    let pasos = &a.pasos[desde..];
    // Sin nada a medias, está pensando qué sigue.
    let piensa = pasos.last().is_none_or(Paso::listo);
    let pasos = if piensa && pasos.len() == PASOS { &pasos[1..] } else { pasos };
    let linea = h2 + 5.0;
    let mut h = 12.0 + h1 + 1.0 + h2 + 7.0 + (pasos.len() + piensa as usize) as f32 * linea - 5.0 + 12.0;
    let cambios = y + h - 8.0;
    if a.cambios {
        h += 22.0;
    }
    if p.mide {
        return h;
    }
    let c = Caja { x: izq, y, w, h };
    abre(p, x, a, &c);
    borde(p, &c, p.a.borde);
    let der = parar(p, a, izq + w - MARGEN, y + 12.0);
    cabeza(p, &a.nombre, &lleva(x.t - a.inicio), cx, der, y + 12.0);
    let encargo = a.encargo.split_whitespace().collect::<Vec<_>>().join(" ");
    p.linea(&encargo, CHICA, cx, y + 13.0 + h1, cw, p.a.suave);
    let mut yl = y + 12.0 + h1 + 1.0 + h2 + 7.0;
    for q in pasos {
        let c = Caja { x: cx, y: yl + (h2 - 13.0) / 2.0, w: 13.0, h: 13.0 };
        let (l, color) = if q.listo() { (CHICA, p.a.suave) } else { (CHICA_FUERTE, p.a.texto) };
        match (q.listo(), q.negado || q.mal) {
            (false, _) => p.aro(&c),
            (_, true) => p.icono(&[EQUIS], 2.6, &al_medio(&c, 11.0), AMBAR),
            _ => p.icono(LISTO, 3.0, &al_medio(&c, 12.0), VERDE),
        }
        p.linea(&q.texto(), l, cx + 21.0, yl, cw - 21.0, color);
        yl += linea;
    }
    if piensa {
        p.aro(&Caja { x: cx, y: yl + (h2 - 13.0) / 2.0, w: 13.0, h: 13.0 });
        p.linea(if a.pasos.is_empty() { "Empezando" } else { "Pensando" }, CHICA_FUERTE, cx + 21.0, yl, cw - 21.0, p.a.texto);
    }
    if a.cambios {
        p.texto("Cambia archivos sin preguntar", MINI, &Caja { x: cx, y: cambios, w: cw, h: 24.0 }, p.a.suave);
        let wl = ancho_enlace(p, "Volver a preguntar");
        enlace(p, EnPanel::PreguntarCambios(a.id), "Volver a preguntar", cx + cw - wl + 6.0, cambios);
    }
    h
}

/// Un chat que no lanzó Orilla: solo se sabe en qué está.
fn chat(p: &mut Pluma, i: usize, o: &Otro, izq: f32, y: f32, w: f32) -> f32 {
    let (h1, h2) = (p.alto(TITULO), p.alto(CHICA));
    let h = 24.0 + h1 + 2.0 + h2;
    if p.mide {
        return h;
    }
    let t = en(EnPanel::ChatDeClaude(i));
    let c = Caja { x: izq, y, w, h };
    let pide = o.estado == Haciendo::Pide;
    p.gota(&c, 14.0, p.encima(&t));
    borde(p, &c, if pide { AMBAR.con(0.75) } else { p.a.borde });
    p.zona(c, t);
    let s = Caja { x: izq + MARGEN, y: y + 12.0 + (h1 - 18.0) / 2.0, w: 18.0, h: 18.0 };
    if pide { signo_en(p.d, &p.calza(&s), AMBAR) } else { p.aro(&al_medio(&s, 15.0)) }
    let boton = if pide { "Responder" } else { "Abrir" };
    let wl = ancho_enlace(p, boton);
    enlace_de(p, t, boton, &Caja { x: izq + w - MARGEN + 6.0 - wl, y: y + (h - 24.0) / 2.0, w: wl, h: 24.0 });
    let tw = w - 2.0 * MARGEN - 28.0 - wl;
    p.linea(&o.nombre, TITULO, izq + MARGEN + 28.0, y + 12.0, tw, p.a.texto);
    p.linea(o.donde, CHICA, izq + MARGEN + 28.0, y + 14.0 + h1, tw, p.a.suave);
    h
}

fn enlace_de(p: &mut Pluma, t: Toca, texto: &str, c: &Caja) {
    p.enlace_en(t, texto, *c, 6.0);
}

// --- Listos ---

/// Cómo terminó: su signo, de 18 px.
fn final_de(p: &Pluma, a: &Agente, c: &Caja) {
    if p.mide {
        return;
    }
    let s = p.calza(c);
    match a.estado {
        Estado::Fallo => signo_en(p.d, &s, ROJO),
        Estado::Detenido => {
            p.fondo(&s, 9.0, p.a.suave.con(0.45));
            p.fondo(&al_medio(&s, 6.0), 1.5, p.a.texto);
        }
        _ => {
            p.fondo(&s, 9.0, VERDE);
            p.icono(LISTO, 3.6, &al_medio(&s, 11.0), Color::TINTA);
        }
    }
}

fn listo(p: &mut Pluma, x: &Datos, a: &Agente, izq: f32, y: f32, w: f32) -> f32 {
    let (cx, tw) = (izq + MARGEN + 28.0, w - 2.0 * MARGEN - 28.0);
    let (h1, ht) = (p.alto(TITULO), p.alto(CHICA));
    let h = 12.0 + h1 + 2.0 + ht + 12.0;
    if p.mide {
        return h;
    }
    let c = Caja { x: izq, y, w, h };
    abre(p, x, a, &c);
    borde(p, &c, p.a.borde);
    final_de(p, a, &Caja { x: izq + MARGEN, y: y + 12.0 + (h1 - 18.0) / 2.0, w: 18.0, h: 18.0 });
    cabeza(p, &a.nombre, &calendario::hace((x.t - a.fin) / 60_000), cx, izq + w - MARGEN, y + 12.0);
    let boton = if a.conversa() { "Responder" } else { "Ver" };
    let ver = ancho_enlace(p, boton);
    let resumen = a.resumen.split_whitespace().collect::<Vec<_>>().join(" ");
    p.linea(&resumen, CHICA, cx, y + 14.0 + h1, tw - ver, p.a.suave);
    enlace_de(p, en(EnPanel::VerAgente(a.id)), boton, &Caja { x: izq + w - MARGEN + 6.0 - ver, y: y + 14.0 + h1 + (ht - 24.0) / 2.0, w: ver, h: 24.0 });
    h
}

// --- Una conversación ---

/// Lo último arriba, junto a donde se escribe.
fn charla(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    let mut van = y + pedidos(p, x, izq, y, w);
    let Some(a) = conversacion(x) else {
        let Some(q) = perfil(x) else { return 0.0 };
        let donde = match x.junto(q) {
            Some(_) => format!("en equipo con {}", nombres(&x.companeros(Some(q.id)))),
            None if q.ruta.is_empty() => format!("en ~\\Orilla\\{}", q.carpeta()),
            None => format!("en {}", proyecto(&q.ruta)),
        };
        let texto = format!("Esfuerzo {}. Trabaja {donde}. Escríbele algo, o toca la flecha y se presenta.", q.esfuerzo.nombre().to_lowercase());
        return van - y + nada(p, &format!("Empieza con {}", q.nombre), &texto, &Caja { x: izq, y: van, w, h: 150.0 }).max(150.0);
    };
    if perfil(x).and_then(|q| x.junto(q)).is_some_and(|e| !misma(e, &a.ruta)) {
        let texto = "Esta conversación es de antes de tener equipo y sigue en su carpeta. Para que trabaje con los demás, toca Empezar de nuevo.";
        van += p.parrafo(texto, CHICA, izq + 4.0, van, w - 8.0, 16.2, 4, p.a.suave) + 10.0;
    }
    if a.trabaja() {
        van += if a.pide.is_empty() { trabajo(p, x, a, izq, van, w) } else { espera(p, x, a, izq, van, w) } + 10.0;
    } else if a.estado != Estado::Listo {
        final_de(p, a, &Caja { x: izq + 2.0, y: van + 1.0, w: 18.0, h: 18.0 });
        van += p.parrafo(&a.resumen, CHICA, izq + 30.0, van + 1.5, w - 32.0, 17.0, 12, p.a.texto).max(18.0) + 6.0;
        van += acciones(p, x, a, izq, van);
    }
    for (n, d) in a.dichos.iter().enumerate().rev() {
        let (l, linea) = (CHICA, RENGLON);
        if d.mio {
            // Uno largo la ocupa entera: no hace falta medirlo.
            let tw = if d.texto.len() > 120 { w - 70.0 } else { p.ancho(&d.texto, l).clamp(12.0, w - 70.0) };
            let h = p.d.alto_parrafo(&d.texto, l, tw + 1.0, linea, MUCHAS);
            let c = Caja { x: izq + w - tw - 25.0, y: van, w: tw + 25.0, h: h + 16.0 };
            p.fondo(&c, 14.0, p.a.acento.con(0.24));
            // Lo que hay hasta el botón también es suyo: al ir hacia él no desaparece.
            p.zona(Caja { x: c.x - 34.0, w: c.w + 34.0, ..c }, en(EnPanel::Dicho(n)));
            dicho(p, x, n, &d.texto, &Caja { x: c.x + 12.0, y: van + 8.0, w: tw + 1.0, h });
            copiar(p, x, n, &c, c.x - 32.0);
            van += c.h + 10.0;
        } else {
            let tw = w - 2.0 * MARGEN;
            let h = p.d.alto_parrafo(&d.texto, l, tw, linea, MUCHAS) + 22.0;
            let c = Caja { x: izq, y: van, w, h };
            p.gota(&c, 14.0, false);
            borde(p, &c, p.a.borde);
            p.zona(c, en(EnPanel::Dicho(n)));
            dicho(p, x, n, &d.texto, &Caja { x: izq + MARGEN, y: van + 11.0, w: tw, h: h - 22.0 });
            copiar(p, x, n, &c, c.x + c.w - 31.0);
            van += h + 4.0;
            van += if n + 1 == a.dichos.len() && a.estado == Estado::Listo { acciones(p, x, a, izq, van) } else { 6.0 };
        }
    }
    van - 10.0 - y
}
const MUCHAS: usize = 4000;

/// "Ana", "Ana y Leo", "Ana, Leo y 2 más".
fn nombres(l: &[&str]) -> String {
    match l {
        [] => String::new(),
        [a] => a.to_string(),
        [a, b] => format!("{a} y {b}"),
        [a, b, c] => format!("{a}, {b} y {c}"),
        [a, b, r @ ..] => format!("{a}, {b} y {} más", r.len()),
    }
}

/// Lo que le dejaron pedido los demás, si está libre para hacerlo.
fn pedidos(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    let Some(n) = x.con.and_then(|id| x.pedidos.get(&id)).filter(|_| conversacion(x).is_none_or(|a| !a.trabaja())) else { return 0.0 };
    let c = Caja { x: izq, y, w, h: 40.0 };
    p.gota(&c, 14.0, false);
    borde(p, &c, p.a.acento.con(0.6));
    let boton = "Que los atienda";
    let wb = ancho_enlace(p, boton);
    let texto = if *n == 1 { "Tiene 1 pedido del equipo".into() } else { format!("Tiene {n} pedidos del equipo") };
    p.texto(&texto, CHICA, &Caja { x: izq + MARGEN, w: w - MARGEN - wb - 10.0, ..c }, p.a.texto);
    enlace(p, EnPanel::AtenderPedidos, if *n == 1 { "Que lo atienda" } else { boton }, izq + w - wb - 8.0, y + 8.0);
    c.h + 10.0
}

/// El texto de un mensaje: se elige con el mouse, y sus rutas y páginas se tocan.
fn dicho(p: &mut Pluma, x: &Datos, n: usize, texto: &str, c: &Caja) {
    if p.mide || p.a_la_vista(c.y, c.h).is_none() {
        return;
    }
    let Some(t) = p.d.tendido_largo(texto, CHICA, c.w, RENGLON) else { return };
    p.textos.push((n, *c));
    let en_su_lugar = |q: Caja| Caja { x: c.x + q.x, y: c.y + q.y, ..q };
    if let Some((_, a, b)) = x.marca.filter(|m| m.0 == n && m.1 != m.2) {
        for q in t.trozo(a.min(b), a.abs_diff(b)) {
            p.d.redondeado(&en_su_lugar(q), 0.0, p.a.acento.con(0.45));
        }
    }
    for (i, e) in x.enlaces.get(n).into_iter().flatten().enumerate() {
        let toca = en(EnPanel::Enlace(n, i));
        let (desde, largo) = (e.desde as u32, e.largo as u32);
        p.d.marcar(&t, desde, largo, p.acento_texto, p.encima(&toca));
        for q in t.trozo(desde, largo) {
            p.zona(en_su_lugar(q), toca);
        }
    }
    p.d.poner(&t, c.x, c.y, p.a.texto);
}

/// El botón que copia un mensaje entero. Está solo mientras el mouse anda encima.
fn copiar(p: &mut Pluma, x: &Datos, n: usize, c: &Caja, bx: f32) {
    let t = en(EnPanel::CopiarDicho(n));
    let encima = p.encima(&t) || p.encima(&en(EnPanel::Dicho(n))) || matches!(p.sobre, Some(Toca::Panel(EnPanel::Enlace(m, _))) if m == n);
    let Some((arriba, _)) = p.a_la_vista(c.y, c.h).filter(|_| encima && !p.mide) else { return };
    // En uno largo, sigue a la vista.
    let y = if c.h < 36.0 { c.y + (c.h - 26.0) / 2.0 } else { (arriba + 5.0).min(c.y + c.h - 31.0) };
    let b = p.calza(&Caja { x: bx, y, w: 26.0, h: 26.0 });
    p.fondo(&b, 8.0, borde::panel(p.a.ambiente));
    p.fondo(&b, 8.0, if p.encima(&t) { p.a.gota_fuerte } else { p.a.gota });
    if x.copiado == Some(n) {
        p.icono(LISTO, 3.0, &al_medio(&b, 14.0), VERDE);
    } else {
        p.icono(COPIAR, 2.2, &al_medio(&b, 14.0), p.a.texto);
    }
    p.zona(b, t);
}

/// Lo que se puede hacer con lo último que contestó.
fn acciones(p: &mut Pluma, x: &Datos, a: &Agente, izq: f32, y: f32) -> f32 {
    let mut l = vec![];
    if a.dichos.iter().any(|d| !d.mio) {
        l.push((EnPanel::CopiarRespuesta(a.id), "Copiar"));
    }
    if !a.sesion.is_empty() {
        l.push((EnPanel::EnTerminal(a.id), "Abrir en terminal"));
    }
    l.push(if x.con.is_some() { (EnPanel::OtraConversacion, "Empezar de nuevo") } else { (EnPanel::QuitarAgente(a.id), "Quitar") });
    let mut bx = izq + 4.0;
    for (e, texto) in l {
        enlace(p, e, texto, bx, y);
        bx += ancho_enlace(p, texto) + 4.0;
    }
    24.0 + 8.0
}

// --- Elegir el proyecto ---

fn proyectos(p: &mut Pluma, x: &Datos, izq: f32, y: f32, w: f32) -> f32 {
    p.texto(if x.con.is_some() { "¿Dónde trabaja?" } else { "¿En qué proyecto?" }, CHICA_FUERTE, &Caja { x: izq, y, w: 200.0, h: 20.0 }, p.a.suave);
    let mut van = y + 26.0;
    let (h1, h2) = (p.alto(FUERTE), p.alto(MINI));
    let alto = 15.0 + h1 + h2;
    let suya = perfil(x).map(|q| if x.junto(q).is_some() { "" } else { q.ruta.as_str() });
    if let Some(q) = perfil(x) {
        let otros = x.companeros(Some(q.id));
        let junto = x.junto(q).is_some();
        let suelta = !junto && !x.proyectos.iter().any(|o| o.ruta == q.ruta);
        let mut l = vec![(EnPanel::SuCarpeta, "Su propia carpeta", format!("~\\Orilla\\{}", q.carpeta()), suelta)];
        if !otros.is_empty() {
            l.insert(0, (EnPanel::ConEquipo, "Con el equipo", format!("Comparte carpeta con {}", nombres(&otros)), junto));
        }
        for (e, nombre, detalle, elegida) in l {
            let (t, c) = (en(e), Caja { x: izq, y: van, w, h: alto });
            if elegida || p.encima(&t) {
                p.fondo(&c, 10.0, if p.encima(&t) { p.a.gota_fuerte } else { p.a.gota });
            }
            p.linea(nombre, FUERTE, izq + 12.0, van + 7.0, w - 24.0, p.a.texto);
            p.linea(&detalle, MINI, izq + 12.0, van + 8.0 + h1, w - 24.0, p.a.suave);
            p.zona(c, t);
            van += alto + 2.0;
        }
    } else if x.proyectos.is_empty() {
        return 26.0 + p.parrafo("Aún no hay proyectos. Aparecerán aquí cuando uses Claude Code en una carpeta.", CHICA, izq, van, w, 17.0, 4, p.a.suave).max(114.0);
    }
    for (i, q) in x.proyectos.iter().enumerate() {
        if !p.mide {
            let t = en(EnPanel::Proyecto(i));
            let c = Caja { x: izq, y: van, w, h: alto };
            let elegido = suya.or(x.proyecto.as_ref().map(|e| e.ruta.as_str())) == Some(q.ruta.as_str());
            if elegido || p.encima(&t) {
                p.fondo(&c, 10.0, if p.encima(&t) { p.a.gota_fuerte } else { p.a.gota });
            }
            let hace = calendario::hace_dias(x.ahora - a_local(q.fecha));
            let wh = p.ancho(&hace, MINI);
            p.linea(&hace, MINI, izq + w - 12.0 - wh, van + 7.0 + h1 - h2 - 0.5, wh + 1.0, p.a.suave);
            p.linea(&q.nombre, FUERTE, izq + 12.0, van + 7.0, w - 36.0 - wh, p.a.texto);
            p.linea(&q.corta, MINI, izq + 12.0, van + 8.0 + h1, w - 24.0, p.a.suave);
            p.zona(c, t);
        }
        van += alto + 2.0;
    }
    van - 2.0 - y
}
