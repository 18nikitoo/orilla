//! La Configuración: sus secciones, lo que se elige en cada una y todo lo que se puede tocar.
use super::config::{ATAJOS, Atajo};
use super::version::Instalador;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seccion {
    Apariencia,
    Piezas,
    Paginas,
    Sonidos,
    Claude,
    Atajos,
    Acerca,
}

pub const SECCIONES: [(Seccion, &str); 7] = [
    (Seccion::Apariencia, "Apariencia"), (Seccion::Piezas, "Piezas"), (Seccion::Paginas, "Páginas"), (Seccion::Sonidos, "Sonidos"),
    (Seccion::Claude, "Claude"), (Seccion::Atajos, "Atajos"), (Seccion::Acerca, "Acerca de"),
];

/// Donde se elige una sola cosa.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Grupo {
    Aspecto,
    Tamano,
    Tema,
    Acento,
    Isla,
    Barra,
    Suenan,
    Estilo,
    Fuerza,
}

pub const GRUPOS: [Grupo; 9] = [Grupo::Aspecto, Grupo::Tamano, Grupo::Tema, Grupo::Acento, Grupo::Isla, Grupo::Barra, Grupo::Suenan, Grupo::Estilo, Grupo::Fuerza];
const MODOS: &[(&str, &str)] = &[("fija", "Siempre visible"), ("inteligente", "Inteligente"), ("oculta", "Escondida")];

impl Grupo {
    /// Con qué nombre se guarda.
    pub fn clave(self) -> &'static str {
        match self {
            Grupo::Aspecto => "aspecto",
            Grupo::Tamano => "tamano",
            Grupo::Tema => "tema",
            Grupo::Acento => "acento",
            Grupo::Isla => "islaModo",
            Grupo::Barra => "barraModo",
            Grupo::Suenan => "sonidos",
            Grupo::Estilo => "sonidoEstilo",
            Grupo::Fuerza => "sonidoVolumen",
        }
    }
    /// (cómo se guarda, cómo se lee)
    pub fn opciones(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Grupo::Aspecto => &[("orilla", "Orilla"), ("bosque", "Bosque"), ("aurora", "Aurora"), ("marea", "Marea"), ("cerezo", "Cerezo"), ("ciudad", "Ciudad")],
            Grupo::Tamano => &[("pequeno", "Pequeño"), ("mediano", "Mediano"), ("grande", "Grande")],
            Grupo::Tema => &[("sistema", "Sistema"), ("oscuro", "Oscuro"), ("claro", "Claro")],
            // El primero es el del aspecto.
            Grupo::Acento => &[("#D97757", "Terracota"), ("#C96442", "Arcilla"), ("#8BA888", "Salvia"), ("#9C8FD9", "Lavanda")],
            Grupo::Isla | Grupo::Barra => MODOS,
            Grupo::Suenan => &[("todos", "Siempre"), ("avisos", "Solo avisos"), ("no", "Nunca")],
            Grupo::Estilo => &[("burbujas", "Burbujas"), ("madera", "Madera"), ("cristal", "Cristal")],
            Grupo::Fuerza => &[("bajo", "Bajo"), ("medio", "Medio"), ("alto", "Alto")],
        }
    }
    /// La que viene de fábrica.
    pub fn de_fabrica(self) -> usize {
        match self { Grupo::Tamano | Grupo::Isla | Grupo::Fuerza => 1, _ => 0 }
    }
    pub fn cual(self, valor: &str) -> usize {
        self.opciones().iter().position(|o| o.0 == valor).unwrap_or(self.de_fabrica())
    }
}

/// Lo que se prende y se apaga.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cambia {
    Vidrio,
    PiezaIsla,
    PiezaVolumen,
    PiezaBrillo,
    PiezaBarra,
    HoraViaja,
    Arranque,
    SinBarraWindows,
    Selector,
    Panorama,
    MenuEscritorio,
    Avisos,
    Responder,
    Trabajando,
    Limite,
    Versiones,
    /// Esa página, en la barra.
    Pagina(usize),
}

