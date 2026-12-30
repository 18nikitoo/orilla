//! Lo que cuenta Claude Code: los avisos, qué hace cada chat, qué pide y qué se le quiere
//! decir. Acá solo están las reglas; quién llega y cómo se contesta está en
//! servicios/avisos.rs. Los momentos van en milisegundos desde 1970.
use super::solicitudes::{Decision, Solicitud, describir, responder};
use regex_lite::Regex;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::LazyLock;

const MAX_AVISOS: usize = 30;
const MAX_CHATS: usize = 12;
const MAX_MENSAJE: usize = 8000;
const HORA: i64 = 3_600_000;
pub const PERMITE: &str = r#"{"hookSpecificOutput":{"decision":{"behavior":"allow"}}}"#;
const NIEGA: &str = r#"{"hookSpecificOutput":{"decision":{"behavior":"deny"}}}"#;
const VENCE: i64 = 2 * HORA; // un mensaje en espera no se entrega horas después

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clase {
    Listo,
    Permiso,
    Esperando,
}

/// De dónde viene: la conversación, el programa, el chat de la app de escritorio y su nombre.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quien {
    pub sesion: String,
    pub origen: String,
    pub chat: String,
    pub nombre: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Aviso {
    pub id: u64,
    pub quien: Quien,
    pub clase: Clase,
    pub titulo: String,
    pub detalle: String,
    pub fecha: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Haciendo {
    Listo,
    Trabajando,
    Pide,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chat {
    pub quien: Quien,
    pub estado: Haciendo,
    pub detalle: String,
    pub fecha: i64,
    responde: bool,
    entregado: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pedido {
    pub id: u64,
    pub quien: Quien,
    pub fecha: i64,
    pub solicitud: Solicitud,
    /// Claude Code ya avisó que sigue esperando.
    pub sigue: bool,
    /// Lo pide un agente de Orilla, no un chat.
    pub agente: bool,
    /// Era muy largo y se abrió completo aparte: ya se puede decidir.
    pub leida: bool,
    herramienta: String,
    datos: Value,
}

struct Mensaje {
    sesion: String,
    texto: String,
    fecha: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Envio {
    Enviado,
    /// Se entrega cuando Claude termine.
    Espera,
    Cerrado,
}

#[derive(Default)]
pub struct Charlas {
    pub avisos: Vec<Aviso>,
    pub pedidos: Vec<Pedido>,
    /// "Responder desde Orilla" encendido.
    pub activo: bool,
    /// Qué contestar a quien espera: (conexión, texto). None: sin decisión.
    pub respuestas: Vec<(u64, Option<String>)>,
    trabajando: HashMap<String, String>,
    terminadas: Vec<i64>,
    chats: Vec<Chat>,
    esperas: HashMap<String, u64>,
    cola: Vec<Mensaje>,
    cuenta: u64,
}

pub fn corto(t: &str, n: usize) -> String {
    let s = t.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > n { s.chars().take(n - 1).chain(['…']).collect() } else { s }
}

/// Quita las marcas de Markdown: el aviso muestra texto plano.
pub fn sin_formato(t: &str) -> String {
    static ENLACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[([^\]]+)\]\([^)]*\)").expect("enlace"));
    let t = ENLACE.replace_all(t, "$1").replace("**", "").replace('`', "");
    t.lines().map(|l| l.trim_start_matches('#').trim_start()).collect::<Vec<_>>().join("\n")
}

/// Los chats sin carpeta trabajan en una inventada por la app: su nombre no dice nada.
pub fn proyecto(carpeta: &str) -> String {
    let nombre = carpeta.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or("");
    let inventada = nombre.strip_prefix("scratch-").is_some_and(|r| r.len() > 4 && r.as_bytes()[..4].iter().all(u8::is_ascii_digit) && r.as_bytes()[4] == b'-');
    if nombre.is_empty() || inventada { "Claude Code".into() } else { nombre.into() }
}

impl Charlas {
    fn id(&mut self) -> u64 {
        self.cuenta += 1;
        self.cuenta
    }

    pub fn trabajan(&self) -> usize {
        self.trabajando.len()
    }
    pub fn terminadas_desde(&self, fecha: i64) -> usize {
        self.terminadas.iter().filter(|f| **f >= fecha).count()
    }
    pub fn quitar(&mut self, id: u64) {
        self.avisos.retain(|a| a.id != id);
    }

    /// d: lo que Claude Code le pasa a su hook. Devuelve el aviso nuevo, si lo hubo.
    pub fn suceso(&mut self, d: &Value, quien: Quien, t: i64) -> Option<Aviso> {
        let dato = |k: &str| d[k].as_str().unwrap_or("");
        let tipo = dato("hook_event_name").to_string();
        let sesion = quien.sesion.clone();
        let ultimo = || Some(corto(&sin_formato(&dato("last_assistant_message").chars().take(300).collect::<String>()), 120)).filter(|t| !t.is_empty()).unwrap_or("Claude terminó de responder".into());
        let mut nuevo = None;
        match tipo.as_str() {
            "UserPromptSubmit" => {
                self.trabajando.insert(sesion.clone(), quien.nombre.clone());
                // Si había un aviso pendiente de esa sesión, ya se respondió.
                self.avisos.retain(|a| a.quien.sesion != sesion || a.clase == Clase::Listo);
            }
            "Stop" => {
                self.trabajando.remove(&sesion);
                self.terminadas.push(t);
                if self.terminadas.len() > 200 {
                    self.terminadas.remove(0);
                }
                self.avisos.retain(|a| a.quien.sesion != sesion || a.clase == Clase::Listo);
                nuevo = Some((Clase::Listo, "Tarea terminada", ultimo()));
            }
            "Notification" => {
                let mensaje = dato("message").chars().take(300).collect::<String>();
                let m = mensaje.to_lowercase();
                // Para Claude Code, una pregunta con opciones o un plan también son permisos.
                let pide = mensaje.split_once("permission to use ").map(|(_, r)| r.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect::<String>()).filter(|p| !p.is_empty());
                let consulta = match pide.as_deref() { Some("AskUserQuestion") => Some("Tiene una pregunta para ti"), Some("ExitPlanMode") => Some("Tiene un plan para que lo revises"), _ => None };
                let clase = dato("notification_type");
                let permiso = consulta.is_none() && (clase == "permission_prompt" || ["permis", "approv"].iter().any(|p| m.contains(p)));
                let esperando = consulta.is_some() || clase == "idle_prompt" || ["waiting", "esperando"].iter().any(|p| m.contains(p));
                if (permiso || consulta.is_some()) && self.pedidos.iter().any(|p| p.quien.sesion == sesion) {
                    // Se responde desde la isla.
                    self.pedidos.iter_mut().filter(|p| p.quien.sesion == sesion).for_each(|p| p.sigue = true);
                    return None;
                }
                if permiso {
                    let detalle = pide.map(|p| format!("Quiere usar {p}")).unwrap_or_else(|| corto(&mensaje, 120));
                    nuevo = Some((Clase::Permiso, "Claude necesita tu permiso", if detalle.is_empty() { "Revisa Claude Code".into() } else { detalle }));
                } else if esperando {
                    let detalle = consulta.map_or_else(|| corto(&mensaje, 120), String::from);
                    nuevo = Some((Clase::Esperando, "Esperando tu respuesta", if detalle.is_empty() { "Claude espera tu mensaje".into() } else { detalle }));
                }
                if let Some((clase, ..)) = nuevo {
                    self.avisos.retain(|a| a.quien.sesion != sesion || a.clase != clase);
                }
                if permiso || consulta.is_some() {
                    self.trabajando.remove(&sesion);
                }
            }
            "SessionEnd" => {
                self.trabajando.remove(&sesion);
            }
            _ => return None,
        }
        let aviso = nuevo.map(|(clase, titulo, detalle)| Aviso { id: self.id(), quien: quien.clone(), clase, titulo: titulo.into(), detalle, fecha: t });
        if let Some(a) = &aviso {
            self.avisos.insert(0, a.clone());
            self.avisos.truncate(MAX_AVISOS);
        }
        if quien.origen == "claude-desktop" {
            self.en_chat(&tipo, quien, if tipo == "Stop" { ultimo() } else { String::new() }, t);
        }
        aviso
    }

    fn en_chat(&mut self, tipo: &str, quien: Quien, detalle: String, t: i64) {
        let sesion = quien.sesion.clone();
        if tipo != "Notification" {
            self.retirar(|p| p.quien.sesion == sesion, t);
        }
        match tipo {
            "UserPromptSubmit" => {
                self.soltar(&sesion); // escribió en Claude: el próximo final trae otra espera
                self.anotar(&quien, Haciendo::Trabajando, detalle, t);
            }
            // Si recién se le entregó un mensaje, este final es el anterior.
            "Stop" if self.chat(&sesion).is_none_or(|c| t - c.entregado > 1500) => {
                self.anotar(&quien, Haciendo::Listo, detalle, t);
            }
            "SessionEnd" => {
                self.soltar(&sesion);
                self.chats.retain(|c| c.quien.sesion != sesion);
            }
            _ => {}
        }
    }

    // --- Chats ---

    pub fn chat(&self, sesion: &str) -> Option<&Chat> {
        self.chats.iter().find(|c| c.quien.sesion == sesion)
    }

    fn anotar(&mut self, quien: &Quien, estado: Haciendo, detalle: String, t: i64) -> &mut Chat {
        // Con el tiempo no se acumulan chats viejos.
        self.chats.retain(|c| t - c.fecha <= 24 * HORA || self.esperas.contains_key(&c.quien.sesion));
        let i = self.chats.iter().position(|c| c.quien.sesion == quien.sesion).unwrap_or_else(|| {
            self.chats.push(Chat { quien: quien.clone(), estado, detalle: String::new(), fecha: t, responde: false, entregado: 0 });
            self.chats.len() - 1
        });
        let c = &mut self.chats[i];
        (c.quien, c.estado, c.detalle, c.fecha) = (quien.clone(), estado, detalle, t);
        c
    }

    /// Los que se muestran, del más reciente al más antiguo.
    pub fn lista(&self) -> Vec<&Chat> {
        let mut l: Vec<&Chat> = self.chats.iter().filter(|_| self.activo).collect();
        l.sort_by_key(|c| std::cmp::Reverse(c.fecha));
        l.truncate(MAX_CHATS);
        l
    }
    /// ¿Se le puede escribir?
    pub fn puede(&self, sesion: &str) -> bool {
        self.activo && (self.esperas.contains_key(sesion) || self.chat(sesion).is_some_and(|c| c.responde))
    }
    pub fn en_cola(&self, sesion: &str) -> usize {
        self.cola.iter().filter(|m| m.sesion == sesion).count()
    }

    // --- Permisos y preguntas ---

    /// id: la conexión que queda esperando. true si hay que mostrarlo.
    pub fn pedir(&mut self, id: u64, d: &Value, quien: Quien, t: i64) -> bool {
        if !self.activo {
            self.respuestas.push((id, None));
            return false;
        }
        let herramienta = d["tool_name"].as_str().unwrap_or("").to_string();
        let datos = if d["tool_input"].is_null() { json!({}) } else { d["tool_input"].clone() };
        let solicitud = describir(&herramienta, &datos);
        self.anotar(&quien, Haciendo::Pide, solicitud.titulo.clone(), t);
        self.pedidos.push(Pedido { id, quien, fecha: t, solicitud, sigue: false, agente: false, leida: false, herramienta, datos });
        true
    }

    /// Lo que pide un agente de Orilla: se muestra aunque no se respondan los chats desde aquí.
    pub fn pedir_agente(&mut self, id: u64, herramienta: &str, datos: &Value, quien: Quien, t: i64) {
        let solicitud = describir(herramienta, datos);
        self.pedidos.push(Pedido { id, quien, fecha: t, solicitud, sigue: true, agente: true, leida: false, herramienta: herramienta.into(), datos: datos.clone() });
    }

    /// Se abrió completo aparte, para leerlo.
    pub fn leida(&mut self, id: u64) {
        if let Some(p) = self.pedidos.iter_mut().find(|p| p.id == id && p.agente) {
            p.leida = true;
        }
    }

    fn sacar(&mut self, id: u64, t: i64) -> Option<Pedido> {
        let p = self.pedidos.remove(self.pedidos.iter().position(|p| p.id == id)?);
        let sesion = &p.quien.sesion;
        if self.chat(sesion).is_some_and(|c| c.estado == Haciendo::Pide) && !self.pedidos.iter().any(|x| x.quien.sesion == *sesion) {
            self.anotar(&p.quien, Haciendo::Trabajando, String::new(), t);
        }
        Some(p)
    }

    fn retirar(&mut self, cual: impl Fn(&Pedido) -> bool, t: i64) {
        for id in self.pedidos.iter().filter(|p| cual(p)).map(|p| p.id).collect::<Vec<_>>() {
            self.sacar(id, t);
            self.respuestas.push((id, None));
        }
    }
    /// Se respondió en Claude: su historial ya trae el resultado.
    pub fn resuelta(&mut self, id: u64, t: i64) {
        self.retirar(|p| p.id == id, t);
    }

    pub fn decidir(&mut self, id: u64, decision: &Decision, t: i64) -> bool {
        let Some(p) = self.pedidos.iter().find(|p| p.id == id) else { return false };
        let salida = match decision {
            Decision::Permitir if p.leida => Some(PERMITE.to_string()),
            Decision::Negar if p.agente => Some(NIEGA.to_string()),
            _ => responder(&p.herramienta, &p.datos, decision),
        };
        let Some(salida) = salida else { return false };
        self.sacar(id, t);
        self.respuestas.push((id, Some(salida)));
        true
    }

    // --- Mensajes ---

    fn soltar(&mut self, sesion: &str) {
        if let Some(id) = self.esperas.remove(sesion) {
            self.respuestas.push((id, None));
        }
    }

    /// Un chat terminó y espera por si la persona le escribe.
    pub fn esperar(&mut self, id: u64, quien: Quien, ultimo: &str, t: i64) {
        self.soltar(&quien.sesion);
        let detalle = Some(corto(&sin_formato(ultimo), 120)).filter(|t| !t.is_empty()).unwrap_or("Claude terminó de responder".into());
        self.anotar(&quien, Haciendo::Listo, detalle, t).responde = true;
        self.esperas.insert(quien.sesion.clone(), id);
        self.entregar(&quien.sesion, t);
    }

    /// Quien esperaba se fue: se canceló, o ese chat ya no está abierto.
    pub fn corte(&mut self, id: u64, t: i64) {
        self.sacar(id, t);
        if let Some(sesion) = self.esperas.iter().find(|e| *e.1 == id).map(|e| e.0.clone()) {
            self.esperas.remove(&sesion);
            if let Some(c) = self.chats.iter_mut().find(|c| c.quien.sesion == sesion) {
                c.responde = false;
            }
        }
    }

    fn entregar(&mut self, sesion: &str, t: i64) -> bool {
        self.cola.retain(|m| t - m.fecha < VENCE);
        if self.en_cola(sesion) == 0 {
            return false;
        }
        let Some(id) = self.esperas.remove(sesion) else { return false };
        let texto = self.cola.iter().filter(|m| m.sesion == sesion).map(|m| m.texto.as_str()).collect::<Vec<_>>().join("\n\n");
        self.cola.retain(|m| m.sesion != sesion);
        self.respuestas.push((id, Some(texto)));
        if let Some(c) = self.chats.iter_mut().find(|c| c.quien.sesion == sesion) {
            (c.estado, c.detalle, c.entregado, c.fecha) = (Haciendo::Trabajando, String::new(), t, t);
        }
        true
    }

    pub fn escribir(&mut self, sesion: &str, texto: &str, t: i64) -> Envio {
        let texto: String = texto.trim().chars().take(MAX_MENSAJE).collect();
        if texto.is_empty() || !self.puede(sesion) {
            return Envio::Cerrado;
        }
        self.cola.push(Mensaje { sesion: sesion.into(), texto, fecha: t });
        if self.entregar(sesion, t) { Envio::Enviado } else { Envio::Espera }
    }

    pub fn cancelar_mensajes(&mut self, sesion: &str) {
        self.cola.retain(|m| m.sesion != sesion);
    }

    /// Para no perder los mensajes en espera si Orilla se cierra.
    pub fn guardar_cola(&self) -> Value {
        self.cola.iter().map(|m| json!({ "sesion": m.sesion, "texto": m.texto, "fecha": m.fecha })).collect()
    }
    pub fn leer_cola(&mut self, v: &Value, t: i64) {
        self.cola = v.as_array().into_iter().flatten().filter_map(|m| {
            let fecha = m["fecha"].as_f64()? as i64;
            (t - fecha < VENCE).then_some(Mensaje { sesion: m["sesion"].as_str()?.into(), texto: m["texto"].as_str()?.into(), fecha })
        }).collect();
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn q(s: &str) -> Quien {
        Quien { sesion: s.into(), origen: "claude-desktop".into(), chat: String::new(), nombre: format!("Chat {s}") }
    }
    fn ev(tipo: &str) -> Value {
        json!({ "hook_event_name": tipo, "last_assistant_message": "# Listo\n**Quedó** en `a.js`, [ver](http://x)" })
    }
    fn nuevas() -> Charlas {
        Charlas { activo: true, ..Default::default() }
    }

    #[test]
    fn avisa_cuando_termina_y_limpia_lo_respondido() {
        let mut c = nuevas();
        assert!(c.suceso(&ev("UserPromptSubmit"), q("a"), 0).is_none());
        assert_eq!((c.trabajan(), c.lista()[0].estado), (1, Haciendo::Trabajando));
        let n = c.suceso(&json!({ "hook_event_name": "Notification", "message": "Claude needs your permission to use Bash" }), q("a"), 1).unwrap();
        assert_eq!((n.clase, n.detalle.as_str()), (Clase::Permiso, "Quiere usar Bash"));
        c.suceso(&ev("UserPromptSubmit"), q("a"), 2);
        assert!(c.avisos.is_empty());
        let n = c.suceso(&ev("Stop"), q("a"), 3).unwrap();
        assert_eq!((n.clase, n.detalle.as_str(), c.trabajan()), (Clase::Listo, "Listo Quedó en a.js, ver", 0));
        assert_eq!((c.terminadas_desde(3), c.terminadas_desde(4)), (1, 0));
        let n = c.suceso(&json!({ "hook_event_name": "Notification", "message": "permission to use AskUserQuestion" }), q("a"), 4).unwrap();
        assert_eq!((n.clase, n.detalle.as_str()), (Clase::Esperando, "Tiene una pregunta para ti"));
        assert!(c.suceso(&json!({ "hook_event_name": "Notification", "message": "hola" }), q("a"), 5).is_none());
    }

    #[test]
    fn un_permiso_se_decide_una_vez() {
        let mut c = nuevas();
        let d = json!({ "tool_name": "Bash", "tool_input": { "command": "ls" } });
        assert!(c.pedir(7, &d, q("a"), 0));
        assert_eq!(c.lista()[0].estado, Haciendo::Pide);
        assert!(c.suceso(&json!({ "hook_event_name": "Notification", "message": "permission to use Bash" }), q("a"), 1).is_none() && c.pedidos[0].sigue);
        assert!(c.decidir(7, &Decision::Permitir, 2) && !c.decidir(7, &Decision::Permitir, 2));
        assert!(c.respuestas.len() == 1 && c.respuestas[0].1.as_ref().unwrap().contains("allow"));
        assert_eq!(c.lista()[0].estado, Haciendo::Trabajando);
        // Responderlo en Claude lo retira, sin decisión.
        c.pedir(8, &d, q("a"), 3);
        c.resuelta(8, 4);
        assert_eq!((c.pedidos.len(), c.respuestas.pop()), (0, Some((8, None))));
        c.activo = false;
        assert!(!c.pedir(9, &d, q("a"), 5) && c.respuestas.pop() == Some((9, None)));
    }

    #[test]
    fn un_mensaje_espera_a_que_claude_termine() {
        let mut c = nuevas();
        assert_eq!(c.escribir("a", "hola", 0), Envio::Cerrado);
        c.esperar(1, q("a"), "fin", 0);
        assert_eq!(c.escribir("a", " hola ", 10), Envio::Enviado);
        assert_eq!(c.respuestas.pop(), Some((1, Some("hola".into()))));
        c.suceso(&ev("Stop"), q("a"), 100); // el final anterior, recién llegado
        assert_eq!(c.lista()[0].estado, Haciendo::Trabajando);
        assert_eq!((c.escribir("a", "uno", 200), c.escribir("a", "dos", 300), c.en_cola("a")), (Envio::Espera, Envio::Espera, 2));
        let guardada = c.guardar_cola();
        c.leer_cola(&guardada, 400);
        c.esperar(2, q("a"), "fin", 500);
        assert_eq!(c.respuestas.pop(), Some((2, Some("uno\n\ndos".into()))));
        c.leer_cola(&guardada, VENCE + 1000);
        assert_eq!(c.en_cola("a"), 0);
        // Al cerrar el chat ya no se le puede escribir.
        c.esperar(3, q("a"), "fin", 600);
        c.corte(3, 700);
        assert!(!c.puede("a") && c.escribir("a", "x", 800) == Envio::Cerrado);
    }

    #[test]
    fn el_proyecto_sale_de_la_carpeta() {
        assert_eq!(proyecto(r"C:\Users\x\mi-web\"), "mi-web");
        assert_eq!(proyecto(r"C:\t\scratch-2026-12-21-abc"), "Claude Code");
        assert_eq!(proyecto(""), "Claude Code");
        assert_eq!(corto("a  b\nc", 4), "a b…");
    }

    #[test]
    fn lo_que_pide_un_agente_no_depende_de_los_chats() {
        let mut c = Charlas::default(); // sin "Responder desde Orilla"
        let largo = json!({ "command": "x".repeat(9000) });
        c.pedir_agente(7, "Bash", &largo, Quien::default(), 0);
        assert!(!c.decidir(7, &Decision::Permitir, 0)); // no se alcanza a leer
        c.leida(7);
        assert!(c.decidir(7, &Decision::Permitir, 0) && c.respuestas[0].1.as_ref().unwrap().contains("allow") && c.lista().is_empty());
        c.pedir_agente(8, "AskUserQuestion", &json!({}), Quien::default(), 0);
        assert!(c.decidir(8, &Decision::Negar, 0) && c.respuestas[1].1.as_ref().unwrap().contains("deny"));
    }
}
