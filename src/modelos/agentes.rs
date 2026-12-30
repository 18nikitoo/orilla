//! Los agentes: encargos que Claude Code hace en un proyecto mientras la persona sigue en lo
//! suyo. Acá están las reglas: qué se entiende de lo que cuenta Claude Code (un suceso por
//! línea), qué pasos se muestran, qué se le contesta y qué se guarda. Quién lo echa a andar
//! está en servicios/agentes.rs. Los momentos van en milisegundos desde 1970.
use super::charlas::{corto, proyecto, sin_formato};
use super::solicitudes::{Solicitud, describir};
use regex_lite::{Captures, Regex};
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAX_A_LA_VEZ: usize = 3;
pub const MAX_ENCARGO: usize = 8000;
const MAX_GUARDADOS: usize = 20;
const MAX_PASOS: usize = 60;
const MAX_RESUMEN: usize = 8000;
/// De cada conversación, lo último que se dijo.
const MAX_DICHOS: usize = 40;
/// Los permisos de los agentes no se confunden con los de los chats.
const PRIMERO: u64 = 1 << 40;
/// ¿Lo pide un agente, o un chat?
pub fn es_pedido(id: u64) -> bool {
    id >= PRIMERO
}
pub const NO_PERMITIO: &str = "La persona no lo permitió.";
/// Que un botón aparezca justo bajo el mouse no es un clic.
pub const ARMAR: i64 = 700;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estado {
    Trabajando,
    Listo,
    Fallo,
    Detenido,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hace {
    Lee,
    Busca,
    Cambia,
    Escribe,
    Ejecuta,
    Pagina,
    Internet,
    Delega,
    /// Le pregunta a otro agente del equipo.
    Consulta,
    Usa,
}

/// Algo que hizo o está haciendo. Lo seguido y parecido queda en uno solo.
#[derive(Clone, Debug, PartialEq)]
pub struct Paso {
    pub hace: Hace,
    pub que: Vec<String>,
    faltan: usize,
    /// La persona dijo que no.
    pub negado: bool,
    pub mal: bool,
}

impl Paso {
    pub fn listo(&self) -> bool {
        self.faltan == 0
    }
    pub fn texto(&self) -> String {
        let (ahora, antes) = match self.hace {
            Hace::Lee => ("Leyendo", "Leyó"),
            Hace::Busca => return if self.listo() { "Buscó en el proyecto".into() } else { "Buscando en el proyecto".into() },
            Hace::Cambia => ("Cambiando", "Cambió"),
            Hace::Escribe => ("Escribiendo", "Escribió"),
            Hace::Ejecuta => ("Ejecutando", "Ejecutó"),
            Hace::Pagina => ("Leyendo", "Leyó"),
            Hace::Internet => return if self.listo() { "Buscó en internet".into() } else { "Buscando en internet".into() },
            Hace::Delega => ("Delegando:", "Delegó:"),
            Hace::Consulta => ("Consultando a", "Consultó a"),
            Hace::Usa => ("Usando", "Usó"),
        };
        let ultimo = self.que.last().map_or("", String::as_str);
        if self.negado {
            return format!("No permitido: {ultimo}");
        }
        match (self.listo(), self.que.len()) {
            (true, n) if n > 1 && self.hace == Hace::Consulta => format!("{antes} {}", self.que.join(" y ")),
            (false, _) => format!("{ahora} {ultimo}"),
            (true, 0 | 1) => format!("{antes} {ultimo}"),
            (true, n) => format!("{antes} {n} {}", match self.hace { Hace::Ejecuta => "comandos", Hace::Pagina => "páginas", Hace::Usa => "herramientas", Hace::Delega => "partes", _ => "archivos" }),
        }
    }
}

/// Lo que Claude Code pide para seguir.
#[derive(Clone, Debug, PartialEq)]
pub struct Peticion {
    pub id: u64,
    pub solicitud: Solicitud,
    pub desde: i64,
    pub herramienta: String,
    pub datos: Value,
    pide: String,
}

impl Peticion {
    pub fn es_cambio(&self) -> bool {
        archivo_que_cambia(&self.herramienta, &self.datos).is_some()
    }
    pub fn armada(&self, t: i64) -> bool {
        t - self.desde >= ARMAR
    }
}

/// El archivo que se quiere escribir. None: no es un cambio de archivo.
pub fn archivo_que_cambia<'a>(herramienta: &str, datos: &'a Value) -> Option<&'a str> {
    let clave = match herramienta { "Write" | "Edit" | "MultiEdit" => "file_path", "NotebookEdit" => "notebook_path", _ => return None };
    datos[clave].as_str().filter(|r| !r.is_empty())
}

