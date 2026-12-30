//! Los paneles de los bordes: cuándo se abren, qué muestran y qué hace cada botón.
//! Se mueve igual que en la versión anterior: uno a la vez, y con su mismo atajo se va.
use super::*;
use crate::modelos::calendario;
use crate::modelos::charlas::Envio;
use crate::modelos::fechas;
use crate::modelos::isla::Cuadro;
use crate::modelos::limite::DIA;
use crate::modelos::notificacion::{Grupo, Notificacion, agrupar};
use crate::modelos::paneles::{EnPanel, Ficha as Chip, Pestana, Vista};
use crate::modelos::pendientes::cuantas;
use crate::servicios::imagenes::Icono;
use crate::servicios::notificaciones;
use crate::ventanas::panel::Panel;
use crate::ventanas::panel_toques::Accion;
use crate::vistas::barra::Dibujo;
use windows::Win32::UI::WindowsAndMessaging::{IDC_ARROW, IDC_HAND, IDC_IBEAM, IDC_SIZEALL};

const CADA_NOTIFICACIONES: Duration = Duration::from_secs(3);
const CADA_ARCHIVO: Duration = Duration::from_millis(400);
/// Cuánto se espera, después de escribir, para guardar.
const GUARDAR: Duration = Duration::from_millis(300);

pub(super) struct Paneles {
    /// El último es el abierto; los otros se están yendo.
    pub todos: Vec<Panel>,
    leer: Instant,
    /// De cuándo son las tareas que se muestran.
    fecha: Option<SystemTime>,
    borrador: Option<Instant>,
}

impl Paneles {
    pub fn nuevos() -> Paneles {
        Paneles { todos: vec![], leer: Instant::now(), fecha: None, borrador: None }
    }
    pub fn abierto(&mut self) -> Option<&mut Panel> {
        self.todos.iter_mut().rev().find(|p| !p.cerrando)
    }
    pub fn vista(&self) -> Option<Vista> {
        self.todos.iter().rev().find(|p| !p.cerrando).map(Panel::vista)
    }
}

impl App {
    // --- Abrir y cerrar ---

    pub(super) fn alternar_panel(&mut self, v: Vista) {
        if !self.centro.presente {
            return;
        }
        if self.paneles.vista() == Some(v) {
            return self.volver_del_panel();
        }
        // Con la versión anterior abierta, las tareas son suyas.
        if !matches!(v, Vista::Notificaciones | Vista::Agentes) && !self.centro.son_mios() {
            return self.toast_nota("Las tareas las tiene la otra Orilla", "Cierra la versión 0.4.0 para verlas aquí.");
        }
        let antes = self.donde_estaba();
        self.cerrar_panel();
        self.cerrar_anotar();
        self.isla.datos.foco = None;
        self.isla.cerrar();
        self.barra.sale();
        let estilo = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
        let Ok(h) = ventana(w!("OrillaPanel"), w!("Panel"), estilo, Some(al_panel)) else { return };
        let mut p = Panel::nuevo(h, v, antes);
        let ahora = equipo::ahora();
        let (a, m, _) = calendario::civil(ahora.div_euclid(DIA));
        let x = &mut p.datos;
        (x.ahora, x.mes, x.elegido) = (ahora, (a, m), ahora.div_euclid(DIA));
        if v == Vista::Pendientes {
            x.pestana = Pestana::de_clave(self.ajustes.valor("pendientesPestana").as_str().unwrap_or_default());
            let borrador = self.ajustes.valor("borrador").as_str().unwrap_or_default().to_string();
            x.campos.get_mut(&Cuadro::Tarea).expect("está").poner(&borrador);
        }
        p.enfocar_lo_primero();
        self.paneles.todos.push(p);
        if v == Vista::Notificaciones {
            self.paneles.leer = Instant::now() + CADA_NOTIFICACIONES;
            notificaciones::leer(&self.centro.buzon); // sale cuando llegan
        } else if v == Vista::Agentes {
            self.preparar_agentes();
            if let Some(p) = self.paneles.abierto() {
                p.salir();
            }
        } else {
            self.leer_tareas();
            self.poner_renovaciones();
            self.entender_en_panel();
            if let Some(p) = self.paneles.abierto() {
                p.salir();
            }
        }
        self.hacer();
        self.hacer_panel();
        self.refrescar();
    }

