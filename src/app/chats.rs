//! Claude en la isla: preguntas rápidas, chats abiertos, permisos y preguntas que contestar.
use super::*;
use crate::modelos::agentes::es_pedido;
use crate::modelos::ajustes::Seccion;
use crate::modelos::calendario;
use crate::modelos::charlas::{Envio, Haciendo, Quien};
use crate::modelos::dock::Ventana;
use crate::modelos::isla::*;
use crate::modelos::solicitudes::{Decision, Tipo as Clase};
use crate::servicios::avisos::Llega;
use crate::servicios::claude::Avance;
use crate::ventanas::isla::{ANOTAR, SOLICITUD};
use crate::vistas::isla::{FilaAviso, FilaChat, Pide, Respuesta};
use crate::vistas::isla_claude::PIDE;
use std::collections::HashSet;

const NOTA: Duration = Duration::from_secs(4);
const DURA: Duration = Duration::from_secs(45); // a la vista sin tocarla; después queda en la lista
const ARMAR: Duration = Duration::from_millis(700); // que aparezca justo bajo el mouse no es un clic
const LEYENDO: Duration = Duration::from_secs(300); // se abrió completo aparte
const VIGILA: Duration = Duration::from_secs(2);
const CADA_LISTA: Duration = Duration::from_secs(30); // los "hace 5 min"

#[derive(Default)]
pub(super) struct Charla {
    /// Llegó una respuesta con el panel cerrado.
    pub nueva: bool,
    pregunta: String,
    nota_hasta: Option<Instant>,
    destino: Option<String>,
    pide: Option<Pidiendo>,
    vistas: HashSet<u64>, // ya se mostraron solas
    aptas: HashSet<u64>,  // pueden mostrarse solas
    renovar: Option<Instant>,
    cola: usize, // mensajes en espera ya guardados
}

impl Charla {
    /// Lo que se está pidiendo en la isla.
    pub fn id_pedido(&self) -> Option<u64> {
        self.pide.as_ref().map(|p| p.id)
    }
}

struct Pidiendo {
    id: u64,
    respuestas: Vec<String>, // de una pregunta con varias partes
    marcadas: Vec<usize>,
    armada: Instant,
    plegar: Instant,
    vigila: Instant,
    en_claude: bool,
}

/// ¿Esa ventana es de donde corre Claude?
fn es_origen(v: &Ventana, origen: &str) -> bool {
    let exe = v.exe.to_lowercase();
    let programa = exe.rsplit('\\').next().unwrap_or("");
    match origen {
        "claude-desktop" => v.app_id.starts_with("Claude_") || programa == "claude.exe",
        "claude-vscode" => programa == "code.exe",
        "cli" => matches!(programa, "windowsterminal.exe" | "cmd.exe" | "powershell.exe" | "pwsh.exe"),
        _ => false,
    }
}
fn ventana_de(origen: &str) -> Option<Ventana> {
    let mut l: Vec<Ventana> = ventanas::lista(false).into_iter().filter(|v| es_origen(v, origen)).collect();
    l.sort_by_key(|v| v.minimizada);
    (!l.is_empty()).then(|| l.swap_remove(0))
}
fn origen_al_frente(origen: &str) -> bool {
    let h = ventanas::al_frente().0 as isize;
    ventanas::lista(false).iter().any(|v| v.id == h && es_origen(v, origen))
}

/// local_ y un número de identificación: lo demás no es un chat.
fn es_chat(id: &str) -> bool {
    id.strip_prefix("local_").is_some_and(|r| r.len() == 36 && r.char_indices().all(|(i, c)| if matches!(i, 8 | 13 | 18 | 23) { c == '-' } else { c.is_ascii_hexdigit() }))
}

