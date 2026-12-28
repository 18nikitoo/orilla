//! Volumen (borde izquierdo) o brillo (borde derecho): sale al tocar el borde de la
//! pantalla y se va al alejarse. Lo transparente deja pasar los clics por sí solo.
use crate::modelos::config::Color;
use crate::modelos::curva::{Paso, salida};
use crate::modelos::medidas::*;
use crate::servicios::ajustes::Ajustes;
#[cfg(feature = "pruebas")]
use crate::servicios::pantalla::Imagen;
use crate::servicios::pantalla::{Lector, Lectura};
use crate::vistas::borde::{self, Aspecto, Tipo};
use crate::vistas::lienzo::{Dibujante, Lienzo};
use crate::vistas::vidrio::{self, Molde};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::Result;

const ENTRA: Duration = Duration::from_millis(200);
const SALE: Duration = Duration::from_millis(340);
const PAUSA: Duration = Duration::from_millis(300); // antes de esconderse
const NIVEL: Duration = Duration::from_millis(80); // lo que tarda el relleno en llegar
const CERCANIA: f32 = 18.0; // salirse por poco no la esconde
const RAPIDO: Duration = Duration::from_millis(160); // entre lecturas, si lo de atrás se mueve
const LENTO: Duration = Duration::from_millis(1100); // si está quieto

/// Pantalla principal en píxeles, y cuántos píxeles son un px de diseño.
#[derive(Clone, Copy, PartialEq)]
pub struct Monitor {
    pub zona: RECT,
    /// Sin la barra de Windows.
    pub trabajo: RECT,
    pub escala: f32,
}

/// Lo que depende del tamaño. Se rehace si cambia la pantalla o la configuración.
struct Lamina {
    monitor: Monitor,
    molde: Molde,
    dibujo: Lienzo,
    final_: Lienzo,
}

impl Lamina {
    fn nueva(d: &Dibujante, lado: Lado, monitor: Monitor) -> Result<Lamina> {
        let e = monitor.escala;
        let (ancho, alto) = ((LIENZO_W * e).ceil() as usize, (LIENZO_H * e).ceil() as usize);
        let mut dibujo = Lienzo::nuevo(ancho, alto)?;
        let x = if lado == Lado::Izquierda { 0.0 } else { ancho as f32 / e - PANEL_W };
        d.pintar(&mut dibujo, e, |d| d.forma(&silueta(lado), x, AIRE, Color::BLANCO))?;
        let cubre = dibujo.pixeles().iter().map(|p| (p >> 24) as f32 / 255.0).collect();
        Ok(Lamina { monitor, molde: Molde { cubre, ancho, lado, escala: e }, dibujo, final_: Lienzo::nuevo(ancho, alto)? })
    }
}

pub struct Pieza {
    pub ventana: HWND,
    pub lado: Lado,
    pub tipo: Tipo,
    pub valor: i32,
    pub silencio: bool,
    pub arrastrando: bool,
    visible: bool,
    en_pantalla: bool,
    entro: bool, // el mouse estuvo encima desde que apareció
    cerca: bool,
    sobre_boton: bool,
    esconder: Option<Instant>,
    lugar: Paso, // 0 afuera, 1 en su lugar
    nivel: Paso,
    lamina: Option<Lamina>,
    base: Vec<u32>, // el vidrio, sin lo dibujado encima
    con_vidrio: bool,
    huella: Option<u64>,
    leer: Instant,
    espera: Duration,
    fallos: u32,
    sucio: bool,
}

impl Pieza {
    pub fn nueva(ventana: HWND, lado: Lado, tipo: Tipo) -> Pieza {
        Pieza {
            ventana, lado, tipo, valor: 50, silencio: false, arrastrando: false,
            visible: false, en_pantalla: false, entro: false, cerca: false, sobre_boton: false, esconder: None,
            lugar: Paso::quieto(0.0), nivel: Paso::quieto(50.0), lamina: None, base: Vec::new(), con_vidrio: false,
            huella: None, leer: Instant::now(), espera: RAPIDO, fallos: 0, sucio: false,
        }
    }

    pub fn a_la_vista(&self) -> bool {
        self.visible || self.arrastrando
    }

    /// El valor o el silencio cambiaron.
    pub fn poner(&mut self, valor: i32, silencio: bool) {
        if (valor, silencio) == (self.valor, self.silencio) {
            return;
        }
        (self.valor, self.silencio) = (valor, silencio);
        let dura = if self.arrastrando || !self.en_pantalla { Duration::ZERO } else { NIVEL };
        self.nivel.ir(valor as f32, dura, |t| t);
        self.sucio = true;
    }

