//! Windows + Tab: cubre toda la pantalla, salvo la barra de Orilla, que queda encima.
//! Cerrado no guarda nada: las miniaturas grandes se sueltan.
use super::pieza::Monitor;
use super::teclado::{self, Tecleo};
use crate::modelos::campo::Campo;
use crate::modelos::catalogo::llano;
use crate::modelos::curva::{Paso, cubica, salida};
use crate::modelos::panorama::{Letras, Parte, Plano, Reparto, acomodar, espacio};
use crate::servicios::ajustes::Ajustes;
use crate::servicios::fondo::{Muestra, SOBRA};
use crate::vistas::lienzo::{Dibujante, Foto, Lienzo};
use crate::vistas::paleta::Paleta;
use crate::vistas::panorama::{Datos, Momento, dibujar, letras};
use crate::vistas::pluma::Pluma;
use crate::modelos::paisaje::Ambiente;
use crate::vistas::vidrio::telon;
use crate::modelos::config::Color;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}
const APARECE: Duration = ms(100);
const ENTRA: Duration = ms(300);
const SALE: Duration = ms(160);
const BUSCA: Duration = ms(200);
const BOTON: Duration = ms(120);
const PESTANEO: u128 = 500; // ms del cursor
const RUEDA: f32 = 100.0; // px por muesca

/// Lo que se pidió, para que lo haga app/panorama.rs.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Accion {
    Salir,
    Elegir(isize),
    Cerrar(isize),
    Ir(usize),
    Nuevo,
    Quitar(usize),
}

pub struct Panorama {
    pub ventana: HWND,
    pub datos: Datos,
    pub acciones: Vec<Accion>,
    pub sucio: bool,
    pub sobre: Option<Parte>,
    sobre_desde: Instant,
    apretado: Option<Option<Parte>>,
    /// Con Tab se llega a los escritorios. None: en la búsqueda.
    foco: Option<Parte>,
    /// Última posición del mouse: al aparecer algo debajo no se elige solo.
    raton: Option<POINT>,
    reparto: Reparto,
    plano: Plano,
    /// Cuánto se deslizaron las ventanas y los escritorios.
    baja: (f32, f32),
    medida: (f32, f32),
    letras: Letras,
    visible: bool,
    en_pantalla: bool,
    se_ve: Paso,
    entra: Paso,
    busca: Paso,
    escrito: Instant,
    fotos: HashMap<isize, (Foto, f32, f32)>,
    fondo: Option<(Foto, f32, f32)>,
    telon: Option<Vec<u32>>,
    lienzo: Option<Lienzo>,
}

fn se_va(t: f32) -> f32 {
    cubica([0.42, 0.0, 1.0, 1.0], t)
}
fn parejo(t: f32) -> f32 {
    t
}

/// Lo que cubre la pantalla si no hay imagen del fondo.
fn sin_fondo(a: &Ajustes) -> u32 {
    let c = a.ambiente().tenir(Color::rgb(if a.oscuro { 0x181310 } else { 0xF7F1EA }));
    let byte = |v: f32| (v * 255.0).round() as u32;
    0xFF00_0000 | byte(c.r) << 16 | byte(c.g) << 8 | byte(c.b)
}

impl Panorama {
    pub fn nuevo(ventana: HWND) -> Panorama {
        let ahora = Instant::now();
        Panorama {
            ventana, datos: Datos::default(), acciones: vec![], sucio: false, sobre: None, sobre_desde: ahora, apretado: None, foco: None, raton: None,
            reparto: Reparto::default(), plano: Plano::default(), baja: (0.0, 0.0), medida: (1.0, 1.0), letras: Letras::default(),
            visible: false, en_pantalla: false, se_ve: Paso::quieto(0.0), entra: Paso::quieto(0.0), busca: Paso::quieto(0.0), escrito: ahora,
            fotos: HashMap::new(), fondo: None, telon: None, lienzo: None,
        }
    }

    pub fn visible(&self) -> bool {
        self.visible
    }

    /// Abierta del todo: lo de atrás no se ve.
    pub fn tapa(&self) -> bool {
        self.visible && self.en_pantalla && !self.se_ve.anda()
    }

    // --- Lo que llega de afuera ---

