//! El menú de arriba: una píldora pegada al borde que crece al abrirse.
//! Aquí está cómo se ve y se mueve; qué hace cada clic está en isla_toques.rs.
use super::isla_toques::Accion;
use super::pieza::Monitor;
use crate::modelos::config::Modo;
use crate::modelos::curva::{Paso, salida};
use crate::modelos::isla::*;
use crate::modelos::medidas::Caja;
use crate::servicios::ajustes::Ajustes;
use crate::servicios::pantalla::{Imagen, Lector, Lectura};
use crate::vistas::isla::{self, CHICA_W, Datos, Forma, GRANDE_W, UNION};
use crate::vistas::lienzo::{Dibujante, Lienzo};
use crate::vistas::mascota::{Estado, Postura};
use crate::vistas::paleta::Paleta;
use crate::vistas::pluma::{Pluma, letra_en};
use crate::vistas::vidrio::{self, Borde, Colgante, Detras};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::*;

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}
const ENTRA: Duration = ms(200);
const SALE: Duration = ms(340);
const CRECE: Duration = ms(320);
const PASA: Duration = ms(260); // de una página a otra
const TINE: Duration = ms(400);
const GIRA: Duration = ms(400);
const CURSOR: u128 = 530;
const RAPIDO: Duration = ms(160);
const LENTO: Duration = ms(1100);
const CERCANIA: f32 = 18.0;
const ZONA_W: f32 = 520.0;
const ZONA_H: f32 = 48.0;
const SUAVE: Duration = ms(33); // lo que se mueve siempre no necesita más cuadros

pub const TOAST: usize = 0;
pub const ANOTAR: usize = 1;
pub const SOLICITUD: usize = 2;
pub const RECORDATORIO: usize = 3;

pub struct Isla {
    pub ventana: HWND,
    pub datos: Datos,
    pub acciones: Vec<Accion>,
    pub modo: Modo,
    /// Salió por el mouse, o por un rato.
    pub visible: bool,
    pub abierta: bool,
    /// Nada la tapa: se queda chica a la vista.
    pub asomada: bool,
    /// No se usa: solo aparece si tiene algo que decir.
    pub apagada: bool,
    /// En qué página se abre al tocarla.
    pub inicial: Pagina,
    pub franja: [bool; 4],
    pub sobre: Option<Toca>,
    pub apretado: Option<Toca>,
    pub raton: (f32, f32),
    pub ultimo_toque: Option<(f32, f32)>,
    /// Lo que hay que volver a dibujar.
    pub sucio: bool,
    pub zonas: Vec<(Caja, Toca)>,
    pub listas: Vec<(Caja, Lista, f32)>,
    pub cuadros: Vec<(Caja, Cuadro, f32)>,
    /// La página nueva llega desde este lado.
    pub pasa: Option<f32>,
    pub tecleo: Instant,
    /// Falta llevar el cursor de ese cuadro a esa posición.
    pub mide_en: Option<(Cuadro, f32, bool)>,
    pub antes: isize, // la ventana que estaba al frente
    pub cerca: bool,
    esconder: Option<Instant>,
    alejar: Option<Instant>,
    entro: bool,
    en_pantalla: bool,
    abrio: Instant,
    nacio: Instant,
    saluda: Instant, // desde cuándo se mueve la mascota del aviso
    lugar: Paso,
    ancho: Paso,
    cabecera: Paso,
    radio: Paso,
    panel: Paso,
    alto: Paso,
    corre: Paso,
    lado: f32,
    abre: [Paso; 4],
    altos: [f32; 4],
    tinte: Paso,
    mini: Paso,
    giro: Paso,
    suena_desde: Option<Instant>,
    sonado: f32, // segundos que lleva moviéndose la música
    proximo: Instant,
    lienzo: Option<Lienzo>,
    lector: Option<Lector>,
    imagen: Option<(Imagen, f32, f32)>,
    detras: Option<Detras>,
    huella: Option<u64>,
    leer: Instant,
    espera: Duration,
    fallos: u32,
    zona: (f32, f32),
}