    /// un_rato: se va sola, salvo que el mouse esté cerca.
    pub fn mostrar(&mut self, un_rato: Option<Duration>) {
        self.esconder = un_rato.map(|r| Instant::now() + r);
        if !self.visible {
            self.visible = true;
            self.lugar.ir(1.0, ENTRA, salida);
            self.huella = None;
            self.leer = Instant::now();
            self.sucio = true;
        }
    }

    pub fn ocultar(&mut self) {
        self.esconder = None;
        self.entro = false;
        if self.visible {
            self.visible = false;
            self.lugar.ir(0.0, SALE, salida);
        }
    }

    pub fn soltar(&mut self) {
        if self.arrastrando {
            self.arrastrando = false;
            self.entro = true;
        }
    }

    /// Cambió el tema, el color o la pantalla.
    pub fn rehacer(&mut self) {
        self.lamina = None;
        self.huella = None;
        self.leer = Instant::now();
        self.sucio = true;
    }

    /// Punto de la pantalla en px de diseño dentro de la ventana.
    fn adentro(&self, p: POINT, m: &Monitor) -> (f32, f32) {
        let x = if self.lado == Lado::Izquierda { (p.x - m.zona.left) as f32 / m.escala } else { LIENZO_W - (m.zona.right - p.x) as f32 / m.escala };
        let medio = (m.zona.top + m.zona.bottom) as f32 / 2.0;
        (x, (p.y as f32 - medio) / m.escala + LIENZO_H / 2.0)
    }

    /// Mira dónde está el mouse. true si hay que mostrarla: tocó el borde.
    pub fn mirar(&mut self, p: POINT, m: &Monitor) -> bool {
        let (x, y) = self.adentro(p, m);
        let dentro = p.y >= m.zona.top && p.y < m.zona.bottom && p.x >= m.zona.left && p.x < m.zona.right;
        let distancia = if self.lado == Lado::Izquierda { p.x - m.zona.left } else { m.zona.right - 1 - p.x };
        let borde = dentro && distancia <= 1 && (y - LIENZO_H / 2.0).abs() <= LARGO_BORDE / 2.0;
        let partes = partes(self.lado, LIENZO_W);
        self.cerca = borde || (dentro && partes.panel.crecida(CERCANIA).tiene(x, y));
        let sobre = self.visible && self.tipo == Tipo::Volumen && partes.boton.tiene(x, y);
        if sobre != self.sobre_boton {
            self.sobre_boton = sobre;
            self.sucio = true;
        }
        let sale = borde && !self.a_la_vista();
        if self.cerca {
            self.entro = self.visible || sale;
            self.esconder = None;
        } else if self.entro && self.esconder.is_none() && self.visible {
            self.esconder = Some(Instant::now() + PAUSA);
        }
        if self.esconder.is_some_and(|t| Instant::now() >= t) && !self.arrastrando {
            self.ocultar();
        }
        sale
    }

    /// Dónde cayó un clic, en px de diseño. La ventana puede estar a medio salir.
    pub fn clic(&self, x: i32, y: i32) -> (f32, f32) {
        let e = self.lamina.as_ref().map_or(1.0, |l| l.monitor.escala);
        let corrido = if self.lado == Lado::Izquierda { self.corrido() } else { 0 };
        ((x + corrido) as f32 / e, y as f32 / e)
    }

    fn corrido(&self) -> i32 {
        let e = self.lamina.as_ref().map_or(1.0, |l| l.monitor.escala);
        ((1.0 - self.lugar.valor(salida)) * PANEL_W * 1.1 * e).round() as i32
    }

    pub fn se_mueve(&self) -> bool {
        self.lugar.avance() < 1.0 || self.nivel.avance() < 1.0 || self.sucio || (!self.visible && self.en_pantalla)
    }

    /// Lee lo que hay detrás, si ya toca.
    pub fn refrescar(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor, lector: &mut Option<Lector>, fuera: &mut [HWND]) {
        if !self.a_la_vista() || Instant::now() < self.leer {
            return;
        }
        if self.lamina.as_ref().is_none_or(|l| l.monitor != *m) {
            match Lamina::nueva(d, self.lado, *m) {
                Ok(l) => self.lamina = Some(l),
                Err(_) => return,
            }
            self.base.clear();
            self.huella = None;
        }
        let Some(l) = &self.lamina else { return };
        let lectura = if a.config.vidrio { leer_zona(self.lado, m, lector, fuera, &mut self.huella) } else { Lectura::Nada };
        match lectura {
            Lectura::Nueva(img) => {
                self.base = vidrio::pintar(&img, &l.molde, a.ambiente());
                self.con_vidrio = true;
                self.fallos = 0;
                self.espera = RAPIDO;
                self.sucio = true;
            }
            Lectura::Igual => self.espera = self.espera.mul_f32(1.5).min(LENTO),
            Lectura::Nada => {
                // Sin imagen, vuelve a su fondo de siempre.
                self.fallos += 1;
                self.espera = LENTO * 2;
                if self.fallos >= 3 || self.base.is_empty() || !a.config.vidrio {
                    self.base = vidrio::liso(&l.molde, borde::panel(a.ambiente()));
                    self.con_vidrio = false;
                    self.huella = None;
                    self.sucio = true;
                }
            }
        }
        self.leer = Instant::now() + self.espera;
    }