/// Lleva a ese chat, o al programa donde corre. false: no se sabe dónde está.
fn abrir_chat(q: &Quien) -> bool {
    if q.origen != "claude-desktop" || !es_chat(&q.chat) {
        let v = ventana_de(&q.origen);
        if let Some(v) = &v {
            ventanas::traer(v.id);
        }
        return v.is_some();
    }
    equipo::abrir_enlace(&format!("claude://claude.ai/epitaxy/{}", q.chat));
    // Claude pasa sola al frente. Si no lo hizo, se trae su ventana.
    std::thread::spawn(|| {
        for _ in 0..10 {
            std::thread::sleep(Duration::from_millis(150));
            if origen_al_frente("claude-desktop") {
                return;
            }
        }
        if let Some(v) = ventana_de("claude-desktop") {
            ventanas::traer(v.id);
        }
    });
    true
}

impl App {
    pub(super) fn nota(&mut self, t: &str) {
        self.isla.datos.nota = t.into();
        self.centro.charla.nota_hasta = (!t.is_empty()).then(|| Instant::now() + NOTA);
        self.isla.sucio = true;
    }

    pub(super) fn latido_charlas(&mut self) {
        let ahora = Instant::now();
        if self.centro.charla.nota_hasta.is_some_and(|t| ahora >= t) {
            self.nota("");
        }
        if self.centro.charla.renovar.is_none_or(|t| ahora >= t) {
            self.poner_charlas();
        }
        self.vigilar_solicitud(ahora);
    }

    // --- Lo que cuenta Claude Code ---

    pub(super) fn llega(&mut self, l: Llega) {
        let t = equipo::ms();
        let c = &mut self.centro.charlas;
        let mut nuevo = None;
        match l {
            Llega::Suceso(d, q) => nuevo = c.suceso(&d, q, t),
            Llega::Decidir(id, d, q) => {
                // Con Claude al frente, primero se deja responder ahí.
                if c.pedir(id, &d, q, t) && !origen_al_frente("claude-desktop") {
                    self.centro.charla.aptas.insert(id);
                }
            }
            Llega::Esperar(id, d, q) => c.esperar(id, q, d["last_assistant_message"].as_str().unwrap_or(""), t),
            Llega::Corte(id) => c.corte(id, t),
            Llega::Resuelta(id) => c.resuelta(id, t),
            Llega::Mios(_) => {}
        }
        self.tras_charlas();
        if let Some(a) = nuevo
            && !self.isla.abierta
        {
            self.toast_aviso(&a);
        }
    }

    /// Después de cualquier cambio en los chats: contesta a quien espera y lo muestra.
    pub(super) fn tras_charlas(&mut self) {
        for (id, texto) in std::mem::take(&mut self.centro.charlas.respuestas) {
            match texto {
                Some(d) if es_pedido(id) => self.contestar_agente(id, &d),
                None if es_pedido(id) => {}
                texto => self.centro.avisos.contestar(id, texto),
            }
        }
        let cola = self.centro.charlas.guardar_cola();
        let n = cola.as_array().map_or(0, Vec::len);
        if n != self.centro.charla.cola {
            self.centro.charla.cola = n;
            self.ajustes.fijar("porEnviar", cola);
        }
        let ch = &mut self.centro.charla;
        ch.aptas.extend(self.centro.charlas.pedidos.iter().filter(|p| p.sigue).map(|p| p.id));
        if ch.pide.as_ref().is_some_and(|p| !self.centro.charlas.pedidos.iter().any(|x| x.id == p.id)) {
            self.guardar_solicitud(); // se respondió en Claude
        }
        if self.centro.charla.destino.as_ref().is_some_and(|d| !self.centro.charlas.puede(d)) {
            self.escribir_a(None);
        }
        self.poner_charlas();
        self.siguiente_solicitud();
        self.revisar_toast();
    }

