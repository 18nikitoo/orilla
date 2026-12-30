//! La isla y lo que la alimenta: los controles, la música, el temporizador y los proyectos.
//! Los chats de Claude, las tareas y los avisos están en chats.rs y franjas.rs.
use super::chats::Charla;
use super::agentes::Taller;
use super::franjas::Franjas;
use super::*;
use crate::modelos::catalogo::llano;
use crate::modelos::charlas::Charlas;
use crate::modelos::config::{Atajo, Modo};
use crate::modelos::isla::*;
use crate::modelos::teclas::Paso;
use crate::modelos::temporizador::{Estado, Temporizador, Termino, final_};
use crate::servicios::atajos::Atajos;
use crate::servicios::avisos::{self, Avisos, Llega};
use crate::servicios::claude::{self, Preguntas};
use crate::servicios::imagenes::Icono;
use crate::servicios::musica::{Musica, Orden, Suena};
use crate::servicios::novedades::{Buzon, Novedad, aparte};
use crate::servicios::proyectos::{self, Proyecto};
use crate::servicios::radios::{Cual, Mando, Radios};
use crate::servicios::tareas::Tareas;
use crate::servicios::{ganchos, notificaciones};
use crate::ventanas::isla::{SOLICITUD, TOAST};
use crate::ventanas::isla_toques::Accion;
use crate::vistas::barra::Dibujo;
use crate::vistas::isla::{Extra, Tile};
use std::sync::mpsc::Receiver;

const CADA_SEGUNDO: Duration = Duration::from_secs(1);
const CADA_RADIO: Duration = Duration::from_secs(3);
const RECIENTE: Duration = Duration::from_secs(60); // en pausa, la carátula se queda este rato
const MOVIDO: u64 = 800; // recién movido a mano: la lectura no lo pisa
const RADIO_TARDA: Duration = Duration::from_secs(4);

pub(super) struct Centro {
    pub buzon: Buzon,
    recibe: Receiver<Novedad>,
    radios: Option<Mando>,
    musica: Option<Musica>,
    pub avisos: Avisos,
    pub charlas: Charlas,
    pub preguntas: Preguntas,
    pub tareas: Tareas,
    pub atajos: Atajos,
    /// ¿Los avisos de Claude llegan acá, o los tiene la versión anterior? None: aún no se sabe.
    mios: Option<bool>,
    /// Las piezas las pone esta versión.
    pub presente: bool,
    cada_segundo: Instant,
    cada_radio: Instant,
    pagina: Pagina, // la última que se eligió a mano
    ultimo_atajo: Option<Atajo>,
    movido: Option<Instant>,
    radio: [Option<(bool, Instant)>; 2], // lo que se pidió
    sono: Option<Instant>,
    fondo: Vec<Ficha>,
    pub todos: Vec<Proyecto>,
    pub copiado: String,
    pub charla: Charla,
    pub taller: Taller,
    pub franjas: Franjas,
}

impl Centro {
    pub fn nuevo(control: Control, ajustes: &Ajustes) -> Centro {
        let (buzon, recibe) = Buzon::nuevo(control);
        let carpeta = ajustes.carpeta();
        let mut charlas = Charlas::default();
        charlas.leer_cola(ajustes.valor("porEnviar"), equipo::ms());
        let ahora = Instant::now();
        Centro {
            radios: None,
            musica: None,
            avisos: Avisos::nuevos(&carpeta, buzon.clone()),
            charlas,
            preguntas: Preguntas::default(),
            tareas: Tareas::nuevas(&carpeta),
            atajos: Atajos::nuevos(control.ventana()),
            mios: None,
            presente: false,
            cada_segundo: ahora,
            cada_radio: ahora,
            pagina: ajustes.valor("islaPagina").as_str().map_or(Pagina::Claude, Pagina::de_clave),
            ultimo_atajo: None,
            movido: None,
            radio: [None; 2],
            sono: None,
            fondo: vec![],
            todos: vec![],
            copiado: String::new(),
            charla: Charla::default(),
            franjas: Franjas::default(),
            taller: Taller::nuevo(carpeta),
            buzon,
            recibe,
        }
    }