    pub fn abrir(&mut self, datos: Datos, d: &Dibujante, m: &Monitor) {
        self.datos = Datos { campo: Campo::nuevo(80), ..datos };
        self.datos.mirando = self.datos.actual;
        (self.sobre, self.apretado, self.foco, self.raton, self.baja) = (None, None, None, None, (0.0, 0.0));
        self.busca = Paso::quieto(0.0);
        self.medir(d, m);
        self.poner_fotos();
        self.listar(None);
        self.visible = true;
        self.se_ve.ir(1.0, APARECE, parejo);
        self.entra.ir(1.0, ENTRA, if self.entra.meta() == 1.0 { salida } else { se_va });
        self.sucio = true;
    }

    /// Cambió algo mientras estaba a la vista: se conserva lo elegido.
    pub fn actualizar(&mut self, datos: Datos) {
        let elegida = self.elegida();
        let mirando = if datos.escritorios.len() == self.datos.escritorios.len() { self.datos.mirando } else { datos.actual };
        self.datos = Datos { mirando, campo: std::mem::take(&mut self.datos.campo), ..datos };
        self.fotos.retain(|h, _| self.datos.ventanas.iter().any(|v| v.t.id == *h));
        self.poner_fotos();
        self.foco = None;
        self.listar(elegida);
    }

    pub fn cerrar(&mut self) {
        if self.visible {
            self.visible = false;
            self.se_ve.ir(0.0, SALE, parejo);
            self.entra.ir(0.0, SALE, salida);
        }
    }

    pub fn poner_foto(&mut self, id: isize, f: Foto, w: f32, h: f32) {
        if let Some(v) = self.datos.ventanas.iter_mut().find(|v| v.t.id == id) {
            v.t.foto = Some((f.clone(), w, h));
            self.fotos.insert(id, (f, w, h));
            self.sucio = true;
        }
    }
    fn poner_fotos(&mut self) {
        for v in &mut self.datos.ventanas {
            if let Some(f) = self.fotos.get(&v.t.id) {
                v.t.foto = Some(f.clone());
            }
        }
    }

    /// None: el fondo de pantalla es un color.
    pub fn poner_fondo(&mut self, x: Option<&Muestra>, d: &Dibujante, a: &Ajustes, m: &Monitor) {
        let (w, h) = tamano(m);
        self.fondo = x.and_then(|x| Some((d.foto(&x.imagen)?, x.imagen.ancho as f32, x.imagen.alto as f32)));
        self.telon = Some(match x {
            Some(x) => telon(&x.borrosa, w, h, SOBRA * m.escala, a.ambiente()),
            None => vec![sin_fondo(a); w * h],
        });
        self.sucio = true;
    }

    /// Cambió el tema o la pantalla.
    pub fn rehacer(&mut self, d: &Dibujante, m: &Monitor) {
        self.lienzo = None;
        self.medir(d, m);
        self.listar(self.elegida());
    }

    fn medir(&mut self, d: &Dibujante, m: &Monitor) {
        let (w, h) = tamano(m);
        self.medida = (w as f32 / m.escala, h as f32 / m.escala);
        self.letras = letras(&Pluma::nueva(d, Paleta::nueva(Ambiente::nuevo(0, true), false, Color::TINTA), None, m.escala));
    }

    /// El alto más grande con que se verá alguna, en cualquier escritorio.
    pub fn alto_fotos(&self) -> f32 {
        (0..self.datos.escritorios.len()).map(|i| {
            let formas: Vec<f32> = self.datos.ventanas.iter().filter(|v| v.escritorio == i).map(|v| v.forma).collect();
            acomodar(&formas, espacio(self.medida.0, self.medida.1)).alto
        }).fold(0.0, f32::max)
    }

    // --- Qué se muestra ---

    fn elegida(&self) -> Option<isize> {
        self.datos.lista.get(self.datos.elegida).map(|k| self.datos.ventanas[*k].t.id)
    }

