//! La barra de abajo: una píldora que flota, a la vista siempre o al tocar el borde.
//! Aquí está cómo se ve y se mueve; qué hace cada clic está en barra_toques.rs.
use super::barra_toques::{Accion, Flotante, Menu};
use super::pieza::Monitor;
use crate::modelos::catalogo::{EnInicio, Ficha, Origen, llano};
use crate::modelos::config::Modo;
use crate::modelos::curva::{Paso, salida};
use crate::modelos::dock::App;
use crate::modelos::limite::Limite;
use crate::modelos::medidas::Caja;
use crate::modelos::plano::*;
use crate::servicios::ajustes::Ajustes;
use crate::servicios::equipo::{self, ENERGIA, Energia};
use crate::servicios::imagenes::Icono;
use crate::servicios::pantalla::{Imagen, Lector, Lectura};
use crate::vistas::barra::{self, Cara, Dibujo, Hora, Pildora};
use crate::vistas::flotante::{self, Medido, Vista};
use crate::vistas::inicio;
use crate::vistas::lienzo::{Dibujante, Lienzo};
use crate::vistas::mascota::{self, Estado, Postura};
use crate::vistas::paleta::Paleta;
use crate::vistas::panel_agentes::aro_en;
use crate::vistas::vidrio::{self, Detras};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
use windows::Win32::UI::WindowsAndMessaging::*;

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}
const ENTRA: Duration = ms(200);
const SALE: Duration = ms(340);
const ABRE: Duration = ms(320); // la hora y el límite se hacen lugar
const CRECE: Duration = ms(180);
const APARECE: Duration = ms(250);
const REBOTE: Duration = ms(1800);
const SALTO: Duration = ms(1500); // la mascota confirma el toque
const NOMBRE_TRAS: Duration = ms(350);
const NOMBRE_ENTRA: Duration = ms(150);
const PAUSA: Duration = ms(300);
const FLOTA_ENTRA: Duration = ms(200);
const CURSOR: u128 = 530;
const RAPIDO: Duration = ms(160);
const LENTO: Duration = ms(1100);
const CERCANIA: f32 = 18.0;
const A_LA_VISTA: Duration = ms(2900); // la hora llegó: deja ver dónde quedó
const MARGEN: f32 = 80.0; // a los lados, para los nombres
const ARRIBA: f32 = 50.0;

/// Movimiento del ícono de una app.
struct Movido {
    crece: Paso,
    sube: Paso,
    nacio: Instant,
}

/// Lo que se redibuja solo, sin tocar el resto de la barra.
#[derive(Clone, Copy)]
enum Movil {
    Mascota,
    Aro,
}

pub struct Arrastre {
    pub id: String,
    pub desde: f32,
    pub anda: bool,
}

pub struct Barra {
    pub ventana: HWND,
    pub apps: Vec<App>,
    pub acciones: Vec<Accion>,
    pub modo: Modo,
    pub menu: Option<Menu>,
    pub flotante: Option<Flotante>,
    pub sobre: Option<Parte>,
    pub apretado: Option<Parte>,
    pub arrastre: Option<Arrastre>,
    pub paginas: Vec<Ficha>,
    pub todas: Vec<EnInicio>,
    pub plano: Option<Plano>,
    pub plano_menu: Option<PlanoMenu>,
    pub flota: Option<Medido>,
    pub sucio: bool,
    pub ancho_fijar: f32,
    iconos: HashMap<String, Option<Dibujo>>,
    movidos: HashMap<String, Movido>,
    rebota: Option<(String, Instant)>,
    sobre_desde: Instant,
    flota_desde: Instant,
    /// No se usa: ni el borde la trae.
    apagada: bool,
    visible: bool,
    en_pantalla: bool,
    entro: bool,
    cerca: bool,
    esconder: Option<Instant>,
    lugar: Paso,
    abre_hora: Paso,
    abre_limite: Paso,
    abre_agentes: Paso,
    pub abre_menu: Paso,
    alto_menu: f32,
    hora: Hora,
    limite: Option<Limite>,
    agentes: (usize, usize),
    /// La hora anda de viaje.
    pub sin_hora: bool,
    completa: bool,
    /// Con Windows + Tab abierto se queda a la vista, encima.
    panorama: bool,
    tapada: bool,
    salta: Option<Instant>,
    nacio: Instant,
    postura: Postura,
    persona: String,
    lienzo: Option<Lienzo>,
    bajo_mascota: Vec<u32>,
    /// Por dónde va el aro de los agentes, y lo que hay debajo.
    vuelta: u128,
    bajo_aro: Vec<u32>,
    lector: Option<Lector>,
    imagen: Option<(Imagen, f32, f32)>, // y el ancho y alto de la zona
    detras: Option<Detras>,
    zona: (f32, f32), // ancho y alto de lo que se lee
    huella: Option<u64>,
    leer: Instant,
    espera: Duration,
    fallos: u32,
    escala: f32,
    ancho: f32, // del lienzo, en px de diseño
}