    /// Pasa los chats y avisos a lo que se dibuja.
    pub(super) fn poner_charlas(&mut self) {
        let t = equipo::ms();
        self.centro.charla.renovar = Some(Instant::now() + CADA_LISTA);
        let (c, ch) = (&self.centro.charlas, &self.centro.charla);
        let chats: Vec<FilaChat> = c.lista().into_iter().map(|x| {
            let s = &x.quien.sesion;
            let espera = c.en_cola(s) > 0;
            let detalle = match (espera, x.detalle.is_empty(), x.estado) {
                (true, ..) => "Leerá tu mensaje cuando termine".into(),
                (_, false, _) => x.detalle.clone(),
                (_, _, Haciendo::Trabajando) => "Trabajando…".into(),
                (_, _, Haciendo::Pide) => "Espera tu respuesta".into(),
                _ => "Listo".into(),
            };
            let boton = if c.pedidos.iter().any(|p| p.quien.sesion == *s) { "Responder" } else if espera { "Cancelar" } else { "Abrir" };
            FilaChat { sesion: s.clone(), nombre: x.quien.nombre.clone(), detalle, estado: x.estado, elegido: ch.destino.as_ref() == Some(s), boton }
        }).collect();
        let x = &mut self.isla.datos;
        // Los de un chat que ya está en la lista no se repiten.
        x.avisos = c.avisos.iter().filter(|a| !chats.iter().any(|f| f.sesion == a.quien.sesion)).map(|a| FilaAviso {
            id: a.id, clase: a.clase, titulo: a.titulo.clone(), detalle: a.detalle.clone(), meta: format!("{} · {}", a.quien.nombre, calendario::hace((t - a.fecha + 30_000) / 60_000)),
        }).collect();
        x.chats = chats;
        x.hay_avisos = !c.avisos.is_empty();
        x.con_avisos = x.hay_avisos || ch.nueva;
        x.trabaja = self.ajustes.config.mostrar_trabajando && (c.trabajan() > 0 || x.respuesta.as_ref().is_some_and(|r| r.pensando));
        x.destino = ch.destino.as_ref().and_then(|d| c.chat(d)).map(|c| c.quien.nombre.clone());
        x.pista = if x.destino.is_some() {
            "Escribe tu mensaje…".into()
        } else {
            match self.ajustes.config.atajos.iter().find(|a| a.0 == crate::modelos::config::Atajo::Preguntar).filter(|a| !a.1.is_empty()) {
                Some((_, t)) => format!("Pregúntale a Claude… ({})", t.replace('+', " + ")),
                None => "Pregúntale a Claude…".into(),
            }
        };
        self.isla.sucio = true;
        self.poner_inicial();
    }

    // --- Preguntas rápidas ---

    fn campo_claude(&mut self) -> &mut crate::modelos::campo::Campo {
        self.isla.datos.campos.get_mut(&Cuadro::Claude).expect("está")
    }

    pub(super) fn enviar(&mut self) {
        let texto = self.campo_claude().texto().trim().to_string();
        if texto.is_empty() {
            return;
        }
        let Some(sesion) = self.centro.charla.destino.clone() else { return self.preguntar(&texto) };
        let nombre = self.isla.datos.destino.clone().unwrap_or_default();
        let r = self.centro.charlas.escribir(&sesion, &texto, equipo::ms());
        let nota = match r {
            Envio::Cerrado => "Ese chat ya no está abierto en Claude. Ábrelo y escríbele ahí.".into(),
            Envio::Enviado => format!("Enviado a {nombre}."),
            Envio::Espera => format!("{nombre} lo leerá cuando termine lo que está haciendo."),
        };
        if r != Envio::Cerrado {
            self.sonar(Sonido::Anotado);
            self.campo_claude().limpiar();
            self.escribir_a(None);
        }
        self.tras_charlas();
        self.nota(&nota);
    }

    /// Desde los pendientes: una tarea que se le pasa a Claude.
    pub(super) fn escribir_a_chat(&mut self, sesion: &str, texto: &str) -> Envio {
        let r = self.centro.charlas.escribir(sesion, texto, equipo::ms());
        self.tras_charlas();
        r
    }

    fn preguntar(&mut self, texto: &str) {
        let ch = &mut self.centro.charla;
        (ch.nueva, ch.pregunta) = (false, texto.into());
        self.campo_claude().limpiar();
        self.isla.datos.respuesta = Some(Respuesta { pregunta: texto.into(), texto: "Pensando…".into(), pensando: true, ..Default::default() });
        self.isla.datos.bajan.remove(&Lista::Respuesta);
        self.centro.preguntas.preguntar(texto, &self.centro.copiado, &self.centro.buzon);
        self.poner_charlas();
    }