    /// Las del escritorio que se mira o, al buscar, las de todos. conserva: la que estaba elegida.
    fn listar(&mut self, conserva: Option<isize>) {
        let x = &mut self.datos;
        let busca = llano(&x.campo.texto());
        let palabras: Vec<&str> = busca.split_whitespace().collect();
        x.mirando = x.mirando.min(x.escritorios.len().saturating_sub(1));
        x.lista = (0..x.ventanas.len()).filter(|k| {
            let v = &x.ventanas[*k];
            if palabras.is_empty() { v.escritorio == x.mirando } else { palabras.iter().all(|p| v.busca.contains(p)) }
        }).collect();
        // Parte en la anterior a la que está en uso, igual que Alt + Tab.
        let antes = conserva.and_then(|h| x.lista.iter().position(|k| x.ventanas[*k].t.id == h));
        let en_uso = palabras.is_empty() && x.lista.first().is_some_and(|k| x.ventanas[*k].t.id == x.frente);
        x.elegida = antes.unwrap_or(if en_uso { 1.min(x.lista.len() - 1) } else { 0 });
        let formas: Vec<f32> = x.lista.iter().map(|k| x.ventanas[*k].forma).collect();
        let meta = if x.campo.largo() > 0 { 1.0 } else { 0.0 };
        if meta != self.busca.meta() {
            self.busca.ir(meta, BUSCA, salida);
        }
        self.reparto = acomodar(&formas, espacio(self.medida.0, self.medida.1));
        self.marcar(self.datos.elegida);
    }

    fn trazar(&mut self) {
        self.plano = Plano::nuevo(self.medida, self.datos.escritorios.len(), &self.reparto, self.letras, self.baja);
        self.baja = (self.baja.0.clamp(0.0, self.plano.tope), self.baja.1.clamp(0.0, self.plano.tope_panel));
        self.sucio = true;
    }
    fn marcar(&mut self, i: usize) {
        self.datos.elegida = i;
        self.trazar();
        let baja = self.plano.a_la_vista(i, self.baja.0);
        if baja != self.baja.0 {
            self.baja.0 = baja;
            self.trazar();
        }
    }
    fn mirar_escritorio(&mut self, i: usize) {
        if i != self.datos.mirando {
            self.datos.mirando = i;
            self.datos.campo.limpiar();
            self.baja.0 = 0.0;
            self.listar(None);
        }
    }

    // --- Mouse ---

    pub fn mirar(&mut self, p: POINT, m: &Monitor) {
        if !self.visible {
            return;
        }
        let en = |v: i32, desde: i32| (v - desde) as f32 / m.escala;
        let sobre = self.plano.en(en(p.x, m.zona.left), en(p.y, m.zona.top), self.busca.meta() == 1.0);
        self.sobrevolar(sobre);
        let movio = self.raton.replace(p).is_some_and(|antes| antes != p);
        if movio {
            match sobre {
                Some(Parte::Escritorio(i) | Parte::Quitar(i)) => self.mirar_escritorio(i),
                Some(Parte::Ventana(i) | Parte::Cerrar(i)) if i != self.datos.elegida => self.marcar(i),
                _ => {}
            }
        }
    }
    fn sobrevolar(&mut self, sobre: Option<Parte>) {
        if sobre == self.sobre {
            return;
        }
        // El botón de la esquina aparece de a poco al llegar a esa ventana, no al pasar a él.
        let de_quien = |p: Option<Parte>| match p {
            Some(Parte::Ventana(i) | Parte::Cerrar(i)) => Some((0, i)),
            Some(Parte::Escritorio(i) | Parte::Quitar(i)) => Some((1, i)),
            _ => None,
        };
        if de_quien(sobre) != de_quien(self.sobre) {
            self.sobre_desde = Instant::now();
        }
        self.sobre = sobre;
        self.sucio = true;
    }

    pub fn aprieta(&mut self) {
        self.apretado = Some(self.sobre);
    }
    pub fn suelta(&mut self) {
        // Lo que se apretó antes de abrir, o en otra parte, no cuenta.
        if self.visible && self.apretado.take() == Some(self.sobre) {
            match self.sobre {
                None => self.acciones.push(Accion::Salir), // tocar el fondo cierra
                Some(p) => {
                    self.foco = None;
                    self.tocar(p);
                }
            }
        }
    }
    fn tocar(&mut self, p: Parte) {
        let id = |x: &Datos, i: usize| x.lista.get(i).map(|k| x.ventanas[*k].t.id);
        let pide = match p {
            Parte::Panel | Parte::Buscar => None,
            Parte::Escritorio(i) => Some(Accion::Ir(i)),
            Parte::Quitar(i) => Some(Accion::Quitar(i)),
            Parte::Nuevo => Some(Accion::Nuevo),
            Parte::Ventana(i) => id(&self.datos, i).map(Accion::Elegir),
            Parte::Cerrar(i) => id(&self.datos, i).map(Accion::Cerrar),
        };
        self.acciones.extend(pide);
        self.sucio = true;
    }
    /// Botón del medio: cerrar, como en las pestañas del navegador.
    pub fn del_medio(&mut self) {
        if let Some(Parte::Ventana(i) | Parte::Cerrar(i)) = self.sobre {
            self.tocar(Parte::Cerrar(i));
        }
    }
    pub fn rueda(&mut self, muescas: f32) {
        let en_panel = matches!(self.sobre, Some(Parte::Panel | Parte::Escritorio(_) | Parte::Quitar(_) | Parte::Nuevo));
        *(if en_panel { &mut self.baja.1 } else { &mut self.baja.0 }) -= muescas * RUEDA;
        self.trazar();
    }

