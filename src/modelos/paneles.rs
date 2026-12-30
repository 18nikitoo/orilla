//! Los paneles que salen de un borde: notificaciones, pendientes y agentes de la derecha, el
//! calendario de arriba. Qué se puede tocar en ellos.

use super::perfiles::Esfuerzo;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vista {
    Notificaciones,
    Pendientes,
    Calendario,
    Agentes,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Pestana {
    #[default]
    Tareas,
    Notas,
}

impl Pestana {
    pub fn otra(self) -> Pestana {
        if self == Pestana::Tareas { Pestana::Notas } else { Pestana::Tareas }
    }
    pub fn clave(self) -> &'static str {
        if self == Pestana::Tareas { "tareas" } else { "notas" }
    }
    pub fn de_clave(t: &str) -> Pestana {
        if t == "notas" { Pestana::Notas } else { Pestana::Tareas }
    }
}

/// Lo que se hace con la tarea que se está editando.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ficha {
    Hoy,
    Manana,
    SinFecha,
    AClaude,
    /// A cuál de los chats.
    Chat(usize),
    Eliminar,
}

/// Las tareas y las notas van por su lugar en la lista leída.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnPanel {
    // Notificaciones
    BorrarTodo,
    Abrir(u32),
    Descartar(u32),
    BorrarGrupo(usize),
    Desplegar(usize),
    Permiso,
    // Pendientes
    Pestana(Pestana),
    Agregar,
    /// Solo cambia de color al pasar el mouse.
    Fila(usize),
    Casilla(usize),
    Texto(usize),
    Ficha(Ficha),
    BorrarHechas,
    VerHechas,
    Deshacer,
    Nota(usize),
    NotaNueva,
    VolverANotas,
    QuitarNota,
    // Calendario
    Dia(i64),
    Mes(i64),
    IrAHoy,
    SinFecha,
    // Agentes: los de permisos llevan el número de lo que se pide; los otros, el del agente
    Lanzar,
    LanzarIgual,
    ElegirProyecto,
    Proyecto(usize),
    /// La carpeta propia de ese agente, no un proyecto.
    SuCarpeta,
    Permitir(u64),
    Negar(u64),
    TodosLosCambios(u64),
    Revisar(u64),
    PreguntarCambios(u64),
    DetenerAgente(u64),
    /// Abre su conversación.
    VerAgente(u64),
    CopiarRespuesta(u64),
    /// Un mensaje de la conversación: su texto se elige con el mouse.
    Dicho(usize),
    CopiarDicho(usize),
    /// Lo que se abre desde un mensaje: cuál mensaje y cuál de sus enlaces.
    Enlace(usize, usize),
    /// Donde trabaja quien está a la vista, en el Explorador.
    AbrirCarpeta,
    EnTerminal(u64),
    QuitarAgente(u64),
    LimpiarAgentes,
    ChatDeClaude(usize),
    /// De una conversación a la lista.
    VolverAAgentes,
    // Los agentes que arma la persona
    AbrirPerfil(u64),
    OtraConversacion,
    NuevoPerfil,
    EditarPerfil(u64),
    Esfuerzo(Esfuerzo),
    BuscarSolo,
    GuardarSolo,
    /// Si trabaja con los demás.
    Acompanado,
    /// De vuelta a la carpeta que comparten.
    ConEquipo,
    /// Que haga lo que le pidieron los otros agentes.
    AtenderPedidos,
    ElegirArchivo,
    GuardarPerfil,
    EliminarPerfil,
    DejarPerfil,
}