    pub(super) fn respondio(&mut self, turno: u32, a: Avance) {
        if !self.centro.preguntas.es_actual(turno) {
            return; // ya hay otra pregunta o se cerró
        }
        let pregunta = self.centro.charla.pregunta.clone();
        let Some(r) = &mut self.isla.datos.respuesta else { return };
        match a {
            Avance::Va(t) => {
                r.texto = t;
                // Si estaba al final, sigue al final.
                let tope = self.isla.listas.iter().find(|l| l.1 == Lista::Respuesta).map_or(0.0, |l| l.2);
                if tope - self.isla.datos.baja(Lista::Respuesta) < 24.0 {
                    self.isla.datos.bajan.insert(Lista::Respuesta, 1e6);
                }
                self.isla.sucio = true;
                return;
            }
            Avance::Listo(t) => {
                *r = Respuesta { pregunta: r.pregunta.clone(), texto: t.clone(), ..Default::default() };
                self.centro.preguntas.termino(&pregunta, Some(&t));
                // Con el panel cerrado, la píldora baja para avisar que ya respondió.
                if !self.isla.abierta {
                    self.centro.charla.nueva = true;
                    self.toast_respuesta(&t);
                }
            }
            Avance::Fallo { texto, falta_sesion } => {
                let texto = if texto.is_empty() { "Claude no respondió. Inténtalo de nuevo.".into() } else { texto };
                *r = Respuesta { pregunta: r.pregunta.clone(), texto, falta_sesion, fallo: true, pensando: false };
                self.centro.preguntas.termino(&pregunta, None);
                // La pregunta vuelve al cuadro para no reescribirla.
                let c = self.campo_claude();
                if c.vacio() {
                    c.poner(&pregunta);
                }
            }
        }
        self.poner_charlas();
    }

    fn detener(&mut self) {
        self.centro.preguntas.cancelar();
        if let Some(r) = self.isla.datos.respuesta.as_mut().filter(|r| r.pensando) {
            (r.pensando, r.fallo) = (false, true);
            if r.texto == "Pensando…" {
                r.texto = "Pregunta detenida.".into();
            }
        }
        self.poner_charlas();
    }

    pub(super) fn cerrar_charla(&mut self) {
        self.centro.preguntas.cancelar();
        self.centro.preguntas.olvidar();
        self.centro.charla.nueva = false;
        self.isla.datos.respuesta = None;
        self.poner_charlas();
    }

    /// A qué chat va lo que se escriba. None: es una pregunta rápida.
    pub(super) fn escribir_a(&mut self, sesion: Option<String>) {
        self.centro.charla.destino = sesion.filter(|s| self.centro.charlas.puede(s));
        self.poner_charlas();
        if self.isla.abierta {
            self.isla.escribir_en(Cuadro::Claude);
        }
    }

