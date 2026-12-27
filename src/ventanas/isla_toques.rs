//! Qué hace cada clic y cada tecla en la isla. Lo que es solo de la vista se resuelve
//! acá; lo demás queda anotado en `acciones` y lo hace app_isla.rs.
use super::isla::{ANOTAR, Isla, SOLICITUD};
use super::teclado::{self, Tecleo};
use crate::modelos::isla::*;
use crate::servicios::sonidos::Sonido;
use crate::vistas::isla::Extra;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

const GESTO: Duration = Duration::from_millis(180);
const PASO_LISTA: f32 = 84.0;

#[derive(Debug, PartialEq)]
pub enum Accion {
    Sonar(Sonido),
    /// Acaba de quedar a la vista.
    Aparecio,
    Abrio,
    /// Cerrar y volver a la ventana donde estaba la persona.
    Volver,
    Enfocar,
    Toca(Toca),
    Nivel(Nivel, i32),
    /// Mover la canción: a cuántos ms.
    Ir(i64),
    Escribio(Cuadro),
    Entro(Cuadro),
    Pagina(Pagina),
    /// Escape mientras se anota.
    CerrarAnotar,
}

/// Una página por gesto de rueda, aunque mande muchos avisos.
#[derive(Default)]
pub struct Gesto {
    ultimo: Option<Instant>,
    gastado: bool,
}

impl Isla {
    // --- Abrir, cerrar y cambiar de página ---

    pub fn abrir(&mut self) {
        if !self.abierta {
            self.acciones.push(Accion::Sonar(Sonido::Abrir));
            self.fijar_abierta(true);
            self.acciones.push(Accion::Enfocar);
            self.acciones.push(Accion::Abrio);
            self.ir_a(self.inicial, 0.0, false);
        }
    }
    pub fn cerrar(&mut self) {
        if self.abierta {
            self.acciones.push(Accion::Sonar(Sonido::Cerrar));
        }
        self.datos.foco = None;
        self.fijar_abierta(false);
    }
    pub fn abrir_en(&mut self, p: Pagina, rapido: bool) {
        self.abrir();
        self.ir_a(p, 0.0, rapido);
    }

    /// lado: 1 entra desde la derecha, -1 desde la izquierda, 0 sin deslizar.
    pub fn ir_a(&mut self, p: Pagina, lado: f32, rapido: bool) {
        self.datos.pagina = p;
        self.datos.rapido = rapido;
        self.datos.reinicio = false;
        self.datos.extra = Extra::Nada;
        self.datos.foco = None;
        self.datos.bajan.remove(&Lista::Fondo);
        self.datos.bajan.remove(&Lista::Proyectos);
        self.pasa = (lado != 0.0 && self.abierta).then_some(lado);
        self.ultimo_toque = Some(self.raton);
        self.otra_zona();
        self.revisar();
        self.acciones.push(Accion::Pagina(p));
    }
    fn elegir(&mut self, p: Pagina, lado: f32) {
        if p != self.datos.pagina {
            self.acciones.push(Accion::Sonar(Sonido::Pagina));
            self.ir_a(p, lado, false);
        }
    }
    pub fn mover(&mut self, sentido: i32) {
        self.elegir(self.datos.pagina.al_lado(sentido), sentido as f32);
    }

    pub fn escribir_en(&mut self, c: Cuadro) {
        self.datos.foco = Some(c);
        self.datos.cursor = true;
        self.tecleo = Instant::now();
        self.sucio = true;
    }

    // --- Mouse. x, y: dentro del lienzo, en px de diseño ---

    pub fn aprieta(&mut self, x: f32, y: f32, mayus: bool, doble: bool) {
        self.ultimo_toque = Some(self.raton);
        let que = self.que_hay(x, y);
        self.apretado = que;
        match que {
            Some(Toca::Cuadro(c)) => {
                self.escribir_en(c);
                self.acciones.push(Accion::Enfocar);
                if doble {
                    self.campo(c, |f| f.todo());
                    self.apretado = None;
                } else {
                    self.cursor_en(c, x, mayus);
                }
            }
            Some(Toca::Nivel(_) | Toca::Avance) => self.arrastra(x),
            _ => {}
        }
        self.sucio = true;
    }

    pub fn mueve(&mut self, x: f32) {
        match self.apretado {
            Some(Toca::Cuadro(c)) => self.cursor_en(c, x, true),
            Some(Toca::Nivel(_) | Toca::Avance) => self.arrastra(x),
            _ => {}
        }
    }

    pub fn suelta(&mut self, x: f32, y: f32) {
        let Some(que) = self.apretado.take() else { return };
        self.sucio = true;
        if que == Toca::Avance {
            if let Some(m) = &self.datos.musica {
                self.acciones.push(Accion::Ir(m.pos));
            }
        } else if self.que_hay(x, y) == Some(que) {
            self.tocar(que);
        }
    }
    pub fn interrumpe(&mut self) {
        if self.apretado.take().is_some() {
            self.sucio = true;
        }
    }

    fn arrastra(&mut self, x: f32) {
        let Some(que) = self.apretado else { return };
        let Some((c, _)) = self.zonas.iter().find(|z| z.1 == que) else { return };
        // La bolita queda bajo el mouse, como en cualquier control de Windows.
        let bola = if que == Toca::Avance { 12.0 } else { 16.0 };
        let parte = ((x - c.x - bola / 2.0) / (c.w - bola)).clamp(0.0, 1.0);
        match (que, &mut self.datos.musica) {
            (Toca::Nivel(n), _) => self.acciones.push(Accion::Nivel(n, (parte * 100.0).round() as i32)),
            (Toca::Avance, Some(m)) => m.pos = (parte as f64 * m.dur as f64) as i64,
            _ => {}
        }
        self.sucio = true;
    }

