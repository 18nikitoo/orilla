//! Los agentes: lanzarlos, lo que piden, lo que cuentan y su panel. Crearlos y cambiarlos está
//! en perfiles.rs.
use super::*;
use crate::modelos::agentes::{Agentes, Estado, Freno, Hace, MAX_A_LA_VEZ, Nuevo, Suceso, archivo_que_cambia, de_clave, es_pedido, misma};
use crate::modelos::charlas::{Haciendo, PERMITE, Quien, proyecto};
use crate::modelos::companeros::{ATIENDE, clave, presentacion};
use crate::modelos::isla::Cuadro;
use crate::modelos::limite::DIA;
use crate::modelos::paneles::EnPanel;
use crate::modelos::solicitudes::{Decision, completo};
use crate::modelos::perfiles::{EMPIEZA, Perfil, Perfiles};
use crate::modelos::rutas::{Destino, Enlace};
use crate::servicios::agentes::{Encargo, Obreros, carpeta_propia, dentro, enlaces, guardar, leer, guardar_perfiles, leer_perfiles, mostrar_completo, olvidar_completo};
use crate::servicios::companeros;
use crate::servicios::proyectos::{self, Proyecto};
use crate::vistas::panel::{Edita, Otro};
use std::collections::HashMap;
use std::path::PathBuf;

/// El último proyecto en que se lanzó uno.
const PROYECTO: &str = "agentesProyecto";

/// Qué se ve en el panel: con cuál de sus agentes, y en qué conversación. (None, None): la lista.
pub(super) type Lugar = (Option<u64>, Option<u64>);

pub(super) struct Taller {
    pub todos: Agentes,
    pub perfiles: Perfiles,
    obreros: Obreros,
    pub carpeta: PathBuf,
    pub lugar: Lugar,
    /// Lo que se estaba escribiendo en cada lugar.
    borradores: HashMap<Lugar, String>,
    proyecto: Option<Proyecto>,
    /// El agente que se está creando o cambiando, con su nombre y su prompt.
    pub edita: Option<(Edita, String, String)>,
    /// Los que quedaron a medio escribir. None: uno nuevo.
    pub a_medias: HashMap<Option<u64>, (Edita, String, String)>,
    /// Está abierta la ventana para elegir un archivo.
    pub en_archivo: bool,
    /// Lo que se abre desde los mensajes a la vista, y de qué conversación y cuántos son.
    enlaces: (Option<(u64, usize)>, Vec<Vec<Enlace>>),
    /// Lo que los demás le dejaron pedido a cada uno.
    pedidos: HashMap<u64, usize>,
}

impl Taller {
    pub fn nuevo(carpeta: PathBuf) -> Taller {
        Taller {
            todos: leer(&carpeta, equipo::ms()), perfiles: leer_perfiles(&carpeta), obreros: Obreros::default(), carpeta, lugar: (None, None), borradores: HashMap::new(), proyecto: None,
            edita: None, a_medias: HashMap::new(), en_archivo: false, enlaces: (None, vec![]), pedidos: HashMap::new(),
        }
    }
    /// Con cuál de sus agentes se está.
    fn con(&self) -> Option<&Perfil> {
        self.lugar.0.and_then(|id| self.perfiles.de(id))
    }
    pub fn trabajan(&self) -> bool {
        self.todos.cuantos() != (0, 0)
    }
    pub fn guardar(&self) {
        guardar(&self.carpeta, &self.todos);
    }