    /// La ventana de la persona, aunque ahora mande una pieza de Orilla.
    fn donde_estaba(&mut self) -> isize {
        let h = ventanas::al_frente();
        if h == self.isla.ventana {
            return self.isla.antes;
        }
        if h == self.barra.ventana {
            return self.barra.menu.as_ref().map_or(0, |m| m.antes);
        }
        self.paneles.todos.iter().find(|p| p.ventana == h).map_or(h.0 as isize, |p| p.antes)
    }

    pub(super) fn cerrar_panel(&mut self) {
        let Some(p) = self.paneles.abierto() else { return };
        p.guardar_edicion(); // lo que se estaba cambiando no se pierde
        self.guardar_escrito();
        self.hacer_panel();
        let Some(p) = self.paneles.abierto() else { return };
        let se_vio = p.esperando.is_none();
        p.cerrar();
        if se_vio {
            self.sonar(Sonido::Cerrar);
        }
    }

    /// Con el teclado se vuelve a la ventana donde estaba la persona.
    pub(super) fn volver_del_panel(&mut self) {
        let Some(p) = self.paneles.abierto() else { return };
        let (h, antes) = (p.ventana, p.antes);
        self.cerrar_panel();
        if ventanas::al_frente() == h {
            ventanas::enfocar(ventanas::manejador(antes));
        }
    }

    // --- Lo que se muestra ---

    pub(super) fn latido_paneles(&mut self, p: POINT) {
        self.paneles.todos.retain(|p| !p.termino());
        for x in &mut self.paneles.todos {
            x.mirar(p, &self.monitor);
        }
        let ahora = Instant::now();
        let Some(v) = self.paneles.vista() else { return };
        if self.paneles.borrador.is_some_and(|t| ahora >= t) || self.paneles.abierto().is_some_and(|p| p.nota_sucia.is_some_and(|t| ahora >= t)) {
            self.guardar_escrito();
        }
        let minuto = equipo::ahora();
        let cambia = self.paneles.abierto().is_some_and(|p| std::mem::replace(&mut p.datos.ahora, minuto) != minuto && { p.sucio = true; true });
        if cambia && v == Vista::Calendario {
            self.poner_renovaciones();
        }
        if cambia && v == Vista::Agentes {
            self.poner_agentes(); // los minutos que lleva cada uno
        }
        if ahora >= self.paneles.leer {
            if v == Vista::Notificaciones {
                self.paneles.leer = ahora + CADA_NOTIFICACIONES;
                notificaciones::leer(&self.centro.buzon);
            } else if v == Vista::Agentes {
                self.paneles.leer = ahora + CADA_ARCHIVO;
                self.mirar_otros_chats();
            } else {
                self.paneles.leer = ahora + CADA_ARCHIVO;
                let quieto = self.paneles.abierto().is_some_and(|p| p.apretado.is_none());
                if quieto && self.centro.tareas.fecha() != self.paneles.fecha {
                    self.leer_tareas();
                }
                self.poner_chats();
            }
        }
        self.hacer_panel();
    }

    fn leer_tareas(&mut self) {
        self.paneles.fecha = self.centro.tareas.fecha();
        if let (Some((tareas, notas)), Some(p)) = (self.centro.tareas.todo(), self.paneles.abierto()) {
            (p.datos.tareas, p.datos.notas) = (tareas, notas);
            p.sucio = true;
        }
        self.contar_pendientes();
    }

    fn poner_chats(&mut self) {
        let c = &self.centro.charlas;
        let chats: Vec<_> = c.lista().into_iter().filter(|x| c.puede(&x.quien.sesion)).map(|x| (x.quien.sesion.clone(), x.quien.nombre.clone())).collect();
        if let Some(p) = self.paneles.abierto()
            && p.datos.chats != chats
        {
            p.datos.a_claude = false; // cambiaron de lugar
            p.datos.chats = chats;
            p.sucio = true;
        }
    }

    pub(super) fn poner_renovaciones(&mut self) {
        let ahora = equipo::ahora();
        let uno = |u: Option<crate::modelos::limite::Uso>, n| u.and_then(|u| u.renueva).filter(|r| *r > ahora).map(|r| (r, n));
        let l = self.limites.ultimo.unwrap_or_default();
        if let Some(p) = self.paneles.abierto() {
            p.datos.renuevan = [uno(l.sesion, "Claude, sesión"), uno(l.semana, "Claude, semana")].into_iter().flatten().collect();
            p.sucio = true;
        }
    }

    // --- Notificaciones ---

