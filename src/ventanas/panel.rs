//! Un panel que sale de un borde: notificaciones, pendientes y agentes de la derecha, el calendario
//! de arriba. Su ventana existe solo mientras está abierto.
//! Aquí está cómo se ve y se mueve; qué hace cada clic está en panel_toques.rs.
use super::panel_toques::Accion;
use super::pieza::{Monitor, lupa};
use crate::modelos::charlas::Haciendo;
use crate::modelos::config::Color;
use crate::modelos::curva::{Paso, salida};
use crate::modelos::isla::{Cuadro, Lista, Toca};
use crate::modelos::medidas::{Caja, UNION};
use crate::modelos::paneles::{EnPanel, Vista};
use crate::servicios::ajustes::Ajustes;
use crate::servicios::equipo;
use crate::servicios::pantalla::{Imagen, Lector, Lectura};
use crate::vistas::lienzo::{Dibujante, Lienzo};
use crate::vistas::paleta::Paleta;
use crate::vistas::panel_agentes::{RENGLON, aro_en};
use crate::vistas::panel::{self, Datos};
use crate::vistas::panel_pendientes::{AIRE_NOTA, LINEA_NOTA};
use crate::vistas::pluma::{CHICA, LETRA_CUADRO, Pluma, letra_en};
use crate::vistas::vidrio::{self, Borde, Colgante, Corte};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::*;

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}
const RAPIDO: Duration = ms(160);
const LENTO: Duration = ms(1100);
const CURSOR: u128 = 530;
const SUAVE: Duration = ms(50); // la mascota dormida no necesita más cuadros
const GIRA: Duration = ms(80); // ni el aro de los agentes
const ENTERO: Duration = Duration::from_secs(5);
/// Cuánto se espera lo que hay que mostrar antes de salir igual.
const PACIENCIA: Duration = ms(600);
const AIRE: f32 = 4.0;
const MARGEN: f32 = 40.0; // arriba y abajo
const UNION_ARRIBA: f32 = 18.0;

pub struct Panel {
    pub ventana: HWND,
    pub datos: Datos,
    pub acciones: Vec<Accion>,
    /// La ventana que estaba al frente.
    pub antes: isize,
    pub cerrando: bool,
    pub sobre: Option<Toca>,
    pub apretado: Option<Toca>,
    /// Dónde se apretó: un poco más allá ya es arrastrar.
    pub desde: (f32, f32),
    pub sucio: bool,
    pub zonas: Vec<(Caja, Toca)>,
    pub listas: Vec<(Caja, Lista, f32)>,
    pub cuadros: Vec<(Caja, Cuadro, f32)>,
    pub tecleo: Instant,
    /// Falta llevar el cursor a esa posición.
    pub mide_en: Option<(Cuadro, (f32, f32), bool)>,
    /// La nota se desliza para que el cursor se vea.
    pub sigue_cursor: bool,
    /// Los mensajes que se ven, y lo que falta por elegir en uno.
    textos: Vec<(usize, Caja)>,
    pub mide_marca: Option<(usize, (f32, f32), Marca)>,
    /// Id de la nota abierta, y desde cuándo le falta guardarse.
    pub nota: Option<String>,
    pub nota_sucia: Option<Instant>,
    pub aviso_hasta: Option<Instant>,
    /// Aún no llega lo que hay que mostrar.
    pub esperando: Option<Instant>,
    lugar: Paso,
    en_pantalla: bool,
    nacio: Instant,
    proximo: Instant,
    alto: f32,
    lienzo: Option<Lienzo>,
    imagen: Option<Imagen>,
    /// El vidrio ya con la forma del panel: no cambia mientras no cambie lo de atrás.
    vidrio: Option<Vec<u32>>,
    huella: Option<u64>,
    leer: Instant,
    espera: Duration,
    /// Los que giran, hasta dónde se ven y lo que hay debajo.
    aros: Vec<(Caja, Option<Caja>, Vec<u32>)>,
    pintado: Instant,
    fallos: u32,
}

/// Cómo se elige lo que dice un mensaje.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Marca {
    Empieza,
    Sigue,
    Palabra,
}

