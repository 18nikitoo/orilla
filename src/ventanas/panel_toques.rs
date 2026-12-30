//! Qué hace cada clic y cada tecla en un panel. Lo que es solo de la vista se resuelve acá;
//! lo demás queda anotado en `acciones` y lo hace app/paneles.rs.
use super::panel::{Marca, Panel, mensaje_de};
use super::teclado::{self, Tecleo};
use crate::modelos::campo::Campo;
use crate::modelos::isla::{Cuadro, Lista, Toca};
use crate::modelos::limite::DIA;
use crate::modelos::paneles::{EnPanel, Ficha, Pestana, Vista};
use crate::servicios::sonidos::Sonido;
use crate::vistas::lienzo::Dibujante;
use crate::vistas::panel::Arrastre;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

const PASO_LISTA: f32 = 84.0;
const CON_DESHACER: Duration = Duration::from_secs(8);
const SOLO_DECIR: Duration = Duration::from_millis(3500);
/// Cuánto hay que mover el mouse para que sea arrastrar.
const HOLGURA: f32 = 8.0;

#[derive(Debug, PartialEq)]
pub enum Accion {
    Sonar(Sonido),
    Enfocar,
    /// Cerrar y volver a la ventana donde estaba la persona.
    Volver,
    Toca(EnPanel),
    Escribio(Cuadro),
    Entro(Cuadro),
    /// Guardar lo que se estaba cambiando en esa tarea: (id, texto).
    Guardar(String, String),
    /// Se soltó una tarea sobre ese día.
    Mover(String, i64),
    /// Cambió el día elegido.
    Elegir,
    Pestana(Pestana),
}

impl Panel {
    fn sonar(&mut self, s: Sonido) {
        self.acciones.push(Accion::Sonar(s));
    }

    pub fn escribir_en(&mut self, c: Cuadro) {
        self.datos.foco = Some(c);
        self.datos.cursor = true;
        self.tecleo = Instant::now();
        self.sucio = true;
    }
    fn campo<R>(&mut self, c: Cuadro, f: impl FnOnce(&mut Campo) -> R) -> R {
        self.tecleo = Instant::now();
        self.datos.cursor = true;
        self.sucio = true;
        self.sigue_cursor |= c.varias();
        f(self.datos.campos.get_mut(&c).expect("todos los cuadros tienen su campo"))
    }

    /// Lo primero que se puede usar con el teclado.
    pub fn enfocar_lo_primero(&mut self) {
        let d = &self.datos;
        match (d.vista, d.pestana) {
            (Vista::Notificaciones, _) => self.datos.foco = None,
            (Vista::Pendientes, Pestana::Notas) if d.en_nota => self.escribir_en(Cuadro::Nota),
            (Vista::Pendientes, Pestana::Notas) => self.datos.foco = None,
            (Vista::Agentes, _) if d.edita.is_some() => self.escribir_en(Cuadro::NombreAgente),
            (Vista::Agentes, _) => self.escribir_en(Cuadro::Encargo),
            _ => self.escribir_en(Cuadro::Tarea),
        }
        self.sucio = true;
    }

    /// Un aviso abajo, por un rato.
    pub fn decir(&mut self, texto: &str, deshacer: bool) {
        self.datos.aviso = Some((texto.into(), deshacer));
        let largo = deshacer || self.vista() == Vista::Pendientes;
        self.aviso_hasta = Some(Instant::now() + if largo { CON_DESHACER } else { SOLO_DECIR });
        self.sucio = true;
    }

    // --- Mouse. x, y: dentro del lienzo, en px de diseño ---

