//! Lo que baja solo en la isla: avisos, anotar una tarea y recordatorios.
use super::*;
use crate::modelos::calendario;
use crate::modelos::charlas::{self, Clase};
use crate::modelos::fechas;
use crate::modelos::isla::*;
use crate::servicios::tareas::Recordatorio;
use crate::ventanas::isla::{ANOTAR, RECORDATORIO, TOAST};
use crate::modelos::ajustes::Version;
use crate::vistas::isla::{Aviso, EnAviso, Toast};

const TOAST_DURA: Duration = Duration::from_secs(7);
const TIEMPO_DURA: Duration = Duration::from_secs(10);
const ESPERA_TOAST: Duration = Duration::from_millis(600);
const RECUERDO_DURA: Duration = Duration::from_secs(45); // espera más que un aviso: pide una respuesta
const VERSION_DURA: Duration = Duration::from_secs(30);
const BAJANDO: Duration = Duration::from_secs(3600);
const DESPEDIDA: Duration = Duration::from_millis(1400);
const CADA_TAREAS: Duration = Duration::from_secs(10);
const EN_USO: Duration = Duration::from_secs(60);
const EJEMPLO: &str = "Con una hora, Orilla te avisa";

#[derive(Clone)]
struct Baja {
    aviso: Option<u64>,
    sesion: String,
    clase: Option<Clase>,
    pagina: Option<Pagina>,
    /// Lleva a su panel.
    agente: Option<u64>,
    toast: Toast,
    dura: Duration,
}

enum Recuerdo {
    Tarea(Recordatorio),
    Resumen(usize),
    /// Hay otra versión de Orilla.
    Version,
}

#[derive(Default)]
pub(super) struct Franjas {
    toast: Option<(Baja, Instant)>,
    /// Avisos de otros chats: esperan su turno para no cambiar justo antes del clic.
    cola: Vec<Baja>,
    recuerdo: Option<(Recuerdo, Instant)>,
    recuerdos: Vec<Recuerdo>,
    /// Ya se guardó y se está despidiendo.
    anotado: Option<Instant>,
    mirar: Option<Instant>,
}

impl App {
    pub(super) fn latido_franjas(&mut self) {
        let ahora = Instant::now();
        if self.centro.franjas.toast.as_ref().is_some_and(|t| ahora >= t.1) {
            // Con el mouse encima se queda, para alcanzar a leerlo.
            if self.isla.cerca {
                self.centro.franjas.toast.as_mut().unwrap().1 = ahora + ESPERA_TOAST;
            } else {
                self.retirar_toast();
            }
        }
        if self.centro.franjas.anotado.is_some_and(|t| ahora >= t) {
            self.cerrar_anotar();
        }
        if self.centro.franjas.recuerdo.as_ref().is_some_and(|r| ahora >= r.1) {
            if self.isla.cerca {
                self.centro.franjas.recuerdo.as_mut().unwrap().1 = ahora + Duration::from_secs(1);
            } else {
                self.siguiente_recuerdo();
            }
        }
        if self.centro.son_mios() && self.centro.franjas.mirar.is_none_or(|t| ahora >= t) {
            self.centro.franjas.mirar = Some(ahora + CADA_TAREAS);
            self.mirar_tareas();
        }
    }

    /// Nada la sostiene: si el mouse no está cerca, se va.
    pub(super) fn soltar_isla(&mut self) {
        if !self.isla.sostenida() && !self.isla.franja[TOAST] && !self.isla.cerca {
            self.isla.ocultar();
        }
    }

    // --- Avisos ---

    fn mostrar_toast(&mut self, b: Baja) {
        let f = &mut self.centro.franjas;
        if f.toast.as_ref().is_some_and(|t| t.0.sesion != b.sesion) {
            f.cola.retain(|x| x.sesion != b.sesion);
            f.cola.push(b);
            return;
        }
        match b.clase {
            Some(Clase::Listo) => self.sonar(Sonido::Listo),
            Some(_) => self.sonar(Sonido::Pregunta),
            None => {} // el temporizador trae el suyo
        }
        self.isla.datos.toast = b.toast.clone();
        self.isla.mostrar(Some(b.dura));
        self.centro.franjas.toast = Some((b.clone(), Instant::now() + b.dura));
        self.isla.fijar_franja(TOAST, true);
    }