impl Panel {
    pub fn nuevo(ventana: HWND, vista: Vista, antes: isize) -> Panel {
        let ahora = Instant::now();
        Panel {
            ventana, datos: Datos::nuevos(vista), acciones: vec![], antes, cerrando: false, sobre: None, apretado: None, desde: (0.0, 0.0), sucio: true, zonas: vec![], listas: vec![], cuadros: vec![],
            tecleo: ahora, mide_en: None, sigue_cursor: false, textos: vec![], mide_marca: None, nota: None, nota_sucia: None, aviso_hasta: None, esperando: Some(ahora + PACIENCIA), lugar: Paso::quieto(0.0), en_pantalla: false, nacio: ahora,
            proximo: ahora, alto: 0.0, lienzo: None, imagen: None, vidrio: None, huella: None, leer: ahora, espera: RAPIDO, aros: vec![], pintado: ahora, fallos: 0,
        }
    }

    pub fn vista(&self) -> Vista {
        self.datos.vista
    }
    fn arriba(&self) -> bool {
        self.vista() == Vista::Calendario
    }

    /// Ya hay qué mostrar: sale del borde.
    pub fn salir(&mut self) {
        self.esperando = None;
        self.lugar.ir(1.0, ms(if self.arriba() { 320 } else { 280 }), salida);
        self.sucio = true;
    }
    pub fn cerrar(&mut self) {
        self.cerrando = true;
        self.esperando = None;
        self.sobre = None;
        self.lugar.ir(0.0, ms(300), salida);
    }
    pub fn termino(&self) -> bool {
        self.cerrando && !self.lugar.anda()
    }

    pub fn rehacer(&mut self) {
        (self.lienzo, self.vidrio, self.imagen) = (None, None, None);
        self.otra_zona();
        self.sucio = true;
    }
    fn otra_zona(&mut self) {
        self.leer = Instant::now();
        self.huella = None;
        self.espera = RAPIDO;
    }

    // --- Medidas ---

    /// La parte de la pantalla que se lee, en píxeles: x, y, ancho y alto.
    fn trozo(&self, m: &Monitor) -> (i32, i32, i32, i32) {
        let z = m.zona;
        let (zw, zh) = (z.right - z.left, z.bottom - z.top);
        let justo = |v: f32, tope: i32| (v * m.escala) as i32 / 3 * 3 - if (v * m.escala) as i32 > tope { ((v * m.escala) as i32 - tope + 2) / 3 * 3 } else { 0 };
        if self.arriba() {
            let (w, h) = (justo(940.0, zw), justo(390.0, zh));
            return (z.left + (zw - w) / 2, z.top, w, h);
        }
        let (w, h) = (justo(376.0, zw), justo(760.0, zh - (2.0 * MARGEN * m.escala) as i32));
        (z.right - w, z.top + (zh - h) / 2, w, h)
    }

    /// Lo que hay detrás, si está a la vista, y dónde.
    pub fn detras(&self, m: &Monitor) -> Option<(&Imagen, i32, i32)> {
        let (x, y, ..) = self.trozo(m);
        self.imagen.as_ref().filter(|_| self.en_pantalla).map(|i| (i, x, y))
    }

    /// Tamaño del lienzo, en píxeles.
    fn medidas(&self, m: &Monitor) -> (usize, usize) {
        let par = |v: f32| ((v * m.escala).ceil() as usize + 1) & !1;
        let w = self.datos.ancho();
        if self.arriba() { (par(w + 2.0 * UNION_ARRIBA + 2.0 * AIRE), par(self.alto + AIRE)) } else { (par(w + AIRE), par(self.alto + 2.0 * UNION + 2.0 * AIRE)) }
    }

    /// Esquina de arriba del lienzo en la pantalla, con el panel afuera del todo.
    fn esquina(&self, m: &Monitor, (w, h): (usize, usize)) -> (i32, i32) {
        let z = m.zona;
        if self.arriba() { ((z.left + z.right - w as i32) / 2, z.top) } else { (z.right - w as i32, (z.top + z.bottom - h as i32) / 2) }
    }

    /// El panel dentro del lienzo, en px de diseño.
    fn caja(&self, m: &Monitor, (w, h): (usize, usize)) -> Caja {
        let (w, h) = (w as f32 / m.escala, h as f32 / m.escala);
        let ancho = self.datos.ancho();
        if self.arriba() { Caja { x: (w - ancho) / 2.0, y: 0.0, w: ancho, h: self.alto } } else { Caja { x: w - ancho, y: (h - self.alto) / 2.0, w: ancho, h: self.alto } }
    }

    // --- Mouse ---

