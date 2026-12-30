//! La configuración de Orilla, tal como la guarda la versión anterior.
use super::paisaje::PAISAJES;
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const fn rgb(hex: u32) -> Color {
        Color { r: ((hex >> 16) & 255) as f32 / 255.0, g: ((hex >> 8) & 255) as f32 / 255.0, b: (hex & 255) as f32 / 255.0, a: 1.0 }
    }
    pub const fn con(self, a: f32) -> Color {
        Color { a, ..self }
    }
    /// El mismo, un poco más oscuro.
    pub const fn hondo(self) -> Color {
        Color { r: self.r * 0.86, g: self.g * 0.86, b: self.b * 0.86, a: self.a }
    }
    pub const BLANCO: Color = Color::rgb(0xFFFFFF);
    pub const TINTA: Color = Color::rgb(0x141413);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tema {
    Sistema,
    Oscuro,
    Claro,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estilo {
    Burbujas,
    Madera,
    Cristal,
}

/// Cuándo se ve: siempre, si nada la tapa, o al tocar el borde.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modo {
    Fija,
    Inteligente,
    Oculta,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub escala: f32,
    pub tema: Tema,
    /// El aspecto: cuál de `PAISAJES`.
    pub paisaje: usize,
    /// El que eligió la persona. None: el del aspecto.
    pub acento: Option<Color>,
    pub vidrio: bool,
    /// Suenan las acciones, no solo los avisos.
    pub sonidos: bool,
    pub sonidos_aviso: bool,
    pub estilo: Estilo,
    pub fuerza: f32,
    pub barra: Modo,
    pub isla: Modo,
    /// La hora baja a la barra cuando algo tapa el menú de arriba.
    pub hora_viaja: bool,
    pub limite: bool,
    /// La barra de Windows está escondida: se puede usar toda la pantalla.
    pub sin_barra_windows: bool,
    /// Las apps de la barra, tal como están guardadas. Null: las de fábrica.
    pub fijadas: Value,
    /// Qué piezas se usan.
    pub piezas: Piezas,
    pub mostrar_trabajando: bool,
    /// El Alt + Tab es el de Orilla.
    pub selector: bool,
    /// Y el Windows + Tab.
    pub panorama: bool,
    /// Y el menú de clic derecho del escritorio.
    pub menu_escritorio: bool,
    pub atajos: Vec<(Atajo, String)>,
    pub temporizador: Value,
    /// El fondo de pantalla lo puso Orilla.
    pub fondo_orilla: bool,
    pub avisar_versiones: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piezas {
    pub isla: bool,
    pub volumen: bool,
    pub brillo: bool,
    pub barra: bool,
}

/// Lo que se puede hacer con el teclado desde cualquier app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Atajo {
    Preguntar,
    Copiado,
    Proyecto,
    Notificaciones,
    Anotar,
    Pendientes,
    Calendario,
    Agentes,
}

pub const ATAJOS: [(Atajo, &str, &str); 8] = [
    (Atajo::Preguntar, "preguntar", "Alt+Q"), (Atajo::Copiado, "copiado", "Alt+C"), (Atajo::Proyecto, "proyecto", "Alt+J"), (Atajo::Notificaciones, "notificaciones", "Alt+N"),
    (Atajo::Anotar, "anotar", "Alt+T"), (Atajo::Pendientes, "pendientes", "Alt+P"), (Atajo::Calendario, "calendario", "Alt+K"),
    (Atajo::Agentes, "agentes", "Alt+A"),
];

fn modo(v: &Value, si_no: Modo) -> Modo {
    match v.as_str() { Some("fija") => Modo::Fija, Some("inteligente") => Modo::Inteligente, Some("oculta") => Modo::Oculta, _ => si_no }
}

impl Default for Config {
    fn default() -> Self {
        Config::leer("{}")
    }
}