/// Un mensaje de la conversación.
#[derive(Clone, Debug, PartialEq)]
pub struct Dicho {
    /// Lo escribió la persona.
    pub mio: bool,
    pub texto: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Agente {
    pub id: u64,
    /// Cuál de los agentes de la persona es. None: un encargo suelto.
    pub perfil: Option<u64>,
    /// Del más antiguo al más nuevo.
    pub dichos: Vec<Dicho>,
    /// La persona ya vio lo que contestó.
    pub leido: bool,
    /// La conversación de Claude Code. Vacía: todavía no parte.
    pub sesion: String,
    pub nombre: String,
    pub ruta: String,
    pub encargo: String,
    pub estado: Estado,
    pub pasos: Vec<Paso>,
    pub pide: Vec<Peticion>,
    pub resumen: String,
    pub inicio: i64,
    pub fin: i64,
    /// La persona dejó que cambie archivos del proyecto sin preguntar, en este encargo.
    pub cambios: bool,
    abiertas: Vec<(String, usize)>,
    dice: String,
}

impl Agente {
    pub fn trabaja(&self) -> bool {
        self.estado == Estado::Trabajando
    }
    /// Cómo se llama en la isla.
    pub fn clave(&self) -> String {
        format!("{CLAVE}{}", self.id)
    }
    /// Terminó su turno y le toca a la persona: con sus agentes se conversa, y un encargo suelto
    /// puede terminar preguntando algo.
    pub fn conversa(&self) -> bool {
        self.estado == Estado::Listo && (self.perfil.is_some() || self.resumen.chars().rev().take(300).any(|c| c == '?'))
    }
    /// Va entre los que terminaron. La conversación con un agente propio ya leída se abre desde su nombre.
    pub fn por_ver(&self) -> bool {
        !self.trabaja() && (self.perfil.is_none() || !self.leido)
    }
    fn dijo(&mut self, mio: bool, texto: &str) {
        self.dichos.push(Dicho { mio, texto: texto.into() });
        let sobra = self.dichos.len().saturating_sub(MAX_DICHOS);
        self.dichos.drain(..sobra);
    }

    /// Lo que se hace a la vez va junto; lo ya hecho se junta cuando empieza otro, así
    /// siempre se ve qué está haciendo ahora.
    fn paso(&mut self, id: String, hace: Hace, que: String) {
        if let [.., a, b] = &mut self.pasos[..]
            && a.hace == b.hace && [&*a, &*b].iter().all(|p| p.listo() && !p.negado && !p.mal)
        {
            let b = self.pasos.pop().expect("hay dos");
            let a = self.pasos.last_mut().expect("hay uno");
            a.que.retain(|q| !b.que.contains(q));
            a.que.extend(b.que);
        }
        let junta = self.pasos.last().is_some_and(|p| p.hace == hace && !p.negado && !p.mal && !p.listo());
        if !junta {
            if self.pasos.len() == MAX_PASOS {
                self.pasos.remove(0);
                self.abiertas.retain_mut(|a| { let queda = a.1 > 0; a.1 = a.1.saturating_sub(1); queda });
            }
            self.pasos.push(Paso { hace, que: vec![], faltan: 0, negado: false, mal: false });
        }
        let i = self.pasos.len() - 1;
        let p = &mut self.pasos[i];
        p.que.retain(|q| *q != que); // el mismo archivo dos veces es uno
        p.que.push(que);
        p.faltan += 1;
        self.abiertas.push((id, i));
    }

    fn resultado(&mut self, id: &str, mal: bool, negado: bool) {
        let Some(n) = self.abiertas.iter().position(|a| a.0 == id) else { return };
        let (_, i) = self.abiertas.remove(n);
        let p = &mut self.pasos[i];
        p.faltan = p.faltan.saturating_sub(1);
        if negado && p.que.len() > 1 {
            // Lo que se negó va aparte de lo que sí se hizo.
            let (hace, que) = (p.hace, p.que.pop().into_iter().collect());
            self.pasos.push(Paso { hace, que, faltan: 0, negado, mal });
        } else {
            p.negado |= negado;
            p.mal |= mal;
        }
    }