impl Cambia {
    /// Los que son un sí o un no en la configuración.
    pub fn clave(self) -> Option<&'static str> {
        Some(match self {
            Cambia::Vidrio => "vidrio",
            Cambia::HoraViaja => "horaViaja",
            Cambia::SinBarraWindows => "ocultarBarraWindows",
            Cambia::Selector => "selector",
            Cambia::Panorama => "panorama",
            Cambia::MenuEscritorio => "menuEscritorio",
            Cambia::Trabajando => "mostrarTrabajando",
            Cambia::Limite => "limiteBarra",
            Cambia::Versiones => "avisarActualizaciones",
            _ => return None,
        })
    }
    pub fn pieza(self) -> Option<&'static str> {
        Some(match self { Cambia::PiezaIsla => "isla", Cambia::PiezaVolumen => "volumen", Cambia::PiezaBrillo => "brillo", Cambia::PiezaBarra => "barra", _ => return None })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnAjustes {
    Ir(Seccion),
    Salir,
    Cerrar,
    Elige(Grupo, usize),
    Cambia(Cambia),
    /// Poner el fondo de Orilla, o volver al de la persona.
    Fondo,
    Windows,
    // Páginas
    AgregarPagina,
    QuitarPagina(usize),
    NombrePagina(usize),
    // Claude
    Sesion,
    CancelarSesion,
    TengoCodigo,
    EntregarCodigo,
    Chat,
    /// Agregar los hooks de los avisos, o dejarlo.
    ActivarAvisos(bool),
    ActivarResponder(bool),
    // Atajos
    Teclas(Atajo),
    RestablecerAtajos,
    // Acerca de
    Mascota,
    Actualizar,
}

/// Qué hace cada atajo.
pub const NOMBRES: [(&str, &str); 8] = [
    ("Preguntarle a Claude", "Abre el cuadro de pregunta desde cualquier app"),
    ("Preguntar sobre lo copiado", "Explicar, resumir, corregir o traducir el texto que copiaste"),
    ("Abrir Claude Code en un proyecto", "Elige entre tus proyectos recientes"),
    ("Ver notificaciones", "Abre el panel de la derecha; otra vez lo cierra"),
    ("Anotar una tarea", "Escribes, Enter y listo. Entiende fechas como “mañana a las 18:00”"),
    ("Ver tus pendientes", "Abre el panel de tareas y notas; otra vez lo cierra"),
    ("Ver el calendario", "El mes con tus tareas; otra vez lo cierra"),
    ("Ver tus agentes", "Dale un encargo a Claude y mira cómo va; otra vez lo cierra"),
];

/// "Alt+Q" como se lee en el teclado.
pub fn partes_de_atajo(t: &str) -> Vec<&str> {
    t.split('+').filter(|p| !p.is_empty()).map(|p| match p {
        "Space" => "Espacio",
        "Up" => "↑",
        "Down" => "↓",
        "Left" => "←",
        "Right" => "→",
        "Super" => "Windows",
        "Shift" => "Mayús",
        "Home" => "Inicio",
        "End" => "Fin",
        "PageUp" => "Re Pág",
        "PageDown" => "Av Pág",
        otra => otra,
    }).collect()
}

/// ¿Es una tecla que puede llevar un atajo?
fn tecla_vale(t: &str) -> bool {
    let b = t.as_bytes();
    b.len() == 1 && (b[0].is_ascii_uppercase() || b[0].is_ascii_digit())
        || funcion(t).is_some()
        || matches!(t, "Space" | "Up" | "Down" | "Left" | "Right" | "Home" | "End" | "PageUp" | "PageDown" | "Insert")
}
fn funcion(t: &str) -> Option<u8> {
    t.strip_prefix('F')?.parse().ok().filter(|n| (1..=24).contains(n))
}

/// Por qué esa combinación no sirve. None: sirve.
pub fn problema(id: Atajo, teclas: &str, todos: &[(Atajo, String)]) -> Option<&'static str> {
    let mut partes: Vec<&str> = teclas.split('+').collect();
    let tecla = partes.pop().unwrap_or("");
    let repetida = partes.iter().enumerate().any(|(i, m)| partes[..i].contains(m));
    if !tecla_vale(tecla) || repetida || partes.iter().any(|m| !["Ctrl", "Alt", "Shift", "Super"].contains(m)) {
        return Some("Esa tecla no se puede usar en un atajo.");
    }
    let con = |m: &str| partes.contains(&m);
    let alta = funcion(tecla).is_some_and(|n| n >= 13); // esas no las usa nadie
    if !alta && !con("Ctrl") && !con("Alt") && !con("Super") {
        return Some("Agrega Ctrl, Alt o Windows a la combinación.");
    }
    if con("Ctrl") && con("Alt") {
        return Some("Ctrl + Alt es lo mismo que AltGr en tu teclado, y dejarías de poder escribir símbolos como @.");
    }
    if partes.len() == 1 && con("Ctrl") {
        return Some("Ctrl con una sola tecla lo usan casi todas las apps (copiar, pegar…). Agrega Mayús o usa Alt.");
    }
    if con("Alt") && tecla == "F4" {
        return Some("Alt + F4 cierra ventanas en Windows.");
    }
    todos.iter().any(|(otra, t)| *otra != id && t == teclas).then_some("Ya usas esa combinación en otra acción de Orilla.")
}