    /// None: falta el permiso de Windows.
    pub(super) fn llegaron_notificaciones(&mut self, l: Option<Vec<Notificacion>>) {
        let Some(p) = self.paneles.abierto().filter(|p| p.vista() == Vista::Notificaciones) else { return };
        let permiso = l.is_some();
        let grupos = agrupar(l.unwrap_or_default());
        if p.datos.permiso != permiso || p.datos.grupos != grupos {
            for g in &grupos {
                if !g.app.is_empty() && !p.datos.iconos.contains_key(&g.app) {
                    p.datos.iconos.insert(g.app.clone(), None);
                    self.apps.pedir_icono(&Ficha::de_inicio(&g.app, &g.nombre));
                }
            }
            (p.datos.permiso, p.datos.grupos) = (permiso, grupos);
            p.sucio = true;
        }
        if p.esperando.is_some() {
            p.salir();
        }
        self.contar_notificaciones();
        self.hacer_panel();
    }

    fn contar_notificaciones(&mut self) {
        let Some(p) = self.paneles.abierto() else { return };
        self.isla.datos.notificaciones = p.datos.grupos.iter().map(|g| g.avisos.len() as u32).sum();
        self.isla.sucio = true;
    }

    pub(super) fn icono_de_panel(&mut self, id: &str, i: Option<&Icono>) {
        let Some(p) = self.paneles.abierto().filter(|p| p.vista() == Vista::Notificaciones) else { return };
        let Some(app) = p.datos.grupos.iter().find(|g| Ficha::de_inicio(&g.app, &g.nombre).id == id).map(|g| g.app.clone()) else { return };
        let Some(dibujo) = i.and_then(|i| Some(Dibujo { foto: self.dibujante.foto(i)?, placa: i.placa, web: false })) else { return };
        p.datos.iconos.insert(app, Some(dibujo));
        p.sucio = true;
    }

    fn quitar_notificaciones(&mut self, ids: Vec<u32>) {
        let Some(p) = self.paneles.abierto() else { return };
        for g in &mut p.datos.grupos {
            g.avisos.retain(|a| !ids.contains(&a.id));
        }
        p.datos.grupos.retain(|g| !g.avisos.is_empty());
        p.sucio = true;
        self.paneles.leer = Instant::now() + CADA_NOTIFICACIONES; // que una lectura de antes no las traiga de vuelta
        notificaciones::quitar(&self.centro.buzon, ids);
        self.contar_notificaciones();
    }

    fn abrir_notificacion(&mut self, id: u32) {
        let de = |g: &&Grupo| g.avisos.iter().any(|a| a.id == id);
        let Some(g) = self.paneles.abierto().and_then(|p| p.datos.grupos.iter().find(de).cloned()) else { return };
        self.quitar_notificaciones(vec![id]);
        self.cerrar_panel();
        if !g.app.is_empty() {
            self.barra.acciones.push(crate::ventanas::barra_toques::Accion::Tocar(Ficha::de_inicio(&g.app, &g.nombre), false));
            self.hacer();
        }
    }

    // --- Lo que se escribe ---

    fn en_campo(&mut self, c: Cuadro) -> String {
        self.paneles.abierto().map(|p| p.datos.campos[&c].texto()).unwrap_or_default()
    }

    /// Qué fecha se entiende de lo escrito.
    fn entender_en_panel(&mut self) {
        let texto = self.en_campo(Cuadro::Tarea);
        let Some(p) = self.paneles.abierto() else { return };
        let ahora = p.datos.ahora;
        let dia = (p.vista() == Vista::Calendario).then_some(p.datos.elegido);
        let e = fechas::entender(&texto, ahora, dia);
        p.datos.pista = e.fecha.filter(|_| !texto.trim().is_empty()).map(|f| calendario::frase(f, e.con_hora, ahora)).unwrap_or_default();
        p.sucio = true;
    }

    /// El borrador y la nota abierta.
    fn guardar_escrito(&mut self) {
        if self.paneles.borrador.take().is_some() {
            let texto = self.en_campo(Cuadro::Tarea);
            self.ajustes.fijar("borrador", texto.into());
        }
        let Some(p) = self.paneles.abierto() else { return };
        if p.nota_sucia.take().is_none() || !p.datos.en_nota {
            return;
        }
        let texto = p.datos.campos[&Cuadro::Nota].texto();
        if let Some(id) = self.centro.tareas.guardar_nota(p.nota.as_deref(), &texto) {
            p.nota = Some(id);
        }
        self.leer_tareas();
    }