    fn cerrar(&mut self, estado: Estado, resumen: String, t: i64) {
        self.pasos.iter_mut().for_each(|p| p.faltan = 0);
        self.abiertas.clear();
        self.pide.clear();
        (self.estado, self.resumen, self.fin, self.cambios) = (estado, resumen, t, false);
    }
}

const CLAVE: &str = "agente-";
/// El agente con esa clave.
pub fn de_clave(t: &str) -> Option<u64> {
    t.strip_prefix(CLAVE)?.parse().ok()
}

// --- Lo que cuenta Claude Code ---

#[derive(Clone, Debug, PartialEq)]
pub enum Suceso {
    Parte(String),
    Paso { id: String, hace: Hace, que: String },
    Resultado { id: String, mal: bool, negado: bool },
    Dice(String),
    Pide { pide: String, herramienta: String, datos: Value },
    /// Ya no hace falta que se responda.
    YaNo(String),
    /// Terminó su encargo. bien: sin errores.
    Fin { bien: bool, texto: String },
    /// El programa se cerró, con lo último que dijo.
    Cerro(String),
}

fn que_hace(herramienta: &str, d: &Value) -> Option<(Hace, String)> {
    let dato = |k: &str| d[k].as_str().unwrap_or("");
    let archivo = |k: &str| corto(dato(k).rsplit(['\\', '/']).next().unwrap_or(""), 60);
    Some(match herramienta {
        "Read" => (Hace::Lee, archivo("file_path")),
        "Glob" | "Grep" | "LS" => (Hace::Busca, String::new()),
        "Edit" | "MultiEdit" => (Hace::Cambia, archivo("file_path")),
        "NotebookEdit" => (Hace::Cambia, archivo("notebook_path")),
        "Write" => (Hace::Escribe, archivo("file_path")),
        "Bash" | "PowerShell" => (Hace::Ejecuta, corto(dato("command").lines().next().unwrap_or(""), 80)),
        "WebFetch" => (Hace::Pagina, corto(dato("url").split("//").last().and_then(|r| r.split('/').next()).unwrap_or(""), 60)),
        "WebSearch" => (Hace::Internet, String::new()),
        // Con los suyos no hay a quién nombrar: los de un complemento llevan dos puntos.
        "Task" | "Agent" if !matches!(dato("subagent_type"), "" | "general-purpose" | "claude" | "fork" | "Explore" | "Plan") && !dato("subagent_type").contains(':') => (Hace::Consulta, dato("subagent_type").into()),
        "Task" | "Agent" => (Hace::Delega, corto(dato("description"), 60)),
        "Skill" => (Hace::Usa, corto(dato("skill"), 60)),
        // Su propia lista de tareas y lo que pregunta no son pasos.
        "TodoWrite" | "TaskCreate" | "TaskUpdate" | "TaskList" | "TaskGet" | "ToolSearch" | "AskUserQuestion" => return None,
        otra => (Hace::Usa, corto(otra.rsplit("__").next().unwrap_or(otra), 60)),
    })
}

/// Una línea de Claude Code. Lo que no se conoce se ignora.
pub fn entender(linea: &str) -> Vec<Suceso> {
    let Ok(v) = serde_json::from_str::<Value>(linea) else { return vec![] };
    let t = |x: &Value| x.as_str().unwrap_or("").to_string();
    // Lo de adentro de una parte que delegó no se detalla.
    let propio = v["parent_tool_use_id"].is_null();
    let partes = || v["message"]["content"].as_array().into_iter().flatten();
    match v["type"].as_str().unwrap_or("") {
        "system" if v["subtype"] == "init" => vec![Suceso::Parte(t(&v["session_id"]))],
        "assistant" if propio => partes().filter_map(|c| match c["type"].as_str()? {
            "tool_use" => que_hace(c["name"].as_str()?, &c["input"]).map(|(hace, que)| Suceso::Paso { id: t(&c["id"]), hace, que }),
            "text" => Some(Suceso::Dice(t(&c["text"]))),
            _ => None,
        }).collect(),
        "user" if propio => partes().filter(|c| c["type"] == "tool_result").map(|c| {
            let texto = c["content"].as_str().or_else(|| c["content"][0]["text"].as_str()).unwrap_or("");
            Suceso::Resultado { id: t(&c["tool_use_id"]), mal: c["is_error"] == true, negado: c["is_error"] == true && texto.contains(NO_PERMITIO) }
        }).collect(),
        "control_request" if v["request"]["subtype"] == "can_use_tool" => {
            let r = &v["request"];
            vec![Suceso::Pide { pide: t(&v["request_id"]), herramienta: t(&r["tool_name"]), datos: if r["input"].is_null() { json!({}) } else { r["input"].clone() } }]
        }
        "control_cancel_request" => vec![Suceso::YaNo(t(&v["request_id"]))],
        "result" => {
            let texto = v["result"].as_str().map(String::from).or_else(|| v["errors"][0].as_str().map(String::from)).unwrap_or_default();
            vec![Suceso::Fin { bien: v["is_error"] != true && v["subtype"].as_str().is_none_or(|s| s == "success"), texto }]
        }
        _ => vec![],
    }
}

/// Un enlace de Markdown, con su dirección a la vista: se toca ahí.
fn con_destinos(t: &str) -> String {
    static ENLACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[([^\]\n]+)\]\(<?([^)>\n]+)>?\)").expect("enlace"));
    ENLACE.replace_all(t, |c: &Captures| if c[1].trim_matches('`') == &c[2] { c[2].to_string() } else { format!("{}: {}", &c[1], &c[2]) }).into_owned()
}

/// Lo que se le manda para que parta.
pub fn mensaje(encargo: &str) -> String {
    json!({ "type": "user", "message": { "role": "user", "content": encargo }, "parent_tool_use_id": null, "session_id": "" }).to_string()
}

pub fn interrumpir() -> String {
    json!({ "type": "control_request", "request_id": "orilla-detener", "request": { "subtype": "interrupt" } }).to_string()
}

