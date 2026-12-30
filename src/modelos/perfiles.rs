//! Los agentes que arma la persona: cómo se llaman, su prompt y cuánto se esfuerzan. Lo que
//! hacen está en agentes.rs; acá está quiénes son.
use serde_json::{Value, json};

pub const MAX_NOMBRE: usize = 40;
pub const MAX_PROMPT: usize = 60_000;
pub const MAX_PERFILES: usize = 24;
/// Lo que se le dice si se lo echa a andar sin escribirle nada.
pub const EMPIEZA: &str = "Preséntate y empecemos.";
/// Va después de su prompt.
const DESDE_ORILLA: &str = "---\nTrabajas desde Orilla, un panel angosto en el escritorio de la persona. Ella lee solo el mensaje final de cada turno y te contesta en ese mismo panel: cuando necesites algo de ella, termina el turno con tus preguntas y espera. Cada permiso que pidas le llega como una pregunta aparte. Escribe en texto plano, sin Markdown ni tablas; para las listas usa guiones o números. Si te piden una carpeta, un archivo o un acceso directo, comprueba que exista y escribe su ruta completa, sola en una línea y sin comillas: la persona la toca y se abre en el Explorador de archivos. Lo que debas recordar entre conversaciones, guárdalo en archivos de esta carpeta y revísalos al empezar.";

/// Cuánto piensa antes de contestar. Más esfuerzo gasta más del plan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Esfuerzo {
    Bajo,
    #[default]
    Medio,
    Alto,
    MuyAlto,
    Maximo,
}

impl Esfuerzo {
    pub const TODOS: [Esfuerzo; 5] = [Esfuerzo::Bajo, Esfuerzo::Medio, Esfuerzo::Alto, Esfuerzo::MuyAlto, Esfuerzo::Maximo];