    /// La carpeta que comparten, lista para usarse. None: no hay equipo, o no se pudo escribir.
    pub fn integrar(&mut self) -> Option<PathBuf> {
        let equipo = self.perfiles.juntos();
        if equipo.is_empty() {
            return None;
        }
        let base = companeros::carpeta(&self.perfiles)?;
        let areas = companeros::preparar(&base, &equipo).ok()?;
        let areas: Vec<(u64, String)> = equipo.iter().map(|q| q.id).zip(areas).collect();
        let antes = self.perfiles.clone();
        self.perfiles.equipo = base.to_string_lossy().into_owned();
        for (id, area) in areas {
            if let Some(q) = self.perfiles.de_mut(id) {
                q.area = area;
            }
        }
        if self.perfiles != antes {
            guardar_perfiles(&self.carpeta, &self.perfiles);
        }
        Some(base)
    }
    /// Los agentes pueden haber dejado archivos y pedidos nuevos.
    fn mirar_carpeta(&mut self) {
        self.enlaces.0 = None;
        let equipo = self.perfiles.juntos();
        let base = PathBuf::from(&self.perfiles.equipo);
        self.pedidos = if self.perfiles.equipo.is_empty() { HashMap::new() } else { equipo.iter().map(|p| (p.id, companeros::pedidos(&base, &clave(p, &equipo)))).filter(|p| p.1 > 0).collect() };
    }
    fn enlazar(&mut self) {
        let a = self.lugar.1.and_then(|id| self.todos.de(id));
        let cual = a.map(|a| (a.id, a.dichos.len()));
        if self.enlaces.0 != cual || cual.is_none() {
            self.enlaces = (cual, a.map(|a| enlaces(&a.ruta, &a.dichos)).unwrap_or_default());
        }
    }
    /// A quién consulta, por su nombre. Si no es del equipo, es una parte que delegó.
    fn nombrar(&self, s: Suceso) -> Suceso {
        let Suceso::Paso { id, hace: Hace::Consulta, que } = s else { return s };
        let equipo = self.perfiles.juntos();
        match equipo.iter().find(|p| clave(p, &equipo) == que) {
            Some(p) => Suceso::Paso { id, hace: Hace::Consulta, que: p.nombre.clone() },
            None => Suceso::Paso { id, hace: Hace::Delega, que },
        }
    }
}

impl App {
    // --- El panel ---

    pub(super) fn abrir_agentes(&mut self, ver: Option<u64>) {
        if self.paneles.vista() != Some(Vista::Agentes) {
            self.alternar_panel(Vista::Agentes);
        }
        if ver.is_some() {
            self.abrir_conversacion(ver);
        }
    }

    pub(super) fn panel_agentes(&mut self) -> Option<&mut crate::ventanas::panel::Panel> {
        self.paneles.abierto().filter(|p| p.vista() == Vista::Agentes)
    }

    /// Recién creado, antes de que se vea.
    pub(super) fn preparar_agentes(&mut self) {
        // Lo que se pedía en la isla se responde en el panel.
        if self.centro.charla.id_pedido().is_some_and(es_pedido) {
            self.guardar_solicitud();
        }
        // Vuelve a donde estaba, salvo que otro lo esté esperando.
        let taller = &mut self.centro.taller;
        if taller.edita.is_none() && taller.todos.todos.iter().any(|a| !a.pide.is_empty() && Some(a.id) != taller.lugar.1) {
            taller.lugar = (None, None);
        }
        // Los que ya estaban antes de que hubiera equipo.
        if taller.perfiles.equipo.is_empty() {
            taller.integrar();
        }
        taller.mirar_carpeta();
        self.leer_respuesta();
        self.poner_escrito();
        proyectos::pedir(&self.centro.buzon);
        if self.ajustes.config.limite {
            self.limites.revisar(true);
        }
        self.llegaron_proyectos();
        self.siguiente_solicitud();
    }

    /// Pasa todo a lo que se dibuja, en el panel y en la barra.
    pub(super) fn poner_agentes(&mut self) {
        let t = equipo::ms();
        self.centro.taller.enlazar();
        let taller = &self.centro.taller;
        self.barra.poner_agentes(taller.todos.cuantos());
        let ahora = equipo::ahora();
        let otros = self.otros_chats();
        let queda = self.limites.ultimo.and_then(|l| l.sesion).filter(|u| u.renueva.is_none_or(|r| r > ahora)).map(|u| 100 - u.usado.min(100));
        let Some(p) = self.paneles.abierto().filter(|p| p.vista() == Vista::Agentes) else { return };
        let x = &mut p.datos;
        x.t = t;
        x.agentes = taller.todos.todos.clone();
        x.hoy = taller.todos.desde(t - ahora.rem_euclid(DIA) * 60_000 - t.rem_euclid(60_000));
        x.proyectos = self.centro.todos.clone();
        x.proyecto = taller.proyecto.clone();
        x.perfiles = taller.perfiles.todos.iter().map(|p| Perfil { nombre: p.nombre.clone(), ruta: p.ruta.clone(), prompt: String::new(), area: String::new(), ..*p }).collect();
        if (x.con, x.charla) != taller.lugar || x.enlaces.len() != taller.enlaces.1.len() {
            (x.marca, x.copiado) = (None, None); // eran de otros mensajes
        }
        (x.con, x.charla) = taller.lugar;
        x.enlaces.clone_from(&taller.enlaces.1);
        x.pedidos.clone_from(&taller.pedidos);
        x.equipo = Some(taller.perfiles.equipo.clone()).filter(|e| !e.is_empty() && !taller.perfiles.juntos().is_empty());
        x.edita = taller.edita.as_ref().map(|e| e.0.clone());
        (x.queda, x.otros) = (queda, otros);
        p.sucio = true;
    }