    pub fn aspecto(&self, a: &Ajustes) -> Aspecto {
        Aspecto {
            lado: self.lado, tipo: self.tipo, nivel: self.nivel.valor(|t| t), valor: self.valor, silencio: self.silencio,
            sobre_boton: self.sobre_boton, oscuro: a.oscuro, con_vidrio: self.con_vidrio, acento: a.acento(),
        }
    }

    /// Un cuadro de la animación.
    pub fn cuadro(&mut self, d: &Dibujante, a: &Ajustes) {
        let (nivel_quieto, corrido, aspecto) = (self.nivel.avance() >= 1.0, self.corrido(), self.aspecto(a));
        let Some(l) = &mut self.lamina else { return };
        if self.base.len() != l.molde.cubre.len() {
            return;
        }
        let (ancho, alto) = (l.final_.ancho as i32, l.final_.alto as i32);
        if self.sucio {
            let e = l.monitor.escala;
            if d.pintar(&mut l.dibujo, e, |d| borde::dibujar(d, &aspecto, ancho as f32 / e)).is_err() {
                return;
            }
            vidrio::encima(&self.base, l.dibujo.pixeles(), l.final_.pixeles());
            self.sucio = !nivel_quieto;
        } else if !nivel_quieto {
            self.sucio = true;
        }
        let z = l.monitor.zona;
        if corrido >= ancho || (!self.visible && !self.arrastrando && self.lugar.avance() >= 1.0) {
            self.en_pantalla = false;
            let _ = unsafe { ShowWindow(self.ventana, SW_HIDE) };
            return;
        }
        let y = z.top + (z.bottom - z.top - alto) / 2;
        match self.lado {
            Lado::Izquierda => l.final_.mostrar(self.ventana, z.left, y, corrido, ancho - corrido),
            Lado::Derecha => l.final_.mostrar(self.ventana, z.right - ancho + corrido, y, 0, ancho - corrido),
        }
        if !self.en_pantalla {
            self.en_pantalla = true;
            unsafe {
                let _ = ShowWindow(self.ventana, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(self.ventana, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }
}

/// La lupa que comparten los costados y los paneles.
pub fn lupa<'a>(m: &Monitor, lector: &'a mut Option<Lector>) -> Option<&'a Lector> {
    let (ancho, alto) = ((ZONA_W * m.escala).round() as i32, (ZONA_H * m.escala).round() as i32);
    if !lector.as_ref().is_some_and(|l| l.mide(ancho, alto)) {
        *lector = None; // primero se suelta la anterior
        *lector = Lector::nuevo(ancho, alto);
    }
    lector.as_ref()
}

fn leer_zona(lado: Lado, m: &Monitor, lector: &mut Option<Lector>, fuera: &mut [HWND], huella: &mut Option<u64>) -> Lectura {
    let (ancho, alto) = ((ZONA_W * m.escala).round() as i32, (ZONA_H * m.escala).round() as i32);
    let Some(l) = lupa(m, lector) else { return Lectura::Nada };
    let x = if lado == Lado::Izquierda { m.zona.left } else { m.zona.right - ancho };
    l.leer(x, m.zona.top + (m.zona.bottom - m.zona.top - alto) / 2, fuera, huella)
}

/// Dibuja una pieza quieta con una imagen dada, sin abrir ventanas.
#[cfg(feature = "pruebas")]
pub fn foto(d: &Dibujante, img: Option<&Imagen>, a: &Ajustes, aspecto: Aspecto, escala: f32) -> Result<(usize, Vec<u32>)> {
    let monitor = Monitor { zona: RECT::default(), trabajo: RECT::default(), escala };
    let mut l = Lamina::nueva(d, aspecto.lado, monitor)?;
    let base = match img {
        Some(i) => vidrio::pintar(i, &l.molde, a.ambiente()),
        None => vidrio::liso(&l.molde, borde::panel(a.ambiente())),
    };
    let ancho = l.final_.ancho as f32 / escala;
    d.pintar(&mut l.dibujo, escala, |d| borde::dibujar(d, &aspecto, ancho))?;
    vidrio::encima(&base, l.dibujo.pixeles(), l.final_.pixeles());
    Ok((l.final_.ancho, l.final_.pixeles().to_vec()))
}