    pub fn son_mios(&self) -> bool {
        self.mios == Some(true)
    }
    fn pedir_musica(&self, o: Orden) {
        if let Some(m) = &self.musica {
            m.pedir(o);
        }
    }
}

impl App {
    /// Con la versión anterior abierta, todo lo pone ella.
    fn revisar_presencia(&mut self) {
        let Some(mios) = self.centro.mios else { return };
        if mios == self.centro.presente {
            return;
        }
        let si = mios;
        self.centro.presente = si;
        self.aplicar_isla();
        if si {
            let buzon = self.centro.buzon.clone();
            self.centro.radios.get_or_insert_with(|| Mando::nuevo(buzon.clone()));
            self.centro.musica.get_or_insert_with(|| Musica::nueva(buzon.clone()));
            self.isla.datos.tiempo = Temporizador::de(&self.ajustes.config.temporizador);
            claude::mirar_sesion(&buzon);
            self.aplicar_piezas();
            if self.ajustes.config.piezas.isla {
                self.isla.mostrar(Some(SALUDO));
            }
            self.barra.mostrar(Some(SALUDO));
            for i in 0..self.piezas.len() {
                if self.con_pieza(self.piezas[i].tipo) {
                    self.mostrar(i, Some(SALUDO));
                }
            }
            ganchos::actualizar_programa();
            // Si el instalador no alcanzó a limpiar todo.
            crate::servicios::novedades::aparte(crate::servicios::instalacion::limpiar);
        } else {
            self.cerrar_ajustes();
            self.aplicar_piezas();
            self.centro.atajos.soltar();
            self.isla.franja = [false; 4];
            self.isla.asomada = false;
            self.isla.abierta = false;
            self.isla.ocultar();
        }
    }

    /// Lo que la configuración dice de la isla.
    pub(super) fn aplicar_isla(&mut self) {
        let c = &self.ajustes.config;
        self.isla.modo = c.isla;
        let x = &mut self.isla.datos;
        (x.barra, x.isla) = (c.barra, c.isla);
        self.centro.charlas.activo = avisos::responde();
        x.conectado = avisos::conectado();
        if self.centro.presente {
            self.centro.atajos.poner(&c.atajos);
        }
        self.isla.rehacer();
        self.poner_charlas();
        self.aplicar_alt_tab();
    }

    pub(super) fn latido_isla(&mut self, p: POINT) {
        self.revisar_presencia();
        if !self.centro.presente {
            return;
        }
        let ms = equipo::ms();
        if let Some(t) = self.isla.datos.tiempo.revisar(ms) {
            self.guardar_tiempo();
            if t.a_tiempo {
                self.termino_el_tiempo(t);
            }
        }
        let t = &self.isla.datos.tiempo;
        let cuenta = (t.estado != Estado::Quieto).then(|| t.cuenta(ms));
        if cuenta != self.isla.datos.cuenta {
            self.isla.datos.cuenta = cuenta;
            self.isla.sucio = true;
        }
        self.isla.mirar(p, &self.monitor);
        self.turnos();
        self.latido_charlas();
        self.latido_franjas();
        self.hacer_isla();
    }

    /// Lo que se lee cada tanto, y solo mientras se ve.
    fn turnos(&mut self) {
        let ahora = Instant::now();
        let (abierta, pagina) = (self.isla.abierta, self.isla.datos.pagina);
        let en = |p: Pagina| abierta && pagina == p;
        if ahora >= self.centro.cada_segundo {
            // Cerrada, la música se mira la mitad de las veces.
            self.centro.cada_segundo = ahora + CADA_SEGUNDO * if abierta { 1 } else { 2 };
            if self.isla.a_la_vista() && self.isla.apretado != Some(Toca::Avance) {
                self.centro.pedir_musica(Orden::Leer);
            }
            if en(Pagina::Controles) || en(Pagina::Musica) {
                self.leer_niveles();
            }
            self.con_musica();
        }
        if ahora >= self.centro.cada_radio {
            self.centro.cada_radio = ahora + CADA_RADIO;
            self.centro.atajos.insistir();
            if en(Pagina::Controles) {
                self.leer_controles();
            }
        }
        self.copiar_niveles();
    }