    pub(super) fn toca_charla(&mut self, t: Toca) {
        match t {
            Toca::Limpiar => {
                self.centro.charlas.avisos.clear();
                self.tras_charlas();
            }
            Toca::QuitarDestino => self.escribir_a(None),
            Toca::Enviar => self.enviar(),
            Toca::Pide(i) => {
                if let Some((_, pide)) = PIDE.get(i) {
                    self.preguntar(pide);
                    self.isla.escribir_en(Cuadro::Claude);
                }
            }
            Toca::Detener => self.detener(),
            Toca::Sesion => self.conectar(),
            Toca::Configurar if !self.isla.datos.sesion => self.conectar(),
            Toca::Configurar => self.abrir_ajustes(Some(Seccion::Claude)),
            Toca::Copiar => {
                if let Some(r) = &self.isla.datos.respuesta {
                    equipo::copiar(&r.texto);
                    self.nota("Respuesta copiada.");
                }
            }
            Toca::CerrarRespuesta => {
                self.cerrar_charla();
                self.poner_copiado("");
            }
            Toca::Chat(i) => {
                if let Some(f) = self.isla.datos.chats.get(i).cloned() {
                    if !self.centro.charlas.puede(&f.sesion) {
                        self.ir_al_chat(&f.sesion);
                    } else {
                        self.escribir_a((!f.elegido).then_some(f.sesion));
                    }
                }
            }
            Toca::ChatMas(i) => {
                let Some(f) = self.isla.datos.chats.get(i).cloned() else { return };
                let pedido = self.centro.charlas.pedidos.iter().find(|p| p.quien.sesion == f.sesion).map(|p| p.id);
                if let Some(id) = pedido {
                    self.mostrar_solicitud(id, false);
                } else if self.centro.charlas.en_cola(&f.sesion) > 0 {
                    self.centro.charlas.cancelar_mensajes(&f.sesion);
                    self.tras_charlas();
                } else {
                    self.ir_al_chat(&f.sesion);
                }
            }
            Toca::Aviso(id) => {
                if self.ir_al_aviso(id) {
                    self.isla.cerrar();
                }
            }
            Toca::QuitarAviso(id) => {
                self.centro.charlas.quitar(id);
                self.tras_charlas();
            }
            Toca::Decidir(d) => self.decide(d),
            Toca::Opcion(i) => self.opcion(i),
            Toca::OtraRespuesta => self.otra_respuesta(),
            Toca::Despues => self.guardar_solicitud(),
            _ => self.toca_franja(t),
        }
    }

    fn conectar(&mut self) {
        let si = self.iniciar_sesion();
        self.nota(if si { "Se abrió tu navegador: entra ahí con tu cuenta de Claude." } else { "Para conectar tu cuenta necesitas tener Claude Code instalado en este equipo." });
    }

    pub(super) fn ir_al_chat(&mut self, sesion: &str) {
        if self.centro.charlas.chat(sesion).is_some_and(|c| abrir_chat(&c.quien)) {
            self.isla.cerrar();
        }
    }
    pub(super) fn ir_al_aviso(&mut self, id: u64) -> bool {
        self.centro.charlas.avisos.iter().find(|a| a.id == id).is_some_and(|a| abrir_chat(&a.quien))
    }

    // --- Permisos y preguntas ---

    pub(super) fn mostrar_solicitud(&mut self, id: u64, sola: bool) {
        let ahora = Instant::now();
        let ch = &mut self.centro.charla;
        if ch.pide.as_ref().is_none_or(|p| p.id != id) {
            ch.pide = Some(Pidiendo { id, respuestas: vec![], marcadas: vec![], armada: ahora, plegar: ahora, vigila: ahora, en_claude: true });
            self.isla.datos.campos.get_mut(&Cuadro::OtraRespuesta).expect("está").limpiar();
        }
        ch.vistas.insert(id);
        if let Some(p) = &mut ch.pide {
            (p.armada, p.plegar, p.vigila, p.en_claude) = (ahora + ARMAR, ahora + DURA, ahora + VIGILA, true);
        }
        self.pintar_solicitud();
        self.isla.fijar_franja(SOLICITUD, true);
        if sola {
            self.sonar(Sonido::Pregunta);
        }
    }

    fn pintar_solicitud(&mut self) {
        let Some(p) = &self.centro.charla.pide else { return };
        let pedidos = &self.centro.charlas.pedidos;
        let Some(q) = pedidos.iter().find(|x| x.id == p.id) else { return };
        let mut partes = vec![q.solicitud.titulo.clone(), q.solicitud.nota.clone()];
        if pedidos.len() > 1 {
            partes.push(format!("hay {} esperando", pedidos.len()));
        }
        partes.retain(|t| !t.is_empty());
        self.isla.datos.pide = Some(Pide {
            id: p.id, chat: q.quien.nombre.clone(), detalle: partes.join(" · "), solicitud: q.solicitud.clone(), parte: p.respuestas.len(), marcadas: p.marcadas.clone(), armando: Instant::now() < p.armada,
            agente: q.agente, leida: q.leida, cambio: q.agente && self.centro.taller.todos.peticion(p.id).is_some_and(|x| x.1.es_cambio()),
        });
        self.isla.sucio = true;
    }