/// Por qué falló, en palabras de la persona.
fn por_que(t: &str) -> String {
    let m = t.to_lowercase();
    let tiene = |l: &[&str]| l.iter().any(|p| m.contains(p));
    let limpio = corto(&sin_formato(t), 300);
    if tiene(&["/login", "log in", "authenticat", "oauth"]) {
        "Inicia sesión con tu cuenta de Claude en Configuración y vuelve a lanzarlo.".into()
    } else if tiene(&["usage limit", "hit your limit", "limit reached", "session limit", "weekly limit"]) {
        format!("Se acabó tu límite de Claude: {limpio}")
    } else if limpio.is_empty() {
        "Claude Code se cerró antes de terminar.".into()
    } else {
        limpio
    }
}

// --- Todos ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Freno {
    /// Ya hay demasiados trabajando.
    Lleno,
    /// Otro trabaja en la misma carpeta: se pueden pisar.
    MismoProyecto,
}

/// Qué hay que hacer después de un suceso.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nuevo {
    Nada,
    Cambio,
    /// Cambió algo que hay que guardar.
    Guarda,
    Pide(u64),
    /// Ya no espera esa respuesta.
    YaNo(u64),
    Termino,
}

#[derive(Default)]
pub struct Agentes {
    /// Del más nuevo al más antiguo.
    pub todos: Vec<Agente>,
    cuenta: u64,
    pedidos: u64,
}

pub fn misma(a: &str, b: &str) -> bool {
    let limpia = |r: &str| r.replace('/', "\\").trim_end_matches('\\').to_lowercase();
    limpia(a) == limpia(b)
}

impl Agentes {
    pub fn de(&self, id: u64) -> Option<&Agente> {
        self.todos.iter().find(|a| a.id == id)
    }
    pub fn de_mut(&mut self, id: u64) -> Option<&mut Agente> {
        self.todos.iter_mut().find(|a| a.id == id)
    }
    /// (trabajan solos, esperan a la persona)
    pub fn cuantos(&self) -> (usize, usize) {
        let activos = self.todos.iter().filter(|a| a.trabaja());
        activos.fold((0, 0), |(t, e), a| if a.pide.is_empty() { (t + 1, e) } else { (t, e + 1) })
    }
    pub fn desde(&self, t: i64) -> usize {
        self.todos.iter().filter(|a| a.inicio >= t).count()
    }

    pub fn freno(&self, ruta: &str) -> Option<Freno> {
        let activos = || self.todos.iter().filter(|a| a.trabaja());
        if activos().count() >= MAX_A_LA_VEZ {
            return Some(Freno::Lleno);
        }
        activos().any(|a| misma(&a.ruta, ruta)).then_some(Freno::MismoProyecto)
    }

    pub fn nuevo(&mut self, nombre: &str, ruta: &str, encargo: &str, t: i64) -> u64 {
        self.cuenta += 1;
        let nombre = if nombre.is_empty() { proyecto(ruta) } else { nombre.into() };
        self.todos.insert(0, Agente {
            id: self.cuenta, perfil: None, dichos: vec![Dicho { mio: true, texto: encargo.into() }], leido: false, sesion: String::new(), nombre, ruta: ruta.into(), encargo: encargo.into(), estado: Estado::Trabajando, pasos: vec![], pide: vec![], resumen: String::new(),
            inicio: t, fin: 0, cambios: false, abiertas: vec![], dice: String::new(),
        });
        // Los que trabajan no se olvidan, y la última conversación con cada agente propio es lo
        // último que se va.
        while self.todos.len() > MAX_GUARDADOS {
            let vieja = |i: usize| self.todos[i].perfil.is_none_or(|p| self.todos[..i].iter().any(|a| a.perfil == Some(p)));
            let sueltos = (0..self.todos.len()).rev().filter(|i| !self.todos[*i].trabaja());
            let Some(i) = sueltos.clone().find(|i| vieja(*i)).or(sueltos.clone().next()) else { break };
            self.todos.remove(i);
        }
        self.cuenta
    }

    /// La última conversación con ese agente de la persona.
    pub fn con(&self, perfil: u64) -> Option<&Agente> {
        self.todos.iter().find(|a| a.perfil == Some(perfil))
    }
    /// Se eliminó: sus conversaciones quedan como encargos sueltos.
    pub fn sin_perfil(&mut self, perfil: u64) {
        self.todos.iter_mut().filter(|a| a.perfil == Some(perfil)).for_each(|a| a.perfil = None);
    }

    /// Otro encargo en la misma conversación.
    pub fn seguir(&mut self, id: u64, encargo: &str, t: i64) -> bool {
        let Some(i) = self.todos.iter().position(|a| a.id == id && !a.trabaja()) else { return false };
        let mut a = self.todos.remove(i);
        (a.encargo, a.estado, a.inicio, a.fin) = (encargo.into(), Estado::Trabajando, t, 0);
        a.pasos.clear();
        a.resumen.clear();
        a.dice.clear();
        a.leido = false;
        a.dijo(true, encargo);
        self.todos.insert(0, a);
        true
    }