    /// Los chats de Claude que trabajan o esperan algo, aunque no los haya lanzado Orilla.
    fn otros_chats(&self) -> Vec<Otro> {
        self.centro.charlas.lista().into_iter().filter(|c| matches!(c.estado, Haciendo::Trabajando | Haciendo::Pide)).map(|c| Otro {
            sesion: c.quien.sesion.clone(),
            nombre: c.quien.nombre.clone(),
            donde: match c.quien.origen.as_str() { "claude-desktop" => "En la app de Claude", "claude-vscode" => "En VS Code", "cli" => "En una terminal", _ => "En Claude Code" },
            estado: c.estado,
        }).collect()
    }

    /// Los demás chats van cambiando mientras el panel está abierto.
    pub(super) fn mirar_otros_chats(&mut self) {
        let otros = self.otros_chats();
        if self.panel_agentes().is_some_and(|p| p.datos.otros != otros) {
            self.poner_agentes();
        }
    }

    pub(super) fn llegaron_proyectos(&mut self) {
        let todos = &self.centro.todos;
        let taller = &mut self.centro.taller;
        if taller.proyecto.as_ref().is_none_or(|e| !todos.iter().any(|p| p.ruta == e.ruta)) {
            let ultimo = self.ajustes.valor(PROYECTO).as_str().unwrap_or_default();
            taller.proyecto = todos.iter().find(|p| p.ruta == ultimo).or(todos.first()).cloned();
        }
        self.poner_agentes();
    }

    pub(super) fn escribio_encargo(&mut self) {
        let Some(p) = self.panel_agentes() else { return };
        p.datos.freno.clear();
        p.datos.insiste = false;
        let texto = p.datos.campos[&Cuadro::Encargo].texto();
        let taller = &mut self.centro.taller;
        taller.borradores.insert(taller.lugar, texto);
    }

    /// Lo que había escrito donde se está ahora.
    pub(super) fn poner_escrito(&mut self) {
        let taller = &self.centro.taller;
        let borrador = taller.borradores.get(&taller.lugar).cloned().unwrap_or_default();
        let edita = taller.edita.clone();
        let Some(p) = self.panel_agentes() else { return };
        let mut pon = |c, t: &str| p.datos.campos.get_mut(&c).expect("está").poner(t);
        pon(Cuadro::Encargo, &borrador);
        if let Some((_, nombre, prompt)) = &edita {
            pon(Cuadro::NombreAgente, nombre);
            pon(Cuadro::Prompt, prompt);
        }
        let x = &mut p.datos;
        x.edita = edita.map(|e| e.0);
        x.freno.clear();
        (x.insiste, x.eligiendo, x.baja, x.baja_nota) = (false, false, 0.0, 0.0);
        p.enfocar_lo_primero();
    }

    /// Pasa de la lista a un agente o a una conversación, y de vuelta.
    pub(super) fn ir_a_lugar(&mut self, lugar: Lugar) {
        let taller = &mut self.centro.taller;
        taller.lugar = lugar;
        // Salió sin guardar: lo escrito lo espera.
        if let Some(e) = taller.edita.take().filter(|e| !(e.1.trim().is_empty() && e.2.trim().is_empty())) {
            taller.a_medias.insert(e.0.id, e);
        }
        taller.mirar_carpeta();
        self.leer_respuesta();
        self.poner_escrito();
        self.sonar(Sonido::Pagina);
        self.poner_agentes();
    }
    fn abrir_conversacion(&mut self, id: Option<u64>) {
        let taller = &self.centro.taller;
        let Some(a) = id.and_then(|id| taller.todos.de(id)) else { return self.ir_a_lugar((None, None)) };
        self.ir_a_lugar((a.perfil.filter(|p| taller.perfiles.de(*p).is_some()), id));
    }
    /// La conversación que está a la vista ya no es novedad.
    fn leer_respuesta(&mut self) {
        let taller = &mut self.centro.taller;
        let id = taller.lugar.1;
        if let Some(a) = id.and_then(|id| taller.todos.de_mut(id)).filter(|a| !a.trabaja() && !a.leido) {
            a.leido = true;
            taller.guardar();
        }
    }