impl Barra {
    pub fn nueva(ventana: HWND) -> Barra {
        let ahora = Instant::now();
        Barra {
            ventana, apps: vec![], acciones: vec![], modo: Modo::Fija, menu: None, flotante: None, sobre: None, apretado: None, arrastre: None,
            paginas: vec![], todas: vec![], plano: None, plano_menu: None, flota: None, sucio: true, ancho_fijar: 46.0,
            iconos: HashMap::new(), movidos: HashMap::new(), rebota: None, sobre_desde: ahora, flota_desde: ahora,
            apagada: true, visible: false, en_pantalla: false, entro: false, cerca: false, esconder: None, lugar: Paso::quieto(0.0),
            abre_hora: Paso::quieto(0.0), abre_limite: Paso::quieto(0.0), abre_agentes: Paso::quieto(0.0), abre_menu: Paso::quieto(0.0), alto_menu: 0.0,
            hora: Hora::default(), limite: None, agentes: (0, 0), sin_hora: false, completa: false, panorama: false, tapada: false, salta: None, nacio: ahora,
            postura: Postura::de(Estado::Paseando, 0), persona: equipo::persona(), lienzo: None, bajo_mascota: vec![], vuelta: 0, bajo_aro: vec![],
            lector: None, imagen: None, detras: None, zona: (1.0, 1.0), huella: None, leer: ahora, espera: RAPIDO, fallos: 0, escala: 1.0, ancho: 0.0,
        }
    }

    pub fn a_la_vista(&self) -> bool {
        self.visible
    }

    // --- Lo que llega de afuera ---

    pub fn poner_apps(&mut self, nuevas: Vec<App>) {
        if self.arrastre.as_ref().is_some_and(|a| a.anda) {
            return;
        }
        let cara = |l: &[App]| l.iter().map(|a| (a.ficha.clone(), a.fijada, a.activa, a.ventanas.len().min(2))).collect::<Vec<_>>();
        if cara(&nuevas) != cara(&self.apps) {
            self.sucio = true;
            let primera = self.apps.is_empty();
            for a in &nuevas {
                let id = &a.ficha.id;
                if !self.iconos.contains_key(id) {
                    self.iconos.insert(id.clone(), None);
                    self.acciones.push(Accion::Icono(a.ficha.clone()));
                }
                // Una app suelta aparece creciendo.
                let hace = if primera || a.fijada { APARECE } else { Duration::ZERO };
                let nacio = Instant::now().checked_sub(hace).unwrap_or_else(Instant::now);
                self.movidos.entry(id.clone()).or_insert_with(|| Movido { crece: Paso::quieto(1.0), sube: Paso::quieto(0.0), nacio });
            }
            self.movidos.retain(|id, _| nuevas.iter().any(|a| a.ficha.id == *id));
        }
        self.apps = nuevas;
    }

    pub fn poner_icono(&mut self, d: &Dibujante, id: String, i: Option<Icono>) {
        if let Some(i) = i {
            let dibujo = d.foto(&i).map(|foto| Dibujo { foto, placa: i.placa, web: id.starts_with("web:") });
            self.iconos.insert(id, dibujo);
            self.sucio = true;
        }
    }

    pub fn icono(&self, id: &str) -> Option<&Dibujo> {
        self.iconos.get(id).and_then(Option::as_ref)
    }
    /// Se pidió y todavía no llega.
    pub fn espera_icono(&self, id: &str) -> bool {
        matches!(self.iconos.get(id), Some(None))
    }
    /// El ícono de cualquier app. Si nunca se leyó, lo pide.
    pub fn icono_de(&mut self, f: &Ficha) -> Option<Dibujo> {
        if !self.iconos.contains_key(&f.id) {
            self.iconos.insert(f.id.clone(), None);
            self.acciones.push(Accion::Icono(f.clone()));
        }
        self.icono(&f.id).cloned()
    }

    pub fn poner_hora(&mut self, h: Hora) {
        if h != self.hora {
            self.hora = h;
            self.sucio = true;
        }
    }

    pub fn hora(&self) -> &Hora {
        &self.hora
    }

    pub fn poner_limite(&mut self, l: Option<Limite>) {
        let meta = l.is_some() as u8 as f32;
        if meta != self.abre_limite.meta() {
            self.abre_limite.ir(meta, if self.en_pantalla { ABRE } else { Duration::ZERO }, salida);
            if l.is_none() && matches!(self.flotante, Some(Flotante::Limite)) {
                self.cerrar_flotante();
            }
        }
        if l.is_some() && l != self.limite {
            self.limite = l; // al irse, se achica mostrando lo último
        }
        self.sucio = true;
    }

    /// Cuántos agentes trabajan y cuántos esperan a la persona.
    pub fn poner_agentes(&mut self, n: (usize, usize)) {
        let meta = (n != (0, 0)) as u8 as f32;
        if meta != self.abre_agentes.meta() {
            self.abre_agentes.ir(meta, if self.en_pantalla { ABRE } else { Duration::ZERO }, salida);
            self.sucio = true;
        }
        if n != (0, 0) && n != self.agentes {
            self.agentes = n; // al irse, se achica mostrando lo último
            self.sucio = true;
        }
    }
    /// El aro da ocho pasos por segundo. None: nadie trabaja.
    fn vuelta_ahora(&self) -> u128 {
        if self.agentes.0 > 0 && self.abre_agentes.meta() > 0.0 { self.nacio.elapsed().as_millis() / 125 } else { self.vuelta }
    }

