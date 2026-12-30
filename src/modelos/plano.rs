//! Dónde queda cada cosa de la barra y del menú de Inicio, en px de diseño.
use super::medidas::Caja;

pub const FLOTA: f32 = 8.0; // separación del borde de abajo
pub const BARRA_H: f32 = 58.0;
pub const BORDE: f32 = 1.0;
pub const TOPE: f32 = 1062.0; // ancho máximo de la píldora
pub const RADIO: f32 = 29.0;
const LADO: f32 = 12.0;
const ENTRE: f32 = 4.0;
const SEP: f32 = 13.0;
const BOTON: f32 = 46.0;
const BOTON_MIN: f32 = 22.0; // con 23 apps y todo lo demás a la vista
pub const LIMITE_H: f32 = 42.0;
pub const MENU_W: f32 = 602.0;
/// Donde importa el mouse, y lo que se lee para el vidrio con el menú abierto.
pub const ZONA_ANCHO: f32 = 1100.0;
pub const ZONA_ALTO: f32 = 84.0;
/// Lo que ocupa la píldora, más o menos: si una ventana pasa por aquí, la tapa.
pub const TAPA: (f32, f32) = (560.0, 66.0);
/// Lo mismo para el menú de arriba.
pub const TAPA_ISLA: (f32, f32) = (300.0, 48.0);

/// Todo lo que se puede tocar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Parte {
    Inicio,
    Buscar,
    App(usize),
    Agentes,
    Reloj,
    Limite,
    Mascota,
    Buscador,
    Fija(usize),
    Fila(usize),
    Fijar(usize),
    Encendido,
    /// Una opción del menú flotante.
    Opcion(usize),
    /// Fondo de la barra, del menú o de lo que flota encima.
    Fondo,
}

#[derive(Clone, Copy, Default)]
pub struct Medidas {
    pub fijadas: usize,
    pub sueltas: usize,
    /// Ancho completo y cuánto está abierto, de 0 a 1.
    pub reloj: (f32, f32),
    pub limite: (f32, f32),
    /// Con su propia raya, que solo está si hay agentes.
    pub agentes: (f32, f32),
    pub menu_ancho: f32,
    pub menu_alto: f32,
}

pub struct Plano {
    pub panel: Caja,
    pub radio: f32,
    pub inicio: Caja,
    pub buscar: Caja,
    pub apps: Vec<Caja>,
    pub seps: Vec<f32>,
    pub agentes: Caja,
    pub reloj: Caja,
    pub limite: Caja,
    pub mascota: Caja,
}

impl Plano {
    /// w y h: el lienzo, con la píldora centrada abajo.
    pub fn nuevo(m: &Medidas, w: f32, h: f32) -> Plano {
        let n = m.fijadas + m.sueltas;
        let (reloj, limite) = (m.reloj.0 * m.reloj.1, m.limite.0 * m.limite.1);
        let grupos = (m.fijadas > 0) as usize + if m.sueltas > 0 { 2 } else { 0 };
        let abre = m.agentes.1;
        let fijo = 2.0 * LADO + reloj + limite + (m.agentes.0 + SEP + 2.0 * ENTRE) * abre + SEP * 2.0 + if m.sueltas > 0 { SEP } else { 0.0 };
        // Entre hijos: Inicio, buscar, raya, grupos, raya, hora, límite y mascota.
        let huecos = ENTRE * (6 + grupos + m.fijadas.saturating_sub(1) + m.sueltas.saturating_sub(1)) as f32;
        let boton = ((TOPE - 2.0 * BORDE - fijo - huecos) / (n + 3) as f32).clamp(BOTON_MIN, BOTON);
        let barra = fijo + huecos + boton * (n + 3) as f32;
        let ancho = barra.max(m.menu_ancho - 2.0 * BORDE) + 2.0 * BORDE;
        let alto = BARRA_H + 2.0 * BORDE + m.menu_alto;
        let panel = Caja { x: (w - ancho) / 2.0, y: h - FLOTA - alto, w: ancho, h: alto };
        let piso = panel.y + panel.h - BORDE - BARRA_H;
        let mut x = (w - barra) / 2.0 + LADO;
        let mut toma_con = |w: f32, h: f32, entre: f32| {
            let c = Caja { x, y: piso + (BARRA_H - h) / 2.0, w, h };
            x += w + entre;
            c
        };
        let mut toma = |w: f32, h: f32| toma_con(w, h, ENTRE);
        let inicio = toma(boton, BOTON);
        let buscar = toma(boton, BOTON);
        let mut seps = vec![toma(SEP, 28.0).x + 6.0];
        let mut apps: Vec<Caja> = (0..m.fijadas).map(|_| toma(boton, BOTON)).collect();
        if m.sueltas > 0 {
            seps.push(toma(SEP, 28.0).x + 6.0);
            apps.extend((0..m.sueltas).map(|_| toma(boton, BOTON)));
        }
        seps.push(toma(SEP, 28.0).x + 6.0);
        let agentes = toma_con(m.agentes.0 * abre, LIMITE_H, ENTRE * abre);
        let raya = toma_con(SEP * abre, 28.0, ENTRE * abre);
        if abre > 0.5 {
            seps.push(raya.x + 6.0 * abre);
        }
        let mut toma = |w: f32, h: f32| toma_con(w, h, ENTRE);
        let reloj = toma(reloj, LIMITE_H);
        let limite = toma(limite, LIMITE_H);
        let mascota = toma(boton, BOTON);
        Plano { panel, radio: RADIO, inicio, buscar, apps, seps, agentes, reloj, limite, mascota }
    }