    pub(super) fn frenar(&mut self, porque: String, insiste: bool) {
        self.sonar(Sonido::Borrar);
        if let Some(p) = self.panel_agentes() {
            (p.datos.freno, p.datos.insiste) = (porque, insiste);
            p.sucio = true;
        }
    }

    // --- Lanzar ---

    /// igual: la persona ya sabe que se pueden pisar.
    pub(super) fn lanzar_agente(&mut self, igual: bool) {
        self.lanzar(None, igual);
    }
    /// dicho: en vez de lo que está escrito, que se queda donde está.
    fn lanzar(&mut self, dicho: Option<&str>, igual: bool) {
        let Some(p) = self.panel_agentes() else { return };
        let mut encargo = dicho.map_or_else(|| p.datos.campos[&Cuadro::Encargo].texto().trim().to_string(), String::from);
        let igual = igual || p.datos.insiste;
        let taller = &mut self.centro.taller;
        let perfil = taller.con().cloned();
        let sigue = taller.lugar.1.and_then(|id| taller.todos.de(id)).map(|a| (a.id, a.ruta.clone(), a.sesion.clone(), a.trabaja()));
        if encargo.is_empty() {
            if perfil.is_none() || sigue.is_some() {
                return if let Some(p) = self.panel_agentes() { p.escribir_en(Cuadro::Encargo) };
            }
            encargo = EMPIEZA.into(); // que parta él
        }
        if sigue.as_ref().is_some_and(|s| s.3) {
            return self.frenar("Todavía está trabajando. Espera a que termine, o detenlo.".into(), false);
        }
        // Los que trabajan juntos comparten carpeta. Una conversación de antes sigue en la suya.
        let equipo = if perfil.as_ref().is_some_and(|p| taller.perfiles.en_equipo(p.id)) {
            let Some(base) = taller.integrar() else { return self.frenar("No se pudo preparar la carpeta del equipo. Revisa que se pueda escribir en ella.".into(), false) };
            Some(base.to_string_lossy().into_owned())
        } else {
            None
        };
        let ruta = match (&sigue, &perfil, &taller.proyecto) {
            (Some(s), ..) => s.1.clone(),
            _ if equipo.is_some() => equipo.clone().unwrap_or_default(),
            (_, Some(p), _) if !p.ruta.is_empty() => p.ruta.clone(),
            (_, Some(p), _) => match carpeta_propia(p) { Ok(r) => r, Err(porque) => return self.frenar(porque.into(), false) },
            (.., Some(p)) => p.ruta.clone(),
            _ => return self.elegir_proyecto(None),
        };
        let junto = equipo.is_some_and(|e| misma(&e, &ruta));
        let nombre = perfil.as_ref().map_or_else(|| proyecto(&ruta), |p| p.nombre.clone());
        match taller.todos.freno(&ruta) {
            Some(Freno::Lleno) => return self.frenar(format!("Ya hay {MAX_A_LA_VEZ} agentes trabajando. Espera a que termine uno."), false),
            Some(Freno::MismoProyecto) if !igual && !junto => return self.frenar(format!("Ya hay un agente en {}. Los dos podrían cambiar los mismos archivos.", proyecto(&ruta)), true),
            _ => {}
        }
        let t = equipo::ms();
        let nueva = sigue.is_none();
        let id = sigue.as_ref().map_or_else(|| taller.todos.nuevo(&nombre, &ruta, &encargo, t), |s| s.0);
        let sesion = sigue.map(|s| s.2).unwrap_or_default();
        let quien = perfil.as_ref().map(|p| (p, taller.carpeta.as_path()));
        let presenta = perfil.as_ref().filter(|_| junto).map(|p| presentacion(p, &taller.perfiles.juntos())).unwrap_or_default();
        let partio = taller.obreros.lanzar(id, &Encargo { ruta: &ruta, texto: &encargo, sesion: &sesion, perfil: quien, equipo: &presenta }, &self.centro.buzon);
        if let Err(porque) = partio {
            if nueva {
                taller.todos.detener(id, t);
                taller.todos.quitar(id);
            }
            return self.frenar(porque.into(), false);
        }
        if !nueva {
            taller.todos.seguir(id, &encargo, t);
        }
        let borrador = taller.borradores.remove(&taller.lugar);
        if let Some(p) = &perfil {
            if let Some(a) = taller.todos.de_mut(id) {
                a.perfil = Some(p.id);
            }
            // Aunque después cambie de nombre, su carpeta es esa.
            if p.ruta.is_empty() && !junto && let Some(p) = taller.perfiles.de_mut(p.id) {
                p.ruta = ruta.clone();
                guardar_perfiles(&taller.carpeta, &taller.perfiles);
            }
            taller.lugar.1 = Some(id);
        } else if nueva {
            self.ajustes.fijar(PROYECTO, ruta.into());
        }
        let taller = &mut self.centro.taller;
        if let Some(b) = borrador.filter(|_| dicho.is_some()) {
            taller.borradores.insert(taller.lugar, b);
        }
        taller.guardar();
        self.sonar(Sonido::Anotado);
        self.poner_escrito();
        self.poner_agentes();
    }

