//! Los agentes que arma la persona: crearlos, cambiarlos, eliminarlos y abrirlos.
use super::*;
use crate::modelos::isla::Cuadro;
use crate::modelos::paneles::EnPanel;
use crate::modelos::perfiles::{Perfil, nombre_en};
use crate::servicios::agentes::{elegir_prompt, guardar_perfiles, olvidar_prompt};
use crate::vistas::panel::Edita;

impl App {
    pub(super) fn toca_perfiles(&mut self, e: EnPanel) {
        match e {
            EnPanel::AbrirPerfil(id) => {
                let ultima = self.centro.taller.todos.con(id).map(|a| a.id);
                self.ir_a_lugar((Some(id), ultima));
            }
            EnPanel::NuevoPerfil => self.editar_perfil(None),
            EnPanel::EditarPerfil(id) => self.editar_perfil(Some(id)),
            EnPanel::Esfuerzo(n) => self.cambiar_edicion(|e| e.esfuerzo = n),
            EnPanel::BuscarSolo => self.cambiar_edicion(|e| e.busca = !e.busca),
            EnPanel::GuardarSolo => self.cambiar_edicion(|e| e.guarda = !e.guarda),
            EnPanel::Acompanado => self.cambiar_edicion(|e| e.solo = !e.solo),
            EnPanel::ElegirArchivo => {
                if !std::mem::replace(&mut self.centro.taller.en_archivo, true) {
                    self.sonar(Sonido::Toque);
                    elegir_prompt(&self.centro.buzon);
                }
            }
            EnPanel::GuardarPerfil => self.guardar_perfil(),
            EnPanel::EliminarPerfil => self.eliminar_perfil(),
            EnPanel::DejarPerfil => self.dejar_perfil(),
            EnPanel::SuCarpeta | EnPanel::ConEquipo => {
                if let Some(id) = self.centro.taller.lugar.0 {
                    // Sin otros, no hay de quién separarse: si llega uno, trabajan juntos.
                    let solo = e == EnPanel::SuCarpeta && self.centro.taller.perfiles.en_equipo(id);
                    self.fijar_carpeta(id, String::new(), solo);
                }
                self.sonar(Sonido::Toque);
                if let Some(p) = self.panel_agentes() {
                    (p.datos.eligiendo, p.datos.baja) = (false, 0.0);
                    p.escribir_en(Cuadro::Encargo);
                }
                self.poner_agentes();
            }
            _ => {} // las resuelve el mismo panel
        }
    }

    /// None: uno nuevo.
    fn editar_perfil(&mut self, id: Option<u64>) {
        let taller = &mut self.centro.taller;
        taller.edita = match id {
            _ if taller.a_medias.contains_key(&id) => taller.a_medias.remove(&id),
            None => Some((Edita { nombre_solo: true, ..Default::default() }, String::new(), String::new())),
            Some(id) => taller.perfiles.de(id).map(|p| (Edita { id: Some(id), esfuerzo: p.esfuerzo, busca: p.busca, guarda: p.guarda, solo: p.solo, ..Default::default() }, p.nombre.clone(), p.prompt.clone())),
        };
        self.sonar(Sonido::Pagina);
        self.poner_escrito();
        self.poner_agentes();
    }

    /// Vuelve sin guardar. Uno nuevo a medio escribir queda para después.
    fn dejar_perfil(&mut self) {
        let taller = &mut self.centro.taller;
        taller.edita.take_if(|e| e.0.id.is_some());
        let lugar = taller.lugar;
        self.ir_a_lugar(lugar);
    }

    fn cambiar_edicion(&mut self, f: impl FnOnce(&mut Edita)) {
        let Some((e, ..)) = &mut self.centro.taller.edita else { return };
        e.borra = false;
        f(e);
        self.sonar(Sonido::Toque);
        self.poner_agentes();
    }

    pub(super) fn escribio_perfil(&mut self, c: Cuadro) {
        let Some(p) = self.panel_agentes() else { return };
        let texto = p.datos.campos[&c].texto();
        let Some((e, nombre, prompt)) = &mut self.centro.taller.edita else { return };
        (e.borra, e.falta) = (false, String::new());
        if c == Cuadro::NombreAgente {
            e.nombre_solo = texto.is_empty();
            *nombre = texto;
        } else {
            *prompt = texto;
        }
        self.nombrar_solo();
        self.poner_agentes();
    }