    fn leer_controles(&mut self) {
        if let Some(r) = &self.centro.radios {
            r.leer();
        }
        notificaciones::contar(&self.centro.buzon);
        self.contar_pendientes();
    }

    // --- Volumen y brillo: los mismos de los costados ---

    fn leer_niveles(&mut self) {
        if !hace_poco(self.centro.movido, MOVIDO) {
            (0..self.piezas.len()).for_each(|i| self.sincronizar(i));
        }
    }
    fn copiar_niveles(&mut self) {
        let x = &mut self.isla.datos;
        let antes = (x.volumen, x.brillo);
        for p in &self.piezas {
            match p.tipo {
                Tipo::Volumen => x.volumen = (p.valor, p.silencio),
                Tipo::Brillo => x.brillo = Some(p.valor),
            }
        }
        if antes != (x.volumen, x.brillo) {
            self.isla.sucio = true;
        }
    }

    // --- Abrir y cerrar ---

    pub(super) fn abrir_isla(&mut self, p: Pagina, rapido: bool) {
        if self.centro.presente {
            self.isla.abrir_en(p, rapido);
            self.hacer_isla();
        }
    }
    pub(super) fn volver_isla(&mut self) {
        self.isla.cerrar();
        self.devolver_foco();
        self.hacer_isla();
    }
    pub(super) fn devolver_foco(&mut self) {
        self.isla.datos.foco = None;
        self.isla.sucio = true;
        if ventanas::al_frente() == self.isla.ventana {
            ventanas::enfocar(ventanas::manejador(self.isla.antes));
        }
    }
    pub(super) fn enfocar_isla(&mut self) {
        let antes = ventanas::al_frente();
        if antes != self.isla.ventana {
            self.isla.antes = antes.0 as isize;
            ventanas::enfocar(self.isla.ventana);
        }
    }
    /// La persona se fue a otra ventana.
    pub(super) fn salio_de_isla(&mut self) {
        self.isla.datos.foco = None;
        self.isla.sucio = true;
        if self.isla.abierta {
            self.isla.cerrar();
        }
        self.salio_de_anotar();
        self.hacer_isla();
        self.refrescar();
    }

    /// En qué página se abre: la última elegida, o donde está lo nuevo.
    pub(super) fn poner_inicial(&mut self) {
        self.isla.inicial = if self.centro.charla.nueva { Pagina::Claude } else { self.centro.pagina };
    }

    // --- Atajos de teclado ---