    /// None: se muestra la lista para elegirlo.
    pub(super) fn elegir_proyecto(&mut self, i: Option<usize>) {
        let Some(p) = self.panel_agentes() else { return };
        let elegido = i.and_then(|i| p.datos.proyectos.get(i).cloned());
        (p.datos.eligiendo, p.datos.baja) = (i.is_none(), 0.0);
        p.datos.freno.clear();
        p.datos.insiste = false;
        if i.is_some() {
            p.escribir_en(Cuadro::Encargo);
        }
        let taller = &mut self.centro.taller;
        match (elegido, taller.lugar.0) {
            (Some(e), Some(id)) => self.fijar_carpeta(id, e.ruta, true),
            (Some(e), None) => taller.proyecto = Some(e),
            _ => {}
        }
        self.sonar(Sonido::Toque);
        self.poner_agentes();
    }

    // --- Lo que cuentan ---

    pub(super) fn llego_agente(&mut self, id: u64, vuelta: u32, s: Suceso) {
        let taller = &mut self.centro.taller;
        if !taller.obreros.es_actual(id, vuelta) {
            return; // se detuvo, o ya terminó
        }
        let s = taller.nombrar(s);
        match taller.todos.suceso(id, s, equipo::ms()) {
            Nuevo::Nada => return,
            Nuevo::Cambio => {}
            Nuevo::Guarda => taller.guardar(),
            Nuevo::Pide(pedido) => return self.llego_peticion(pedido),
            Nuevo::YaNo(pedido) => {
                self.centro.charlas.resuelta(pedido, equipo::ms());
                self.tras_charlas();
            }
            Nuevo::Termino => self.termino_agente(id),
        }
        self.poner_agentes();
    }

    fn termino_agente(&mut self, id: u64) {
        self.centro.taller.obreros.soltar(id);
        self.retirar_pedidos(id);
        self.centro.taller.guardar();
        self.centro.taller.mirar_carpeta();
        let en_panel = self.panel_agentes().is_some();
        if en_panel && self.centro.taller.lugar.1 == Some(id) {
            self.leer_respuesta();
        }
        let Some(a) = self.centro.taller.todos.de(id) else { return };
        if en_panel {
            return self.sonar(if a.estado == Estado::Listo { Sonido::Listo } else { Sonido::Pregunta });
        }
        let bien = a.estado == Estado::Listo;
        let titulo = format!("{} {}", a.nombre, if !bien { "no pudo terminar" } else if a.perfil.is_some() { "te respondió" } else if a.conversa() { "te pregunta" } else { "terminó" });
        let detalle = a.resumen.clone();
        self.toast_agente(id, titulo, bien, &detalle);
    }

    fn detener_agente(&mut self, id: u64) {
        self.centro.taller.todos.detener(id, equipo::ms());
        self.centro.taller.obreros.detener(id);
        self.retirar_pedidos(id);
        self.centro.taller.guardar();
        self.sonar(Sonido::Borrar);
        self.poner_agentes();
    }