    /// Lo que hay en la pantalla. hora: si le toca a la barra mostrarla.
    pub fn poner_pantalla(&mut self, completa: bool, tapada: bool, hora: bool) {
        (self.completa, self.tapada) = (completa, tapada);
        if hora as u8 as f32 != self.abre_hora.meta() {
            let recien = self.nacio.elapsed() < Duration::from_secs(4);
            self.abre_hora.ir(hora as u8 as f32, if recien { Duration::ZERO } else { ABRE }, salida);
            self.sucio = true;
            if hora && !recien && !completa && !self.visible {
                self.mostrar(Some(A_LA_VISTA));
            }
        }
        self.revisar_visible();
    }

    pub fn poner_modo(&mut self, m: Modo) {
        if m != self.modo {
            self.modo = m;
            self.sucio = true;
            self.revisar_visible();
        }
    }

    pub fn saltar(&mut self) {
        self.salta = Some(Instant::now());
    }

    pub fn rebotar(&mut self, id: String) {
        self.rebota = Some((id, Instant::now()));
    }

    /// Cambió el tema, el color o la pantalla.
    pub fn rehacer(&mut self) {
        (self.lienzo, self.detras, self.huella) = (None, None, None);
        self.leer = Instant::now();
        self.sucio = true;
    }

    // --- Se ve o no se ve ---