impl Isla {
    pub fn nueva(ventana: HWND) -> Isla {
        let ahora = Instant::now();
        let q = Paso::quieto;
        Isla {
            ventana, datos: Datos::default(), acciones: vec![], modo: Modo::Oculta, visible: false, abierta: false, asomada: false, apagada: false, inicial: Pagina::Claude, franja: [false; 4],
            sobre: None, apretado: None, raton: (0.0, 0.0), ultimo_toque: None, sucio: true, zonas: vec![], listas: vec![], cuadros: vec![], pasa: None,
            tecleo: ahora, mide_en: None, antes: 0, cerca: false, esconder: None, alejar: None, entro: false, en_pantalla: false, abrio: ahora, nacio: ahora, saluda: ahora,
            lugar: q(0.0), ancho: q(CHICA_W), cabecera: q(36.0), radio: q(18.0), panel: q(0.0), alto: q(0.0), corre: q(0.0), lado: 1.0, abre: [q(0.0); 4], altos: [0.0; 4],
            tinte: q(0.0), mini: q(0.0), giro: q(0.0), suena_desde: None, sonado: 0.0, proximo: ahora,
            lienzo: None, lector: None, imagen: None, detras: None, huella: None, leer: ahora, espera: RAPIDO, fallos: 0, zona: (1.0, 1.0),
        }
    }

    pub fn a_la_vista(&self) -> bool {
        self.visible || self.abierta || self.asomada || self.sostenida()
    }
    /// Se está anotando algo, o hay algo que responder.
    pub fn sostenida(&self) -> bool {
        self.franja[ANOTAR] || self.franja[SOLICITUD] || self.franja[RECORDATORIO]
    }
    /// Chica y sin nada: la hora se puede ir de viaje.
    pub fn quieta(&self) -> bool {
        !self.abierta && !self.visible && !self.sostenida()
    }

    /// Hay que llamarla después de cambiar cualquiera de los estados.
    pub fn revisar(&mut self) {
        let (ab, vista) = (self.abierta, self.a_la_vista());
        let grande = ab || self.franja.iter().any(|f| *f);
        let dura = if self.en_pantalla { CRECE } else { Duration::ZERO };
        let ir = |p: &mut Paso, meta: f32, dura: Duration| {
            if p.meta() != meta {
                p.ir(meta, dura, salida);
            }
        };
        ir(&mut self.ancho, if grande { GRANDE_W } else { CHICA_W }, dura);
        ir(&mut self.cabecera, if ab { 48.0 } else { 36.0 }, dura);
        ir(&mut self.radio, if ab { 26.0 } else { 18.0 }, dura);
        let panel = ab && !self.franja[SOLICITUD];
        ir(&mut self.panel, panel as u8 as f32, dura);
        for (i, paso) in self.abre.iter_mut().enumerate() {
            let va = self.franja[i] && (i != TOAST || !ab);
            ir(paso, va as u8 as f32, dura);
        }
        ir(&mut self.tinte, (ab && self.datos.tenida()) as u8 as f32, TINE);
        if (vista as u8 as f32) != self.lugar.meta() {
            self.lugar.ir(vista as u8 as f32, if vista { ENTRA } else { SALE }, salida);
            if vista {
                self.otra_zona();
                self.acciones.push(Accion::Aparecio);
            } else {
                self.entro = false;
                self.sobrevolar(None);
            }
        }
        self.sucio = true;
    }

    pub fn mostrar(&mut self, un_rato: Option<Duration>) {
        self.visible = true;
        self.esconder = un_rato.map(|r| Instant::now() + r);
        self.revisar();
    }
    pub fn apagar(&mut self, si: bool) {
        if si != self.apagada {
            self.apagada = si;
            if si && !self.abierta && !self.sostenida() && !self.franja[TOAST] {
                self.asomada = false;
                self.ocultar();
            }
        }
    }
    pub fn ocultar(&mut self) {
        self.esconder = None;
        if !self.abierta {
            self.visible = false;
            self.revisar();
        }
    }
    pub fn fijar_abierta(&mut self, si: bool) {
        if si != self.abierta {
            self.abierta = si;
            self.abrio = Instant::now();
            self.esconder = None;
            self.otra_zona();
        }
        self.visible = si;
        self.revisar();
    }
    pub fn fijar_franja(&mut self, cual: usize, si: bool) {
        if si != self.franja[cual] {
            self.franja[cual] = si;
            self.otra_zona();
        }
        if si {
            self.saluda = Instant::now();
        }
        self.revisar();
    }
    /// Aparece o desaparece sin deslizarse: el movimiento lo hace la hora.
    pub fn de_golpe(&mut self) {
        self.lugar = Paso::quieto(self.lugar.meta());
        self.sucio = true;
    }
    pub fn rehacer(&mut self) {
        (self.lienzo, self.detras) = (None, None);
        self.otra_zona();
        self.sucio = true;
    }