pub fn clave_de_atajo(a: Atajo) -> &'static str {
    ATAJOS.iter().find(|x| x.0 == a).map_or("", |x| x.1)
}

/// En qué va el inicio de sesión en Claude Code.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Fase {
    #[default]
    Quieta,
    Esperando,
    Revisando,
    /// Ese código no sirvió.
    Malo,
    /// Se abrió su propia ventana.
    Consola,
    Error,
}

impl Fase {
    pub fn en_curso(self) -> bool {
        matches!(self, Fase::Esperando | Fase::Revisando | Fase::Malo)
    }
}

/// En qué va la búsqueda de versiones nuevas.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Version {
    #[default]
    Quieta,
    Buscando,
    AlDia,
    Disponible(Instalador),
    /// Y cuánto lleva, de 0 a 100.
    Bajando(Instalador, u32),
    Instalando,
    SinBuscar,
    /// Se puede volver a intentar.
    SinInstalar(Instalador),
}

impl Version {
    pub fn ocupada(&self) -> bool {
        matches!(self, Version::Buscando | Version::Bajando(..) | Version::Instalando)
    }
    pub fn lista(&self) -> Option<&Instalador> {
        match self { Version::Disponible(i) | Version::SinInstalar(i) => Some(i), _ => None }
    }
    pub fn texto(&self) -> String {
        match self {
            Version::Quieta => String::new(),
            Version::Buscando => "Buscando…".into(),
            Version::AlDia => "Tienes la última versión.".into(),
            Version::Disponible(i) => format!("Está disponible la {}.", i.version),
            Version::Bajando(i, n) => format!("Bajando la {}: {n}%", i.version),
            Version::Instalando => "Instalando. Orilla se cierra y vuelve sola en un momento.".into(),
            Version::SinBuscar => "No se pudo buscar. Revisa tu internet.".into(),
            Version::SinInstalar(_) => "No se pudo actualizar. Inténtalo de nuevo.".into(),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn dice_por_que_un_atajo_no_sirve() {
        let todos = vec![(Atajo::Anotar, "Alt+T".to_string()), (Atajo::Copiado, "Alt+C".to_string())];
        let p = |t: &str| problema(Atajo::Anotar, t, &todos).map(|t| t.split(' ').take(2).collect::<Vec<_>>().join(" "));
        for bueno in ["Alt+T", "Alt+Shift+F5", "F13", "Super+Alt+Space", "Ctrl+Shift+9", "Alt+PageUp"] {
            assert_eq!(p(bueno), None, "{bueno}");
        }
        for (malo, dice) in [("Q", "Agrega Ctrl,"), ("Shift+Q", "Agrega Ctrl,"), ("Ctrl+Alt+Q", "Ctrl +"), ("Ctrl+V", "Ctrl con"), ("Alt+F4", "Alt +"), ("Alt+C", "Ya usas"), ("Alt+Enter", "Esa tecla"), ("Alt+Alt+Q", "Esa tecla"), ("Alt", "Esa tecla"), ("", "Esa tecla")] {
            assert_eq!(p(malo).as_deref(), Some(dice), "{malo}");
        }
    }

    #[test]
    fn lee_los_atajos_en_espanol() {
        assert_eq!(partes_de_atajo("Ctrl+Shift+PageUp"), ["Ctrl", "Mayús", "Re Pág"]);
        assert!(partes_de_atajo("").is_empty());
    }

    #[test]
    fn lo_desconocido_queda_como_de_fabrica() {
        assert_eq!((Grupo::Tamano.cual("enorme"), Grupo::Tema.cual(""), Grupo::Acento.cual("#8BA888"), Grupo::Isla.cual("x")), (1, 0, 2, 1));
    }

    #[test]
    fn estan_todos_los_aspectos() {
        assert!(Grupo::Aspecto.opciones().iter().map(|o| o.0).eq(crate::modelos::paisaje::PAISAJES.iter().map(|p| p.clave)));
    }
}