    pub fn piso(&self) -> f32 {
        self.panel.y + self.panel.h - BORDE - BARRA_H
    }

    pub fn en(&self, x: f32, y: f32) -> Option<Parte> {
        let fijas = [(Parte::Inicio, &self.inicio), (Parte::Buscar, &self.buscar), (Parte::Agentes, &self.agentes), (Parte::Reloj, &self.reloj), (Parte::Limite, &self.limite), (Parte::Mascota, &self.mascota)];
        fijas.into_iter().find(|(_, c)| c.tiene(x, y)).map(|(p, _)| p)
            .or_else(|| self.apps.iter().position(|c| c.tiene(x, y)).map(Parte::App))
            .or_else(|| self.panel.tiene(x, y).then_some(Parte::Fondo))
    }

    pub fn caja(&self, p: Parte) -> Option<Caja> {
        match p {
            Parte::Inicio => Some(self.inicio),
            Parte::Buscar => Some(self.buscar),
            Parte::App(i) => self.apps.get(i).copied(),
            Parte::Agentes => Some(self.agentes),
            Parte::Reloj => Some(self.reloj),
            Parte::Limite => Some(self.limite),
            Parte::Mascota => Some(self.mascota),
            _ => None,
        }
    }
}

// --- Menú de Inicio ---
const AIRE: f32 = 20.0;
const HUECO: f32 = 16.0;
const TITULO: f32 = 17.0;
const FIJA_H: f32 = 78.0;
const FILA_H: f32 = 40.0;
const REJILLA_MAX: f32 = 160.0;
const LISTA_MAX: f32 = 158.0;
const PIE_H: f32 = 55.0;
const BARRITA: f32 = 6.0;
pub const POR_FILA: usize = 7;

pub struct PlanoMenu {
    pub buscador: Caja,
    /// Vacía si se está buscando.
    pub titulo_fijadas: Caja,
    pub rejilla: Caja,
    pub titulo_todas: Caja,
    pub lista: Caja,
    pub raya: f32,
    pub avatar: Caja,
    pub encendido: Caja,
    fijadas: usize,
    filas: usize,
    bajan: (f32, f32),
}

fn alto_rejilla(n: usize) -> f32 {
    let f = n.div_ceil(POR_FILA) as f32;
    (f * (FIJA_H + 4.0) - 4.0).max(0.0)
}
fn alto_lista(n: usize) -> f32 {
    (n.div_ceil(2) as f32 * (FILA_H + 2.0) - 2.0).max(0.0)
}

/// Lo que mide el menú abierto.
pub fn alto_menu(fijadas: usize, filas: usize, buscando: bool) -> f32 {
    let arriba = if buscando { 0.0 } else { TITULO + 8.0 + alto_rejilla(fijadas).min(REJILLA_MAX) + HUECO };
    let lista = if filas == 0 { 8.0 + TITULO + 8.0 } else { alto_lista(filas).min(LISTA_MAX) };
    AIRE + 44.0 + HUECO + arriba + TITULO + 8.0 + lista + HUECO + PIE_H + 6.0
}

/// Hasta dónde se puede deslizar cada parte.
pub fn topes(fijadas: usize, filas: usize) -> (f32, f32) {
    ((alto_rejilla(fijadas) - REJILLA_MAX).max(0.0), (alto_lista(filas) - LISTA_MAX).max(0.0))
}

