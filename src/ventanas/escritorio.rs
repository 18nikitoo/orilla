//! La ventana del menú del escritorio. Es una sola: el menú y el que se abre al lado. Lo que
//! queda entre ellos es transparente y deja pasar los clics.
use super::pieza::Monitor;
use crate::modelos::curva::{Paso, salida};
use crate::modelos::escritorio::*;
use crate::modelos::medidas::Caja;
use crate::servicios::ajustes::Ajustes;
use crate::servicios::pantalla::{Imagen, copiar};
use crate::vistas::escritorio::{RADIO, dibujar};
use crate::vistas::lienzo::{Dibujante, Lienzo};
use crate::vistas::paleta::Paleta;
use crate::vistas::vidrio::{self, Corte, Detras, Pildora};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const ENTRA: Duration = Duration::from_millis(120);
const SALE: Duration = Duration::from_millis(90);
/// Para llegar en diagonal al menú de al lado sin que se cierre.
const PACIENCIA: Duration = Duration::from_millis(220);

/// En cuál de los dos, y qué renglón.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lugar {
    pub al_lado: bool,
    pub i: usize,
}

struct Abierto {
    estado: Estado,
    monitor: Monitor,
    plano: Plano,
    /// Esquina de la ventana en la pantalla y su tamaño, en píxeles.
    marco: (i32, i32, usize, usize),
    items: Vec<Item>,
    sub: Option<Sub>,
    cambia: Option<(Option<Sub>, Instant)>,
    sobre: Option<Lugar>,
    /// Lo que hay detrás, y qué parte del marco es, en px de diseño.
    imagen: Option<(Imagen, Caja)>,
    vidrios: [Option<Detras>; 4], // el del menú y los de al lado
    lienzo: Option<Lienzo>,
}

pub struct Menu {
    pub ventana: HWND,
    /// Dónde se hizo clic.
    pub punto: POINT,
    a: Option<Abierto>,
    visible: bool,
    en_pantalla: bool,
    sucio: bool,
    luz: Paso,
    mouse: POINT,
}

impl Menu {
    pub fn nuevo(ventana: HWND) -> Menu {
        Menu { ventana, punto: POINT::default(), a: None, visible: false, en_pantalla: false, sucio: false, luz: Paso::quieto(0.0), mouse: POINT::default() }
    }
    pub fn visible(&self) -> bool {
        self.visible
    }
    pub fn estado(&self) -> Option<Estado> {
        self.a.as_ref().map(|a| a.estado)
    }

    pub fn abrir(&mut self, p: POINT, estado: Estado, m: Monitor, con_vidrio: bool) {
        self.esconder();
        let e = m.escala;
        let t = m.trabajo;
        let area = Caja { x: t.left as f32 / e, y: t.top as f32 / e, w: (t.right - t.left) as f32 / e, h: (t.bottom - t.top) as f32 / e };
        let plano = plano(p.x as f32 / e, p.y as f32 / e, &area, &estado);
        let marco = ((plano.marco.x * e).floor() as i32, (plano.marco.y * e).floor() as i32, (plano.marco.w * e).ceil() as usize + 1, (plano.marco.h * e).ceil() as usize + 1);
        let mut a = Abierto { estado, monitor: m, plano, marco, items: principal(&estado), sub: None, cambia: None, sobre: None, imagen: None, vidrios: [const { None }; 4], lienzo: Lienzo::nuevo(marco.2, marco.3).ok() };
        if con_vidrio {
            // Se copia una vez, justo antes de aparecer: dura poco.
            let (x, y) = (marco.0.max(m.zona.left), marco.1.max(m.zona.top));
            let (w, h) = ((marco.0 + marco.2 as i32).min(m.zona.right) - x, (marco.1 + marco.3 as i32).min(m.zona.bottom) - y);
            if w > 3 && h > 3 {
                let parte = Caja { x: (x - marco.0) as f32 / e, y: (y - marco.1) as f32 / e, w: w as f32 / e, h: h as f32 / e };
                a.imagen = copiar(x, y, w, h).map(|i| (i, parte));
            }
        }
        (self.a, self.punto, self.mouse) = (Some(a), p, p);
        self.visible = true;
        self.sucio = true;
        self.luz.ir(1.0, ENTRA, salida);
    }

    pub fn cerrar(&mut self) {
        if self.visible {
            self.visible = false;
            self.luz.ir(0.0, SALE, salida);
        }
    }
    /// De una vez: lo que sigue necesita ese lugar de la pantalla libre.
    pub fn esconder(&mut self) {
        if self.en_pantalla {
            let _ = unsafe { ShowWindow(self.ventana, SW_HIDE) };
        }
        (self.visible, self.en_pantalla, self.a, self.luz) = (false, false, None, Paso::quieto(0.0));
    }