    pub fn detener(&mut self, id: u64, t: i64) {
        if let Some(a) = self.de_mut(id).filter(|a| a.trabaja()) {
            a.cerrar(Estado::Detenido, "Lo detuviste.".into(), t);
        }
    }

    pub fn quitar(&mut self, id: u64) {
        self.todos.retain(|a| a.id != id || a.trabaja());
    }
    /// Las conversaciones con los agentes propios solo dejan de estar a la vista.
    pub fn limpiar(&mut self) {
        self.todos.retain(|a| a.trabaja() || a.perfil.is_some());
        self.todos.iter_mut().filter(|a| !a.trabaja()).for_each(|a| a.leido = true);
    }

    pub fn suceso(&mut self, id: u64, s: Suceso, t: i64) -> Nuevo {
        let siguiente = PRIMERO + self.pedidos;
        let Some(a) = self.todos.iter_mut().find(|a| a.id == id && a.trabaja()) else { return Nuevo::Nada };
        match s {
            Suceso::Parte(sesion) => {
                a.sesion = sesion;
                return Nuevo::Guarda;
            }
            Suceso::Paso { id, hace, que } => a.paso(id, hace, que),
            Suceso::Resultado { id, mal, negado } => a.resultado(&id, mal, negado),
            Suceso::Dice(texto) => a.dice = texto,
            Suceso::Pide { pide, herramienta, datos } => {
                self.pedidos += 1;
                a.pide.push(Peticion { id: siguiente, solicitud: describir(&herramienta, &datos), desde: t, herramienta, datos, pide });
                return Nuevo::Pide(siguiente);
            }
            Suceso::YaNo(pide) => {
                let Some(i) = a.pide.iter().position(|p| p.pide == pide) else { return Nuevo::Nada };
                return Nuevo::YaNo(a.pide.remove(i).id);
            }
            Suceso::Fin { bien, texto } => {
                let texto = if texto.trim().is_empty() { std::mem::take(&mut a.dice) } else { texto };
                let resumen = if bien { sin_formato(&con_destinos(texto.trim())).chars().take(MAX_RESUMEN).collect() } else { por_que(&texto) };
                let resumen = if resumen.is_empty() { "Terminó.".into() } else { resumen };
                if bien {
                    a.dijo(false, &resumen);
                }
                a.cerrar(if bien { Estado::Listo } else { Estado::Fallo }, resumen, t);
                return Nuevo::Termino;
            }
            Suceso::Cerro(texto) => {
                a.cerrar(Estado::Fallo, por_que(&texto), t);
                return Nuevo::Termino;
            }
        }
        Nuevo::Cambio
    }

    // --- Permisos y preguntas ---

    pub fn peticion(&self, pedido: u64) -> Option<(&Agente, &Peticion)> {
        self.todos.iter().find_map(|a| a.pide.iter().find(|p| p.id == pedido).map(|p| (a, p)))
    }

    /// decision: lo que se le diría al hook de Claude Code. Devuelve a quién y qué decirle.
    pub fn contestar(&mut self, pedido: u64, decision: &str) -> Option<(u64, String)> {
        let d: Value = serde_json::from_str(decision).ok()?;
        let d = &d["hookSpecificOutput"]["decision"];
        let a = self.todos.iter_mut().find(|a| a.pide.iter().any(|p| p.id == pedido))?;
        let p = a.pide.remove(a.pide.iter().position(|p| p.id == pedido)?);
        let respuesta = if d["behavior"] == "allow" {
            json!({ "behavior": "allow", "updatedInput": d.get("updatedInput").unwrap_or(&p.datos) })
        } else {
            json!({ "behavior": "deny", "message": NO_PERMITIO })
        };
        Some((a.id, json!({ "type": "control_response", "response": { "subtype": "success", "request_id": p.pide, "response": respuesta } }).to_string()))
    }

    // --- Guardar ---

    pub fn guardar(&self) -> Value {
        self.todos.iter().map(|a| json!({
            "perfil": a.perfil, "leido": a.leido, "dichos": a.dichos.iter().map(|d| json!([d.mio, d.texto])).collect::<Vec<_>>(),
            "sesion": a.sesion, "nombre": a.nombre, "ruta": a.ruta, "encargo": a.encargo, "resumen": a.resumen, "inicio": a.inicio, "fin": a.fin,
            "estado": match a.estado { Estado::Trabajando => "trabajando", Estado::Listo => "listo", Estado::Fallo => "fallo", Estado::Detenido => "detenido" },
        })).collect()
    }