    // --- Lo que piden ---

    fn llego_peticion(&mut self, pedido: u64) {
        let Some((a, q)) = self.centro.taller.todos.peticion(pedido) else { return };
        // Solo si la persona lo eligió para este encargo o para este agente, y solo dentro de su
        // carpeta. Para siempre no vale en los documentos que decide ella.
        let perfiles = &self.centro.taller.perfiles;
        let guarda = a.perfil.and_then(|id| perfiles.de(id)).is_some_and(|p| p.guarda);
        if (a.cambios || guarda) && archivo_que_cambia(&q.herramienta, &q.datos).is_some_and(|f| dentro(&a.ruta, f) && (a.cambios || !companeros::es_central(&a.ruta, f, &perfiles.juntos()))) {
            return self.contestar_agente(pedido, PERMITE);
        }
        let quien = Quien { sesion: a.clave(), origen: "orilla".into(), chat: String::new(), nombre: a.nombre.clone() };
        self.centro.charlas.pedir_agente(pedido, &q.herramienta, &q.datos, quien, equipo::ms());
        if self.panel_agentes().is_some() {
            self.sonar(Sonido::Pregunta);
        }
        self.tras_charlas();
        self.poner_agentes();
    }

    /// Lo que decidió la persona, en el panel o en la isla.
    pub(super) fn contestar_agente(&mut self, pedido: u64, decision: &str) {
        let taller = &mut self.centro.taller;
        if let Some((id, linea)) = taller.todos.contestar(pedido, decision) {
            taller.obreros.decir(id, linea);
        }
        olvidar_completo(&taller.carpeta, pedido);
        self.poner_agentes();
    }

    fn retirar_pedidos(&mut self, id: u64) {
        let suyos: Vec<u64> = self.centro.charlas.pedidos.iter().filter(|p| de_clave(&p.quien.sesion) == Some(id)).map(|p| p.id).collect();
        for p in suyos {
            olvidar_completo(&self.centro.taller.carpeta, p);
            self.centro.charlas.resuelta(p, equipo::ms());
        }
        self.tras_charlas();
    }

    fn decidir_en_panel(&mut self, pedido: u64, d: Decision) {
        let t = equipo::ms();
        // Lo que apareció justo bajo el mouse todavía no se puede tocar.
        if !self.centro.taller.todos.peticion(pedido).is_some_and(|q| q.1.armada(t)) {
            return;
        }
        if self.centro.charlas.decidir(pedido, &d, t) {
            self.sonar(if matches!(d, Decision::Negar) { Sonido::Toque } else { Sonido::Hecha });
        }
        self.tras_charlas();
    }

    /// Desde ahora ese agente cambia los archivos de su proyecto sin preguntar.
    pub(super) fn dejar_cambios(&mut self, pedido: u64) {
        let Some(id) = self.centro.taller.todos.peticion(pedido).map(|q| q.0.id) else { return };
        let Some(a) = self.centro.taller.todos.de_mut(id) else { return };
        a.cambios = true;
        let listos: Vec<u64> = a.pide.iter().filter(|q| q.id != pedido && archivo_que_cambia(&q.herramienta, &q.datos).is_some_and(|f| dentro(&a.ruta, f))).map(|q| q.id).collect();
        for p in listos {
            self.centro.charlas.resuelta(p, equipo::ms());
            self.contestar_agente(p, PERMITE);
        }
    }

    /// Lo muy largo se lee entero aparte; después se puede decidir.
    pub(super) fn ver_completo(&mut self, pedido: u64) -> bool {
        let Some((_, q)) = self.centro.taller.todos.peticion(pedido) else { return false };
        let si = mostrar_completo(&self.centro.taller.carpeta, pedido, &completo(&q.herramienta, &q.datos));
        if si {
            self.centro.charlas.leida(pedido);
        }
        si
    }

    // --- Lo que se toca en el panel ---

    fn abrir_lugar(&mut self, r: &std::path::Path) {
        if equipo::mostrar_lugar(r) {
            self.sonar(Sonido::Toque);
        } else {
            self.frenar("Eso ya no está en ese lugar.".into(), false);
        }
    }