impl PlanoMenu {
    pub fn nuevo(panel: &Caja, fijadas: usize, filas: usize, buscando: bool, bajan: (f32, f32)) -> PlanoMenu {
        let (x, w) = (panel.x + BORDE + AIRE, panel.w - 2.0 * (BORDE + AIRE));
        let mut y = panel.y + BORDE + AIRE;
        let mut toma = |h: f32, hueco: f32| {
            let c = Caja { x, y, w, h };
            y += h + hueco;
            c
        };
        let buscador = toma(44.0, HUECO);
        let (titulo_fijadas, rejilla) = if buscando { (Caja { h: 0.0, ..buscador }, Caja { h: 0.0, ..buscador }) } else { (toma(TITULO, 8.0), toma(alto_rejilla(fijadas).min(REJILLA_MAX), HUECO)) };
        let titulo_todas = toma(TITULO, 8.0);
        let lista = toma(if filas == 0 { 8.0 + TITULO + 8.0 } else { alto_lista(filas).min(LISTA_MAX) }, HUECO);
        let pie = toma(PIE_H, 0.0);
        PlanoMenu {
            buscador, titulo_fijadas, rejilla, titulo_todas, lista,
            raya: pie.y,
            avatar: Caja { x, y: pie.y + 15.0, w: 32.0, h: 32.0 },
            encendido: Caja { x: x + w - 40.0, y: pie.y + 11.0, w: 40.0, h: 40.0 },
            fijadas, filas, bajan,
        }
    }

    pub fn fija(&self, i: usize) -> Caja {
        let sobra = if alto_rejilla(self.fijadas) > REJILLA_MAX { BARRITA } else { 0.0 };
        let w = (self.rejilla.w - sobra - 4.0 * (POR_FILA - 1) as f32) / POR_FILA as f32;
        Caja { x: self.rejilla.x + (i % POR_FILA) as f32 * (w + 4.0), y: self.rejilla.y + (i / POR_FILA) as f32 * (FIJA_H + 4.0) - self.bajan.0, w, h: FIJA_H }
    }

    pub fn fila(&self, i: usize) -> Caja {
        let sobra = if alto_lista(self.filas) > LISTA_MAX { BARRITA } else { 0.0 };
        let w = (self.lista.w - sobra - 8.0) / 2.0;
        Caja { x: self.lista.x + (i % 2) as f32 * (w + 8.0), y: self.lista.y + (i / 2) as f32 * (FILA_H + 2.0) - self.bajan.1, w, h: FILA_H }
    }

    /// Botón "Fijar" de esa fila.
    pub fn fijar(&self, i: usize, ancho: f32) -> Caja {
        let f = self.fila(i);
        Caja { x: f.x + f.w - 6.0 - ancho, y: f.y + 7.0, w: ancho, h: 26.0 }
    }

    /// Barrita que muestra por dónde va la lista. None: cabe entera.
    pub fn barrita(&self, de: &Caja) -> Option<Caja> {
        let (total, baja) = if de.y == self.lista.y { (alto_lista(self.filas), self.bajan.1) } else { (alto_rejilla(self.fijadas), self.bajan.0) };
        (total > de.h + 0.5 && de.h > 0.0).then(|| {
            let h = (de.h * de.h / total).max(20.0);
            Caja { x: de.x + de.w - BARRITA, y: de.y + (de.h - h) * baja / (total - de.h), w: BARRITA, h }
        })
    }

    pub fn a_la_vista(&self, c: &Caja, en: &Caja) -> bool {
        c.y < en.y + en.h && c.y + c.h > en.y
    }