    pub(super) fn atajo(&mut self, id: usize) {
        let Some(a) = self.centro.atajos.cual(id).filter(|_| self.centro.presente) else { return };
        if a == Atajo::Anotar {
            return self.atajo_anotar();
        }
        let vista = match a { Atajo::Notificaciones => Some(Vista::Notificaciones), Atajo::Pendientes => Some(Vista::Pendientes), Atajo::Calendario => Some(Vista::Calendario), Atajo::Agentes => Some(Vista::Agentes), _ => None };
        if let Some(v) = vista {
            return self.alternar_panel(v);
        }
        self.cerrar_anotar();
        let copiado = if a == Atajo::Copiado { equipo::pegar().filter(|_| !equipo::copiado_es_privado()).unwrap_or_default() } else { String::new() };
        // El mismo atajo otra vez cierra, salvo que ahora haya otro texto copiado.
        let otro = !copiado.is_empty() && recorte(&copiado) != self.centro.copiado;
        if self.isla.abierta && self.centro.ultimo_atajo == Some(a) && !otro {
            return self.volver_isla();
        }
        match a {
            Atajo::Preguntar => {
                self.abrir_isla(Pagina::Claude, true);
                self.nota("");
                self.poner_copiado("");
                self.escribir_a(None);
                self.isla.escribir_en(Cuadro::Claude);
            }
            Atajo::Copiado => {
                self.abrir_isla(Pagina::Claude, true);
                self.escribir_a(None);
                if recorte(&copiado) != self.centro.copiado {
                    self.cerrar_charla(); // es otro tema, no sigue la conversación anterior
                }
                self.poner_copiado(&copiado);
                self.nota(if !copiado.is_empty() {
                    ""
                } else if equipo::copiado_es_privado() {
                    "Lo copiado está marcado como privado (por ejemplo, una contraseña), así que Orilla no lo lee."
                } else {
                    "No hay texto copiado. Copia algo con Ctrl+C y vuelve a intentarlo."
                });
                self.isla.escribir_en(Cuadro::Claude);
            }
            Atajo::Proyecto => self.abrir_proyectos(),
            _ => {}
        }
        self.centro.ultimo_atajo = Some(a); // después: cambiar de página lo borra
        self.hacer_isla();
        self.refrescar();
    }

    /// Texto copiado que acompaña a la pregunta. Vacío: ninguno.
    pub(super) fn poner_copiado(&mut self, t: &str) {
        let texto = recorte(t);
        let (total, van) = (t.chars().count(), texto.chars().count());
        self.isla.datos.contexto = (!texto.is_empty()).then(|| {
            let titulo = if total > van {
                format!("Texto copiado · solo los primeros {} de {} caracteres", miles(van), miles(total))
            } else {
                format!("Texto copiado · {} {}", miles(total), if total == 1 { "carácter" } else { "caracteres" })
            };
            (titulo, seguido(&texto.chars().take(300).collect::<String>()))
        });
        self.centro.copiado = texto;
        self.isla.sucio = true;
    }

    // --- Proyectos ---

    fn abrir_proyectos(&mut self) {
        self.isla.datos.campos.get_mut(&Cuadro::Proyectos).expect("está").limpiar();
        self.abrir_isla(Pagina::Proyectos, false);
        self.isla.escribir_en(Cuadro::Proyectos);
        self.filtrar_proyectos();
        proyectos::pedir(&self.centro.buzon);
    }
    fn filtrar_proyectos(&mut self) {
        let x = &mut self.isla.datos;
        let busca = llano(x.campos[&Cuadro::Proyectos].texto().trim());
        x.proyectos = self.centro.todos.iter().filter(|p| llano(&p.nombre).contains(&busca)).cloned().collect();
        x.elegido = 0;
        x.bajan.remove(&Lista::Proyectos);
        x.nota_proyectos = match (x.proyectos.is_empty(), self.centro.todos.is_empty()) {
            (false, _) => "",
            (_, false) => "Ningún proyecto con ese nombre.",
            _ => "Aún no hay proyectos. Aparecerán aquí cuando uses Claude Code en una carpeta.",
        }.into();
        self.isla.sucio = true;
    }
    fn abrir_proyecto(&mut self, i: usize) {
        if let Some(p) = self.isla.datos.proyectos.get(i) {
            proyectos::abrir(p.ruta.clone(), "", &self.centro.buzon);
            self.isla.cerrar();
        }
    }

    // --- Temporizador ---

    fn guardar_tiempo(&mut self) {
        self.ajustes.fijar("temporizador", self.isla.datos.tiempo.guardar());
        self.isla.sucio = true;
    }
    fn termino_el_tiempo(&mut self, t: Termino) {
        self.sonar(Sonido::Recordatorio);
        if self.isla.abierta {
            self.isla.ir_a(Pagina::Calendario, 1.0, false);
        } else {
            let tareas = self.centro.charlas.terminadas_desde(t.inicio);
            self.toast_tiempo(final_(t.minutos, tareas), if tareas > 0 { Pagina::Claude } else { Pagina::Calendario });
        }
    }