    pub(super) fn toca_agentes(&mut self, e: EnPanel) {
        match e {
            EnPanel::Lanzar => self.lanzar_agente(false),
            EnPanel::LanzarIgual => self.lanzar_agente(true),
            EnPanel::ElegirProyecto => {
                self.sonar(Sonido::Toque);
                proyectos::pedir(&self.centro.buzon);
            }
            EnPanel::Proyecto(i) => self.elegir_proyecto(Some(i)),
            EnPanel::Permitir(p) => self.decidir_en_panel(p, Decision::Permitir),
            EnPanel::Negar(p) => self.decidir_en_panel(p, Decision::Negar),
            EnPanel::TodosLosCambios(p) => {
                if self.centro.taller.todos.peticion(p).is_some_and(|q| q.1.armada(equipo::ms())) {
                    self.dejar_cambios(p);
                    self.decidir_en_panel(p, Decision::Permitir);
                }
            }
            EnPanel::PreguntarCambios(id) => {
                if let Some(a) = self.centro.taller.todos.de_mut(id) {
                    a.cambios = false;
                }
                self.sonar(Sonido::Toque);
                self.poner_agentes();
            }
            EnPanel::Revisar(p) => {
                self.cerrar_panel();
                self.mostrar_solicitud(p, false);
            }
            EnPanel::DetenerAgente(id) => self.detener_agente(id),
            EnPanel::VerAgente(id) => self.abrir_conversacion(Some(id)),
            EnPanel::VolverAAgentes => self.ir_a_lugar((None, None)),
            EnPanel::OtraConversacion => {
                let con = self.centro.taller.lugar.0;
                self.ir_a_lugar((con, None));
            }
            EnPanel::CopiarRespuesta(id) => {
                let dijo = self.centro.taller.todos.de(id).and_then(|a| a.dichos.iter().rev().find(|d| !d.mio)).map(|d| d.texto.clone());
                if let Some(t) = dijo {
                    equipo::copiar(&t);
                    self.sonar(Sonido::Hecha);
                }
            }
            EnPanel::CopiarDicho(n) => {
                if let Some(p) = self.panel_agentes()
                    && let Some(t) = p.datos.dicho(n)
                {
                    equipo::copiar(t);
                    p.datos.copiado = Some(n);
                    p.sucio = true;
                    self.sonar(Sonido::Hecha);
                }
            }
            EnPanel::Enlace(n, i) => match self.centro.taller.enlaces.1.get(n).and_then(|l| l.get(i)).map(|e| e.destino.clone()) {
                Some(Destino::Pagina(p)) => equipo::abrir_enlace(&p),
                Some(Destino::Lugar(r)) => self.abrir_lugar(&r),
                None => {}
            },
            EnPanel::AbrirCarpeta => {
                let taller = &mut self.centro.taller;
                let ruta = taller.lugar.1.and_then(|id| taller.todos.de(id)).map(|a| PathBuf::from(&a.ruta)).or_else(|| taller.integrar());
                if let Some(r) = ruta {
                    self.abrir_lugar(&r);
                }
            }
            EnPanel::AtenderPedidos => self.lanzar(Some(ATIENDE), false),
            EnPanel::EnTerminal(id) => {
                if let Some(a) = self.centro.taller.todos.de(id) {
                    proyectos::abrir(a.ruta.clone(), &a.sesion, &self.centro.buzon);
                }
                self.cerrar_panel();
            }
            EnPanel::QuitarAgente(id) => {
                self.centro.taller.todos.quitar(id);
                self.centro.taller.guardar();
                self.ir_a_lugar((None, None));
            }
            EnPanel::LimpiarAgentes => {
                self.centro.taller.todos.limpiar();
                self.centro.taller.guardar();
                self.sonar(Sonido::Borrar);
                self.poner_agentes();
            }
            EnPanel::ChatDeClaude(i) => {
                let Some(o) = self.panel_agentes().and_then(|p| p.datos.otros.get(i).cloned()) else { return };
                let pedido = self.centro.charlas.pedidos.iter().find(|p| p.quien.sesion == o.sesion).map(|p| p.id);
                self.cerrar_panel();
                match pedido { Some(id) => self.mostrar_solicitud(id, false), None => self.ir_al_chat(&o.sesion) }
            }
            _ => self.toca_perfiles(e),
        }
    }
}