    fn anotar_en_panel(&mut self) {
        let texto = self.en_campo(Cuadro::Tarea);
        let Some(p) = self.paneles.abierto() else { return };
        p.escribir_en(Cuadro::Tarea);
        if texto.trim().is_empty() {
            return;
        }
        let en_mes = p.vista() == Vista::Calendario;
        let dia = en_mes.then_some(p.datos.elegido);
        let Some(e) = self.centro.tareas.agregar(&texto, dia) else {
            return p.decir("No se pudo guardar. Inténtalo de nuevo.", false);
        };
        p.datos.campos.get_mut(&Cuadro::Tarea).expect("está").limpiar();
        p.datos.baja = 0.0;
        // Si el texto decía otro día, se muestra ese.
        if let Some(d) = e.fecha.map(|f| f.div_euclid(DIA)).filter(|d| en_mes && *d != p.datos.elegido) {
            p.elegir(d, false);
        }
        self.sonar(Sonido::Anotado);
        self.escribio_en_panel(Cuadro::Tarea);
        self.leer_tareas();
    }

    fn escribio_en_panel(&mut self, c: Cuadro) {
        let luego = Some(Instant::now() + GUARDAR);
        match c {
            Cuadro::Tarea => {
                if self.paneles.vista() == Some(Vista::Pendientes) {
                    self.paneles.borrador = luego;
                }
                self.entender_en_panel();
            }
            Cuadro::Nota => {
                if let Some(p) = self.paneles.abierto() {
                    p.nota_sucia = luego;
                }
            }
            Cuadro::Encargo => self.escribio_encargo(),
            Cuadro::NombreAgente | Cuadro::Prompt => self.escribio_perfil(c),
            _ => {}
        }
    }

    // --- Notas ---

    fn abrir_nota(&mut self, i: Option<usize>) {
        let Some(p) = self.paneles.abierto() else { return };
        let n = i.and_then(|i| p.datos.notas.get(i).cloned());
        p.datos.en_nota = true;
        p.nota = n.as_ref().map(|n| n.id.clone());
        p.nota_sucia = None;
        p.datos.baja_nota = 0.0;
        p.datos.campos.get_mut(&Cuadro::Nota).expect("está").poner(&n.map(|n| n.texto).unwrap_or_default());
        p.escribir_en(Cuadro::Nota);
    }

    /// Vuelve a la lista. Una nota que quedó en blanco no se conserva.
    fn cerrar_nota(&mut self, quitar: bool) {
        self.guardar_escrito();
        let Some(p) = self.paneles.abierto() else { return };
        let vacia = p.datos.campos[&Cuadro::Nota].texto().trim().is_empty();
        p.datos.en_nota = false;
        p.datos.baja = 0.0;
        p.enfocar_lo_primero();
        let id = p.nota.take();
        if let Some(id) = id.filter(|_| quitar || vacia)
            && self.centro.tareas.quitar_nota(&id)
            && quitar
        {
            self.ofrecer_deshacer("Nota eliminada");
        }
        self.leer_tareas();
    }

    // --- Lo que pide el panel ---

    fn ofrecer_deshacer(&mut self, texto: &str) {
        self.sonar(Sonido::Borrar);
        if let Some(p) = self.paneles.abierto() {
            p.decir(texto, true);
        }
    }

    pub(super) fn hacer_panel(&mut self) {
        while let Some(p) = self.paneles.todos.iter_mut().find(|p| !p.acciones.is_empty()) {
            for a in std::mem::take(&mut p.acciones) {
                match a {
                    Accion::Sonar(s) => self.sonar(s),
                    Accion::Enfocar => {
                        if let Some(p) = self.paneles.abierto() {
                            ventanas::enfocar(p.ventana);
                        }
                    }
                    Accion::Volver => self.volver_del_panel(),
                    Accion::Toca(e) => self.toca_panel(e),
                    Accion::Escribio(c) => self.escribio_en_panel(c),
                    Accion::Entro(Cuadro::Editar) => {
                        if let Some(p) = self.paneles.abierto() {
                            p.guardar_edicion();
                        }
                    }
                    Accion::Entro(Cuadro::Encargo) => self.lanzar_agente(false),
                    Accion::Entro(Cuadro::NombreAgente) => {
                        if let Some(p) = self.paneles.abierto() {
                            p.escribir_en(Cuadro::Prompt);
                        }
                    }
                    Accion::Entro(_) => self.anotar_en_panel(),
                    Accion::Guardar(id, texto) => {
                        self.centro.tareas.cambiar_texto(&id, &texto);
                        self.leer_tareas();
                    }
                    Accion::Mover(id, d) => {
                        self.sonar(Sonido::Anotado);
                        self.centro.tareas.mover(&id, Some(d));
                        self.leer_tareas();
                        if let Some(p) = self.paneles.abierto() {
                            let hoy = p.datos.ahora.div_euclid(DIA);
                            let el = if (d - hoy).abs() > 1 { "el " } else { "" };
                            p.decir(&format!("Queda para {el}{}", calendario::dia(d * DIA, p.datos.ahora)), false);
                        }
                    }
                    Accion::Elegir => self.entender_en_panel(),
                    Accion::Pestana(p) => {
                        self.guardar_escrito();
                        self.ajustes.fijar("pendientesPestana", p.clave().into());
                    }
                }
            }
        }
    }