    // --- Teclado ---

    pub fn escribe(&mut self, l: char, pegar: impl FnOnce() -> Option<String>, copiar: impl FnOnce(&str)) {
        // En un botón, la barra espaciadora lo aprieta.
        if !self.visible || self.foco.is_some() && (l == ' ' || l.is_control()) {
            return;
        }
        self.foco = None;
        if teclado::letra(&mut self.datos.campo, l, pegar, copiar) == Tecleo::Cambio {
            self.baja.0 = 0.0;
            self.listar(None);
        }
        self.escrito = Instant::now();
        self.sucio = true;
    }

    pub fn tecla(&mut self, k: VIRTUAL_KEY, ctrl: bool, mayus: bool) {
        if !self.visible {
            return;
        }
        let (n, i) = (self.datos.lista.len(), self.datos.elegida);
        self.sucio = true;
        match k {
            VK_ESCAPE if self.datos.campo.largo() == 0 => self.acciones.push(Accion::Salir),
            VK_ESCAPE => {
                self.datos.campo.limpiar();
                self.listar(None);
            }
            VK_TAB if !ctrl => self.enfocar(mayus),
            VK_RETURN | VK_SPACE if self.foco.is_some() => self.foco.into_iter().for_each(|p| self.tocar(p)),
            _ if ctrl => {}
            VK_RIGHT if n > 0 => self.marcar((i + 1) % n),
            VK_LEFT if n > 0 => self.marcar((i + n - 1) % n),
            VK_DOWN if n > 0 => self.marcar(self.plano.otra_fila(&self.reparto, i, 1)),
            VK_UP if n > 0 => self.marcar(self.plano.otra_fila(&self.reparto, i, -1)),
            VK_RETURN if n > 0 => self.tocar(Parte::Ventana(i)),
            VK_DELETE if self.datos.campo.largo() == 0 => {
                if n > 0 {
                    self.tocar(Parte::Cerrar(i));
                }
            }
            VK_HOME | VK_END | VK_DELETE => {
                if teclado::tecla(&mut self.datos.campo, k, ctrl, mayus) == Tecleo::Cambio {
                    self.listar(None);
                }
                self.escrito = Instant::now();
            }
            _ => {}
        }
    }

    /// De la búsqueda a cada escritorio, a Nuevo, y de vuelta.
    fn enfocar(&mut self, atras: bool) {
        let n = self.datos.escritorios.len();
        let mut vuelta = vec![None];
        for i in 0..n {
            vuelta.push(Some(Parte::Escritorio(i)));
            if n > 1 {
                vuelta.push(Some(Parte::Quitar(i)));
            }
        }
        vuelta.push(Some(Parte::Nuevo));
        let va = vuelta.iter().position(|p| *p == self.foco).unwrap_or(0);
        self.foco = vuelta[(va + if atras { vuelta.len() - 1 } else { 1 }) % vuelta.len()];
        if let Some(Parte::Escritorio(i)) = self.foco {
            self.mirar_escritorio(i);
            // Que se vea entero en el panel.
            let (c, l) = (self.plano.escritorios[i], self.plano.lista);
            self.baja.1 += (c.y + c.h + 2.0 - l.y - l.h).max(0.0) - (l.y + 2.0 - c.y).max(0.0);
            self.trazar();
        }
    }

    // --- Dibujar ---