    // --- Mouse y teclado ---

    pub fn mirar(&mut self, p: POINT) {
        let Some(a) = self.a.as_mut().filter(|_| self.visible) else { return };
        // Con el mouse quieto manda el teclado.
        if p != self.mouse {
            self.mouse = p;
            let sobre = a.que_hay(p);
            if sobre != a.sobre {
                a.sobre = sobre;
                self.sucio = true;
            }
            if let Some(Lugar { al_lado: false, i }) = sobre {
                let quiere = match a.items[i] { Item::Opcion { que: Que::Abre(s), .. } => Some(s), _ => None };
                if quiere == a.sub {
                    a.cambia = None;
                } else if a.cambia.is_none_or(|c| c.0 != quiere) {
                    a.cambia = Some((quiere, Instant::now() + if a.sub.is_some() { PACIENCIA } else { PACIENCIA / 3 }));
                }
            } else if sobre.is_some() {
                a.cambia = None;
            }
        }
        if let Some((s, _)) = a.cambia.filter(|c| Instant::now() >= c.1) {
            (a.sub, a.cambia) = (s, None);
            self.sucio = true;
        }
    }

    /// Lo que se eligió, si no era abrir otro menú.
    pub fn tocar(&mut self, p: POINT) -> Option<Hace> {
        let a = self.a.as_mut().filter(|_| self.visible)?;
        a.sobre = a.que_hay(p);
        self.sucio = true;
        a.elegir()
    }

    /// None: nada. Some(None): cerrar.
    pub fn tecla(&mut self, k: VIRTUAL_KEY) -> Option<Option<Hace>> {
        let a = self.a.as_mut().filter(|_| self.visible)?;
        self.sucio = true;
        a.cambia = None;
        let adentro = a.sobre.is_some_and(|l| l.al_lado);
        match k {
            VK_ESCAPE if adentro => a.volver(),
            VK_ESCAPE => return Some(None),
            VK_LEFT if adentro => a.volver(),
            VK_UP | VK_DOWN => {
                let l = a.lista(adentro);
                a.sobre = siguiente(&l, a.sobre.map(|s| s.i), if k == VK_DOWN { 1 } else { -1 }).map(|i| Lugar { al_lado: adentro, i });
                if !adentro {
                    a.sub = None;
                }
            }
            VK_RIGHT | VK_RETURN | VK_SPACE => {
                let abre = a.sobre.is_some_and(|l| matches!(a.lista(l.al_lado)[l.i], Item::Opcion { que: Que::Abre(_), .. }));
                if k != VK_RIGHT || abre {
                    let que = a.elegir();
                    if abre {
                        a.sobre = Some(Lugar { al_lado: true, i: 0 });
                    }
                    return que.map(Some);
                }
            }
            _ => {}
        }
        None
    }

    pub fn mano(&self) -> bool {
        self.a.as_ref().is_some_and(|a| a.sobre.is_some())
    }

    // --- Dibujar ---

    pub fn falta(&self) -> Option<Duration> {
        let animando = self.luz.anda() || self.sucio || !self.visible;
        (self.a.is_some() && animando).then_some(Duration::ZERO)
    }

