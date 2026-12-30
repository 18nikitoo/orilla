//! Qué páginas tiene la isla y qué se puede tocar en ella.
use super::ajustes::EnAjustes;
use super::config::Modo;
use super::paneles::EnPanel;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pagina {
    Claude,
    Controles,
    Musica,
    Calendario,
    /// Salen de Claude y de Controles.
    Proyectos,
    Fondo,
}

pub const PAGINAS: [Pagina; 4] = [Pagina::Claude, Pagina::Controles, Pagina::Musica, Pagina::Calendario];

impl Pagina {
    pub fn madre(self) -> Pagina {
        match self { Pagina::Proyectos => Pagina::Claude, Pagina::Fondo => Pagina::Controles, otra => otra }
    }
    pub fn lugar(self) -> usize {
        PAGINAS.iter().position(|p| *p == self.madre()).unwrap_or(0)
    }
    /// La que sigue, en ese sentido, dando la vuelta.
    pub fn al_lado(self, sentido: i32) -> Pagina {
        PAGINAS[(self.lugar() as i32 + sentido).rem_euclid(PAGINAS.len() as i32) as usize]
    }
    pub fn clave(self) -> &'static str {
        ["claude", "controles", "musica", "calendario"][self.lugar()]
    }
    pub fn de_clave(t: &str) -> Pagina {
        PAGINAS.into_iter().find(|p| p.clave() == t).unwrap_or(Pagina::Claude)
    }
}

/// Dónde se escribe.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Cuadro {
    Claude,
    Proyectos,
    Anotar,
    OtraRespuesta,
    // En los paneles
    Tarea,
    Editar,
    Nota,
    Encargo,
    NombreAgente,
    Prompt,
    // En la Configuración
    Codigo,
    Pagina,
    NombrePagina,
}

impl Cuadro {
    /// ¿Se escriben varias líneas?
    pub fn varias(self) -> bool {
        matches!(self, Cuadro::Nota | Cuadro::Encargo | Cuadro::Prompt)
    }
}

/// Lo que se desliza con la rueda.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Lista {
    Respuesta,
    Chats,
    Avisos,
    Proyectos,
    Fondo,
    Contenido,
    Opciones,
    Panel,
    Nota,
    Ajustes,
    /// Lo que se agrega a Claude Code: para los avisos, y para responder.
    VistaAvisos,
    VistaResponder,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Radio {
    Wifi,
    Bluetooth,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nivel {
    Volumen,
    Brillo,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decide {
    Permitir,
    /// Este y los demás cambios de archivos de ese encargo.
    Cambios,
    Listo,
    Negar,
    Abrir,
    /// Era muy largo: se abre entero aparte.
    Completo,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Recuerda {
    Hecha,
    Diez,
    Manana,
    Ver,
    Luego,
    Actualizar,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Toca {
    /// La píldora chica entera.
    Asa,
    Mini,
    Flecha(i32),
    Punto(Pagina),
    Cuadro(Cuadro),
    // Controles
    Radio(Radio),
    IrWindows(Radio),
    ModoBarra,
    ModoIsla,
    Tema,
    AbrirFondo,
    Volver,
    Notificaciones,
    Pendientes,
    Ajustes,
    Reiniciar,
    ReiniciarSi,
    Restablecer,
    Nivel(Nivel),
    Silencio,
    App(usize),
    // Música
    Avance,
    Sonido,
    Anterior,
    Pausa,
    Siguiente,
    Donde,
    Salida(usize),
    // Calendario
    Hoy,
    Mes(i64),
    CalendarioGrande,
    Agentes,
    Tiempo,
    TiempoReiniciar,
    Minutos(i64),
    // Claude
    Proyectos,
    Limpiar,
    QuitarContexto,
    QuitarDestino,
    Enviar,
    Pide(usize),
    Detener,
    Sesion,
    Copiar,
    CerrarRespuesta,
    Chat(usize),
    ChatMas(usize),
    Aviso(u64),
    QuitarAviso(u64),
    Configurar,
    Proyecto(usize),
    // Franjas
    Toast,
    Responder,
    Guardar,
    VerPendientes,
    Decidir(Decide),
    Opcion(usize),
    OtraRespuesta,
    Despues,
    Recuerda(Recuerda),
    Panel(EnPanel),
    Ajuste(EnAjustes),
}

/// Qué significa cada modo, en una palabra.
pub fn nombre_modo(m: Modo) -> &'static str {
    match m { Modo::Fija => "Siempre visible", Modo::Inteligente => "Inteligente", Modo::Oculta => "Escondida" }
}

pub fn siguiente_modo(m: Modo) -> Modo {
    match m { Modo::Fija => Modo::Inteligente, Modo::Inteligente => Modo::Oculta, Modo::Oculta => Modo::Fija }
}

/// "3:05" o "1:02:09".
pub fn reloj(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

/// Un texto de varias líneas, en una sola.
pub fn seguido(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 12345 como "12.345".
pub fn miles(n: usize) -> String {
    let t = n.to_string();
    let partes: Vec<String> = t.as_bytes().rchunks(3).rev().map(|c| String::from_utf8_lossy(c).into_owned()).collect();
    partes.join(".")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_paginas_dan_la_vuelta() {
        assert_eq!(Pagina::Claude.al_lado(-1), Pagina::Calendario);
        assert_eq!(Pagina::Fondo.al_lado(1), Pagina::Musica);
        assert_eq!(Pagina::de_clave(Pagina::Proyectos.clave()), Pagina::Claude);
    }

    #[test]
    fn numeros_como_se_leen() {
        assert_eq!((reloj(185_000), reloj(3_729_000), reloj(-5)), ("3:05".into(), "1:02:09".into(), "0:00".into()));
        assert_eq!((miles(950), miles(12000), miles(1234567)), ("950".into(), "12.000".into(), "1.234.567".into()));
    }
}