    pub(super) fn toast_aviso(&mut self, a: &charlas::Aviso) {
        let titulo = match a.clase { Clase::Listo => "Claude terminó", Clase::Permiso => "Claude necesita tu permiso", Clase::Esperando => "Claude espera tu respuesta" };
        let detalle = [a.quien.nombre.as_str(), &a.detalle].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
        let listo = a.clase == Clase::Listo;
        let toast = Toast { titulo: titulo.into(), detalle, contento: listo, responder: listo && self.centro.charlas.puede(&a.quien.sesion) };
        self.mostrar_toast(Baja { aviso: Some(a.id), sesion: a.quien.sesion.clone(), clase: Some(a.clase), pagina: Some(Pagina::Claude), agente: None, toast, dura: TOAST_DURA });
    }
    pub(super) fn toast_agente(&mut self, id: u64, titulo: String, bien: bool, detalle: &str) {
        let toast = Toast { titulo, detalle: seguido(detalle), contento: bien, responder: false };
        self.mostrar_toast(Baja { aviso: None, sesion: format!("agente-{id}"), clase: Some(if bien { Clase::Listo } else { Clase::Esperando }), pagina: None, agente: Some(id), toast, dura: TIEMPO_DURA });
    }
    pub(super) fn toast_respuesta(&mut self, texto: &str) {
        let toast = Toast { titulo: "Claude terminó".into(), detalle: seguido(texto), contento: true, responder: false };
        self.mostrar_toast(Baja { aviso: None, sesion: String::new(), clase: Some(Clase::Listo), pagina: Some(Pagina::Claude), agente: None, toast, dura: TOAST_DURA });
    }
    pub(super) fn toast_tiempo(&mut self, texto: String, pagina: Pagina) {
        let toast = Toast { titulo: "Se acabó el tiempo".into(), detalle: texto, contento: true, responder: false };
        self.mostrar_toast(Baja { aviso: None, sesion: "tiempo".into(), clase: None, pagina: Some(pagina), agente: None, toast, dura: TIEMPO_DURA });
    }
    /// Algo que decir que no viene de Claude.
    pub(super) fn toast_nota(&mut self, titulo: &str, detalle: &str) {
        let toast = Toast { titulo: titulo.into(), detalle: detalle.into(), contento: false, responder: false };
        self.mostrar_toast(Baja { aviso: None, sesion: "nota".into(), clase: None, pagina: None, agente: None, toast, dura: TOAST_DURA });
    }

    fn cerrar_toast(&mut self) -> Option<Baja> {
        let b = self.centro.franjas.toast.take()?;
        self.isla.fijar_franja(TOAST, false);
        Some(b.0)
    }
    /// El panel ya los muestra todos.
    pub(super) fn vaciar_toasts(&mut self) {
        self.centro.franjas.cola.clear();
        self.cerrar_toast();
    }
    fn retirar_toast(&mut self) {
        self.cerrar_toast();
        self.siguiente_toast();
    }
    /// El próximo de la cola que siga pendiente. Si no hay, la isla se va.
    fn siguiente_toast(&mut self) {
        while !self.centro.franjas.cola.is_empty() {
            let b = self.centro.franjas.cola.remove(0);
            if b.aviso.is_none_or(|id| self.centro.charlas.avisos.iter().any(|a| a.id == id)) {
                return self.mostrar_toast(b);
            }
        }
        if !self.isla.sostenida() {
            self.isla.ocultar();
        }
    }
    /// Ya se respondió en Claude: el aviso no hace falta.
    pub(super) fn revisar_toast(&mut self) {
        let Some((b, _)) = &self.centro.franjas.toast else { return };
        if b.aviso.is_some_and(|id| !self.centro.charlas.avisos.iter().any(|a| a.id == id)) {
            return self.retirar_toast();
        }
        let responder = b.aviso.is_some() && b.clase == Some(Clase::Listo) && self.centro.charlas.puede(&b.sesion);
        if responder != self.isla.datos.toast.responder {
            self.isla.datos.toast.responder = responder;
            self.isla.sucio = true;
        }
    }

    pub(super) fn toca_franja(&mut self, t: Toca) {
        match t {
            Toca::Toast => {
                let Some(b) = self.cerrar_toast() else { return };
                if b.agente.is_some() {
                    return self.abrir_agentes(b.agente);
                }
                // Lleva a la app donde corre Claude; si no se sabe cuál, muestra el panel.
                match b.pagina {
                    Some(p) if !b.aviso.is_some_and(|id| self.ir_al_aviso(id)) => self.abrir_isla(p, false),
                    _ => self.siguiente_toast(),
                }
            }
            Toca::Responder => {
                let Some(b) = self.cerrar_toast() else { return };
                self.abrir_isla(Pagina::Claude, false);
                self.escribir_a(Some(b.sesion));
            }
            Toca::Guardar => self.guardar_tarea(),
            Toca::Recuerda(r) => self.recuerda(r),
            _ => {}
        }
    }