    pub(super) fn sonar(&mut self, s: Sonido) {
        self.sonidos.tocar(s, &self.ajustes.config);
    }

    // --- Lo que pide la isla ---

    pub(super) fn hacer_isla(&mut self) {
        while !self.isla.acciones.is_empty() {
            for a in std::mem::take(&mut self.isla.acciones) {
                match a {
                    Accion::Sonar(s) => self.sonar(s),
                    Accion::Aparecio => {
                        self.hoy();
                        self.centro.pedir_musica(Orden::Leer);
                    }
                    Accion::Abrio => self.al_abrir(),
                    Accion::Volver => self.volver_isla(),
                    Accion::Enfocar => self.enfocar_isla(),
                    Accion::Toca(t) => self.toca_isla(t),
                    Accion::Nivel(n, v) => {
                        let tipo = match n { Nivel::Volumen => Tipo::Volumen, Nivel::Brillo => Tipo::Brillo };
                        if let Some(i) = self.piezas.iter().position(|p| p.tipo == tipo) {
                            self.centro.movido = Some(Instant::now());
                            self.cambiar(i, v);
                            self.copiar_niveles();
                        }
                    }
                    Accion::Ir(ms) => self.centro.pedir_musica(Orden::Ir(ms)),
                    Accion::Escribio(Cuadro::Proyectos) => self.filtrar_proyectos(),
                    Accion::Escribio(Cuadro::Anotar) => self.entender(),
                    Accion::Escribio(_) => {}
                    Accion::Entro(Cuadro::Claude) => self.enviar(),
                    Accion::Entro(Cuadro::Proyectos) => self.abrir_proyecto(self.isla.datos.elegido),
                    Accion::Entro(Cuadro::Anotar) => self.guardar_tarea(),
                    Accion::Entro(Cuadro::OtraRespuesta) => self.otra_respuesta(),
                    Accion::Entro(Cuadro::Tarea | Cuadro::Editar | Cuadro::Nota | Cuadro::Encargo | Cuadro::NombreAgente | Cuadro::Prompt | Cuadro::Codigo | Cuadro::Pagina | Cuadro::NombrePagina) => {} // viven en otras ventanas
                    Accion::Pagina(p) => self.entrar(p),
                    Accion::CerrarAnotar => {
                        self.cerrar_anotar();
                        self.devolver_foco();
                    }
                }
            }
        }
    }

    fn al_abrir(&mut self) {
        self.centro.charla.nueva = false;
        self.isla.fijar_franja(TOAST, false);
        self.vaciar_toasts();
        self.cerrar_anotar();
        if self.isla.franja[SOLICITUD] {
            self.guardar_solicitud();
        }
        self.poner_charlas();
    }

    fn hoy(&mut self) {
        let (a, m, _) = crate::modelos::calendario::civil(equipo::ahora().div_euclid(crate::modelos::limite::DIA));
        self.isla.datos.mes = (a, m);
        self.isla.sucio = true;
    }

    fn entrar(&mut self, p: Pagina) {
        self.centro.ultimo_atajo = None;
        // Solo se recuerda la que se eligió a mano.
        if self.isla.pasa.is_some() && PAGINAS.contains(&p) && p != self.centro.pagina {
            self.centro.pagina = p;
            self.ajustes.fijar("islaPagina", p.clave().into());
            self.poner_inicial();
        }
        match p {
            Pagina::Claude if !self.isla.datos.sesion => claude::mirar_sesion(&self.centro.buzon),
            Pagina::Controles => {
                self.leer_niveles();
                self.leer_controles();
            }
            Pagina::Musica => {
                self.leer_niveles();
                self.centro.pedir_musica(Orden::Leer);
            }
            Pagina::Calendario => self.hoy(),
            Pagina::Fondo => {
                let buzon = self.centro.buzon.clone();
                aparte(move || buzon.mandar(Novedad::DeFondo(ventanas::de_fondo())));
            }
            _ => {}
        }
    }