    fn se_queda(&self) -> bool {
        !self.apagada && (self.panorama || self.modo != Modo::Oculta && !self.completa && (self.modo == Modo::Fija || !self.tapada))
    }
    pub fn con_panorama(&mut self, si: bool) {
        self.panorama = si;
        self.revisar_visible();
        self.subir();
        self.otra_zona(); // lo que hay detrás cambió entero
    }
    /// Encima de todo, sin quitarle el teclado a nadie.
    pub fn subir(&self) {
        if self.en_pantalla {
            let _ = unsafe { SetWindowPos(self.ventana, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
        }
    }
    fn en_uso(&self) -> bool {
        self.menu.is_some() || self.flotante.is_some() || self.arrastre.is_some()
    }

    fn revisar_visible(&mut self) {
        if self.se_queda() {
            self.mostrar(None);
        } else if self.visible && self.esconder.is_none() && !self.cerca {
            self.ocultar();
        }
    }

    pub fn apagar(&mut self, si: bool) {
        if si == self.apagada {
            return;
        }
        self.apagada = si;
        if si {
            self.sale();
            (self.arrastre, self.cerca) = (None, false);
            self.cerrar_flotante();
            self.ocultar();
        } else {
            self.revisar_visible();
        }
    }

    pub fn mostrar(&mut self, un_rato: Option<Duration>) {
        if self.apagada {
            return;
        }
        self.esconder = un_rato.map(|r| Instant::now() + r);
        if !self.visible {
            self.visible = true;
            self.lugar.ir(1.0, ENTRA, salida);
            self.huella = None;
            self.leer = Instant::now();
            self.sucio = true;
            self.acciones.push(Accion::Actualizar);
        }
    }

    pub fn ocultar(&mut self) {
        self.esconder = None;
        if self.en_uso() || self.se_queda() || !self.visible {
            return;
        }
        self.entro = false;
        self.visible = false;
        self.sobrevolar(None);
        self.lugar.ir(0.0, SALE, salida);
    }

    /// Un punto de la pantalla, en px de diseño dentro del lienzo.
    fn adentro(&self, p: POINT, m: &Monitor, piso: i32) -> (f32, f32) {
        let (w, h) = self.lienzo.as_ref().map_or((0, 0), |l| (l.ancho as i32, l.alto as i32));
        let medio = (m.zona.left + m.zona.right) / 2;
        ((p.x - medio + w / 2) as f32 / m.escala, (p.y - piso + h) as f32 / m.escala)
    }

    pub fn parte_en(&self, x: f32, y: f32) -> Option<Parte> {
        if let Some(f) = self.flota.as_ref().filter(|_| self.flotante.is_some()).and_then(|f| f.en(x, y)) {
            return Some(f);
        }
        let del_menu = self.plano_menu.as_ref().filter(|_| self.menu.is_some()).and_then(|m| m.en(x, y, self.ancho_fijar));
        del_menu.or_else(|| self.plano.as_ref()?.en(x, y))
    }

    /// Mira dónde está el mouse.
    pub fn mirar(&mut self, p: POINT, m: &Monitor, piso: i32) {
        let dentro = p.y < piso && p.y >= m.zona.top && p.x >= m.zona.left && p.x < m.zona.right;
        let medio = (m.zona.left + m.zona.right) / 2;
        // Sobre la barra de Windows el cursor no choca con el borde: se da más margen.
        let holgura = if piso >= m.zona.bottom { 1 } else { 8 };
        let borde = dentro && piso - 1 - p.y <= holgura && ((p.x - medio) as f32).abs() <= ZONA_ANCHO * m.escala / 4.0;
        let (x, y) = self.adentro(p, m, piso);
        let toca = |c: Option<Caja>| c.is_some_and(|c| c.crecida(CERCANIA).tiene(x, y));
        self.cerca = borde || (dentro && self.visible && (toca(self.plano.as_ref().map(|p| p.panel)) || toca(self.flota.as_ref().filter(|_| self.flotante.is_some()).map(|f| f.caja))));
        if borde && !self.visible {
            self.mostrar(None);
        }
        let parte = if self.visible && dentro { self.parte_en(x, y) } else { None };
        if !self.arrastre.as_ref().is_some_and(|a| a.anda) {
            self.sobrevolar(parte);
        }
        // Tocar en otra parte cierra lo que flota.
        if self.flotante.is_some() && self.menu.is_none() && parte.is_none() && [VK_LBUTTON, VK_RBUTTON].iter().any(|b| unsafe { GetAsyncKeyState(b.0 as i32) } < 0) {
            self.cerrar_flotante();
        }
        if self.cerca {
            self.entro = self.visible;
            self.esconder = None;
        } else if self.entro && self.esconder.is_none() && self.visible && !self.se_queda() {
            self.esconder = Some(Instant::now() + PAUSA);
        }
        if self.esconder.is_some_and(|t| Instant::now() >= t) {
            self.ocultar();
        }
        self.a_su_tiempo();
    }

    /// Lo que cambia solo con el paso del tiempo.
    fn a_su_tiempo(&mut self) {
        if !self.visible {
            return;
        }
        let t = self.sobre_desde.elapsed();
        if self.nombre_de(self.sobre).is_some() && t >= NOMBRE_TRAS && t < NOMBRE_TRAS + NOMBRE_ENTRA + ms(60) {
            self.sucio = true;
        }
        if self.salta.is_some_and(|s| s.elapsed() > SALTO) {
            self.salta = None;
        }
        if let Some(m) = &mut self.menu {
            let cursor = m.tecleo.elapsed().as_millis() / CURSOR % 2 == 0;
            if m.foco && cursor != m.cursor {
                self.sucio = true;
            }
            m.cursor = cursor;
            if m.aviso.as_ref().is_some_and(|a| a.2.elapsed() > ms(1500)) {
                m.aviso = None;
                self.sucio = true;
            }
        }
    }

    pub fn sobrevolar(&mut self, parte: Option<Parte>) {
        if parte == self.sobre {
            return;
        }
        self.sobre = parte;
        self.sobre_desde = Instant::now();
        self.sucio = true;
        self.acomodar_iconos();
    }

    /// El ícono crece bajo el mouse y arrastra un poco a sus vecinos.
    pub fn acomodar_iconos(&mut self) {
        let grupo = |i: usize| self.apps.get(i).map(|a| a.fijada);
        let moviendo = self.arrastre.as_ref().filter(|a| a.anda).map(|a| a.id.clone());
        for (i, a) in self.apps.iter().enumerate() {
            let Some(v) = self.movidos.get_mut(&a.ficha.id) else { continue };
            let (crece, sube) = match (&moviendo, self.sobre) {
                (Some(id), _) if *id == a.ficha.id => (1.2, 8.0),
                (Some(_), _) => (1.0, 0.0),
                (None, Some(Parte::App(j))) if j == i => (1.32, 3.0),
                (None, Some(Parte::App(j))) if j.abs_diff(i) == 1 && grupo(i) == grupo(j) => (1.12, 1.0),
                _ => (1.0, 0.0),
            };
            if v.crece.meta() != crece || v.sube.meta() != sube {
                v.crece.ir(crece, CRECE, salida);
                v.sube.ir(sube, CRECE, salida);
            }
        }
    }

    pub fn abrir_flotante(&mut self, f: Flotante) {
        self.flotante = Some(f);
        self.flota_desde = Instant::now();
        self.sucio = true;
    }
    pub fn cerrar_flotante(&mut self) {
        if self.flotante.take().is_some() {
            self.sucio = true;
        }
    }

    // --- Dibujar ---

    fn anda_adentro(&self) -> bool {
        self.abre_hora.anda() || self.abre_limite.anda() || self.abre_agentes.anda() || self.abre_menu.anda()
            || self.movidos.values().any(|m| m.crece.anda() || m.nacio.elapsed() < APARECE)
            || self.rebota.as_ref().is_some_and(|r| r.1.elapsed() < REBOTE)
            || (self.sobre == Some(Parte::Inicio) && self.sobre_desde.elapsed() < ms(1000))
            || (self.flotante.is_some() && self.flota_desde.elapsed() < FLOTA_ENTRA)
    }

    fn estado_mascota(&self) -> (Estado, Instant) {
        match self.salta {
            Some(t) => (Estado::Listo, t),
            None if self.modo == Modo::Oculta => (Estado::Durmiendo, self.nacio),
            None => (Estado::Paseando, self.nacio),
        }
    }
    fn postura_ahora(&self) -> Postura {
        let (e, desde) = self.estado_mascota();
        Postura::de(e, desde.elapsed().as_millis())
    }

    pub fn se_mueve(&self) -> bool {
        if !self.visible && !self.en_pantalla {
            return false;
        }
        self.sucio || self.lugar.anda() || !self.visible || self.anda_adentro() || self.postura != self.postura_ahora() || self.vuelta != self.vuelta_ahora()
    }

    pub fn nombre_de(&self, p: Option<Parte>) -> Option<String> {
        if self.en_uso() {
            return None;
        }
        Some(match p? {
            Parte::Inicio => "Inicio".into(),
            Parte::Buscar => "Buscar".into(),
            Parte::Mascota if self.modo == Modo::Oculta => "Dejar siempre visible".into(),
            Parte::Mascota => "Esconder al salir".into(),
            Parte::Agentes => "Agentes".into(),
            Parte::App(i) => self.apps.get(i)?.ficha.nombre.clone(),
            _ => return None,
        })
    }

    pub fn cuantas_fijadas(&self) -> usize {
        self.apps.iter().filter(|a| a.fijada).count()
    }

    /// Con muchas apps, el límite muestra solo la flor y la sesión.
    fn corto(&self, m: &Monitor) -> bool {
        self.apps.len() as f32 * 50.0 + 560.0 + 110.0 * self.abre_agentes.meta() > TOPE.min((m.zona.right - m.zona.left) as f32 / m.escala)
    }

    /// Las medidas de ahora, y las de cuando todo termine de moverse.
    fn medidas(&mut self, d: &Dibujante, m: &Monitor) -> (Medidas, Medidas) {
        let fijadas = self.cuantas_fijadas();
        if let Some(menu) = &self.menu {
            self.alto_menu = alto_menu(fijadas, menu.filas.len(), menu.buscando());
        }
        let corto = self.corto(m);
        let hora = barra::ancho_reloj(d, &self.hora);
        let limite = self.limite.as_ref().map_or(0.0, |l| barra::ancho_limite(d, l, corto));
        let agentes = barra::ancho_agentes(d, self.agentes);
        let base = Medidas { fijadas, sueltas: self.apps.len() - fijadas, ..Default::default() };
        let abierto = self.abre_menu.valor(salida);
        let con = |h: f32, l: f32, g: f32, menu: f32| Medidas { reloj: (hora, h), limite: (limite, l), agentes: (agentes, g), menu_ancho: MENU_W, menu_alto: self.alto_menu * menu, ..base };
        let mut ahora = con(self.abre_hora.valor(salida), self.abre_limite.valor(salida), self.abre_agentes.valor(salida), abierto);
        let mut despues = con(self.abre_hora.meta().max(ahora.reloj.1), self.abre_limite.meta().max(ahora.limite.1), self.abre_agentes.meta().max(ahora.agentes.1), self.abre_menu.meta().max(abierto));
        // El ancho del menú también va de a poco, desde el de la barra.
        let cerrada = Plano::nuevo(&Medidas { menu_ancho: 0.0, ..ahora }, 0.0, 0.0).panel.w;
        ahora.menu_ancho = cerrada + (MENU_W - cerrada).max(0.0) * abierto;
        if despues.menu_alto == 0.0 {
            despues.menu_ancho = 0.0;
        }
        (ahora, despues)
    }

    /// Dónde queda la hora cuando la barra termine de subir y de hacerle lugar: x desde el
    /// centro de la pantalla, y desde el piso.
    pub fn lugar_hora(&mut self, d: &Dibujante, m: &Monitor) -> Caja {
        let (_, mut despues) = self.medidas(d, m);
        despues.reloj.1 = 1.0;
        Plano::nuevo(&despues, 0.0, 0.0).reloj
    }

    pub fn piso(m: &Monitor, a: &Ajustes) -> i32 {
        if a.config.sin_barra_windows { m.zona.bottom } else { m.trabajo.bottom }
    }

    /// Lee lo que hay detrás, si ya toca.
    pub fn refrescar(&mut self, a: &Ajustes, m: &Monitor, fuera: &mut [HWND]) {
        if !self.visible || Instant::now() < self.leer {
            return;
        }
        let lectura = if a.config.vidrio { self.leer_zona(m, Barra::piso(m, a), fuera) } else { Lectura::Nada };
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

    /// Cerrada basta la franja de la píldora; con el menú, hasta donde crece.
    fn leer_zona(&mut self, m: &Monitor, piso: i32, fuera: &mut [HWND]) -> Lectura {
        let z = m.zona;
        let ancho = ((ZONA_ANCHO * m.escala) as i32).min(z.right - z.left) & !1;
        // Múltiplo de 3, que es lo que se achica: así los tramos calzan.
        let alto = (ZONA_ALTO * m.escala / 3.0).ceil() as i32 * 3;
        if !self.lector.as_ref().is_some_and(|l| l.mide(ancho, alto)) {
            self.lector = None;
            self.lector = Lector::nuevo(ancho, alto);
        }
        let Some(l) = &self.lector else { return Lectura::Nada };
        let tramos = if self.menu.is_some() {
            let falta = ((self.alto_menu + BARRA_H + FLOTA) * m.escala).ceil() as i32;
            (falta / alto + 1).min((piso - z.top) / alto).max(1)
        } else {
            1
        };
        self.zona = (ancho as f32 / m.escala, (alto * tramos) as f32 / m.escala);
        l.leer_tramos((z.left + z.right - ancho) / 2, piso - alto * tramos, tramos, fuera, &mut self.huella)
    }

    /// El menú se abrió o se cerró: hay que leer otra zona, ahora.
    pub fn otra_zona(&mut self) {
        self.leer = Instant::now();
        self.huella = None;
        self.espera = RAPIDO;
    }

    /// Un cuadro de la animación.
    pub fn cuadro(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor) {
        let anda = self.anda_adentro();
        if self.sucio || anda || self.lienzo.is_none() {
            self.sucio = anda; // al terminar, un último cuadro con todo en su lugar
            if !self.pintar(d, a, m) {
                return;
            }
        } else {
            if self.postura != self.postura_ahora() {
                self.pintar_mascota(d, a);
            }
            if self.vuelta != self.vuelta_ahora() {
                self.pintar_aro(d, a);
            }
        }
        self.poner_en_pantalla(m, Barra::piso(m, a));
    }

    fn poner_en_pantalla(&mut self, m: &Monitor, piso: i32) {
        let (Some(l), Some(p)) = (&self.lienzo, &self.plano) else { return };
        let (w, h) = (l.ancho as i32, l.alto as i32);
        // Esconderse es bajar su propio alto y 16 px más.
        let corrido = ((1.0 - self.lugar.valor(salida)) * (p.panel.h + 16.0) * m.escala).round() as i32;
        if !self.visible && !self.lugar.anda() {
            self.en_pantalla = false;
            let _ = unsafe { ShowWindow(self.ventana, SW_HIDE) };
            (self.lienzo, self.detras, self.imagen) = (None, None, None); // nada que guardar escondida
            return;
        }
        l.mostrar_parte(self.ventana, (m.zona.left + m.zona.right) / 2 - w / 2, piso - h + corrido, 0, w, (h - corrido).max(1));
        if !self.en_pantalla {
            self.en_pantalla = true;
            unsafe {
                let _ = ShowWindow(self.ventana, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(self.ventana, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }

    fn paleta(&self, a: &Ajustes) -> Paleta {
        Paleta::nueva(a.ambiente(), self.imagen.is_some(), a.acento())
    }

    /// Dibuja todo de nuevo. false: no se pudo.
    fn pintar(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor) -> bool {
        let e = m.escala;
        self.escala = e;
        let (ahora, despues) = self.medidas(d, m);
        let grande = Plano::nuevo(&despues, 0.0, 0.0).panel;
        // Lo que flota se mide primero, para saber cuánto alto hace falta.
        let minutos = equipo::ahora();
        let nombres = ENERGIA.map(|e| e.1);
        let fuera_h = match &self.flotante {
            Some(f @ (Flotante::App { .. } | Flotante::Limite)) => vista(f, self.limite.as_ref(), minutos, &nombres).map_or(0.0, |v| flotante::medir(d, &v, 0.0, (0.0, 0.0), 0.0).caja.h) + 14.0,
            _ => 0.0,
        };
        let par = |v: f32| ((v * e).ceil() as usize + 1) & !1;
        let (w, h) = (par(grande.w + 2.0 * MARGEN), par(grande.h + FLOTA + fuera_h.max(ARRIBA)));
        if !self.lienzo.as_ref().is_some_and(|l| (l.ancho, l.alto) == (w, h)) {
            self.lienzo = None;
            self.lienzo = Lienzo::nuevo(w, h).ok();
        }
        let (dw, dh) = (w as f32 / e, h as f32 / e);
        self.ancho = dw;
        let plano = Plano::nuevo(&ahora, dw, dh);
        let paleta = self.paleta(a);
        // El vidrio, para lo más grande que va a ser la píldora.
        if let Some((img, zw, zh)) = &self.imagen {
            let (dbw, dbh) = ((grande.w * e).ceil() as usize + 2, (grande.h.min(zh - FLOTA) * e).ceil() as usize + 1);
            if !self.detras.as_ref().is_some_and(|t| t.ancho >= dbw && t.alto >= dbh && t.alto <= dbh * 3) {
                self.detras = Some(vidrio::detras(img, (*zw, *zh), dbw, dbh, e, a.ambiente(), false));
            }
        }
        let Some(mut lienzo) = self.lienzo.take() else { return false };
        let pixeles = lienzo.pixeles();
        pixeles.fill(0);
        let r = |v: f32| (v * e).round();
        let p = &plano.panel;
        if let Some(t) = &self.detras {
            let (x, y) = (r(p.x), r(p.y));
            vidrio::Pildora { x, y, w: r(p.x + p.w) - x, h: r(p.y + p.h) - y, radio: plano.radio * e, escala: e, oscuro: a.oscuro }.pintar(t, pixeles, w);
        }

        let caras: Vec<Cara> = self.apps.iter().map(|app| self.cara(app)).collect();
        let sobre = self.sobre;
        let abierto = self.abre_menu.valor(salida);
        let pestaneo = if sobre == Some(Parte::Inicio) { pestaneo(self.sobre_desde.elapsed()) } else { 1.0 };
        let pildora = Pildora {
            plano: &plano, apps: &caras, sobre, apretado: self.apretado, menu: self.menu.is_some(), detalle: matches!(self.flotante, Some(Flotante::Limite)),
            pestaneo, hora: &self.hora, sin_hora: self.sin_hora, limite: self.limite.as_ref(), agentes: self.agentes, corto: self.corto(m),
        };
        let fijadas = self.cuantas_fijadas();
        let vacio = Menu::default();
        let menu = self.menu.as_ref().unwrap_or(&vacio);
        let plano_menu = (abierto > 0.0).then(|| PlanoMenu::nuevo(p, fijadas, menu.filas.len(), menu.buscando(), menu.bajan));
        let con_menu = plano_menu.as_ref().filter(|_| self.menu.is_some()).map(|pm| inicio::Menu {
            plano: pm,
            fijadas: self.apps.iter().filter(|a| a.fijada).map(|a| (self.iconos.get(&a.ficha.id).and_then(Option::as_ref), a.ficha.corto.as_str())).collect(),
            filas: menu.filas.iter().map(|f| (f.nombre.as_str(), !f.es_web())).collect(),
            busqueda: &menu.texto, foco: menu.foco, cursor: menu.cursor, sobre, persona: &self.persona,
            encendido: matches!(self.flotante, Some(Flotante::Energia | Flotante::Confirmar(_))),
            aviso: menu.aviso.as_ref().map(|a| (a.0, a.1)),
        });
        let flota = self.flotante.as_ref().and_then(|f| {
            let v = vista(f, self.limite.as_ref(), minutos, &nombres)?;
            let (centro, entre, piso) = match f {
                Flotante::App { id, .. } => {
                    let i = self.apps.iter().position(|a| a.ficha.id == *id)?;
                    (plano.apps[i].x + plano.apps[i].w / 2.0, (p.x + 9.0, p.x + p.w - 9.0), p.y - 9.0)
                }
                Flotante::Limite => (plano.limite.x + plano.limite.w / 2.0, (p.x + 9.0, p.x + p.w - 9.0), p.y - 9.0),
                _ => {
                    let b = plano_menu.as_ref()?.encendido;
                    (b.x + b.w, (p.x, b.x + b.w), b.y - 6.0)
                }
            };
            let medido = flotante::medir(d, &v, centro, entre, piso);
            Some((v, medido))
        });
        let nombre = self.nombre_de(sobre).zip(sobre.and_then(|s| plano.caja(s)));
        let t = self.sobre_desde.elapsed().saturating_sub(NOMBRE_TRAS).as_secs_f32() / NOMBRE_ENTRA.as_secs_f32();
        let flota_t = salida(self.flota_desde.elapsed().as_secs_f32() / FLOTA_ENTRA.as_secs_f32());
        let hecho = d.pintar_encima(&mut lienzo, e, |d| {
            if self.detras.is_none() {
                paleta.tarjeta(d, p, plano.radio, crate::vistas::borde::panel(a.ambiente()));
            }
            if let Some(menu) = &con_menu {
                let arriba = Caja { x: p.x, y: p.y + 1.0, w: p.w, h: (plano.piso() - p.y - 1.0).max(0.0) };
                // Aparece un poco después que el fondo.
                let opacidad = ((self.abre_menu.avance() * 340.0 - 100.0) / 180.0).clamp(0.0, 1.0);
                d.recortado(&arriba, || d.con_opacidad(opacidad, || inicio::dibujar(d, &paleta, menu, p)));
            }
            barra::dibujar(d, &paleta, &pildora);
            if let Some((v, medido)) = &flota {
                d.con_opacidad(flota_t, || d.transformado(1.0, 0.0, 8.0 * (1.0 - flota_t), || flotante::dibujar(d, &paleta, v, medido, sobre)));
            }
            if let Some((nombre, caja)) = nombre.as_ref().filter(|_| t > 0.0) {
                barra::etiqueta(d, &paleta, nombre, caja, t.min(1.0));
            }
        });
        let medido = flota.map(|f| f.1);
        drop(caras);
        self.lienzo = Some(lienzo);
        (self.flota, self.plano_menu, self.plano) = (medido, plano_menu, Some(plano));
        if hecho.is_err() {
            return false;
        }
        for (c, bajo) in self.moviles() {
            self.guardar_bajo(c, bajo, false);
        }
        self.pintar_mascota(d, a);
        self.pintar_aro(d, a);
        true
    }

    fn cara<'a>(&'a self, app: &'a App) -> Cara<'a> {
        let id = &app.ficha.id;
        let (mut crece, mut sube, mut boton, mut opacidad) = (1.0, 0.0, 1.0, 1.0);
        if let Some(m) = self.movidos.get(id) {
            (crece, sube) = (m.crece.valor(salida), m.sube.valor(salida));
            let t = salida(m.nacio.elapsed().as_secs_f32() / APARECE.as_secs_f32());
            (boton, opacidad) = (0.4 + 0.6 * t, t);
        }
        if matches!(self.apretado, Some(Parte::App(i)) if self.apps.get(i).is_some_and(|a| a.ficha.id == *id)) {
            boton *= 0.92;
        }
        if let Some((_, desde)) = self.rebota.as_ref().filter(|r| r.0 == *id && r.1.elapsed() < REBOTE) {
            let t = (desde.elapsed().as_secs_f32() / 0.6).fract();
            let k = if t < 0.45 { t / 0.45 } else { (1.0 - t) / 0.55 };
            sube += 9.0 * k * k * (3.0 - 2.0 * k);
        }
        Cara {
            dibujo: self.iconos.get(id).and_then(Option::as_ref), inicial: app.ficha.nombre.chars().next().unwrap_or('?'),
            ventanas: app.ventanas.len(), activa: app.activa, crece, sube, boton, opacidad,
        }
    }

    /// Lo que se mueve a cada rato, y dónde se guarda lo que tiene debajo.
    fn moviles(&self) -> Vec<(Caja, Movil)> {
        self.plano.as_ref().map_or(vec![], |p| vec![(p.mascota, Movil::Mascota), (barra::lugar_aro(&p.agentes), Movil::Aro)])
    }

    /// Lo que hay debajo de algo que se mueve: así no hay que dibujar todo de nuevo.
    fn guardar_bajo(&mut self, c: Caja, cual: Movil, devolver: bool) {
        let Some(l) = &mut self.lienzo else { return };
        let bajo = match cual { Movil::Mascota => &mut self.bajo_mascota, Movil::Aro => &mut self.bajo_aro };
        if devolver { l.repone(&c, self.escala, bajo) } else { *bajo = l.recuerda(&c, self.escala) }
    }

    fn pintar_mascota(&mut self, d: &Dibujante, a: &Ajustes) {
        self.postura = self.postura_ahora();
        let paleta = self.paleta(a);
        if let Some(c) = self.plano.as_ref().map(|p| p.mascota) {
            self.guardar_bajo(c, Movil::Mascota, true);
        }
        let (Some(l), Some(p)) = (&mut self.lienzo, &self.plano) else { return };
        let c = Caja { x: p.mascota.x + (p.mascota.w - 32.0) / 2.0, y: p.mascota.y + 6.0, w: 32.0, h: 34.0 };
        let _ = d.pintar_encima(l, self.escala, |d| mascota::dibujar(d, &paleta, &self.postura, &c));
    }

    fn pintar_aro(&mut self, d: &Dibujante, a: &Ajustes) {
        self.vuelta = self.vuelta_ahora();
        let Some(agentes) = self.plano.as_ref().map(|p| p.agentes) else { return };
        if self.agentes.0 == 0 || agentes.w < 1.0 {
            return;
        }
        let c = barra::lugar_aro(&agentes);
        self.guardar_bajo(c, Movil::Aro, true);
        let paleta = self.paleta(a);
        let grados = (self.vuelta % 8) as f32 * 45.0;
        let Some(l) = &mut self.lienzo else { return };
        let _ = d.pintar_encima(l, self.escala, |d| d.recortado(&agentes, || aro_en(d, &c, paleta.suave.con(0.35), paleta.acento, grados)));
    }

    /// Apps y páginas que se ven en el menú, según lo escrito.
    pub fn filtrar(&mut self) {
        let en_barra: Vec<String> = self.apps.iter().filter(|a| a.fijada).map(|a| a.ficha.id.clone()).collect();
        let Some(m) = &mut self.menu else { return };
        let q = llano(m.texto.trim());
        let url = |f: &Ficha| if let Origen::Web { url, .. } = &f.origen { url.clone() } else { String::new() };
        let paginas = self.paginas.iter().filter(|p| if q.is_empty() { !en_barra.contains(&p.id) } else { llano(&(p.nombre.clone() + &url(p))).contains(&q) }).cloned();
        let apps = self.todas.iter().filter(|a| q.is_empty() || llano(&a.nombre).contains(&q)).map(|a| Ficha { nombre: a.nombre.clone(), ..Ficha::de_inicio(&a.app_id, &a.nombre) });
        m.filas = paginas.chain(apps).collect();
        m.bajan = (m.bajan.0, 0.0);
        m.aviso = None;
        self.sucio = true;
    }

    #[cfg(feature = "pruebas")]
    pub fn foto(&mut self, d: &Dibujante, a: &Ajustes, m: &Monitor, img: Option<(Imagen, f32, f32)>) -> (usize, Vec<u32>) {
        (self.imagen, self.detras, self.visible) = (img, None, true);
        self.pintar(d, a, m);
        let l = self.lienzo.as_mut().expect("lienzo");
        (l.ancho, l.pixeles().to_vec())
    }
}

fn vista<'a>(f: &'a Flotante, limite: Option<&'a Limite>, ahora: i64, nombres: &'a [&'a str]) -> Option<Vista<'a>> {
    Some(match f {
        Flotante::App { renglones, .. } => Vista::App(renglones),
        Flotante::Limite => Vista::Limite(limite?, ahora),
        Flotante::Energia => Vista::Energia(nombres),
        Flotante::Confirmar(Energia::Apagar) => Vista::Confirmar("¿Apagar el equipo?", "Apagar"),
        Flotante::Confirmar(_) => Vista::Confirmar("¿Reiniciar el equipo?", "Reiniciar"),
    })
}

/// La marca pestañea dos veces al pasar el mouse.
fn pestaneo(t: Duration) -> f32 {
    let t = (t.as_secs_f32() - 0.1) / 0.9;
    let cierra = |medio: f32| {
        let k = (1.0 - (t - medio).abs() / 0.11).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    };
    1.0 - 0.9 * cierra(0.11).max(cierra(0.55))
}

/// La zona que una ventana tiene que pisar para tapar la píldora.
pub fn zona_barra(m: &Monitor, piso: i32) -> RECT {
    let medio = (m.zona.left + m.zona.right) / 2;
    let (w, h) = ((TAPA.0 * m.escala) as i32, (TAPA.1 * m.escala) as i32);
    RECT { left: medio - w / 2, top: piso - h, right: medio + w / 2, bottom: piso }
}
pub fn zona_isla(m: &Monitor) -> RECT {
    let medio = (m.zona.left + m.zona.right) / 2;
    let (w, h) = ((TAPA_ISLA.0 * m.escala) as i32, (TAPA_ISLA.1 * m.escala) as i32);
    RECT { left: medio - w / 2, top: m.zona.top, right: medio + w / 2, bottom: m.zona.top + h }
}