    fn toca_panel(&mut self, e: EnPanel) {
        match e {
            EnPanel::BorrarTodo => {
                self.sonar(Sonido::Borrar);
                if let Some(p) = self.paneles.abierto() {
                    p.datos.grupos.clear();
                    p.sucio = true;
                }
                self.paneles.leer = Instant::now() + CADA_NOTIFICACIONES;
                notificaciones::limpiar(&self.centro.buzon);
                self.contar_notificaciones();
            }
            EnPanel::Abrir(id) => self.abrir_notificacion(id),
            EnPanel::Descartar(id) => {
                self.sonar(Sonido::Borrar);
                self.quitar_notificaciones(vec![id]);
            }
            EnPanel::BorrarGrupo(i) => {
                let Some(ids) = self.paneles.abierto().and_then(|p| p.datos.grupos.get(i)).map(|g| g.avisos.iter().map(|a| a.id).collect()) else { return };
                self.sonar(Sonido::Borrar);
                self.quitar_notificaciones(ids);
            }
            EnPanel::Permiso => {
                equipo::abrir_enlace("ms-settings:privacy-notifications");
                self.cerrar_panel();
            }
            EnPanel::Agregar => self.anotar_en_panel(),
            EnPanel::Casilla(i) => {
                let Some(t) = self.paneles.abierto().and_then(|p| p.datos.tareas.get(i).cloned()) else { return };
                let hecha = t.hecha.is_some();
                self.sonar(if hecha { Sonido::Deshacer } else { Sonido::Hecha });
                if hecha { self.centro.tareas.desmarcar(&t.id) } else { self.centro.tareas.hecha(&t.id) }
                self.leer_tareas();
            }
            EnPanel::Ficha(c) => self.toca_ficha(c),
            EnPanel::BorrarHechas => {
                let n = self.centro.tareas.quitar_hechas();
                self.leer_tareas();
                if n > 0 {
                    self.ofrecer_deshacer(&format!("{} {}", cuantas(n), if n == 1 { "borrada" } else { "borradas" }));
                }
            }
            EnPanel::Deshacer => {
                self.sonar(Sonido::Deshacer);
                self.centro.tareas.deshacer();
                self.leer_tareas();
                if let Some(p) = self.paneles.abierto() {
                    p.datos.aviso = None;
                    p.aviso_hasta = None;
                    if p.vista() == Vista::Pendientes && p.datos.editando.is_none() {
                        p.enfocar_lo_primero();
                    }
                }
            }
            EnPanel::Nota(i) => self.abrir_nota(Some(i)),
            EnPanel::NotaNueva => self.abrir_nota(None),
            EnPanel::VolverANotas => self.cerrar_nota(false),
            EnPanel::QuitarNota => self.cerrar_nota(true),
            EnPanel::SinFecha => self.alternar_panel(Vista::Pendientes),
            _ => self.toca_agentes(e),
        }
    }

    fn toca_ficha(&mut self, c: Chip) {
        let Some(p) = self.paneles.abierto() else { return };
        let Some(id) = p.datos.editando.clone() else { return };
        let hoy = p.datos.ahora.div_euclid(DIA);
        let chat = if let Chip::Chat(i) = c { p.datos.chats.get(i).cloned() } else { None };
        let texto = p.datos.campos[&Cuadro::Editar].texto().trim().to_string();
        if c == Chip::Eliminar {
            p.datos.editando = None;
            p.datos.a_claude = false;
            p.datos.foco = None;
            if self.centro.tareas.quitar_tarea(&id) {
                self.leer_tareas();
                self.ofrecer_deshacer("Tarea eliminada");
            }
            return;
        }
        p.guardar_edicion();
        self.hacer_panel(); // primero lo escrito, después su fecha
        match c {
            Chip::Hoy => self.centro.tareas.mover(&id, Some(hoy)),
            Chip::Manana => self.centro.tareas.mover(&id, Some(hoy + 1)),
            Chip::SinFecha => self.centro.tareas.mover(&id, None),
            Chip::Chat(_) => {
                let Some((sesion, nombre)) = chat else { return };
                let texto = if texto.is_empty() { self.paneles.abierto().and_then(|p| p.datos.tareas.iter().find(|t| t.id == id).map(|t| t.texto.clone())).unwrap_or_default() } else { texto };
                let ok = self.escribir_a_chat(&sesion, &texto) != Envio::Cerrado;
                self.sonar(if ok { Sonido::Anotado } else { Sonido::Borrar });
                if let Some(p) = self.paneles.abierto() {
                    p.decir(&if ok { format!("Enviada a {nombre}") } else { "Ese chat ya no está abierto".into() }, false);
                }
            }
            _ => {}
        }
        self.leer_tareas();
    }

