//! La hora viaja: vive en la isla y, cuando una ventana la tapa, cae hasta la barra. Al
//! quedar libre, vuelve a subir.
use super::*;
use crate::ventanas::viajero::Viajero;

const RECIEN: Duration = Duration::from_secs(4);
const LUGAR: Duration = Duration::from_millis(220); // al subir, su lugar en la barra se cierra un poco después

pub(super) struct Viaje {
    pub viajero: Viajero,
    /// Dónde está la hora. None: recién se abre Orilla.
    abajo: Option<bool>,
    nacio: Instant,
    /// Viene subiendo: la isla la espera.
    sube: bool,
    cerrar_lugar: Option<Instant>,
}

impl Viaje {
    pub fn nuevo(ventana: HWND) -> Viaje {
        Viaje { viajero: Viajero::nuevo(ventana), abajo: None, nacio: Instant::now(), sube: false, cerrar_lugar: None }
    }
}

impl App {
    /// asoma: nada tapa la isla.
    pub(super) fn poner_pantalla(&mut self, completa: bool, tapada: bool, asoma: bool) {
        let c = &self.ajustes.config;
        let p = &c.piezas;
        let asoma = asoma && p.isla;
        let baja = c.hora_viaja && !asoma;
        if self.viaje.abajo != Some(baja) {
            // Solo se anima si la píldora está quieta arriba, y no al arrancar.
            let animar = self.viaje.abajo.is_some() && self.centro.presente && p.isla && p.barra && c.hora_viaja && c.isla == Modo::Inteligente && !completa && self.isla.quieta() && self.viaje.nacio.elapsed() > RECIEN;
            self.viaje.abajo = Some(baja);
            self.cortar_viaje();
            if animar {
                self.partir(baja);
            }
        }
        // Mientras sube, la barra guarda su lugar un momento.
        self.barra.poner_pantalla(completa, tapada, baja || self.viaje.cerrar_lugar.is_some());
        self.asomar(asoma && !self.viaje.sube);
    }

    /// El lugar que dejó la hora en la barra se cierra a su tiempo.
    pub(super) fn latido_hora(&mut self) {
        if self.viaje.cerrar_lugar.is_some_and(|t| Instant::now() >= t) {
            self.viaje.cerrar_lugar = None;
            self.mirar_pantalla = Instant::now();
        }
    }

    fn asomar(&mut self, si: bool) {
        let si = si && self.centro.presente;
        if si != self.isla.asomada {
            self.isla.asomada = si;
            self.isla.revisar();
            self.hacer_isla();
        }
    }

    fn partir(&mut self, baja: bool) {
        let m = self.monitor;
        let piso = (Barra::piso(&m, &self.ajustes) - m.zona.top) as f32 / m.escala;
        let mut en_barra = self.barra.lugar_hora(&self.dibujante, &m);
        en_barra.y += piso;
        if baja {
            self.asomar(false);
            self.isla.de_golpe();
        } else {
            if !self.barra.a_la_vista() {
                en_barra.y = piso; // con la barra escondida, sale desde el borde de abajo
            }
            self.viaje.sube = true;
            self.viaje.cerrar_lugar = Some(Instant::now() + LUGAR);
        }
        self.barra.sin_hora = true;
        self.barra.sucio = true;
        self.viaje.viajero.partir(baja, en_barra);
    }

    fn cortar_viaje(&mut self) {
        self.viaje.viajero.esconder();
        self.viaje.sube = false;
        self.viaje.cerrar_lugar = None;
        self.barra.sin_hora = false;
        self.barra.sucio = true;
    }

    /// Un cuadro del viaje. true: sigue.
    pub(super) fn cuadro_viaje(&mut self) -> bool {
        if !self.viaje.viajero.anda() {
            return false;
        }
        if !self.viaje.viajero.cuadro(&self.dibujante, &self.ajustes, &self.monitor, self.barra.hora()) {
            let subia = self.viaje.sube;
            self.viaje.sube = false;
            if subia {
                self.asomar(true);
                self.isla.de_golpe();
                self.refrescar(); // que aparezca ya con su vidrio
                self.isla.cuadro(&self.dibujante, &self.ajustes, &self.monitor);
            }
            // Recién acá se va: quien la recibe ya está en su lugar.
            self.barra.sin_hora = false;
            self.barra.sucio = true;
            self.barra.cuadro(&self.dibujante, &self.ajustes, &self.monitor);
            self.viaje.viajero.esconder();
            return false;
        }
        true
    }
}