    /// Un punto de la pantalla, en px de diseño dentro del lienzo.
    pub fn adentro(&self, p: POINT, m: &Monitor) -> (f32, f32) {
        let (x, y) = self.esquina(m, self.medidas(m));
        ((p.x - x) as f32 / m.escala, (p.y - y) as f32 / m.escala)
    }

    pub fn que_hay(&self, x: f32, y: f32) -> Option<Toca> {
        self.zonas.iter().rev().find(|(c, _)| c.tiene(x, y)).map(|z| z.1)
    }

    pub fn mirar(&mut self, p: POINT, m: &Monitor) {
        if self.cerrando {
            return;
        }
        if self.esperando.is_some_and(|t| Instant::now() >= t) {
            self.salir();
        }
        let (x, y) = self.adentro(p, m);
        let sobre = if self.apretado.is_some() && self.datos.arrastre.is_none() { self.apretado } else { self.que_hay(x, y) };
        if sobre != self.sobre {
            if mensaje_de(sobre) != self.datos.copiado {
                self.datos.copiado = None;
            }
            self.sobre = sobre;
            self.sucio = true;
        }
        if self.aviso_hasta.is_some_and(|t| Instant::now() >= t) {
            self.aviso_hasta = None;
            self.datos.aviso = None;
            self.sucio = true;
        }
        if self.datos.foco.is_some() {
            let cursor = self.tecleo.elapsed().as_millis() / CURSOR % 2 == 0;
            if cursor != self.datos.cursor {
                self.datos.cursor = cursor;
                self.sucio = true;
            }
        }
    }

    // --- Dibujar ---

    /// Algo se mueve solo: la mascota dormida, o los agentes que trabajan.
    fn duerme(&self) -> bool {
        let x = &self.datos;
        match self.vista() {
            Vista::Notificaciones => x.grupos.is_empty(),
            Vista::Agentes => !x.eligiendo && x.edita.is_none() && (x.otros.iter().any(|o| o.estado == Haciendo::Trabajando) || x.agentes.iter().any(|a| a.trabaja() && a.pide.first().is_none_or(|p| !p.armada(x.t)))),
            _ => false,
        }
    }
    /// Donde se escriben varias líneas.
    fn largo(&self) -> Cuadro {
        match self.vista() { Vista::Agentes if self.datos.edita.is_some() => Cuadro::Prompt, Vista::Agentes => Cuadro::Encargo, _ => Cuadro::Nota }
    }

    /// None: quieto. Si no, cuánto falta para el próximo cuadro.
    pub fn falta(&self) -> Option<Duration> {
        if self.esperando.is_some() {
            return None;
        }
        if self.sucio || self.lugar.anda() || self.cerrando {
            return Some(Duration::ZERO);
        }
        self.duerme().then(|| self.proximo.saturating_duration_since(Instant::now()))
    }

    pub fn cuadro(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor) {
        let sucio = self.sucio || (self.duerme() && Instant::now() >= self.proximo);
        if sucio && !self.cerrando {
            // Lo que cambia solo es la hora de cada uno, y lo que está por poder tocarse.
            let gira = !self.sucio && !self.aros.is_empty() && self.pintado.elapsed() < ENTERO && !self.datos.agentes.iter().any(|a| a.pide.first().is_some_and(|p| !p.armada(self.datos.t)));
            if gira {
                self.proximo = Instant::now() + GIRA;
                self.girar(d, a, m);
                return self.poner_en_pantalla(m);
            }
            self.proximo = Instant::now() + if self.vista() == Vista::Agentes { GIRA } else { SUAVE };
            self.datos.t = equipo::ms();
            self.pintar(d, a, m);
        } else if !self.lugar.anda() && !self.cerrando {
            return;
        }
        self.poner_en_pantalla(m);
    }

    /// Los aros, sin dibujar lo demás de nuevo.
    fn girar(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor) {
        let Some(l) = &mut self.lienzo else { return };
        let paleta = Paleta::nueva(a.ambiente(), self.imagen.is_some(), a.acento());
        let grados = (self.nacio.elapsed().as_millis() % 1000) as f32 * 0.36;
        for (c, _, antes) in &self.aros {
            l.repone(c, m.escala, antes);
        }
        let _ = d.pintar_encima(l, m.escala, |d| {
            for (c, hasta, _) in &self.aros {
                let pinta = || aro_en(d, c, paleta.suave.con(0.35), paleta.acento, grados);
                match hasta { Some(h) => d.recortado(h, pinta), None => pinta() }
            }
        });
    }