    // --- Mouse ---

    fn caja(&self) -> Caja {
        let w = self.ancho.valor(salida);
        Caja { x: -w / 2.0, y: 0.0, w, h: self.forma(0.0).alto() }
    }

    /// Un punto de la pantalla, en px de diseño desde el centro de arriba.
    pub fn adentro(p: POINT, m: &Monitor) -> (f32, f32) {
        ((p.x - (m.zona.left + m.zona.right) / 2) as f32 / m.escala, (p.y - m.zona.top) as f32 / m.escala)
    }

    pub fn que_hay(&self, x: f32, y: f32) -> Option<Toca> {
        self.zonas.iter().rev().find(|(c, _)| c.tiene(x, y)).map(|z| z.1)
    }

    pub fn mirar(&mut self, p: POINT, m: &Monitor) {
        let dentro = p.x >= m.zona.left && p.x < m.zona.right && p.y >= m.zona.top && p.y < m.zona.bottom;
        let (x, y) = Self::adentro(p, m);
        self.raton = (x, y);
        let holgura = (2.0 * m.escala) as i32;
        let borde = dentro && p.y - m.zona.top < holgura.max(1) && x.abs() <= ZONA_W * 0.35;
        let vista = self.a_la_vista();
        self.cerca = borde || (dentro && vista && self.caja().crecida(CERCANIA).tiene(x, y));
        if borde && !vista && !self.apagada {
            self.mostrar(None);
        }
        let sobre = if self.apretado.is_some() { self.apretado } else if vista && dentro { self.que_hay(x + self.medio(m), y) } else { None };
        self.sobrevolar(sobre);
        let ahora = Instant::now();
        if self.cerca || self.apretado.is_some() {
            self.entro = self.a_la_vista();
            self.alejar = None;
        } else if self.entro && self.alejar.is_none() {
            self.alejar = Some(ahora + ms(if self.abierta { 700 } else { 300 }));
        }
        if self.alejar.is_some_and(|t| ahora >= t) {
            self.alejar = None;
            self.entro = false;
            if !self.abierta {
                if !self.franja[TOAST] {
                    self.ocultar();
                }
            } else if self.modo != Modo::Fija {
                if self.en_uso() {
                    self.entro = true;
                    self.alejar = Some(ahora + ms(400));
                } else {
                    self.acciones.push(Accion::Volver);
                }
            }
        }
        if self.esconder.is_some_and(|t| ahora >= t) {
            self.esconder = None;
            if !self.cerca && !self.franja[TOAST] {
                self.ocultar();
            }
        }
        self.a_su_tiempo();
    }

    /// Escribiendo, leyendo una respuesta, o el panel se achicó con el mouse quieto.
    fn en_uso(&self) -> bool {
        let escribiendo = self.datos.foco.is_some_and(|c| !self.datos.campos[&c].texto().is_empty());
        let leyendo = self.datos.pagina == Pagina::Claude && self.datos.respuesta.is_some();
        let quieto = self.ultimo_toque.is_some_and(|(x, y)| (x - self.raton.0).hypot(y - self.raton.1) < 24.0);
        escribiendo || leyendo || quieto
    }

    fn a_su_tiempo(&mut self) {
        if !self.a_la_vista() || self.datos.foco.is_none() {
            return;
        }
        let cursor = self.tecleo.elapsed().as_millis() / CURSOR % 2 == 0;
        if cursor != self.datos.cursor {
            self.datos.cursor = cursor;
            self.sucio = true;
        }
    }

    pub fn sobrevolar(&mut self, t: Option<Toca>) {
        if t == self.sobre {
            return;
        }
        let gira = matches!(t, Some(Toca::Ajustes | Toca::Reiniciar));
        self.giro = Paso::quieto(0.0);
        if gira {
            self.giro.ir(1.0, GIRA, salida);
        }
        let mini = (t == Some(Toca::Mini)) as u8 as f32;
        if self.mini.meta() != mini {
            self.mini.ir(mini, ENTRA, salida);
        }
        self.sobre = t;
        self.sucio = true;
        if let Some(Toca::Proyecto(i)) = t {
            self.datos.elegido = i;
        }
    }