    pub fn aprieta(&mut self, x: f32, y: f32, mayus: bool, doble: bool) {
        if self.cerrando {
            return;
        }
        let que = self.que_hay(x, y);
        self.apretado = que;
        self.desde = (x, y);
        // Lo que dice un mensaje se elige arrastrando, también desde un enlace.
        match que {
            Some(Toca::Panel(EnPanel::Dicho(n) | EnPanel::Enlace(n, _))) => {
                self.mide_marca = Some((n, (x, y), if doble { Marca::Palabra } else if mayus { Marca::Sigue } else { Marca::Empieza }));
                if doble {
                    self.apretado = None;
                }
            }
            _ => self.datos.marca = None,
        }
        if let Some(Toca::Cuadro(c)) = que {
            self.escribir_en(c);
            if doble {
                self.campo(c, |f| f.palabra());
                self.apretado = None;
            } else {
                self.mide_en = Some((c, (x, y), mayus));
            }
        }
        self.sucio = true;
    }

    pub fn mueve(&mut self, x: f32, y: f32) {
        match self.apretado {
            Some(Toca::Cuadro(c)) => {
                self.mide_en = Some((c, (x, y), true));
                self.sigue_cursor = c.varias();
                self.sucio = true;
            }
            Some(Toca::Panel(EnPanel::Dicho(n) | EnPanel::Enlace(n, _))) => {
                // Un clic que se corre un poco sigue siendo un clic.
                if (x - self.desde.0).hypot(y - self.desde.1) >= HOLGURA / 2.0 || self.elegido().is_some() {
                    self.mide_marca = Some((n, (x, y), Marca::Sigue));
                    self.sucio = true;
                }
            }
            Some(Toca::Panel(EnPanel::Texto(i))) if self.vista() == Vista::Calendario => {
                if self.datos.arrastre.is_none() && (x - self.desde.0).hypot(y - self.desde.1) < HOLGURA {
                    return;
                }
                let hoy = self.datos.ahora.div_euclid(DIA);
                let hacia = match self.que_hay(x, y) { Some(Toca::Panel(EnPanel::Dia(d))) if d >= hoy => Some(d), _ => None };
                self.datos.arrastre = Some(Arrastre { tarea: i, x, y, hacia });
                self.sucio = true;
            }
            _ => {}
        }
    }

    pub fn suelta(&mut self, x: f32, y: f32) {
        let Some(que) = self.apretado.take() else { return };
        self.sucio = true;
        if let Some(a) = self.datos.arrastre.take() {
            let t = self.datos.tareas.get(a.tarea);
            if let (Some(t), Some(d)) = (t, a.hacia)
                && t.dia() != Some(d)
            {
                self.acciones.push(Accion::Mover(t.id.clone(), d));
            }
        } else if let Toca::Panel(e) = que
            && self.que_hay(x, y) == Some(que)
            && (mensaje_de(Some(que)).is_none() || self.elegido().is_none())
        {
            self.tocar(e);
        }
    }
    /// Lo elegido con el mouse en un mensaje.
    fn elegido(&self) -> Option<String> {
        let (n, a, b) = self.datos.marca.filter(|m| m.1 != m.2)?;
        let letras: Vec<u16> = self.datos.dicho(n)?.encode_utf16().collect();
        letras.get(a.min(b) as usize..a.max(b) as usize).map(String::from_utf16_lossy)
    }
    pub fn interrumpe(&mut self) {
        if self.apretado.take().is_some() {
            self.datos.arrastre = None;
            self.sucio = true;
        }
    }

    /// Lo que se estaba cambiando no se pierde al tocar otra cosa.
    pub fn guardar_edicion(&mut self) {
        let Some(id) = self.datos.editando.take() else { return };
        self.datos.a_claude = false;
        let texto = self.datos.campos[&Cuadro::Editar].texto().trim().to_string();
        let antes = self.datos.tareas.iter().find(|t| t.id == id).map(|t| t.texto.clone());
        if !texto.is_empty() && antes.is_some_and(|a| a != texto) {
            self.acciones.push(Accion::Guardar(id, texto));
        }
        if self.datos.foco == Some(Cuadro::Editar) {
            self.datos.foco = None;
        }
        self.sucio = true;
    }