    pub fn cuadro(&mut self, d: &Dibujante, aj: &Ajustes) {
        if !self.visible && !self.luz.anda() {
            return self.esconder();
        }
        let Some(a) = &mut self.a else { return };
        if std::mem::take(&mut self.sucio) && !a.pintar(d, aj) {
            return self.esconder();
        }
        let Some(l) = &a.lienzo else { return };
        l.mostrar_con(self.ventana, a.marco.0, a.marco.1, (self.luz.valor(salida) * 255.0) as u8);
        if !self.en_pantalla {
            self.en_pantalla = true;
            unsafe {
                let _ = ShowWindow(self.ventana, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(self.ventana, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }

    /// Dibujado sobre una imagen de la pantalla: (ancho, píxeles).
    #[cfg(feature = "pruebas")]
    pub fn foto(&mut self, d: &Dibujante, aj: &Ajustes, sub: Option<Sub>, sobre: Option<Lugar>, pantalla: Option<(&[u8], usize)>) -> (i32, i32, usize, Vec<u32>) {
        let a = self.a.as_mut().unwrap();
        (a.sub, a.sobre) = (sub, sobre);
        let e = a.monitor.escala;
        a.imagen = pantalla.map(|(datos, ancho)| {
            let (x, y) = (a.marco.0.max(0), a.marco.1.max(0));
            let (w, h) = ((a.marco.0 + a.marco.2 as i32).min(ancho as i32) - x, (a.marco.1 + a.marco.3 as i32).min((datos.len() / ancho / 4) as i32) - y);
            let parte = Caja { x: (x - a.marco.0) as f32 / e, y: (y - a.marco.1) as f32 / e, w: w as f32 / e, h: h as f32 / e };
            (Imagen::achicada(&datos[(y as usize * ancho + x as usize) * 4..], w as usize, h as usize, ancho * 4), parte)
        });
        a.vidrios = [const { None }; 4];
        a.pintar(d, aj);
        let l = a.lienzo.as_mut().unwrap();
        (a.marco.0, a.marco.1, l.ancho, l.pixeles().to_vec())
    }
}

impl Abierto {
    fn lista(&self, al_lado: bool) -> Vec<Item> {
        match self.sub {
            Some(s) if al_lado => de_sub(s, &self.estado),
            _ => self.items.clone(),
        }
    }
    fn caja_de(&self, s: Sub) -> Caja {
        self.plano.subs[s as usize]
    }

    fn que_hay(&self, p: POINT) -> Option<Lugar> {
        let e = self.monitor.escala;
        let (x, y) = ((p.x - self.marco.0) as f32 / e, (p.y - self.marco.1) as f32 / e);
        let en = |c: &Caja, l: &[Item]| cajas(l, c).iter().zip(l).position(|(o, i)| o.tiene(x, y) && matches!(i, Item::Opcion { apagada: false, .. }));
        if let Some(i) = self.sub.and_then(|s| en(&self.caja_de(s), &self.lista(true))) {
            return Some(Lugar { al_lado: true, i });
        }
        en(&self.plano.principal, &self.items).map(|i| Lugar { al_lado: false, i })
    }

    fn elegir(&mut self) -> Option<Hace> {
        let l = self.sobre?;
        match self.lista(l.al_lado)[l.i] {
            Item::Opcion { que: Que::Hace(h), apagada: false, .. } => Some(h),
            Item::Opcion { que: Que::Abre(s), .. } => {
                (self.sub, self.cambia) = (Some(s), None);
                None
            }
            _ => None,
        }
    }

    /// Cierra el de al lado y queda en el renglón que lo abrió.
    fn volver(&mut self) {
        let s = self.sub.take();
        self.sobre = self.items.iter().position(|i| matches!(i, Item::Opcion { que: Que::Abre(o), .. } if Some(*o) == s)).map(|i| Lugar { al_lado: false, i });
    }

    fn pintar(&mut self, d: &Dibujante, aj: &Ajustes) -> bool {
        let Some(mut lienzo) = self.lienzo.take() else { return false };
        lienzo.pixeles().fill(0);
        let e = self.monitor.escala;
        let mut partes = vec![(0, self.plano.principal, self.items.clone())];
        if let Some(s) = self.sub {
            partes.push((1 + s as usize, self.caja_de(s), self.lista(true)));
        }
        let con_vidrio = self.imagen.is_some();
        if let Some((img, zona)) = &self.imagen {
            for (n, c, _) in &partes {
                let (x, y, w, h) = ((c.x * e).round(), (c.y * e).round(), (c.w * e).round(), (c.h * e).round());
                let v = self.vidrios[*n].get_or_insert_with(|| {
                    let corte = Corte { x: x / e - zona.x, y: y / e - zona.y, ancla: (c.x - zona.x + c.w / 2.0, c.y - zona.y + c.h / 2.0) };
                    vidrio::detras_en(img, (zona.w, zona.h), &corte, w as usize, h as usize, e, aj.ambiente())
                });
                Pildora { x, y, w, h, radio: RADIO * e, escala: e, oscuro: aj.oscuro }.pintar(v, lienzo.pixeles(), self.marco.2);
            }
        }
        let paleta = Paleta::nueva(aj.ambiente(), con_vidrio, aj.acento());
        let hecho = d.pintar_encima(&mut lienzo, e, |d| {
            for (n, c, items) in &partes {
                let sobre = self.sobre.filter(|l| l.al_lado == (*n > 0)).map(|l| l.i);
                dibujar(d, &paleta, c, items, sobre, self.sub.filter(|_| *n == 0));
            }
        });
        self.lienzo = Some(lienzo);
        hecho.is_ok()
    }
}