    fn modo(&mut self, clave: &str, m: Modo) {
        let t = match m { Modo::Fija => "fija", Modo::Inteligente => "inteligente", Modo::Oculta => "oculta" };
        self.ajustes.fijar(clave, t.into());
        self.aplicar_todo();
    }

    pub(super) fn aplicar_todo(&mut self) {
        self.ajustes.revisar();
        self.monitor = monitor(self.ajustes.config.escala);
        self.rehacer_todo();
        self.mirar_pantalla = Instant::now();
    }

    fn toca_isla(&mut self, t: Toca) {
        match t {
            Toca::Radio(r) => {
                let i = r as usize;
                if self.isla.datos.radios[i].ocupado {
                    return; // ya está cambiando
                }
                let si = !self.isla.datos.radios[i].encendido;
                self.centro.radio[i] = Some((si, Instant::now() + RADIO_TARDA));
                let tile = &mut self.isla.datos.radios[i];
                (tile.ocupado, tile.encendido, tile.detalle) = (true, si, if si { "Encendiendo…" } else { "Apagando…" }.into());
                if let Some(m) = &self.centro.radios {
                    m.fijar(if r == Radio::Wifi { Cual::Wifi } else { Cual::Bluetooth }, si);
                }
            }
            Toca::IrWindows(r) => {
                equipo::abrir_enlace(if r == Radio::Wifi { "ms-settings:network-wifi" } else { "ms-settings:bluetooth" });
                self.isla.cerrar();
            }
            Toca::ModoBarra => self.modo("barraModo", siguiente_modo(self.ajustes.config.barra)),
            Toca::ModoIsla => self.modo("islaModo", siguiente_modo(self.ajustes.config.isla)),
            Toca::Tema => {
                self.ajustes.fijar("tema", if self.ajustes.oscuro { "claro" } else { "oscuro" }.into());
                self.aplicar_todo();
            }
            Toca::Notificaciones => self.alternar_panel(Vista::Notificaciones),
            Toca::Pendientes | Toca::VerPendientes => self.alternar_panel(Vista::Pendientes),
            Toca::CalendarioGrande => self.alternar_panel(Vista::Calendario),
            Toca::Agentes => self.alternar_panel(Vista::Agentes),
            Toca::Ajustes => self.abrir_ajustes(None),
            Toca::ReiniciarSi => self.otra_vez(),
            Toca::Restablecer => {
                self.isla.datos.reinicio = false;
                self.ajustes.restablecer();
                self.aplicar_todo();
            }
            Toca::Silencio => {
                if let Some(i) = self.piezas.iter().position(|p| p.tipo == Tipo::Volumen) {
                    self.silenciar(i);
                    self.copiar_niveles();
                }
            }
            Toca::App(i) => {
                if let Some(f) = self.centro.fondo.get(i) {
                    let inicio = &self.barra.todas;
                    match ventanas::lista(false).iter().find(|v| dock::de_ventana(v, inicio).is_some_and(|x| x.id == f.id)) {
                        Some(v) => ventanas::traer(v.id),
                        None => aplicaciones::abrir(f),
                    }
                    self.isla.cerrar();
                }
            }
            Toca::Anterior => self.centro.pedir_musica(Orden::Anterior),
            Toca::Siguiente => self.centro.pedir_musica(Orden::Siguiente),
            Toca::Pausa => {
                self.centro.pedir_musica(Orden::Pausa);
                if let Some(m) = &mut self.isla.datos.musica {
                    m.suena = !m.suena; // responde al toque; la lectura siguiente confirma
                }
            }
            Toca::Donde => self.leer_salidas(),
            Toca::Salida(i) => {
                if let (Some(a), Some(s)) = (&self.audio, self.isla.datos.salidas.get(i)) {
                    a.elegir(&s.id);
                }
                self.leer_salidas();
            }
            Toca::Hoy => self.hoy(),
            Toca::Mes(d) => {
                let (a, m) = self.isla.datos.mes;
                let n = a * 12 + m - 1 + d;
                self.isla.datos.mes = (n.div_euclid(12), n.rem_euclid(12) + 1);
            }
            Toca::Tiempo => {
                self.isla.datos.tiempo.tocar(equipo::ms());
                self.sonar(Sonido::Toque);
                self.guardar_tiempo();
            }
            Toca::TiempoReiniciar => {
                self.isla.datos.tiempo.reiniciar();
                self.guardar_tiempo();
            }
            Toca::Minutos(m) => {
                self.isla.datos.tiempo.elegir(m);
                self.guardar_tiempo();
            }
            Toca::Proyectos => self.abrir_proyectos(),
            Toca::Proyecto(i) => self.abrir_proyecto(i),
            Toca::QuitarContexto => {
                self.poner_copiado("");
                self.isla.escribir_en(Cuadro::Claude);
            }
            _ => self.toca_charla(t),
        }
        self.isla.sucio = true;
    }