    /// Si el prompt dice cómo se llama, el nombre se llena solo.
    fn nombrar_solo(&mut self) {
        let Some((e, nombre, prompt)) = &mut self.centro.taller.edita else { return };
        let Some(n) = nombre_en(prompt).filter(|n| e.nombre_solo && n != nombre) else { return };
        nombre.clone_from(&n);
        if let Some(p) = self.panel_agentes() {
            p.datos.campos.get_mut(&Cuadro::NombreAgente).expect("está").poner(&n);
        }
    }

    pub(super) fn llego_prompt(&mut self, r: Option<std::result::Result<String, &'static str>>) {
        self.centro.taller.en_archivo = false;
        if let (Some(r), Some((e, _, prompt))) = (r, &mut self.centro.taller.edita) {
            e.falta.clear();
            match r {
                Ok(t) => *prompt = t.clone(),
                Err(porque) => e.falta = porque.into(),
            }
            let t = prompt.clone();
            if let Some(p) = self.panel_agentes() {
                p.datos.campos.get_mut(&Cuadro::Prompt).expect("está").poner(&t);
                p.datos.baja_nota = 0.0;
            }
            self.nombrar_solo();
            self.sonar(Sonido::Anotado);
        }
        if let Some(p) = self.panel_agentes() {
            ventanas::enfocar(p.ventana);
        }
        self.poner_agentes();
    }

    fn guardar_perfil(&mut self) {
        let taller = &mut self.centro.taller;
        let Some((e, nombre, prompt)) = taller.edita.clone() else { return };
        let (ruta, area) = e.id.and_then(|id| taller.perfiles.de(id)).map(|p| (p.ruta.clone(), p.area.clone())).unwrap_or_default();
        let antes = taller.perfiles.clone();
        let r = taller.perfiles.poner(Perfil { id: e.id.unwrap_or(0), nombre, prompt, esfuerzo: e.esfuerzo, busca: e.busca, guarda: e.guarda, solo: e.solo, area, ruta }).and_then(|id| {
            if guardar_perfiles(&taller.carpeta, &taller.perfiles) { Ok(id) } else { Err("No se pudo guardar. Inténtalo de nuevo.") }
        });
        match r {
            Ok(id) => {
                let nombre = taller.perfiles.de(id).map(|p| p.nombre.clone()).unwrap_or_default();
                taller.todos.todos.iter_mut().filter(|a| a.perfil == Some(id)).for_each(|a| a.nombre.clone_from(&nombre));
                let ultima = taller.todos.con(id).map(|a| a.id);
                taller.edita = None;
                taller.integrar();
                self.ir_a_lugar((Some(id), ultima));
            }
            Err(porque) => {
                taller.perfiles = antes;
                if let Some(e) = &mut taller.edita {
                    e.0.falta = porque.into();
                }
                self.sonar(Sonido::Borrar);
                self.poner_agentes();
            }
        }
    }

    /// La primera vez solo pregunta: su prompt no se puede recuperar.
    fn eliminar_perfil(&mut self) {
        let Some(id) = self.centro.taller.edita.as_ref().and_then(|e| e.0.id) else { return };
        self.sonar(Sonido::Borrar);
        let taller = &mut self.centro.taller;
        if let Some((e, ..)) = &mut taller.edita
            && !std::mem::replace(&mut e.borra, true)
        {
            return self.poner_agentes();
        }
        taller.edita = None;
        taller.perfiles.quitar(id);
        taller.todos.sin_perfil(id);
        guardar_perfiles(&taller.carpeta, &taller.perfiles);
        olvidar_prompt(&taller.carpeta, id);
        taller.integrar();
        taller.guardar();
        self.ir_a_lugar((None, None));
    }

    /// Desde su próxima conversación. Vacía: su carpeta propia, o la del equipo si no va solo.
    pub(super) fn fijar_carpeta(&mut self, id: u64, ruta: String, solo: bool) {
        let taller = &mut self.centro.taller;
        if let Some(p) = taller.perfiles.de_mut(id) {
            (p.ruta, p.solo) = (ruta, solo);
            guardar_perfiles(&taller.carpeta, &taller.perfiles);
            taller.integrar();
        }
    }
}