    pub fn en(&self, x: f32, y: f32, ancho_fijar: f32) -> Option<Parte> {
        if self.buscador.tiene(x, y) {
            return Some(Parte::Buscador);
        }
        if self.encendido.tiene(x, y) {
            return Some(Parte::Encendido);
        }
        if self.rejilla.tiene(x, y) {
            return (0..self.fijadas).find(|i| self.fija(*i).tiene(x, y)).map(Parte::Fija);
        }
        if self.lista.tiene(x, y) {
            let i = (0..self.filas).find(|i| self.fila(*i).tiene(x, y))?;
            return Some(if self.fijar(i, ancho_fijar).tiene(x, y) { Parte::Fijar(i) } else { Parte::Fila(i) });
        }
        None
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn m(fijadas: usize, sueltas: usize) -> Medidas {
        Medidas { fijadas, sueltas, reloj: (156.0, 1.0), limite: (219.0, 1.0), ..Default::default() }
    }

    #[test]
    fn la_pildora_queda_centrada_y_todo_cabe() {
        for (f, s, limite) in [(0, 0, 219.0), (7, 0, 219.0), (7, 3, 219.0), (14, 9, 100.0)] {
            let p = Plano::nuevo(&Medidas { limite: (limite, 1.0), ..m(f, s) }, 1200.0, 200.0);
            assert!((p.panel.x + p.panel.w / 2.0 - 600.0).abs() < 0.01 && p.panel.w <= TOPE + 0.01, "{f} {s} {:?}", p.panel);
            assert_eq!(p.panel.y + p.panel.h, 192.0);
            assert!((p.inicio.x - p.panel.x - 13.0).abs() < 0.01 && (p.panel.x + p.panel.w - p.mascota.x - p.mascota.w - 13.0).abs() < 0.01);
            assert_eq!(p.apps.len(), f + s);
            assert!(p.apps.windows(2).all(|c| c[1].x > c[0].x + c[0].w));
        }
        // La cuenta de la versión anterior con 7 apps, sin hora ni límite.
        let p = Plano::nuevo(&Medidas { fijadas: 7, ..Default::default() }, 1200.0, 200.0);
        assert_eq!(p.panel.w, 2.0 + 24.0 + 10.0 * 46.0 + 26.0 + 4.0 * 13.0);
    }

    #[test]
    fn los_agentes_se_hacen_lugar() {
        let sin = Plano::nuevo(&m(3, 1), 1200.0, 200.0);
        assert_eq!((sin.agentes.w, sin.seps.len()), (0.0, 3));
        for (abre, rayas) in [(0.0, 3), (0.3, 3), (1.0, 4)] {
            let p = Plano::nuevo(&Medidas { agentes: (90.0, abre), ..m(3, 1) }, 1200.0, 200.0);
            assert!((p.panel.w - sin.panel.w - (90.0 + 13.0 + 8.0) * abre).abs() < 0.01 && p.seps.len() == rayas, "{abre}");
            assert!((p.panel.x + p.panel.w - p.mascota.x - p.mascota.w - 13.0).abs() < 0.01 && p.reloj.x >= p.agentes.x + p.agentes.w);
        }
        // Con 16 apps respeta el tope; con 23 sigue cabiendo en la pantalla.
        let p = Plano::nuevo(&Medidas { agentes: (90.0, 1.0), limite: (100.0, 1.0), ..m(14, 9) }, 1200.0, 200.0);
        assert!(p.panel.w <= 1180.0, "{}", p.panel.w);
        let p = Plano::nuevo(&Medidas { agentes: (90.0, 1.0), limite: (100.0, 1.0), ..m(7, 9) }, 1200.0, 200.0);
        assert!(p.panel.w <= TOPE + 0.01 && p.en(p.agentes.x + 5.0, p.agentes.y + 5.0) == Some(Parte::Agentes));
    }

    #[test]
    fn el_menu_reparte_todo_su_alto() {
        for (f, n, b) in [(7, 90, false), (0, 3, false), (15, 90, false), (7, 0, true), (7, 5, true)] {
            let alto = alto_menu(f, n, b);
            let p = Plano::nuevo(&Medidas { menu_alto: alto, menu_ancho: MENU_W, ..m(3, 0) }, 1200.0, 800.0);
            let i = PlanoMenu::nuevo(&p.panel, f, n, b, (0.0, 0.0));
            assert!((i.raya + PIE_H + 6.0 - p.piso()).abs() < 0.01);
        }
    }

    #[test]
    fn al_deslizar_hasta_el_final_se_ve_la_ultima() {
        let (f, n) = (30, 91);
        let t = topes(f, n);
        let i = PlanoMenu::nuevo(&Caja { x: 0.0, y: 0.0, w: 602.0, h: 700.0 }, f, n, false, t);
        assert!((i.fila(n - 1).y + 40.0 - i.lista.y - i.lista.h).abs() < 0.01);
        assert!((i.fija(f - 1).y + 78.0 - i.rejilla.y - i.rejilla.h).abs() < 0.01);
        let c = i.fila(n - 1);
        assert_eq!(i.en(c.x + 5.0, c.y + 5.0, 50.0), Some(Parte::Fila(n - 1)));
        assert_eq!(i.en(c.x + c.w - 10.0, c.y + 20.0, 50.0), Some(Parte::Fijar(n - 1)));
    }
}