    pub fn nombre(self) -> &'static str {
        match self { Esfuerzo::Bajo => "Bajo", Esfuerzo::Medio => "Medio", Esfuerzo::Alto => "Alto", Esfuerzo::MuyAlto => "Muy alto", Esfuerzo::Maximo => "Máximo" }
    }
    /// Como lo escribe Claude Code.
    pub fn clave(self) -> &'static str {
        match self { Esfuerzo::Bajo => "low", Esfuerzo::Medio => "medium", Esfuerzo::Alto => "high", Esfuerzo::MuyAlto => "xhigh", Esfuerzo::Maximo => "max" }
    }
    pub fn de_clave(t: &str) -> Esfuerzo {
        Esfuerzo::TODOS.into_iter().find(|e| e.clave() == t).unwrap_or_default()
    }
    pub fn explica(self) -> &'static str {
        match self {
            Esfuerzo::Bajo => "Responde rápido y gasta poco de tu plan.",
            Esfuerzo::Medio => "Equilibrado: sirve para casi todo.",
            Esfuerzo::Alto => "Piensa más antes de responder. Gasta más de tu plan.",
            Esfuerzo::MuyAlto => "Para trabajos largos y difíciles. Gasta bastante de tu plan.",
            Esfuerzo::Maximo => "Lo más que puede pensar. Tu plan se acaba mucho antes.",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Perfil {
    pub id: u64,
    pub nombre: String,
    pub prompt: String,
    pub esfuerzo: Esfuerzo,
    /// Busca en internet sin pedir permiso. Abrir una página sí lo pide.
    pub busca: bool,
    /// Guarda en su carpeta sin pedir permiso, salvo lo que decide la persona.
    pub guarda: bool,
    /// Trabaja por su cuenta: no comparte carpeta con los demás ni se consultan.
    pub solo: bool,
    /// La carpeta que tiene a cargo en el equipo. La elige Orilla la primera vez.
    pub area: String,
    /// Dónde trabaja cuando va solo. Vacía: en su propia carpeta.
    pub ruta: String,
}

impl Perfil {
    /// Lo que se le entrega a Claude Code. equipo: cómo trabaja con los demás.
    pub fn instrucciones(&self, equipo: &str) -> String {
        let prompt = self.prompt.trim();
        // El prompt puede no decir cómo se llama.
        let nombre = if prompt.contains(&self.nombre) { String::new() } else { format!("Te llamas {}.\n\n", self.nombre) };
        let equipo = if equipo.is_empty() { String::new() } else { format!("\n\n{equipo}") };
        format!("{nombre}{prompt}\n\n{DESDE_ORILLA}{equipo}")
    }
    /// Su nombre como carpeta.
    pub fn carpeta(&self) -> String {
        let limpio: String = self.nombre.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c }).collect();
        let limpio = limpio.split_whitespace().collect::<Vec<_>>().join(" ");
        let limpio = limpio.trim_matches(['.', ' ']);
        // Windows reserva algunos nombres.
        let base = limpio.split('.').next().unwrap_or("").trim().to_uppercase();
        let reservado = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL") || (base.len() == 4 && (base.starts_with("COM") || base.starts_with("LPT")) && base.ends_with(|c: char| c.is_ascii_digit()));
        if limpio.is_empty() || reservado { format!("Agente {}", self.id) } else { limpio.into() }
    }
    /// La letra de su círculo.
    pub fn inicial(&self) -> String {
        self.nombre.chars().find(|c| c.is_alphanumeric()).map_or("·".into(), |c| c.to_uppercase().collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Perfiles {
    /// En el orden en que se crearon.
    pub todos: Vec<Perfil>,
    /// La carpeta que comparten. Vacía: todavía no se elige.
    pub equipo: String,
    cuenta: u64,
}

impl Perfiles {
    pub fn de(&self, id: u64) -> Option<&Perfil> {
        self.todos.iter().find(|p| p.id == id)
    }
    pub fn de_mut(&mut self, id: u64) -> Option<&mut Perfil> {
        self.todos.iter_mut().find(|p| p.id == id)
    }

    /// Los que trabajan juntos. Uno solo no es un equipo.
    pub fn juntos(&self) -> Vec<&Perfil> {
        let l: Vec<&Perfil> = self.todos.iter().filter(|p| !p.solo).collect();
        if l.len() > 1 { l } else { vec![] }
    }
    pub fn en_equipo(&self, id: u64) -> bool {
        self.juntos().iter().any(|p| p.id == id)
    }

    /// Lo guarda: cambia el que tenga ese id, o lo agrega. Err: qué le falta.
    pub fn poner(&mut self, mut p: Perfil) -> Result<u64, &'static str> {
        p.nombre = p.nombre.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MAX_NOMBRE).collect();
        p.prompt = p.prompt.trim().chars().take(MAX_PROMPT).collect();
        if p.nombre.is_empty() {
            return Err("Ponle un nombre.");
        }
        if p.prompt.is_empty() {
            return Err("Falta su prompt: qué hace y cómo debe trabajar.");
        }
        if self.todos.iter().any(|x| x.id != p.id && x.nombre.to_lowercase() == p.nombre.to_lowercase()) {
            return Err("Ya tienes un agente con ese nombre.");
        }
        if let Some(x) = self.de_mut(p.id) {
            *x = p;
            return Ok(x.id);
        }
        if self.todos.len() >= MAX_PERFILES {
            return Err("Ya tienes muchos agentes. Elimina uno para agregar otro.");
        }
        self.cuenta += 1;
        p.id = self.cuenta;
        self.todos.push(p);
        Ok(self.cuenta)
    }
    pub fn quitar(&mut self, id: u64) {
        self.todos.retain(|p| p.id != id);
    }

    pub fn guardar(&self) -> Value {
        json!({
            "cuenta": self.cuenta, "equipo": self.equipo,
            "agentes": self.todos.iter().map(|p| json!({ "id": p.id, "nombre": p.nombre, "prompt": p.prompt, "esfuerzo": p.esfuerzo.clave(), "busca": p.busca, "guarda": p.guarda, "solo": p.solo, "area": p.area, "ruta": p.ruta })).collect::<Vec<_>>(),
        })
    }
    pub fn leer(v: &Value) -> Perfiles {
        let mut l = Perfiles { equipo: v["equipo"].as_str().unwrap_or("").into(), ..Default::default() };
        for x in v["agentes"].as_array().into_iter().flatten().take(MAX_PERFILES) {
            let dato = |k: &str| x[k].as_str().unwrap_or("").to_string();
            let Some(id) = x["id"].as_u64().filter(|id| *id > 0 && l.de(*id).is_none()) else { continue };
            // Antes no se elegía: a quien se le dio un proyecto, trabaja solo ahí.
            let solo = x["solo"].as_bool().unwrap_or(!dato("ruta").is_empty() && !dato("ruta").to_lowercase().contains(r"\orilla\"));
            if !dato("nombre").is_empty() {
                l.todos.push(Perfil { id, nombre: dato("nombre"), prompt: dato("prompt"), esfuerzo: Esfuerzo::de_clave(&dato("esfuerzo")), busca: x["busca"] == true, guarda: x["guarda"] == true, solo, area: dato("area"), ruta: dato("ruta") });
            }
        }
        // Un número que ya se usó no vuelve: podría heredar las conversaciones de otro.
        l.cuenta = l.todos.iter().map(|p| p.id).chain(v["cuenta"].as_u64()).max().unwrap_or(0);
        l
    }
}

/// Un prompt suele partir diciendo cómo se llama.
pub fn nombre_en(prompt: &str) -> Option<String> {
    let inicio: String = prompt.chars().take(600).collect();
    let bajo = inicio.to_lowercase();
    if bajo.len() != inicio.len() {
        return None; // alguna letra cambió de largo: los lugares no calzan
    }
    let i = ["tu nombre es ", "te llamas ", "your name is "].iter().find_map(|f| bajo.find(f).map(|i| i + f.len()))?;
    let nombre: String = inicio[i..].chars().take_while(|c| !".,;:\n(".contains(*c)).collect();
    let nombre = nombre.trim_matches(|c: char| c.is_whitespace() || "\"'*«»“”".contains(c)).to_string();
    (!nombre.is_empty() && nombre.chars().count() <= MAX_NOMBRE && nombre.split_whitespace().count() <= 5).then_some(nombre)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn p(nombre: &str) -> Perfil {
        Perfil { nombre: nombre.into(), prompt: "Haz algo.".into(), ..Default::default() }
    }

    #[test]
    fn se_crean_cambian_y_quitan() {
        let mut l = Perfiles::default();
        let a = l.poner(p("  Caza  Temas ")).unwrap();
        assert_eq!(l.de(a).unwrap().nombre, "Caza Temas");
        assert!(l.poner(p("caza temas")).is_err() && l.poner(p(" ")).is_err() && l.poner(Perfil { prompt: "\n".into(), ..p("x") }).is_err());
        assert_eq!(l.poner(Perfil { id: a, esfuerzo: Esfuerzo::Alto, ..p("Caza Temas") }), Ok(a));
        assert!(l.todos.len() == 1 && l.de(a).unwrap().esfuerzo == Esfuerzo::Alto);
        let b = l.poner(p("Revisor")).unwrap();
        l.quitar(b);
        let l = Perfiles::leer(&l.guardar());
        assert!(l.todos.len() == 1 && l.cuenta == b); // el número del que se quitó no se repite
        assert_eq!(Perfiles::leer(&json!("basura")), Perfiles::default());
    }

    #[test]
    fn se_guardan_enteros() {
        let mut l = Perfiles::default();
        l.poner(Perfil { prompt: "Línea 1\n\n* «dos» \"tres\"".into(), esfuerzo: Esfuerzo::Maximo, busca: true, guarda: true, solo: true, area: "10_X".into(), ruta: r"C:\web".into(), ..p("Ñandú 🦤") }).unwrap();
        l.equipo = r"C:\Orilla\Equipo".into();
        assert_eq!(Perfiles::leer(&serde_json::from_str(&l.guardar().to_string()).unwrap()), l);
        assert_eq!(Esfuerzo::de_clave("otra cosa"), Esfuerzo::Medio);
    }

    #[test]
    fn trabajan_juntos_salvo_quien_va_solo() {
        let mut l = Perfiles::leer(&json!({ "agentes": [{ "id": 1, "nombre": "Caza Temas", "ruta": r"C:\Users\x\Orilla\Caza Temas" }, { "id": 2, "nombre": "Revisor" }, { "id": 3, "nombre": "Tienda", "ruta": r"C:\tienda" }] }));
        assert!(l.en_equipo(1) && l.en_equipo(2) && !l.en_equipo(3) && !l.todos[0].guarda);
        // Quien llega entra al equipo.
        let d = l.poner(p("Redactora")).unwrap();
        assert_eq!(l.juntos().iter().map(|p| p.id).collect::<Vec<_>>(), [1, 2, d]);
        l.quitar(1);
        l.quitar(2);
        assert!(l.juntos().is_empty() && !l.en_equipo(d));
    }

    #[test]
    fn su_carpeta_siempre_sirve() {
        let c = |n: &str| Perfil { id: 7, ..p(n) }.carpeta();
        assert_eq!([c("Caza Temas"), c("Ventas: Chile/Perú?"), c("..\\.."), c("con"), c("COM1.txt"), c("???")], ["Caza Temas", "Ventas Chile Perú", "Agente 7", "Agente 7", "Agente 7", "Agente 7"]);
        assert_eq!((p("lead").inicial(), p("¿?").inicial()), ("L".into(), "·".into()));
    }

    #[test]
    fn lee_el_nombre_del_prompt() {
        assert_eq!(nombre_en("QUIÉN ERES\nTu nombre es Caza Temas. Eres el Director").as_deref(), Some("Caza Temas"));
        assert_eq!(nombre_en("Te llamas \"Ana\", y vendes").as_deref(), Some("Ana"));
        assert_eq!((nombre_en("Eres un experto en ventas"), nombre_en("Tu nombre es algo que la persona decide cuando te escribe por primera vez")), (None, None));
    }

    #[test]
    fn el_prompt_va_primero() {
        let t = Perfil { prompt: "Eres Ana.".into(), ..p("Ana") }.instrucciones("Con Leo.");
        assert!(t.starts_with("Eres Ana.\n\n---") && t.ends_with("\n\nCon Leo.") && p("Ana").instrucciones("").starts_with("Te llamas Ana.\n\nHaz algo."));
    }
}