    // --- Anotar ---

    pub(super) fn atajo_anotar(&mut self) {
        if self.isla.franja[ANOTAR] && self.centro.franjas.anotado.is_none() {
            self.cerrar_anotar();
            self.devolver_foco();
        } else {
            self.anotar();
        }
        self.hacer_isla();
        self.refrescar();
    }

    fn anotar(&mut self) {
        self.vaciar_toasts();
        self.isla.cerrar();
        self.sonar(Sonido::Abrir);
        self.centro.franjas.anotado = None;
        self.isla.datos.anotado = false;
        self.isla.fijar_franja(ANOTAR, true);
        self.entender();
        self.enfocar_isla();
        self.isla.datos.campos.get_mut(&Cuadro::Anotar).expect("está").todo();
        self.isla.escribir_en(Cuadro::Anotar);
    }

    pub(super) fn cerrar_anotar(&mut self) {
        if !self.isla.franja[ANOTAR] {
            return;
        }
        if self.centro.franjas.anotado.take().is_none() {
            self.sonar(Sonido::Cerrar);
        }
        if self.isla.datos.foco == Some(Cuadro::Anotar) {
            self.isla.datos.foco = None;
        }
        self.isla.fijar_franja(ANOTAR, false);
        self.soltar_isla();
        self.siguiente_solicitud();
    }
    /// Lo escrito queda para la próxima.
    pub(super) fn salio_de_anotar(&mut self) {
        if self.centro.franjas.anotado.is_none() {
            self.cerrar_anotar();
        }
    }

    pub(super) fn entender(&mut self) {
        let texto = self.isla.datos.campos[&Cuadro::Anotar].texto();
        let ahora = equipo::ahora();
        let e = fechas::entender(&texto, ahora, None);
        self.isla.datos.pista_anotar = e.fecha.filter(|_| !texto.trim().is_empty()).map_or(EJEMPLO.into(), |f| calendario::frase(f, e.con_hora, ahora));
        self.isla.sucio = true;
    }

    pub(super) fn guardar_tarea(&mut self) {
        let campo = self.isla.datos.campos.get_mut(&Cuadro::Anotar).expect("está");
        if self.centro.franjas.anotado.is_some() || campo.vacio() {
            return;
        }
        // Con la versión anterior abierta, ese archivo es suyo.
        let guardada = if self.centro.son_mios() { self.centro.tareas.agregar(&campo.texto(), None) } else { None };
        let Some(e) = guardada else {
            self.isla.datos.pista_anotar = "No se pudo guardar. Inténtalo de nuevo.".into();
            self.isla.sucio = true;
            return;
        };
        campo.limpiar();
        let cuando = e.fecha.map(|f| format!(" · {}", calendario::cuando(f, e.con_hora, equipo::ahora()))).unwrap_or_default();
        self.isla.datos.pista_anotar = format!("Anotado{cuando}");
        self.isla.datos.anotado = true;
        self.centro.franjas.anotado = Some(Instant::now() + DESPEDIDA);
        self.sonar(Sonido::Anotado);
        self.devolver_foco(); // se puede seguir trabajando mientras se despide
        self.contar_pendientes();
    }

    // --- Recordatorios ---

    pub(super) fn contar_pendientes(&mut self) {
        let n = self.centro.tareas.hoy() as u32;
        if n != self.isla.datos.pendientes {
            self.isla.datos.pendientes = n;
            self.isla.sucio = true;
        }
    }

    fn mirar_tareas(&mut self) {
        let (vencidas, resumen) = self.centro.tareas.revisar(equipo::sin_usar() < EN_USO);
        let nuevos = vencidas.into_iter().map(Recuerdo::Tarea).chain(resumen.map(Recuerdo::Resumen));
        self.centro.franjas.recuerdos.extend(nuevos);
        // Resuelta en otra parte: su recordatorio ya no hace falta.
        let ya = matches!(&self.centro.franjas.recuerdo, Some((Recuerdo::Tarea(r), _)) if !self.centro.tareas.sigue(r));
        if ya || (self.centro.franjas.recuerdo.is_none() && !self.centro.franjas.recuerdos.is_empty()) {
            self.siguiente_recuerdo();
        }
        self.contar_pendientes();
    }