    // --- Dibujar ---

    fn anda(&self) -> bool {
        [&self.lugar, &self.ancho, &self.cabecera, &self.radio, &self.panel, &self.alto, &self.corre, &self.tinte, &self.mini, &self.giro].iter().any(|p| p.anda())
            || self.abre.iter().any(Paso::anda)
            || self.abrio.elapsed() < ms(300)
    }
    /// Lo que se mueve siempre: la mascota, la música, un punto que late.
    fn vive(&self) -> bool {
        let x = &self.datos;
        let musica = x.suena() && ((x.con_musica && !x.trabaja && !self.abierta) || (self.abierta && x.pagina == Pagina::Musica));
        let late = self.abierta && (x.radios.iter().any(|r| r.ocupado) && x.pagina == Pagina::Controles || x.pagina == Pagina::Claude && x.chats.iter().any(|c| c.estado == crate::modelos::charlas::Haciendo::Trabajando));
        musica || late || x.trabaja || self.franja[TOAST]
    }

    /// None: quieta. Si no, cuánto falta para el próximo cuadro.
    pub fn falta(&self) -> Option<Duration> {
        if !self.a_la_vista() && !self.en_pantalla {
            return None;
        }
        if self.sucio || self.anda() || !self.a_la_vista() {
            return Some(Duration::ZERO);
        }
        self.vive().then(|| self.proximo.saturating_duration_since(Instant::now()))
    }

    fn opacidad(&self) -> f32 {
        let t = self.abrio.elapsed().as_secs_f32();
        if self.abierta { salida((t - 0.08) / 0.2) } else { 1.0 - salida(t / 0.2) }
    }

    fn forma(&self, medio: f32) -> Forma {
        let v = |p: &Paso| p.valor(salida);
        let corre = v(&self.corre);
        Forma {
            medio, w: v(&self.ancho), cabecera: v(&self.cabecera), abierta: self.abierta, panel: v(&self.panel), alto_pagina: v(&self.alto),
            toast: v(&self.abre[TOAST]), anotar: v(&self.abre[ANOTAR]), solicitud: v(&self.abre[SOLICITUD]), recordatorio: v(&self.abre[RECORDATORIO]),
            opacidad: self.opacidad(), desliza: (self.lado * 40.0 * corre, 1.0 - corre), franjas: self.altos, tinte: v(&self.tinte), radio: v(&self.radio),
            mini: v(&self.mini), t_musica: self.sonado,
        }
    }

    fn medio(&self, m: &Monitor) -> f32 {
        self.lienzo.as_ref().map_or(0.0, |l| l.ancho as f32 / m.escala / 2.0)
    }

    fn paleta(&self, a: &Ajustes) -> Paleta {
        Paleta::nueva(a.ambiente(), self.imagen.is_some(), a.acento())
    }

    fn medir(&mut self, d: &Dibujante, a: &Ajustes, e: f32) {
        let mut p = Pluma::nueva(d, self.paleta(a), None, e);
        self.altos = isla::altos(&mut p, &self.datos);
        let alto = if self.abierta || self.panel.anda() { isla::alto_pagina(&mut p, &self.datos) } else { self.alto.meta() };
        if let Some(lado) = self.pasa.take() {
            self.lado = lado;
            self.corre = Paso::quieto(1.0);
            self.corre.ir(0.0, PASA, salida);
            self.alto.ir(alto, PASA, salida);
        } else if alto != self.alto.meta() {
            self.alto = Paso::quieto(alto);
        }
    }

    pub fn cuadro(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor) {
        if !self.sucio && !self.anda() && self.a_la_vista() && Instant::now() < self.proximo {
            return;
        }
        self.proximo = Instant::now() + SUAVE;
        if !self.a_la_vista() && !self.lugar.anda() {
            self.guardar();
            return;
        }
        if self.pintar(d, a, m) {
            self.poner_en_pantalla(m);
        }
    }