    /// Los que quedaron a medias se pueden seguir, pero ya no trabajan.
    pub fn leer(v: &Value, t: i64) -> Agentes {
        let mut todos = Agentes::default();
        let lista = v.as_array().map_or(&[][..], Vec::as_slice);
        for x in lista.iter().take(MAX_GUARDADOS).rev() {
            let dato = |k: &str| x[k].as_str().unwrap_or("");
            if dato("ruta").is_empty() {
                continue;
            }
            let id = todos.nuevo(dato("nombre"), dato("ruta"), dato("encargo"), x["inicio"].as_i64().unwrap_or(t));
            let a = &mut todos.todos[0];
            debug_assert_eq!(a.id, id);
            a.sesion = dato("sesion").into();
            (a.perfil, a.leido) = (x["perfil"].as_u64(), x["leido"] == true);
            if let Some(l) = x["dichos"].as_array() {
                a.dichos = l.iter().filter_map(|d| Some(Dicho { mio: d[0] == true, texto: d[1].as_str()?.into() })).collect();
            }
            let (estado, resumen) = match dato("estado") {
                "listo" => (Estado::Listo, dato("resumen")),
                "fallo" => (Estado::Fallo, dato("resumen")),
                "detenido" => (Estado::Detenido, dato("resumen")),
                _ => (Estado::Detenido, "Se detuvo al cerrar Orilla. Puedes pedirle que siga."),
            };
            a.cerrar(estado, resumen.into(), x["fin"].as_i64().filter(|f| *f > 0).unwrap_or(t));
        }
        todos
    }
}