    fn siguiente_recuerdo(&mut self) {
        self.centro.franjas.recuerdo = None;
        while !self.centro.franjas.recuerdos.is_empty() {
            let r = self.centro.franjas.recuerdos.remove(0);
            if !matches!(&r, Recuerdo::Tarea(t) if !self.centro.tareas.sigue(t)) {
                return self.mostrar_recuerdo(r);
            }
        }
        self.isla.fijar_franja(RECORDATORIO, false);
        self.soltar_isla();
    }

    fn mostrar_recuerdo(&mut self, r: Recuerdo) {
        let aviso = match &r {
            Recuerdo::Tarea(t) => {
                let cuando = calendario::cuando(t.fecha, true, equipo::ahora());
                let cuando = if t.tarde { format!("Era {cuando}") } else { cuando };
                let quedan = match t.quedan { 0 => String::new(), 1 => " · queda 1 más para hoy".into(), n => format!(" · quedan {n} más para hoy") };
                Aviso { titulo: t.texto.clone(), detalle: cuando + &quedan, clase: EnAviso::Tarea }
            }
            Recuerdo::Resumen(n) => {
                let cuantas = if *n == 1 { "1 pendiente".into() } else { format!("{n} pendientes") };
                Aviso { titulo: format!("Tienes {cuantas} para hoy"), detalle: "Ábrelos para ver qué toca primero.".into(), clase: EnAviso::Resumen }
            }
            Recuerdo::Version => self.aviso_de_version(),
        };
        self.sonar(if aviso.clase == EnAviso::Tarea { Sonido::Recordatorio } else { Sonido::Pregunta });
        self.isla.datos.recuerda = aviso;
        let dura = if matches!(r, Recuerdo::Version) { VERSION_DURA } else { RECUERDO_DURA };
        self.centro.franjas.recuerdo = Some((r, Instant::now() + dura));
        self.isla.fijar_franja(RECORDATORIO, true);
    }

    pub(super) fn ofrecer_version(&mut self) {
        if !self.centro.franjas.recuerdos.iter().any(|r| matches!(r, Recuerdo::Version)) {
            self.centro.franjas.recuerdos.push(Recuerdo::Version);
            if self.centro.franjas.recuerdo.is_none() {
                self.siguiente_recuerdo();
            }
        }
    }
    fn aviso_de_version(&self) -> Aviso {
        let (titulo, detalle, clase) = match &self.conf.version {
            Version::Bajando(i, n) => (format!("Bajando Orilla {}", i.version), format!("{n}%"), EnAviso::Baja(*n)),
            Version::Instalando => ("Instalando".into(), "Orilla se cierra y vuelve sola en un momento.".into(), EnAviso::Instala),
            Version::SinInstalar(_) => ("No se pudo actualizar".into(), "Revisa tu internet e inténtalo de nuevo.".into(), EnAviso::Version("Reintentar")),
            v => {
                let nueva = v.lista().map_or("", |i| i.version.as_str());
                ("Actualización disponible".into(), format!("Orilla {nueva}. Tienes la {}.", env!("CARGO_PKG_VERSION")), EnAviso::Version("Actualizar"))
            }
        };
        Aviso { titulo, detalle, clase }
    }
    /// Si está a la vista, cuenta en qué va.
    pub(super) fn recuerdo_de_version(&mut self) {
        let aviso = self.aviso_de_version();
        let sigue = self.conf.version.ocupada() || self.conf.version.lista().is_some();
        let Some((Recuerdo::Version, hasta)) = &mut self.centro.franjas.recuerdo else { return };
        if !sigue {
            return self.siguiente_recuerdo();
        }
        *hasta = Instant::now() + if self.conf.version.ocupada() { BAJANDO } else { VERSION_DURA };
        self.isla.datos.recuerda = aviso;
        self.isla.sucio = true;
    }

    fn recuerda(&mut self, que: Recuerda) {
        if que == Recuerda::Actualizar {
            return self.instalar_version(); // se queda, para contar en qué va
        }
        let Some((r, _)) = self.centro.franjas.recuerdo.take() else { return };
        if let Recuerdo::Tarea(t) = &r {
            match que {
                Recuerda::Hecha => {
                    self.sonar(Sonido::Hecha);
                    self.centro.tareas.hecha(&t.id);
                }
                Recuerda::Diez => self.centro.tareas.posponer(&t.id, 10),
                Recuerda::Manana => self.centro.tareas.a_manana(&t.id),
                _ => {}
            }
        }
        self.siguiente_recuerdo();
        self.contar_pendientes();
        if que == Recuerda::Ver {
            self.alternar_panel(Vista::Pendientes);
        } else if !self.isla.abierta {
            self.devolver_foco();
        }
    }
}