    fn tocar(&mut self, e: EnPanel) {
        let x = &mut self.datos;
        match e {
            EnPanel::Fila(_) | EnPanel::Dicho(_) => {}
            EnPanel::Desplegar(i) => {
                let Some(app) = x.grupos.get(i).map(|g| g.app.clone()) else { return };
                if !x.desplegados.remove(&app) {
                    x.desplegados.insert(app);
                }
            }
            EnPanel::VerHechas => x.todas_las_hechas = !x.todas_las_hechas,
            EnPanel::Pestana(p) => self.ir_a(p),
            EnPanel::Ficha(Ficha::AClaude) => x.a_claude = true,
            EnPanel::Texto(i) => {
                let Some(t) = x.tareas.get(i).filter(|t| t.hecha.is_none()) else { return };
                let (id, texto) = (t.id.clone(), t.texto.clone());
                self.guardar_edicion();
                self.datos.editando = Some(id);
                self.campo(Cuadro::Editar, |f| f.poner(&texto));
                self.escribir_en(Cuadro::Editar);
            }
            EnPanel::Dia(d) => self.elegir(d, true),
            EnPanel::ElegirProyecto => {
                (x.eligiendo, x.baja) = (!x.eligiendo, 0.0);
                self.acciones.push(Accion::Toca(e)); // pueden haber cambiado
            }
            EnPanel::IrAHoy => self.elegir(self.datos.ahora.div_euclid(DIA), true),
            EnPanel::Mes(n) => self.pasar_mes(n),
            _ => self.acciones.push(Accion::Toca(e)),
        }
        self.sucio = true;
    }

    fn ir_a(&mut self, p: Pestana) {
        self.guardar_edicion();
        self.sonar(Sonido::Pagina);
        self.datos.pestana = p;
        self.datos.baja = 0.0;
        self.acciones.push(Accion::Pestana(p));
        self.enfocar_lo_primero();
    }

    /// suena: lo eligió la persona.
    pub fn elegir(&mut self, d: i64, suena: bool) {
        self.guardar_edicion();
        let (a, m, _) = crate::modelos::calendario::civil(d);
        self.datos.mes = (a, m);
        self.datos.elegido = d;
        self.datos.baja = 0.0;
        if suena {
            self.datos.foco = None; // las flechas siguen por los días
            self.sonar(Sonido::Toque);
        }
        self.acciones.push(Accion::Elegir);
        self.sucio = true;
    }
    fn pasar_mes(&mut self, n: i64) {
        let (a, m) = self.datos.mes;
        let t = a * 12 + m - 1 + n;
        self.datos.mes = (t.div_euclid(12), t.rem_euclid(12) + 1);
        self.sonar(Sonido::Pagina);
        self.sucio = true;
    }

    /// d: positivo hacia abajo, en muescas.
    pub fn rueda(&mut self, d: f32, x: f32, y: f32) {
        let Some((_, l, tope)) = self.listas.iter().rev().find(|(c, ..)| c.tiene(x, y)).copied() else { return };
        let baja = if l == Lista::Nota { &mut self.datos.baja_nota } else { &mut self.datos.baja };
        *baja = (baja.min(tope) + d * PASO_LISTA).clamp(0.0, tope);
        self.sucio = true;
    }

    // --- Teclado ---

    pub fn escribe(&mut self, letra: char, pegar: impl FnOnce() -> Option<String>, copiar: impl FnOnce(&str)) {
        if self.cerrando {
            return;
        }
        if letra == '\u{1b}' {
            return self.escapa();
        }
        if letra == '\u{3}' && let Some(t) = self.elegido() {
            copiar(&t);
            return self.sonar(Sonido::Hecha);
        }
        let Some(c) = self.datos.foco else { return };
        // Enter lanza el encargo; con Mayús, otra línea.
        let otra_linea = matches!(c, Cuadro::Nota | Cuadro::Prompt) || c == Cuadro::Encargo && unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
        if otra_linea && letra == '\r' {
            self.campo(c, |f| f.escribir("\n"));
            return self.acciones.push(Accion::Escribio(c));
        }
        match self.campo(c, |f| teclado::letra(f, letra, pegar, copiar)) {
            Tecleo::Entro => self.acciones.push(Accion::Entro(c)),
            Tecleo::Cambio => self.acciones.push(Accion::Escribio(c)),
            Tecleo::Nada => {}
        }
    }