    // --- Mouse y teclado ---

    pub(super) fn en_panel(&mut self, h: HWND, m: u32, a: WPARAM, x: i32, y: i32) {
        let e = self.monitor.escala;
        let (x, y) = (x as f32 / e, y as f32 / e);
        let abajo = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
        let Some(p) = self.paneles.todos.iter_mut().find(|p| p.ventana == h && !p.cerrando) else { return };
        match m {
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                unsafe { SetCapture(h) };
                p.aprieta(x, y, abajo(VK_SHIFT), m == WM_LBUTTONDBLCLK);
            }
            WM_MOUSEMOVE => p.mueve(x, y),
            WM_LBUTTONUP => {
                p.suelta(x, y);
                let _ = unsafe { ReleaseCapture() };
            }
            WM_CAPTURECHANGED => p.interrumpe(),
            WM_MOUSEWHEEL => p.rueda(-((a.0 >> 16) as i16 as f32) / WHEEL_DELTA as f32, x, y),
            WM_CHAR => {
                if let Some(c) = char::from_u32(a.0 as u32) {
                    p.escribe(c, equipo::pegar, equipo::copiar);
                }
            }
            WM_KEYDOWN => p.tecla(&self.dibujante, VIRTUAL_KEY(a.0 as u16), abajo(VK_CONTROL), abajo(VK_SHIFT)),
            // Está eligiendo el archivo de un prompt: vuelve acá.
            WM_ACTIVATE if self.centro.taller.en_archivo => {}
            // La persona se fue a otra ventana.
            WM_ACTIVATE => self.cerrar_panel(),
            _ => {}
        }
        self.hacer_panel();
        self.refrescar();
    }

    pub(super) fn puntero_panel(&self, h: HWND) -> Option<PCWSTR> {
        let p = self.paneles.todos.iter().find(|p| p.ventana == h)?;
        let hecha = |i: usize| p.datos.tareas.get(i).is_some_and(|t| t.hecha.is_some());
        Some(match p.sobre {
            _ if p.datos.arrastre.is_some() => IDC_SIZEALL,
            Some(Toca::Cuadro(_) | Toca::Panel(EnPanel::Dicho(_))) => IDC_IBEAM,
            None | Some(Toca::Panel(EnPanel::Fila(_))) => IDC_ARROW,
            Some(Toca::Panel(EnPanel::Texto(i))) if hecha(i) => IDC_ARROW,
            _ => IDC_HAND,
        })
    }
}

unsafe extern "system" fn al_panel(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    let (x, y) = (b.0 as i16 as i32, (b.0 >> 16) as i16 as i32);
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_LBUTTONUP | WM_MOUSEMOVE | WM_CAPTURECHANGED | WM_CHAR | WM_KEYDOWN => {
            con_app(|app| app.en_panel(h, m, a, x, y));
            return LRESULT(0);
        }
        WM_MOUSEWHEEL => {
            let mut p = POINT { x, y };
            let _ = unsafe { ScreenToClient(h, &mut p) };
            con_app(|app| app.en_panel(h, m, a, p.x, p.y));
            return LRESULT(0);
        }
        WM_ACTIVATE if a.0 & 0xFFFF == 0 => { con_app(|app| app.en_panel(h, m, a, 0, 0)); }
        WM_SETCURSOR => {
            if let Some(cual) = con_app(|app| app.puntero_panel(h)).flatten() {
                unsafe { SetCursor(LoadCursorW(None, cual).ok()) };
                return LRESULT(1);
            }
        }
        _ => {}
    }
    unsafe { DefWindowProcW(h, m, a, b) }
}