    fn poner_en_pantalla(&mut self, m: &Monitor) {
        let Some(l) = &self.lienzo else { return };
        let (w, h) = (l.ancho as i32, l.alto as i32);
        let (x, y) = self.esquina(m, (l.ancho, l.alto));
        let afuera = (1.0 - self.lugar.valor(salida)) * 1.05;
        if self.arriba() {
            let sube = (afuera * h as f32).round() as i32;
            if h - sube > 0 {
                l.mostrar_desde(self.ventana, x, y, (0, sube), w, h - sube);
            }
        } else {
            let corre = (afuera * w as f32).round() as i32;
            if w - corre > 0 {
                l.mostrar_desde(self.ventana, x + corre, y, (0, 0), w - corre, h);
            }
        }
        if !self.en_pantalla {
            self.en_pantalla = true;
            unsafe {
                let _ = ShowWindow(self.ventana, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(self.ventana, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
            self.acciones.push(Accion::Enfocar);
        }
    }

    fn pintar(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor) {
        let e = m.escala;
        self.sucio = false;
        self.datos.ms = self.nacio.elapsed().as_millis();
        if let Some((c, donde, elige)) = self.mide_en.take() {
            self.llevar_cursor(d, c, donde, elige);
        }
        if let Some((n, donde, como)) = self.mide_marca.take() {
            self.marcar(d, n, donde, como);
        }
        let paleta = Paleta::nueva(a.ambiente(), self.imagen.is_some(), a.acento());
        let (_, _, zw, zh) = self.trozo(m);
        self.alto = panel::alto(&mut Pluma::nueva(d, paleta, None, e), &self.datos, zh as f32 / e - 2.0 * UNION);
        let (w, h) = self.medidas(m);
        if !self.lienzo.as_ref().is_some_and(|l| (l.ancho, l.alto) == (w, h)) {
            self.lienzo = None;
            self.vidrio = None;
            self.lienzo = Lienzo::nuevo(w, h).ok();
        }
        let c = self.caja(m, (w, h));
        if self.vidrio.is_none()
            && let Some(img) = &self.imagen
        {
            let (zw, zh) = (zw as f32 / e, zh as f32 / e);
            let (cw, ch) = (w as f32 / e, h as f32 / e);
            let corte = if self.arriba() { Corte { x: (zw - cw) / 2.0, y: 0.0, ancla: (zw / 2.0, 0.0) } } else { Corte { x: zw - cw, y: (zh - ch) / 2.0, ancla: (zw, zh / 2.0) } };
            let detras = vidrio::detras_en(img, (zw, zh), &corte, w, h, e, a.ambiente());
            let mut v = vec![0; w * h];
            self.forma(m, (w, h), &c, a.oscuro).pintar(&detras, &mut v, w);
            self.vidrio = Some(v);
        }
        if std::mem::take(&mut self.sigue_cursor) {
            self.mostrar_cursor(d);
        }
        let Some(mut lienzo) = self.lienzo.take() else { return };
        match &self.vidrio {
            Some(v) => lienzo.pixeles().copy_from_slice(v),
            None => lienzo.pixeles().fill(0),
        }
        let mut anotado = None;
        let _ = d.pintar_encima(&mut lienzo, e, |d| {
            if self.vidrio.is_none() {
                fondo_liso(d, self.arriba(), &c, crate::vistas::borde::panel(a.ambiente()));
            }
            let mut p = Pluma::nueva(d, paleta, self.sobre, e);
            panel::dibujar(&mut p, &self.datos, &c);
            anotado = Some(((p.zonas, p.listas, p.cuadros, p.textos), p.aros));
        });
        if let Some((a, aros)) = anotado {
            (self.zonas, self.listas, self.cuadros, self.textos) = a;
            self.aros = aros.into_iter().map(|(c, hasta)| (c, hasta, lienzo.recuerda(&c, e))).collect();
        }
        self.lienzo = Some(lienzo);
        self.pintado = Instant::now();
        self.girar(d, a, m);
    }

    fn forma(&self, m: &Monitor, (w, h): (usize, usize), c: &Caja, oscuro: bool) -> Colgante {
        let e = m.escala;
        if self.arriba() {
            Colgante { borde: Borde::Arriba, medio: w as f32 / 2.0, w: c.w * e, h: c.h * e, radio: 26.0 * e, union: UNION_ARRIBA * e, escala: e, oscuro, limpia: false }
        } else {
            Colgante { borde: Borde::Derecha(w as f32), medio: h as f32 / 2.0, w: c.h * e, h: c.w * e, radio: 18.0 * e, union: UNION * e, escala: e, oscuro, limpia: false }
        }
    }

    // --- Lo que se escribe ---

    fn llevar_cursor(&mut self, d: &Dibujante, cual: Cuadro, (x, y): (f32, f32), elige: bool) {
        let Some((c, _, corre)) = self.cuadros.iter().find(|c| c.1 == cual) else { return };
        let campo = self.datos.campos.get_mut(&cual).unwrap();
        let i = if cual.varias() {
            let Some(t) = d.tendido_largo(&campo.texto(), LETRA_CUADRO, c.w, LINEA_NOTA) else { return };
            campo.de_u16(t.lugar(x - c.x, y - c.y - AIRE_NOTA.1 + corre))
        } else {
            letra_en(d, cual, campo, x - c.x + corre)
        };
        campo.ir(i, elige);
    }

    fn marcar(&mut self, d: &Dibujante, n: usize, (x, y): (f32, f32), como: Marca) {
        let Some((_, c)) = self.textos.iter().find(|t| t.0 == n) else { return };
        let Some(texto) = self.datos.dicho(n) else { return };
        let Some(t) = d.tendido_largo(texto, CHICA, c.w, RENGLON) else { return };
        let letras: Vec<u16> = texto.encode_utf16().collect();
        let i = t.lugar(x - c.x, y - c.y).min(letras.len() as u32);
        self.datos.marca = Some(match (como, self.datos.marca) {
            (Marca::Sigue, Some((m, a, _))) if m == n => (n, a, i),
            (Marca::Palabra, _) => {
                let es = |u: &u16| char::from_u32(*u as u32).is_none_or(|c| c.is_alphanumeric() || c == '_');
                let i = i as usize;
                let antes = letras[..i].iter().rev().take_while(|u| es(u)).count();
                (n, (i - antes) as u32, (i + letras[i..].iter().take_while(|u| es(u)).count()) as u32)
            }
            _ => (n, i, i),
        });
    }

    /// Una línea arriba o abajo (sube: en líneas), o a un canto de la línea.
    pub fn mover_en_nota(&mut self, d: &Dibujante, baja: f32, canto: Option<bool>, elige: bool) {
        let cual = self.largo();
        let Some((c, ..)) = self.cuadros.iter().find(|c| c.1 == cual) else { return };
        let campo = self.datos.campos.get_mut(&cual).unwrap();
        let Some(t) = d.tendido_largo(&campo.texto(), LETRA_CUADRO, c.w, LINEA_NOTA) else { return };
        let (x, y) = t.punto(campo.a_u16(campo.cursor()));
        let medio = y + LINEA_NOTA * (0.5 + baja);
        let i = match canto {
            Some(al_final) => campo.de_u16(t.lugar(if al_final { 1e5 } else { -1.0 }, medio)),
            None if medio < 0.0 => 0,
            None if medio > t.alto() => campo.largo(),
            None => campo.de_u16(t.lugar(x, medio)),
        };
        campo.ir(i, elige);
        self.sigue_cursor = true;
        self.sucio = true;
    }

    fn mostrar_cursor(&mut self, d: &Dibujante) {
        let cual = self.largo();
        let Some((c, ..)) = self.cuadros.iter().find(|c| c.1 == cual) else { return };
        let campo = &self.datos.campos[&cual];
        let Some(t) = d.tendido_largo(&campo.texto(), LETRA_CUADRO, c.w, LINEA_NOTA) else { return };
        let y = t.punto(campo.a_u16(campo.cursor())).1;
        let baja = &mut self.datos.baja_nota;
        *baja = baja.min(y).max(y + LINEA_NOTA + 2.0 * AIRE_NOTA.1 - c.h).max(0.0);
    }

    // --- Vidrio ---

    pub fn refrescar(&mut self, a: &Ajustes, m: &Monitor, lector: &mut Option<Lector>, fuera: &mut [HWND]) {
        if self.cerrando || self.esperando.is_some() || Instant::now() < self.leer {
            return;
        }
        let (x, y, w, h) = self.trozo(m);
        let lectura = match lupa(m, lector) {
            Some(l) if a.config.vidrio => l.leer_mosaico(x, y, w, h, fuera, &mut self.huella),
            _ => Lectura::Nada,
        };
        match lectura {
            Lectura::Nueva(img) => {
                self.imagen = Some(img);
                self.vidrio = None;
                self.fallos = 0;
                self.espera = RAPIDO;
                self.sucio = true;
            }
            Lectura::Igual => self.espera = self.espera.mul_f32(1.5).min(LENTO),
            Lectura::Nada => {
                self.fallos += 1;
                self.espera = LENTO * 2;
                self.huella = None;
                if (self.fallos >= 3 || !a.config.vidrio) && self.imagen.is_some() {
                    (self.imagen, self.vidrio) = (None, None);
                    self.sucio = true;
                }
            }
        }
        self.leer = Instant::now() + self.espera;
    }

    /// Dibujado y quieto en su lugar: (x, y, ancho, píxeles).
    #[cfg(feature = "pruebas")]
    pub fn foto(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor, img: Option<Imagen>) -> (i32, i32, usize, Vec<u32>) {
        self.imagen = img;
        self.pintar(d, a, m);
        let l = self.lienzo.as_mut().unwrap();
        let ancho = l.ancho;
        let pixeles = l.pixeles().to_vec();
        let (x, y) = self.esquina(m, (ancho, pixeles.len() / ancho));
        (x, y, ancho, pixeles)
    }
    #[cfg(feature = "pruebas")]
    pub fn zona_leida(&self, m: &Monitor) -> (i32, i32, i32, i32) {
        self.trozo(m)
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.ventana) };
    }
}

/// De qué mensaje es lo que hay bajo el mouse.
pub fn mensaje_de(t: Option<Toca>) -> Option<usize> {
    match t {
        Some(Toca::Panel(EnPanel::Dicho(n) | EnPanel::CopiarDicho(n) | EnPanel::Enlace(n, _))) => Some(n),
        _ => None,
    }
}

/// Sin vidrio: la misma forma, de un solo color.
fn fondo_liso(d: &Dibujante, arriba: bool, c: &Caja, color: Color) {
    let (l, t, r, b) = (c.x, c.y, c.x + c.w, c.y + c.h);
    let trazo = if arriba {
        let (u, q) = (UNION_ARRIBA, 26.0);
        format!("M{} 0H{}A{u} {u} 0 0 0 {r} {u}V{}A{q} {q} 0 0 1 {} {b}H{}A{q} {q} 0 0 1 {l} {}V{u}A{u} {u} 0 0 0 {} 0Z", l - u, r + u, b - q, r - q, l + q, b - q, l - u)
    } else {
        let (u, q) = (UNION, 18.0);
        format!("M{r} {}A{u} {u} 0 0 1 {} {t}H{}A{q} {q} 0 0 0 {l} {}V{}A{q} {q} 0 0 0 {} {b}H{}A{u} {u} 0 0 1 {r} {}Z", t - u, r - u, l + q, t + q, b - q, l + q, r - u, b + u)
    };
    d.forma(&trazo, 0.0, 0.0, color);
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::modelos::agentes::{Agentes, Suceso};
    use crate::modelos::rutas::{Destino, Enlace};
    use windows::Win32::Foundation::RECT;

    /// Con una conversación a la vista, ya dibujada.
    struct Prueba(Panel, Dibujante, Ajustes, Monitor);
    impl Prueba {
        fn nueva(dice: &str) -> Prueba {
            let mut p = Panel::nuevo(HWND::default(), Vista::Agentes, 0);
            let mut a = Agentes::default();
            let id = a.nuevo("Ana", r"C:\x", "Hola", 0);
            a.suceso(id, Suceso::Fin { bien: true, texto: dice.into() }, 1);
            (p.datos.agentes, p.datos.charla) = (a.todos, Some(id));
            let mut ajustes = Ajustes::nuevos();
            ajustes.config.vidrio = false;
            let zona = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
            let mut x = Prueba(p, Dibujante::nuevo().unwrap(), ajustes, Monitor { zona, trabajo: zona, escala: 1.0 });
            x.pinta();
            x
        }
        fn pinta(&mut self) {
            self.0.pintar(&self.1, &self.2, &self.3);
        }
        fn encima(&mut self, x: f32, y: f32) -> Option<Toca> {
            self.0.sobre = self.0.que_hay(x, y);
            self.pinta();
            self.0.sobre
        }
        fn arrastra(&mut self, a: (f32, f32), b: (f32, f32)) -> Vec<Accion> {
            self.0.acciones.clear();
            self.0.aprieta(a.0, a.1, false, false);
            self.pinta();
            self.0.mueve(b.0, b.1);
            self.pinta();
            self.0.suelta(b.0, b.1);
            self.pinta();
            std::mem::take(&mut self.0.acciones)
        }
        fn ctrl_c(&mut self) -> String {
            let mut t = String::new();
            self.0.escribe('\u{3}', || None, |c| t = c.into());
            t
        }
        fn texto(&self, n: usize) -> Caja {
            self.0.textos.iter().find(|t| t.0 == n).unwrap().1
        }
    }

    #[test]
    fn se_copia_cualquier_mensaje() {
        let mut v = Prueba::nueva("Primera línea\nSegunda 🙂 línea");
        for n in [0, 1] {
            let c = v.texto(n);
            let boton = |v: &Prueba| v.0.zonas.iter().find(|z| z.1 == Toca::Panel(EnPanel::CopiarDicho(n))).map(|z| z.0);
            assert_eq!(boton(&v), None);
            assert_eq!(mensaje_de(v.encima(c.x + 5.0, c.y + 5.0)), Some(n));
            // Aparece, y sigue ahí mientras se va hacia él.
            let b = boton(&v).unwrap();
            for i in 0..=10 {
                let x = c.x + 5.0 + (b.x + 13.0 - c.x - 5.0) * i as f32 / 10.0;
                assert_eq!(mensaje_de(v.encima(x, b.y + 13.0)), Some(n), "se perdió al ir al botón de {n}");
            }
            let a = v.arrastra((b.x + 13.0, b.y + 13.0), (b.x + 13.0, b.y + 13.0));
            assert_eq!(a, [Accion::Toca(EnPanel::CopiarDicho(n))]);
            v.encima(0.0, 0.0);
        }
        assert_eq!(v.0.datos.dicho(1), Some("Primera línea\nSegunda 🙂 línea"));
    }

    #[test]
    fn se_elige_un_trozo_con_el_mouse() {
        let mut v = Prueba::nueva("Primera línea\nSegunda 🙂 línea");
        v.0.escribir_en(Cuadro::Encargo);
        let c = v.texto(1);
        // Desde el comienzo de la segunda línea hasta más allá del final, y al revés.
        for (a, b) in [((c.x + 0.5, c.y + 25.0), (c.x + 300.0, c.y + 25.0)), ((c.x + 300.0, c.y + 25.0), (c.x - 5.0, c.y + 25.0))] {
            assert!(v.arrastra(a, b).is_empty());
            assert_eq!(v.ctrl_c(), "Segunda 🙂 línea");
        }
        v.arrastra((c.x + 0.5, c.y + 5.0), (c.x + 300.0, c.y + 25.0));
        assert_eq!(v.ctrl_c(), "Primera línea\nSegunda 🙂 línea");
        v.0.aprieta(c.x + 10.0, c.y + 5.0, false, true);
        v.pinta();
        assert_eq!(v.ctrl_c(), "Primera");
        // Un clic lo suelta, y Ctrl + C vuelve a ser del cuadro donde se escribe.
        v.arrastra((c.x + 10.0, c.y + 5.0), (c.x + 11.0, c.y + 5.0));
        assert_eq!(v.ctrl_c(), "");
    }

    #[test]
    fn los_enlaces_se_tocan() {
        let mut v = Prueba::nueva("Está en Documentos, míralo");
        v.0.datos.enlaces = vec![vec![], vec![Enlace { desde: 8, largo: 10, destino: Destino::Lugar(r"C:\x\Documentos".into()) }]];
        v.pinta();
        let t = Toca::Panel(EnPanel::Enlace(1, 0));
        let c = v.0.zonas.iter().find(|z| z.1 == t).unwrap().0;
        let medio = (c.x + c.w / 2.0, c.y + c.h / 2.0);
        assert_eq!(v.encima(medio.0, medio.1), Some(t));
        assert_eq!(v.arrastra(medio, (medio.0 + 1.0, medio.1)), [Accion::Toca(EnPanel::Enlace(1, 0))]);
        // Si se arrastra para copiarlo, no se abre.
        assert!(v.arrastra((c.x + 0.5, medio.1), (c.x + c.w - 0.5, medio.1)).is_empty());
        assert_eq!(v.ctrl_c(), "Documentos");
    }
}