    /// Se eligió un control de la vista.
    fn tocar(&mut self, t: Toca) {
        match t {
            Toca::Asa => return self.abrir(),
            Toca::Mini => return self.abrir_en(Pagina::Musica, false),
            Toca::Flecha(s) => return self.mover(s),
            Toca::Punto(p) => {
                let lado = p.lugar() as f32 - self.datos.pagina.lugar() as f32;
                return self.elegir(p, if lado == 0.0 { -1.0 } else { lado.signum() });
            }
            Toca::Cuadro(_) | Toca::Nivel(_) | Toca::Avance => return,
            Toca::AbrirFondo => self.ir_a(Pagina::Fondo, 1.0, false),
            Toca::Volver => self.ir_a(Pagina::Controles, -1.0, false),
            Toca::Reiniciar => self.datos.reinicio = !self.datos.reinicio,
            Toca::Sonido => self.abrir_extra(Extra::Volumen),
            Toca::Donde => {
                self.abrir_extra(Extra::Salidas);
                self.acciones.push(Accion::Toca(t));
            }
            _ => self.acciones.push(Accion::Toca(t)),
        }
        // Los que traen su propio sonido no llevan además el del toque.
        if !matches!(t, Toca::Guardar | Toca::OtraRespuesta | Toca::Decidir(Decide::Permitir | Decide::Negar | Decide::Listo) | Toca::Opcion(_) | Toca::Recuerda(Recuerda::Hecha) | Toca::Tiempo) {
            self.acciones.push(Accion::Sonar(Sonido::Toque));
        }
        self.sucio = true;
    }
    fn abrir_extra(&mut self, e: Extra) {
        self.datos.extra = if self.datos.extra == e { Extra::Nada } else { e };
    }

    // --- Rueda ---

    /// d: positivo hacia abajo, en muescas.
    pub fn rueda(&mut self, d: f32, x: f32, y: f32, g: &mut Gesto) {
        if let Some((_, l, tope)) = self.listas.iter().rev().find(|(c, ..)| c.tiene(x, y)).copied() {
            let baja = (self.datos.baja(l) + d * PASO_LISTA).clamp(0.0, tope);
            self.datos.bajan.insert(l, baja);
            self.sucio = true;
            return;
        }
        if !self.abierta || self.franja[SOLICITUD] {
            return;
        }
        if g.ultimo.is_none_or(|u| u.elapsed() > GESTO) {
            g.gastado = false;
        }
        g.ultimo = Some(Instant::now());
        if !g.gastado && d.abs() >= 0.04 {
            g.gastado = true;
            self.mover(d.signum() as i32);
        }
    }

    // --- Teclado ---

    fn campo<R>(&mut self, c: Cuadro, f: impl FnOnce(&mut crate::modelos::campo::Campo) -> R) -> R {
        self.tecleo = Instant::now();
        self.datos.cursor = true;
        self.sucio = true;
        f(self.datos.campos.get_mut(&c).expect("todos los cuadros tienen su campo"))
    }

    /// Lleva el cursor a la letra más cercana a esa posición.
    fn cursor_en(&mut self, c: Cuadro, x: f32, elige: bool) {
        self.mide_en = Some((c, x, elige));
        self.sucio = true;
    }

    /// Una letra, o Ctrl y una letra.
    pub fn escribe(&mut self, letra: char, pegar: impl FnOnce() -> Option<String>, copiar: impl FnOnce(&str)) {
        if letra == '\u{1b}' {
            return self.escapa();
        }
        let Some(c) = self.datos.foco else { return };
        match self.campo(c, |f| teclado::letra(f, letra, pegar, copiar)) {
            Tecleo::Entro => self.acciones.push(Accion::Entro(c)),
            Tecleo::Cambio => self.acciones.push(Accion::Escribio(c)),
            Tecleo::Nada => {}
        }
    }

    fn escapa(&mut self) {
        if self.franja[ANOTAR] {
            self.acciones.push(Accion::CerrarAnotar);
        } else if self.abierta {
            self.acciones.push(Accion::Volver);
        }
    }

    pub fn tecla(&mut self, k: VIRTUAL_KEY, ctrl: bool, mayus: bool) {
        let Some(c) = self.datos.foco else {
            match k {
                VK_RIGHT if self.abierta => self.mover(1),
                VK_LEFT if self.abierta => self.mover(-1),
                _ => {}
            }
            return;
        };
        if c == Cuadro::Proyectos && matches!(k, VK_DOWN | VK_UP) {
            let ultimo = self.datos.proyectos.len().saturating_sub(1);
            self.datos.elegido = if k == VK_DOWN { (self.datos.elegido + 1).min(ultimo) } else { self.datos.elegido.saturating_sub(1) };
            self.a_la_vista_elegido();
            return;
        }
        if self.campo(c, |f| teclado::tecla(f, k, ctrl, mayus)) == Tecleo::Cambio {
            self.acciones.push(Accion::Escribio(c));
        }
    }

    /// La lista de proyectos se desliza para mostrar el elegido.
    fn a_la_vista_elegido(&mut self) {
        self.sucio = true;
        let Some((c, ..)) = self.listas.iter().find(|l| l.1 == Lista::Proyectos) else { return };
        let alto = self.zonas.iter().filter(|z| matches!(z.1, Toca::Proyecto(_))).map(|z| z.0.h).fold(0.0, f32::max) + 2.0;
        let (arriba, baja) = (self.datos.elegido as f32 * alto, self.datos.baja(Lista::Proyectos));
        let nueva = baja.min(arriba).max(arriba + alto - 2.0 - c.h);
        self.datos.bajan.insert(Lista::Proyectos, nueva);
    }
}
