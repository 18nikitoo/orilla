//! Los paneles que salen de un borde: notificaciones y pendientes de la derecha, el
//! calendario de arriba. Qué se puede tocar en ellos.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vista {
    Notificaciones,
    Pendientes,
    Calendario,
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
}
