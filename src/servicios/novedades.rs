//! Lo que los otros hilos le cuentan al principal.
use super::claude::Avance;
use super::fondo::Muestra;
use super::fondo_orilla::Que;
use super::imagenes::Icono;
use super::musica::Suena;
use super::proyectos::Proyecto;
use super::radios::Radios;
use super::avisos::Llega;
use crate::modelos::agentes::Suceso;
use crate::modelos::ajustes::{Fase, Version};
use crate::modelos::dock::Ventana;
use crate::modelos::escritorio::Estado;
use crate::modelos::notificacion::Notificacion;
use crate::modelos::teclas::Paso;
use crate::modelos::tono::Tonos;
use crate::ventanas::control::{Control, NOVEDAD};
use std::sync::mpsc::{Receiver, Sender, channel};
use windows::Win32::Foundation::POINT;

pub enum Novedad {
    Radios(Option<Radios>),
    Musica(Option<Suena>),
    /// La de la canción con esa clave.
    Caratula(String, Option<(Icono, Tonos)>),
    /// Cuántas notificaciones de Windows hay.
    Cuenta(u32),
    /// Las que hay ahora. None: falta el permiso.
    Notificaciones(Option<Vec<Notificacion>>),
    Proyectos(Vec<Proyecto>),
    /// No se pudo abrir la terminal.
    SinAbrir(&'static str),
    DeFondo(Vec<Ventana>),
    /// ¿Hay sesión en Claude Code?
    Sesion(bool),
    /// En qué va el inicio de sesión.
    Fase(Fase),
    Respuesta(u32, Avance),
    Claude(Llega),
    /// De qué agente, de cuál de sus vueltas, y qué pasó.
    Agente(u64, u32, Suceso),
    /// El archivo que se eligió como prompt. None: se arrepintió.
    Prompt(Option<Result<String, &'static str>>),
    /// Alt + Tab o Windows + Tab.
    Tecla(Paso),
    Miniatura(isize, Icono),
    /// Clic derecho en lo vacío del escritorio: dónde, y cómo está.
    Escritorio(POINT, Estado),
    /// Se tocó otra cosa con ese menú abierto.
    FueraDelMenu,
    Fondo(Muestra),
    /// Windows terminó de cambiar los escritorios.
    Escritorios,
    /// Se agregó esa página, o por qué no.
    Pagina(Result<String, String>),
    /// Qué se pidió del fondo de Orilla, y si quedó puesto.
    FondoPuesto(Que, Result<bool, String>),
    /// Y si la pidió la persona.
    Version(Version, bool),
}

#[derive(Clone)]
pub struct Buzon {
    envia: Sender<Novedad>,
    control: Control,
}

impl Buzon {
    pub fn nuevo(control: Control) -> (Buzon, Receiver<Novedad>) {
        let (envia, recibe) = channel();
        (Buzon { envia, control }, recibe)
    }
    pub fn mandar(&self, n: Novedad) {
        if self.envia.send(n).is_ok() {
            self.control.avisar(NOVEDAD, 0, 0);
        }
    }
}

/// Un hilo liviano para lo que tarda.
pub fn aparte(f: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().stack_size(256 * 1024).spawn(f);
}