/// "12 min", o "1 h 5 min".
pub fn lleva(ms: i64) -> String {
    let m = (ms / 60_000).max(0);
    match (m / 60, m % 60) { (0, 0) => "recién".into(), (0, m) => format!("{m} min"), (h, 0) => format!("{h} h"), (h, m) => format!("{h} h {m} min") }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn usa(id: &str, nombre: &str, datos: Value) -> String {
        json!({ "type": "assistant", "parent_tool_use_id": null, "message": { "content": [{ "type": "thinking", "thinking": "x" }, { "type": "tool_use", "id": id, "name": nombre, "input": datos }] } }).to_string()
    }
    fn hecho(id: &str, mal: Option<&str>) -> String {
        json!({ "type": "user", "parent_tool_use_id": null, "message": { "content": [{ "type": "tool_result", "tool_use_id": id, "content": mal.unwrap_or("ok"), "is_error": mal.is_some() }] } }).to_string()
    }
    fn pide(id: &str, nombre: &str, datos: Value) -> String {
        json!({ "type": "control_request", "request_id": id, "request": { "subtype": "can_use_tool", "tool_name": nombre, "input": datos, "tool_use_id": "t" } }).to_string()
    }
    fn con(l: &[String]) -> (Agentes, u64, Vec<Nuevo>) {
        let mut a = Agentes::default();
        let id = a.nuevo("Portafolio", r"C:\p", "Hazlo", 1000);
        let n = l.iter().flat_map(|l| entender(l)).map(|s| a.suceso(id, s, 2000)).collect::<Vec<_>>();
        (a, id, n)
    }
    fn textos(a: &Agentes, id: u64) -> Vec<String> {
        a.de(id).unwrap().pasos.iter().map(Paso::texto).collect()
    }

    #[test]
    fn junta_los_pasos_parecidos() {
        let (mut a, id, _) = con(&[
            usa("1", "Read", json!({ "file_path": r"C:\p\a.js" })), usa("2", "Read", json!({ "file_path": "C:/p/b.js" })), hecho("1", None), hecho("2", None),
            usa("3", "Read", json!({ "file_path": "C:/p/b.js" })), hecho("3", None), usa("4", "TodoWrite", json!({})), usa("5", "Edit", json!({ "file_path": r"C:\p\estilos.css" })),
        ]);
        assert_eq!(textos(&a, id), ["Leyó 2 archivos", "Cambiando estilos.css"]);
        a.suceso(id, entender(&hecho("5", None)).remove(0), 0);
        a.suceso(id, entender(&usa("6", "Bash", json!({ "command": "npm test\notra" }))).remove(0), 0);
        assert_eq!(textos(&a, id), ["Leyó 2 archivos", "Cambió estilos.css", "Ejecutando npm test"]);
        // Lo que hace una parte delegada no se detalla.
        assert!(entender(r#"{"type":"assistant","parent_tool_use_id":"x","message":{"content":[{"type":"text","text":"a"}]}}"#).is_empty());
        assert!(entender("basura").is_empty() && entender(r#"{"type":"system","subtype":"thinking_tokens"}"#).is_empty());
    }

    #[test]
    fn se_ve_lo_que_hace_ahora() {
        let lee = |i: usize| usa(&i.to_string(), "Read", json!({ "file_path": format!("{i}.js") }));
        let (a, id, _) = con(&[lee(1), hecho("1", None), lee(2)]);
        assert_eq!(textos(&a, id), ["Leyó 1.js", "Leyendo 2.js"]);
        let (a, id, _) = con(&[lee(1), hecho("1", None), lee(2), hecho("2", None), lee(3), lee(4), hecho("3", None)]);
        assert_eq!(textos(&a, id), ["Leyó 2 archivos", "Leyendo 4.js"]);
    }

    #[test]
    fn se_ve_a_quien_consulta() {
        let consulta = |i: &str, a: &str| usa(i, "Agent", json!({ "subagent_type": a, "description": "Pregunta por el sitio" }));
        let (a, id, _) = con(&[consulta("1", "revisor"), consulta("2", "redactora"), hecho("1", None), hecho("2", None), consulta("3", "Explore")]);
        assert_eq!(textos(&a, id), ["Consultó a revisor y redactora", "Delegando: Pregunta por el sitio"]);
        assert_eq!(con_destinos("Mira [la ficha](C:\\a b\\f.txt) y [https://a.cl](https://a.cl)"), "Mira la ficha: C:\\a b\\f.txt y https://a.cl");
    }

    #[test]
    fn lo_negado_no_parece_hecho() {
        let (a, id, _) = con(&[usa("1", "Bash", json!({ "command": "ls" })), hecho("1", None), usa("2", "Bash", json!({ "command": "mkdir x" })), hecho("2", Some(NO_PERMITIO))]);
        assert_eq!(textos(&a, id), ["Ejecutó ls", "No permitido: mkdir x"]);
    }

    #[test]
    fn muchos_pasos_no_descuadran_lo_que_falta() {
        let l: Vec<String> = (0..80).flat_map(|i| [usa(&format!("a{i}"), "Read", json!({ "file_path": "a" })), usa(&format!("b{i}"), "Bash", json!({ "command": "b" }))]).collect();
        let (mut a, id, _) = con(&l);
        for i in 0..80 {
            for p in ["a", "b"] {
                a.suceso(id, Suceso::Resultado { id: format!("{p}{i}"), mal: false, negado: false }, 0);
            }
        }
        let x = a.de(id).unwrap();
        assert!(x.pasos.len() == MAX_PASOS && x.pasos.iter().all(Paso::listo) && x.abiertas.is_empty());
    }

    #[test]
    fn pide_y_se_le_contesta() {
        let (mut a, id, n) = con(&[pide("r1", "Bash", json!({ "command": "npm i" })), pide("r2", "Write", json!({ "file_path": "a", "content": "b" }))]);
        let (Nuevo::Pide(p1), Nuevo::Pide(p2)) = (n[0], n[1]) else { panic!("{n:?}") };
        assert!(p1 >= PRIMERO && p2 == p1 + 1 && a.cuantos() == (0, 1));
        assert!(!a.peticion(p1).unwrap().1.es_cambio() && a.peticion(p2).unwrap().1.es_cambio());
        assert!(!a.peticion(p1).unwrap().1.armada(2100) && a.peticion(p1).unwrap().1.armada(2700));
        let (quien, l) = a.contestar(p1, r#"{"hookSpecificOutput":{"decision":{"behavior":"allow"}}}"#).unwrap();
        let v: Value = serde_json::from_str(&l).unwrap();
        assert!(quien == id && v["response"]["request_id"] == "r1" && v["response"]["response"] == json!({ "behavior": "allow", "updatedInput": { "command": "npm i" } }));
        let (_, l) = a.contestar(p2, r#"{"hookSpecificOutput":{"decision":{"behavior":"deny"}}}"#).unwrap();
        assert!(l.contains(r#""behavior":"deny""#) && l.contains(NO_PERMITIO));
        assert!(a.contestar(p2, "{}").is_none() && a.cuantos() == (1, 0));
        // Lo que no se entiende no permite nada.
        let Nuevo::Pide(p3) = a.suceso(id, entender(&pide("r3", "Bash", json!({ "command": "x" }))).remove(0), 0) else { panic!() };
        assert!(a.contestar(p3, "basura").is_none() && a.peticion(p3).is_some());
        assert!(a.contestar(p3, "{}").unwrap().1.contains("deny"));
    }

    #[test]
    fn se_retira_lo_que_ya_no_espera() {
        let (mut a, id, n) = con(&[pide("r1", "Bash", json!({ "command": "x" }))]);
        let Nuevo::Pide(p) = n[0] else { panic!() };
        assert_eq!(a.suceso(id, entender(r#"{"type":"control_cancel_request","request_id":"r1"}"#).remove(0), 0), Nuevo::YaNo(p));
        assert_eq!(a.cuantos(), (1, 0));
    }

    #[test]
    fn termina_bien_o_mal() {
        let fin = |v: Value| entender(&v.to_string()).remove(0);
        let (mut a, id, _) = con(&[r#"{"type":"system","subtype":"init","session_id":"s1"}"#.into(), usa("1", "Bash", json!({ "command": "x" }))]);
        assert_eq!(a.suceso(id, fin(json!({ "type": "result", "subtype": "success", "is_error": false, "result": "**Listo** `a.js`" })), 9000), Nuevo::Termino);
        let x = a.de(id).unwrap();
        assert!(x.estado == Estado::Listo && x.resumen == "Listo a.js" && x.sesion == "s1" && x.fin == 9000 && x.pasos[0].listo());
        assert_eq!(a.suceso(id, Suceso::Cerro(String::new()), 0), Nuevo::Nada); // ya había terminado
        assert!(a.seguir(id, "Ahora esto", 10_000) && !a.seguir(id, "No", 0) && a.de(id).unwrap().pasos.is_empty());
        a.suceso(id, fin(json!({ "type": "result", "subtype": "success", "is_error": true, "result": "Please run /login" })), 0);
        assert!(a.de(id).unwrap().estado == Estado::Fallo && a.de(id).unwrap().resumen.starts_with("Inicia sesión"));
        a.seguir(id, "x", 0);
        a.suceso(id, fin(json!({ "type": "result", "subtype": "error_during_execution", "errors": ["se cayó"] })), 0);
        assert!(a.de(id).unwrap().estado == Estado::Fallo && a.de(id).unwrap().resumen == "se cayó");
        assert!(por_que("You've hit your limit · resets 3am").starts_with("Se acabó tu límite"));
    }

    #[test]
    fn frena_cuando_son_muchos_o_se_pisan() {
        let mut a = Agentes::default();
        let id = a.nuevo("", r"C:\Web\Tienda", "x", 0);
        assert_eq!((a.de(id).unwrap().nombre.as_str(), a.freno("c:/web/tienda/"), a.freno(r"C:\otra")), ("Tienda", Some(Freno::MismoProyecto), None));
        a.nuevo("b", r"C:\b", "x", 0);
        a.nuevo("c", r"C:\c", "x", 0);
        assert_eq!(a.freno(r"C:\otra"), Some(Freno::Lleno));
        a.detener(id, 5);
        assert!(a.freno(r"C:\otra").is_none() && a.de(id).unwrap().estado == Estado::Detenido);
    }

    #[test]
    fn se_guarda_y_se_lee() {
        let mut a = Agentes::default();
        for i in 0..25 {
            let id = a.nuevo(&format!("p{i}"), r"C:\p", "x", i);
            if i != 24 {
                a.suceso(id, Suceso::Fin { bien: i % 2 == 0, texto: "ok".into() }, i + 1);
            }
        }
        assert_eq!(a.todos.len(), MAX_GUARDADOS);
        let b = Agentes::leer(&a.guardar(), 99);
        assert_eq!(b.todos.iter().map(|x| x.nombre.clone()).collect::<Vec<_>>(), a.todos.iter().map(|x| x.nombre.clone()).collect::<Vec<_>>());
        assert!(b.todos[0].estado == Estado::Detenido && b.todos[0].fin == 99 && b.todos[1].estado == Estado::Fallo && b.todos[2].estado == Estado::Listo && b.cuantos() == (0, 0));
        assert!(Agentes::leer(&json!("basura"), 0).todos.is_empty());
        let mut b = b;
        b.quitar(b.todos[1].id);
        assert_eq!(b.todos.len(), MAX_GUARDADOS - 1);
        b.limpiar();
        assert!(b.todos.is_empty());
    }

    #[test]
    fn se_conversa_y_se_recuerda() {
        let fin = |t: &str| Suceso::Fin { bien: true, texto: t.into() };
        let mut a = Agentes::default();
        let id = a.nuevo("Caza Temas", r"C:\p", "Empecemos", 0);
        a.de_mut(id).unwrap().perfil = Some(3);
        a.suceso(id, Suceso::Parte("s".into()), 0);
        a.suceso(id, fin("1. ¿Cómo se llama la revista?"), 5);
        assert!(a.de(id).unwrap().conversa() && a.de(id).unwrap().por_ver());
        assert!(a.seguir(id, "Pixel", 6));
        a.suceso(id, fin("Gracias, anotado."), 7);
        let suelto = Agente { perfil: None, ..a.de(id).unwrap().clone() };
        assert!(!suelto.conversa() && Agente { resumen: "¿Sigo?".into(), ..suelto }.conversa());
        a.limpiar();
        assert!(!a.con(3).unwrap().por_ver());
        // Aunque lleguen muchos encargos, esa conversación sigue ahí, también al volver a abrir.
        for i in 0..30 {
            let x = a.nuevo("x", r"C:\x", "x", i);
            a.detener(x, i);
        }
        let mut b = Agentes::leer(&a.guardar(), 9);
        let x = b.con(3).unwrap();
        assert_eq!(x.dichos.iter().map(|d| (d.mio, d.texto.as_str())).collect::<Vec<_>>(), [(true, "Empecemos"), (false, "1. ¿Cómo se llama la revista?"), (true, "Pixel"), (false, "Gracias, anotado.")]);
        assert!(b.todos.len() == MAX_GUARDADOS && x.leido && x.sesion == "s");
        b.sin_perfil(3);
        assert!(b.con(3).is_none());
    }

    #[test]
    fn cuenta_el_tiempo() {
        assert_eq!([0, 59_000, 720_000, 3_600_000, 3_900_000].map(lleva), ["recién", "recién", "12 min", "1 h", "1 h 5 min"]);
        assert_eq!((de_clave("agente-7"), de_clave("local_1")), (Some(7), None));
    }
}