    fn otra_vez(&mut self) {
        if let Ok(yo) = std::env::current_exe() {
            let _ = std::process::Command::new(yo).arg(OTRA_VEZ).spawn();
            self.control.avisar(WM_CLOSE, 0, 0);
        }
    }

    fn leer_salidas(&mut self) {
        self.isla.datos.salidas = self.audio.as_ref().map(Audio::salidas).unwrap_or_default();
        if self.isla.datos.extra == Extra::Salidas {
            self.isla.sucio = true;
        }
    }

    // --- Novedades de los otros hilos ---

    pub(super) fn novedades(&mut self) {
        while let Ok(n) = self.centro.recibe.try_recv() {
            match n {
                Novedad::Radios(r) => self.radios(r.unwrap_or_default()),
                Novedad::Musica(m) => self.musica(m),
                Novedad::Caratula(clave, c) => {
                    if self.isla.datos.musica.as_ref().is_some_and(|m| m.clave == clave) {
                        let (foto, tonos) = match c { Some((i, t)) => (self.dibujante.foto(&i), Some(t)), None => (None, None) };
                        self.isla.datos.caratula = foto;
                        self.isla.datos.tonos = tonos.unwrap_or(crate::modelos::tono::DE_SIEMPRE);
                    }
                }
                Novedad::Cuenta(n) => self.isla.datos.notificaciones = n,
                Novedad::Notificaciones(l) => self.llegaron_notificaciones(l),
                Novedad::Proyectos(l) => {
                    self.centro.todos = l;
                    let elegido = self.isla.datos.elegido;
                    self.filtrar_proyectos();
                    self.isla.datos.elegido = elegido.min(self.isla.datos.proyectos.len().saturating_sub(1));
                    self.llegaron_proyectos();
                }
                Novedad::SinAbrir(t) => {
                    self.isla.datos.nota_proyectos = t.into();
                    self.toast_nota("No se pudo abrir el proyecto", t);
                }
                Novedad::DeFondo(l) => {
                    let inicio = &self.barra.todas;
                    self.centro.fondo = l.iter().filter_map(|v| dock::de_ventana(v, inicio)).collect();
                    self.centro.fondo.sort_by_key(|f| llano(&f.nombre));
                    self.isla.datos.fondo = self.centro.fondo.iter().map(|f| (f.nombre.clone(), None)).collect();
                    self.centro.fondo.iter().for_each(|f| self.apps.pedir_icono(f));
                }
                Novedad::Sesion(si) => {
                    self.isla.datos.sesion = si;
                    self.en_ventana(|d| d.sesion = si);
                }
                Novedad::Fase(f) => self.llego_fase(f),
                Novedad::Pagina(r) => self.llego_pagina(r),
                Novedad::FondoPuesto(que, r) => self.fondo_puesto(que, r),
                Novedad::Version(v, a_mano) => self.llego_version(v, a_mano),
                Novedad::Respuesta(turno, a) => self.respondio(turno, a),
                Novedad::Claude(Llega::Mios(si)) => {
                    if self.centro.mios.is_none() && !si {
                        super::ajustes::hay_otra();
                    }
                    self.centro.mios = Some(si);
                    self.revisar_presencia();
                    self.aplicar_alt_tab();
                }
                Novedad::Claude(l) => self.llega(l),
                Novedad::Agente(id, vuelta, s) => self.llego_agente(id, vuelta, s),
                Novedad::Prompt(r) => self.llego_prompt(r),
                Novedad::Tecla(Paso::Panorama) => self.tecla_panorama(),
                Novedad::Fondo(m) => self.llego_fondo(m),
                Novedad::Escritorios => self.cambiaron_escritorios(),
                Novedad::Tecla(p) => self.tecla_alt_tab(p),
                Novedad::Escritorio(p, e) => self.abrir_escritorio(p, e),
                Novedad::FueraDelMenu => self.cerrar_escritorio(),
                Novedad::Miniatura(id, i) => self.llego_miniatura(id, &i),
            }
            self.isla.sucio = true;
        }
        self.hacer_isla();
        self.refrescar();
    }