    /// Ya no se ve: se suelta todo lo que ocupa memoria.
    fn guardar(&mut self) {
        let _ = unsafe { ShowWindow(self.ventana, SW_HIDE) };
        self.en_pantalla = false;
        self.sucio = false;
        self.zonas.clear();
        (self.lienzo, self.detras, self.imagen) = (None, None, None);
    }

    fn poner_en_pantalla(&mut self, m: &Monitor) {
        let Some(l) = &self.lienzo else { return };
        let alto = self.forma(0.0).alto();
        let sube = ((1.0 - self.lugar.valor(salida)) * alto * 1.1 * m.escala).round() as i32;
        let h = (((alto + 4.0) * m.escala).ceil() as i32).min(l.alto as i32);
        let x = (m.zona.left + m.zona.right) / 2 - l.ancho as i32 / 2;
        if h - sube > 0 {
            l.mostrar_desde(self.ventana, x, m.zona.top, (0, sube), l.ancho as i32, h - sube);
        }
        if !self.en_pantalla {
            self.en_pantalla = true;
            unsafe {
                let _ = ShowWindow(self.ventana, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(self.ventana, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }

    fn pintar(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor) -> bool {
        let e = m.escala;
        if let Some((c, x, elige)) = self.mide_en.take() {
            self.llevar_cursor(d, c, x, elige);
        }
        if std::mem::take(&mut self.sucio) || self.pasa.is_some() {
            self.medir(d, a, e);
        }
        if self.datos.suena() {
            let desde = self.suena_desde.replace(Instant::now());
            self.sonado += desde.map_or(0.0, |t| t.elapsed().as_secs_f32().min(0.2));
        } else {
            self.suena_desde = None;
        }
        self.datos.ms = crate::servicios::equipo::ms();
        self.datos.giro = self.giro.valor(salida);
        // El lienzo alcanza para lo más grande de este movimiento.
        let ahora = self.forma(0.0);
        let meta = Forma {
            w: self.ancho.meta(), cabecera: self.cabecera.meta(), panel: self.panel.meta(), alto_pagina: self.alto.meta(), toast: self.abre[0].meta(),
            anotar: self.abre[1].meta(), solicitud: self.abre[2].meta(), recordatorio: self.abre[3].meta(), ..ahora
        };
        let grande = (ahora.w.max(meta.w), ahora.alto().max(meta.alto()));
        let par = |v: f32| ((v * e).ceil() as usize + 1) & !1;
        let (w, h) = (par(grande.0 + 2.0 * UNION + 8.0), par(grande.1 + 6.0));
        let sirve = |l: &Lienzo| l.ancho == w && (l.alto == h || (l.alto > h && self.anda()));
        if !self.lienzo.as_ref().is_some_and(sirve) {
            self.lienzo = None;
            self.lienzo = Lienzo::nuevo(w, h).ok();
        }
        if let Some((img, zw, zh)) = &self.imagen {
            let (dw, dh) = (((grande.0 + 2.0 * UNION) * e).ceil() as usize + 4, (grande.1.min(*zh) * e).ceil() as usize + 1);
            if !self.detras.as_ref().is_some_and(|t| t.ancho >= dw && t.alto >= dh && t.alto <= dh * 3) {
                self.detras = Some(vidrio::detras(img, (*zw, *zh), dw, dh, e, a.ambiente(), true));
            }
        }
        let Some(mut lienzo) = self.lienzo.take() else { return false };
        let forma = self.forma(w as f32 / e / 2.0);
        let pixeles = lienzo.pixeles();
        pixeles.fill(0);
        let r = |v: f32| (v * e).round();
        // Al pasarse a los tonos de la música el vidrio queda casi tapado, pero se nota.
        if let Some(t) = &self.detras {
            Colgante { borde: Borde::Arriba, limpia: true, medio: w as f32 / 2.0, w: r(forma.w), h: r(forma.alto()), radio: forma.radio * e, union: UNION * e, escala: e, oscuro: a.oscuro }.pintar(t, pixeles, w);
        }
        let trabaja = Postura::de(Estado::Trabajando, self.nacio.elapsed().as_millis());
        let saluda = Postura::de(if self.datos.toast.contento { Estado::Listo } else { Estado::Permiso }, self.saluda.elapsed().as_millis());
        let paleta = self.paleta(a);
        let mut anotado = None;
        let hecho = d.pintar_encima(&mut lienzo, e, |d| {
            if self.detras.is_none() {
                isla::fondo_liso(d, &forma, crate::vistas::borde::panel(a.ambiente()));
            }
            let mut p = Pluma::nueva(d, paleta, self.sobre, e);
            isla::dibujar(&mut p, &self.datos, &forma, (&trabaja, &saluda));
            anotado = Some((p.zonas, p.listas, p.cuadros));
        });
        self.lienzo = Some(lienzo);
        if let Some(a) = anotado {
            (self.zonas, self.listas, self.cuadros) = a;
        }
        hecho.is_ok()
    }

    fn llevar_cursor(&mut self, d: &Dibujante, cual: Cuadro, x: f32, elige: bool) {
        let Some((c, _, corre)) = self.cuadros.iter().find(|c| c.1 == cual) else { return };
        let (x, campo) = (x - c.x + corre, self.datos.campos.get_mut(&cual).unwrap());
        campo.ir(letra_en(d, cual, campo, x), elige);
    }

    // --- Vidrio ---

    pub fn refrescar(&mut self, a: &Ajustes, m: &Monitor, fuera: &mut [HWND]) {
        if !self.a_la_vista() || Instant::now() < self.leer {
            return;
        }
        let lectura = if a.config.vidrio { self.leer_zona(m, fuera) } else { Lectura::Nada };
        match lectura {
            Lectura::Nueva(img) => {
                self.imagen = Some((img, self.zona.0, self.zona.1));
                self.detras = None;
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
                    (self.imagen, self.detras) = (None, None);
                    self.sucio = true;
                }
            }
        }
        self.leer = Instant::now() + self.espera;
    }

    /// Chica basta una franja; abierta, hasta donde crece.
    fn leer_zona(&mut self, m: &Monitor, fuera: &mut [HWND]) -> Lectura {
        let z = m.zona;
        let ancho = ((ZONA_W * m.escala) as i32).min(z.right - z.left) & !1;
        let alto = (ZONA_H * m.escala / 3.0).ceil() as i32 * 3;
        if !self.lector.as_ref().is_some_and(|l| l.mide(ancho, alto)) {
            self.lector = None;
            self.lector = Lector::nuevo(ancho, alto);
        }
        let Some(l) = &self.lector else { return Lectura::Nada };
        let hasta = self.forma(0.0).alto().max(self.cabecera.meta() + self.panel.meta() * self.alto.meta() + (0..4).map(|i| self.abre[i].meta() * self.altos[i]).sum::<f32>());
        let tramos = ((hasta * m.escala / alto as f32).ceil() as i32).clamp(1, (z.bottom - z.top) / alto);
        self.zona = (ancho as f32 / m.escala, (alto * tramos) as f32 / m.escala);
        l.leer_tramos((z.left + z.right - ancho) / 2, z.top, tramos, fuera, &mut self.huella)
    }

    /// Lo que hay detrás, si está a la vista, y dónde.
    pub fn detras(&self, m: &Monitor) -> Option<(&Imagen, i32, i32)> {
        let (img, w, _) = self.imagen.as_ref().filter(|_| self.en_pantalla)?;
        Some((img, (m.zona.left + m.zona.right - (w * m.escala).round() as i32) / 2, m.zona.top))
    }

    pub fn otra_zona(&mut self) {
        self.leer = Instant::now();
        self.huella = None;
        self.espera = RAPIDO;
    }

    /// Todo en su lugar, sin esperar el movimiento, y dibujado: (ancho, píxeles).
    #[cfg(feature = "pruebas")]
    pub fn foto(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor, img: Option<(Imagen, f32, f32)>) -> (usize, Vec<u32>) {
        self.imagen = img;
        self.revisar();
        self.medir(d, a, m.escala);
        for p in [&mut self.lugar, &mut self.ancho, &mut self.cabecera, &mut self.radio, &mut self.panel, &mut self.alto, &mut self.corre, &mut self.tinte].into_iter().chain(&mut self.abre) {
            *p = Paso::quieto(p.meta());
        }
        self.abrio = Instant::now() - ms(1000);
        self.pintar(d, a, m);
        let l = self.lienzo.as_mut().unwrap();
        (l.ancho, l.pixeles().to_vec())
    }
}