    /// La guarda sin responder: sigue en la lista de chats.
    pub(super) fn guardar_solicitud(&mut self) {
        self.centro.charla.pide = None;
        if self.isla.datos.foco == Some(Cuadro::OtraRespuesta) {
            self.devolver_foco();
        }
        self.isla.fijar_franja(SOLICITUD, false);
        self.soltar_isla();
    }

    pub(super) fn siguiente_solicitud(&mut self) {
        // Con su panel abierto, lo que piden los agentes ya está a la vista.
        if self.paneles.vista() == Some(Vista::Agentes) {
            self.centro.charla.vistas.extend(self.centro.charlas.pedidos.iter().filter(|p| p.agente).map(|p| p.id));
        }
        let ch = &self.centro.charla;
        if ch.pide.is_some() || self.isla.franja[ANOTAR] || !self.centro.presente {
            return;
        }
        let id = self.centro.charlas.pedidos.iter().map(|p| p.id).find(|id| ch.aptas.contains(id) && !ch.vistas.contains(id));
        if let Some(id) = id {
            self.mostrar_solicitud(id, true);
        }
    }

    fn vigilar_solicitud(&mut self, ahora: Instant) {
        let Some(p) = &mut self.centro.charla.pide else { return };
        let armando = ahora < p.armada;
        if self.isla.datos.pide.as_ref().is_some_and(|q| q.armando != armando) {
            self.pintar_solicitud();
            return;
        }
        if ahora >= p.vigila {
            p.vigila = ahora + VIGILA;
            // Si la persona pasa a Claude, va a responder ahí: se guarda.
            let en_claude = !es_pedido(p.id) && origen_al_frente("claude-desktop");
            if en_claude && !std::mem::replace(&mut p.en_claude, en_claude) && !self.isla.cerca {
                return self.guardar_solicitud();
            }
            p.en_claude = en_claude;
        }
        if ahora >= p.plegar {
            let escribiendo = self.isla.datos.foco == Some(Cuadro::OtraRespuesta) && !self.isla.datos.campos[&Cuadro::OtraRespuesta].vacio();
            if self.isla.cerca || escribiendo {
                p.plegar = ahora + Duration::from_millis(1500);
            } else {
                self.guardar_solicitud();
            }
        }
    }

    fn armada(&self) -> bool {
        self.centro.charla.pide.as_ref().is_some_and(|p| Instant::now() >= p.armada)
    }

    fn decide(&mut self, d: Decide) {
        if !self.armada() {
            return;
        }
        match d {
            Decide::Permitir => self.decidir(Decision::Permitir),
            Decide::Negar => self.decidir(Decision::Negar),
            Decide::Cambios => {
                if let Some(id) = self.centro.charla.id_pedido() {
                    self.dejar_cambios(id);
                    self.decidir(Decision::Permitir);
                }
            }
            Decide::Completo => {
                let Some(id) = self.centro.charla.id_pedido() else { return };
                if self.ver_completo(id)
                    && let Some(p) = &mut self.centro.charla.pide
                {
                    p.plegar = Instant::now() + LEYENDO;
                }
                self.pintar_solicitud();
            }
            Decide::Listo => {
                let elegidas = self.elegidas();
                if !elegidas.is_empty() {
                    self.contestar(elegidas.join(", "));
                }
            }
            Decide::Abrir => {
                let id = self.centro.charla.pide.as_ref().map(|p| p.id);
                if let Some(p) = self.centro.charlas.pedidos.iter().find(|p| Some(p.id) == id) {
                    abrir_chat(&p.quien);
                }
                self.guardar_solicitud();
                self.isla.cerrar();
            }
        }
    }