    /// true si el ícono era de las apps de fondo.
    pub(super) fn icono_de_fondo(&mut self, id: &str, i: Option<&Icono>) -> bool {
        let Some(n) = self.centro.fondo.iter().position(|f| f.id == id) else { return false };
        if let (Some(i), Some(f)) = (i, self.isla.datos.fondo.get_mut(n)) {
            f.1 = self.dibujante.foto(i).map(|foto| Dibujo { foto, placa: i.placa, web: false });
            self.isla.sucio = true;
        }
        !self.barra.apps.iter().any(|a| a.ficha.id == id)
    }

    fn radios(&mut self, r: Radios) {
        for (i, una) in [r.wifi, r.bt].into_iter().enumerate() {
            let pedido = self.centro.radio[i];
            let logrado = pedido.is_none_or(|(si, _)| si == una.encendida);
            // Recién pedido: puede ser una lectura de antes.
            if !logrado && pedido.is_some_and(|(_, hasta)| Instant::now() < hasta) {
                continue;
            }
            self.centro.radio[i] = None;
            let detalle = match (logrado, una.hay, una.encendida) {
                (false, ..) => "No se pudo".into(),
                (_, false, _) => "No disponible".into(),
                (_, _, false) => "Apagado".into(),
                _ if !una.nombre.is_empty() => una.nombre,
                _ if i == 0 => "Sin red".into(),
                _ => "Encendido".into(),
            };
            self.isla.datos.radios[i] = Tile { hay: una.hay, encendido: una.encendida, ocupado: false, detalle };
        }
    }

    fn musica(&mut self, m: Option<Suena>) {
        if self.isla.apretado == Some(Toca::Avance) {
            return;
        }
        if m.as_ref().map(|m| &m.clave) != self.isla.datos.musica.as_ref().map(|m| &m.clave) {
            self.isla.datos.caratula = None;
            self.isla.datos.tonos = crate::modelos::tono::DE_SIEMPRE;
        }
        if m.as_ref().is_some_and(|m| m.suena) {
            self.centro.sono = Some(Instant::now());
        }
        let cambia = m.is_some() != self.isla.datos.musica.is_some();
        self.isla.datos.musica = m;
        self.con_musica();
        if cambia {
            self.isla.revisar(); // el panel se tiñe o vuelve a su color
        }
    }
    fn con_musica(&mut self) {
        let si = self.isla.datos.musica.is_some() && self.centro.sono.is_some_and(|t| t.elapsed() < RECIENTE);
        if si != self.isla.datos.con_musica {
            self.isla.datos.con_musica = si;
            self.isla.sucio = true;
        }
    }
}

/// Hasta donde se le manda a Claude.
fn recorte(t: &str) -> String {
    t.chars().take(12_000).collect()
}