impl Config {
    /// Lo que falte o no se entienda queda como viene de fábrica.
    pub fn leer(texto: &str) -> Config {
        Config::de(&serde_json::from_str(texto).unwrap_or(Value::Null))
    }

    pub fn de(v: &Value) -> Config {
        let en = |clave: &str| v[clave].as_str().unwrap_or("");
        Config {
            escala: match en("tamano") { "pequeno" => 0.85, "grande" => 1.15, _ => 1.0 },
            tema: match en("tema") { "oscuro" => Tema::Oscuro, "claro" => Tema::Claro, _ => Tema::Sistema },
            paisaje: PAISAJES.iter().position(|p| p.clave == en("aspecto")).unwrap_or(0),
            acento: match en("acento") {
                "#C96442" => Some(Color::rgb(0xC96442)),
                "#8BA888" => Some(Color::rgb(0x8BA888)),
                "#9C8FD9" => Some(Color::rgb(0x9C8FD9)),
                _ => None,
            },
            vidrio: v["vidrio"].as_bool().unwrap_or(true),
            sonidos: !matches!(en("sonidos"), "avisos" | "no"),
            sonidos_aviso: en("sonidos") != "no",
            estilo: match en("sonidoEstilo") { "madera" => Estilo::Madera, "cristal" => Estilo::Cristal, _ => Estilo::Burbujas },
            fuerza: match en("sonidoVolumen") { "bajo" => 0.09, "alto" => 0.34, _ => 0.18 },
            barra: modo(&v["barraModo"], Modo::Fija),
            isla: modo(&v["islaModo"], Modo::Inteligente),
            hora_viaja: v["horaViaja"].as_bool().unwrap_or(true),
            limite: v["limiteBarra"].as_bool().unwrap_or(true),
            sin_barra_windows: v["ocultarBarraWindows"].as_bool().unwrap_or(true),
            fijadas: v["fijadas"].clone(),
            piezas: {
                let p = |k: &str| v["piezas"][k].as_bool().unwrap_or(true);
                Piezas { isla: p("isla"), volumen: p("volumen"), brillo: p("brillo"), barra: p("barra") }
            },
            mostrar_trabajando: v["mostrarTrabajando"].as_bool().unwrap_or(true),
            selector: v["selector"].as_bool().unwrap_or(true),
            panorama: v["panorama"].as_bool().unwrap_or(true),
            menu_escritorio: v["menuEscritorio"].as_bool().unwrap_or(true),
            atajos: ATAJOS.iter().map(|(a, clave, suyo)| (*a, v["atajos"][clave].as_str().unwrap_or(suyo).to_string())).collect(),
            temporizador: v["temporizador"].clone(),
            fondo_orilla: v["fondoOrilla"] == true,
            avisar_versiones: v["avisarActualizaciones"].as_bool().unwrap_or(true),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn un_archivo_roto_deja_lo_de_fabrica() {
        for malo in ["", "{", "[]", "null", r#"{"tamano": 5, "vidrio": "x"}"#] {
            assert_eq!(Config::leer(malo), Config::default(), "{malo}");
        }
    }

    #[test]
    fn lee_lo_elegido() {
        let c = Config::leer(r##"{"tamano":"grande","tema":"claro","acento":"#8BA888","vidrio":false,"sonidos":"avisos","sonidoEstilo":"cristal","sonidoVolumen":"alto"}"##);
        assert_eq!((c.escala, c.tema, c.vidrio, c.sonidos, c.estilo, c.fuerza), (1.15, Tema::Claro, false, false, Estilo::Cristal, 0.34));
        assert_eq!((c.acento, c.paisaje), (Some(Color::rgb(0x8BA888)), 0));
        let c = Config::leer(r##"{"aspecto":"marea","acento":"#D97757"}"##);
        assert_eq!((c.acento, c.paisaje), (None, 3));
        assert!(c.sonidos_aviso && c.piezas.isla && c.atajos[0].1 == "Alt+Q");
    }
}