    /// Los nombres de las opciones marcadas.
    fn elegidas(&self) -> Vec<String> {
        let Some(q) = &self.isla.datos.pide else { return vec![] };
        q.solicitud.preguntas.get(q.parte).map_or(vec![], |p| q.marcadas.iter().filter_map(|i| p.opciones.get(*i)).map(|o| o.nombre.clone()).collect())
    }

    fn opcion(&mut self, i: usize) {
        let Some(q) = self.isla.datos.pide.as_ref().filter(|_| self.armada()) else { return };
        let Some(parte) = q.solicitud.preguntas.get(q.parte) else { return };
        if !parte.varias {
            if let Some(n) = parte.opciones.get(i).map(|o| o.nombre.clone()) {
                self.contestar(n);
            }
            return;
        }
        if let Some(p) = &mut self.centro.charla.pide {
            match p.marcadas.iter().position(|m| *m == i) {
                Some(n) => { p.marcadas.remove(n); }
                None => p.marcadas.push(i),
            }
        }
        self.sonar(Sonido::Toque);
        self.pintar_solicitud();
    }

    pub(super) fn otra_respuesta(&mut self) {
        let otra = self.isla.datos.campos[&Cuadro::OtraRespuesta].texto().trim().to_string();
        if otra.is_empty() || self.isla.datos.pide.as_ref().is_none_or(|q| q.solicitud.tipo != Clase::Pregunta) {
            return;
        }
        let mut todas = self.elegidas();
        todas.push(otra);
        self.contestar(todas.join(", "));
    }

    /// Responde una parte de la pregunta y pasa a la siguiente, o envía todo.
    fn contestar(&mut self, texto: String) {
        let cuantas = self.isla.datos.pide.as_ref().map_or(0, |q| q.solicitud.preguntas.len());
        self.isla.datos.campos.get_mut(&Cuadro::OtraRespuesta).expect("está").limpiar();
        self.isla.datos.bajan.remove(&Lista::Opciones);
        let Some(p) = &mut self.centro.charla.pide else { return };
        p.respuestas.push(texto);
        p.marcadas.clear();
        if p.respuestas.len() < cuantas {
            p.armada = Instant::now() + ARMAR;
            self.sonar(Sonido::Toque);
            self.pintar_solicitud();
        } else {
            let respuestas = std::mem::take(&mut p.respuestas);
            self.decidir(Decision::Respuestas(respuestas));
        }
    }

    fn decidir(&mut self, d: Decision) {
        let Some(id) = self.centro.charla.pide.as_ref().map(|p| p.id) else { return };
        if self.centro.charlas.decidir(id, &d, equipo::ms()) {
            self.sonar(if matches!(d, Decision::Negar) { Sonido::Toque } else { Sonido::Hecha });
        }
        self.guardar_solicitud(); // si no se pudo, ya se había respondido en Claude
        self.tras_charlas();
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn solo_abre_lo_que_es_un_chat() {
        assert!(es_chat("local_2482ca76-b894-4671-94e4-bac1a6d5a799"));
        for malo in ["", "local_", "local_2482ca76-b894-4671-94e4-bac1a6d5a79", "local_2482ca76-b894-4671-94e4-bac1a6d5a7/9", "local_2482ca76b894-4671-94e4-bac1a6d5a7999", "../2482ca76-b894-4671-94e4-bac1a6d5a799"] {
            assert!(!es_chat(malo), "{malo}");
        }
    }

    #[test]
    fn sabe_de_quien_es_cada_ventana() {
        let v = |exe: &str, app_id: &str| Ventana { exe: exe.into(), app_id: app_id.into(), ..Default::default() };
        assert!(es_origen(&v("", "Claude_pzs8sxrjxfjjc!Claude"), "claude-desktop"));
        assert!(es_origen(&v(r"C:\x\Code.exe", ""), "claude-vscode") && !es_origen(&v(r"C:\x\Code.exe", ""), "claude-desktop"));
        assert!(!es_origen(&v(r"C:\x\cmd.exe", ""), "otra-cosa"));
    }
}