    fn anda(&self) -> bool {
        self.se_ve.anda() || self.entra.anda() || self.busca.anda() || self.boton() < 1.0
    }
    fn boton(&self) -> f32 {
        let con = matches!(self.sobre, Some(Parte::Ventana(_) | Parte::Cerrar(_) | Parte::Escritorio(_) | Parte::Quitar(_)));
        if con { (self.sobre_desde.elapsed().as_secs_f32() / BOTON.as_secs_f32()).min(1.0) } else { 1.0 }
    }
    /// None: quieto. Si no, cuánto falta para el próximo cuadro.
    pub fn falta(&self) -> Option<Duration> {
        if !self.visible {
            return self.en_pantalla.then_some(Duration::ZERO);
        }
        if self.sucio || self.anda() {
            return Some(Duration::ZERO);
        }
        // El cursor pestañea.
        (self.busca.meta() == 1.0 && self.foco.is_none()).then(|| ms((PESTANEO - self.escrito.elapsed().as_millis() % PESTANEO) as u64))
    }

    /// true: acaba de aparecer.
    pub fn cuadro(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor) -> bool {
        if !self.visible && !self.se_ve.anda() {
            // Ya no se ve: se suelta lo que ocupa memoria.
            let _ = unsafe { ShowWindow(self.ventana, SW_HIDE) };
            self.en_pantalla = false;
            (self.lienzo, self.telon, self.fondo) = (None, None, None);
            self.fotos = HashMap::new();
            self.datos = Datos::default();
            return false;
        }
        if !self.pintar(d, a, m) {
            return false;
        }
        let Some(l) = &self.lienzo else { return false };
        l.mostrar_con(self.ventana, m.zona.left, m.zona.top, (self.se_ve.valor(parejo) * 255.0) as u8);
        let aparece = !self.en_pantalla;
        if aparece {
            self.en_pantalla = true;
            unsafe {
                let _ = ShowWindow(self.ventana, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(self.ventana, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
        aparece
    }

    fn pintar(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor) -> bool {
        self.sucio = self.anda(); // al terminar, un último cuadro con todo en su lugar
        let (w, h) = tamano(m);
        if !self.lienzo.as_ref().is_some_and(|l| (l.ancho, l.alto) == (w, h)) {
            self.lienzo = None;
            self.lienzo = Lienzo::nuevo(w, h).ok();
        }
        let Some(mut lienzo) = self.lienzo.take() else { return false };
        match &self.telon {
            Some(t) if t.len() == w * h => lienzo.pixeles().copy_from_slice(t),
            _ => lienzo.pixeles().fill(sin_fondo(a)),
        }
        let curva = if self.visible { salida } else { se_va };
        let momento = Momento {
            panel: self.entra.valor(curva), crece: self.entra.valor(curva), buscar: self.busca.valor(salida), sobre: self.sobre, boton: self.boton(), foco: self.foco,
            cursor: self.escrito.elapsed().as_millis() / PESTANEO % 2 == 0, fondo: self.fondo.as_ref(),
        };
        let mut paleta = Paleta::nueva(a.ambiente(), false, a.acento());
        if a.config.vidrio {
            paleta.vidrio = true;
            let (gota, fuerte) = if a.oscuro { (0.10, 0.18) } else { (0.5, 0.8) };
            (paleta.gota, paleta.gota_fuerte) = (Color::BLANCO.con(gota), Color::BLANCO.con(fuerte));
        }
        let hecho = d.pintar_encima(&mut lienzo, m.escala, |d| dibujar(&Pluma::nueva(d, paleta, None, m.escala), &self.datos, &self.plano, &momento));
        self.lienzo = Some(lienzo);
        hecho.is_ok()
    }

    #[cfg(feature = "pruebas")]
    pub fn cuadro_de_prueba(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor) {
        self.pintar(d, a, m);
    }
    #[cfg(feature = "pruebas")]
    pub fn mirar_de_prueba(&mut self, i: usize) {
        self.mirar_escritorio(i);
    }

    /// Dibujado: (ancho, píxeles). avance: 1 abierto del todo.
    #[cfg(feature = "pruebas")]
    pub fn foto(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor, avance: f32) -> (usize, Vec<u32>) {
        (self.se_ve, self.entra, self.busca) = (Paso::quieto(1.0), Paso::quieto(salida(avance)), Paso::quieto(self.busca.meta()));
        self.escrito = Instant::now();
        self.sobre_desde = self.escrito - BOTON;
        self.pintar(d, a, m);
        let l = self.lienzo.as_mut().unwrap();
        (l.ancho, l.pixeles().to_vec())
    }
}

/// La pantalla, en píxeles.
fn tamano(m: &Monitor) -> (usize, usize) {
    ((m.zona.right - m.zona.left).max(1) as usize, (m.zona.bottom - m.zona.top).max(1) as usize)
}