    fn escapa(&mut self) {
        self.sucio = true;
        if self.datos.arrastre.is_some() {
            self.interrumpe();
        } else if self.datos.editando.is_some() && self.datos.foco == Some(Cuadro::Editar) {
            // Cancela lo que se estaba cambiando, no cierra el panel.
            self.datos.editando = None;
            self.datos.a_claude = false;
            self.datos.foco = None;
        } else if self.vista() == Vista::Agentes && self.datos.eligiendo {
            self.datos.eligiendo = false;
        } else if self.vista() == Vista::Agentes && self.datos.edita.is_some() {
            self.acciones.push(Accion::Toca(EnPanel::DejarPerfil));
        } else if self.vista() == Vista::Agentes && (self.datos.con.is_some() || self.datos.charla.is_some()) {
            self.acciones.push(Accion::Toca(EnPanel::VolverAAgentes));
        } else if self.datos.en_nota && self.datos.pestana == Pestana::Notas {
            self.acciones.push(Accion::Toca(EnPanel::VolverANotas));
        } else {
            self.acciones.push(Accion::Volver);
        }
    }

    pub fn tecla(&mut self, d: &Dibujante, k: VIRTUAL_KEY, ctrl: bool, mayus: bool) {
        if self.cerrando {
            return;
        }
        let Some(c) = self.datos.foco else { return self.tecla_suelta(k) };
        if c.varias() {
            match k {
                VK_TAB if c != Cuadro::Nota => {
                    self.datos.foco = None;
                    self.sucio = true;
                    return;
                }
                VK_UP => return self.mover_en_nota(d, -1.0, None, mayus),
                VK_DOWN => return self.mover_en_nota(d, 1.0, None, mayus),
                VK_PRIOR => return self.mover_en_nota(d, -12.0, None, mayus),
                VK_NEXT => return self.mover_en_nota(d, 12.0, None, mayus),
                VK_HOME | VK_END if !ctrl => return self.mover_en_nota(d, 0.0, Some(k == VK_END), mayus),
                _ => {}
            }
        } else if k == VK_TAB && c == Cuadro::NombreAgente {
            return self.escribir_en(Cuadro::Prompt);
        } else if k == VK_TAB {
            self.datos.foco = None;
            self.sucio = true;
            return;
        }
        if self.campo(c, |f| teclado::tecla(f, k, ctrl, mayus)) == Tecleo::Cambio {
            self.acciones.push(Accion::Escribio(c));
        }
    }

    /// Sin escribir en nada: las flechas mueven el día, o cambian de pestaña.
    fn tecla_suelta(&mut self, k: VIRTUAL_KEY) {
        match (self.vista(), k) {
            (Vista::Notificaciones, _) => {}
            (_, VK_TAB) => self.enfocar_lo_primero(),
            (Vista::Pendientes, VK_LEFT | VK_RIGHT) => {
                self.ir_a(self.datos.pestana.otra());
                self.datos.foco = None;
            }
            (Vista::Pendientes, VK_RETURN) if self.datos.pestana == Pestana::Notas => self.acciones.push(Accion::Toca(EnPanel::NotaNueva)),
            (Vista::Calendario, VK_PRIOR) => self.pasar_mes(-1),
            (Vista::Calendario, VK_NEXT) => self.pasar_mes(1),
            (Vista::Calendario, _) => {
                let paso = match k { VK_LEFT => -1, VK_RIGHT => 1, VK_UP => -7, VK_DOWN => 7, _ => return };
                self.elegir(self.datos.elegido + paso, true);
            }
            _ => {}
        }
    }
}
