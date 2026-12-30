//! La Configuración, y lo que cada ajuste cambia: las piezas que se usan, la barra de
//! Windows, el fondo, las páginas, la cuenta de Claude, los atajos y las versiones nuevas.
use super::*;
use crate::modelos::ajustes::{Cambia, EnAjustes, Fase, GRUPOS, Grupo, Seccion, Version, clave_de_atajo, problema};
use crate::modelos::catalogo::{MAX_FIJADAS, Origen};
use crate::modelos::config::Atajo;
use crate::modelos::isla::Cuadro;
use crate::modelos::paginas::corta;
use crate::servicios::barra_windows::BarraWindows;
use crate::servicios::fondo_orilla::{self, Cual, IMAGENES, Que};
use crate::servicios::imagenes::{Icono, de_archivo};
use crate::servicios::sesion::Sesion;
use crate::servicios::{actualizacion, arranque, avisos, claude, ganchos, paginas};
use crate::ventanas::ajustes::VentanaAjustes;
use crate::ventanas::ajustes_toques::{Accion, Con};
use crate::vistas::ajustes::Pagina;
use crate::vistas::barra::Dibujo;
use serde_json::{Value, json};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_LWIN, VK_MENU, VK_RWIN};

/// Cómo estaba la barra de Windows antes de esconderla. Queda si algo se cierra de golpe.
const DE_WINDOWS: &str = "barraWindowsOriginal";
const YA_USADA: &str = "Otra app o Windows ya usa esa combinación. Prueba con otra.";
const BARRA_LLENA: &str = "La barra está llena. Quita una app o una página para agregar otra.";
const GUARDADA_AFUERA: &str = "Quedó guardada en el menú de Inicio. La barra está llena.";

pub(super) struct Configuracion {
    pub ventana: Option<VentanaAjustes>,
    sesion: Sesion,
    fase: Fase,
    pub version: Version,
    /// Antes de volver a buscar: si falla, se queda con lo que ya sabía.
    version_antes: Version,
    /// Cuándo se vuelve a mirar si hay otra. None: esta copia no se actualiza.
    buscar: Option<Instant>,
    fondo_ocupado: bool,
    /// Con qué aspecto está el fondo de Orilla.
    fondo: Cual,
    barra_windows: BarraWindows,
}

impl Configuracion {
    pub fn nueva(ajustes: &Ajustes) -> Configuracion {
        let instalada = arranque::instalada().is_some();
        if instalada {
            actualizacion::limpiar();
        }
        Configuracion {
            ventana: None, sesion: Sesion::default(), fase: Fase::Quieta, version: Version::Quieta, version_antes: Version::Quieta, buscar: instalada.then(|| Instant::now() + actualizacion::AL_ABRIR), fondo_ocupado: false,
            fondo: fondo_de(ajustes), barra_windows: BarraWindows::nueva(&ajustes.carpeta()),
        }
    }
}

fn fondo_de(a: &Ajustes) -> Cual {
    Cual { paisaje: a.config.paisaje, oscuro: a.oscuro }
}

impl App {
    // --- Qué piezas se usan ---

    pub(super) fn con_pieza(&self, t: Tipo) -> bool {
        let p = &self.ajustes.config.piezas;
        self.centro.presente && match t { Tipo::Volumen => p.volumen, Tipo::Brillo => p.brillo }
    }

    pub(super) fn aplicar_piezas(&mut self) {
        let (si, c) = (self.centro.presente, &self.ajustes.config);
        self.barra.apagar(!(si && c.piezas.barra));
        self.isla.apagar(!(si && c.piezas.isla));
        for i in 0..self.piezas.len() {
            if !self.con_pieza(self.piezas[i].tipo) {
                self.piezas[i].ocultar();
            }
        }
        self.aplicar_barra_windows(si && self.ajustes.config.sin_barra_windows);
    }

    fn aplicar_barra_windows(&mut self, esconder: bool) {
        if esconder == self.conf.barra_windows.escondida {
            return;
        }
        let guardada = self.ajustes.valor(DE_WINDOWS).as_i64();
        let original = guardada.unwrap_or_else(|| crate::servicios::barra_windows::estado() as i64);
        if esconder && guardada.is_none() {
            self.ajustes.fijar(DE_WINDOWS, original.into());
        }
        self.conf.barra_windows.aplicar(esconder, original as isize);
        if !esconder {
            self.ajustes.fijar(DE_WINDOWS, Value::Null);
        }
    }

    /// Antes de cerrarse, Windows queda como estaba.
    pub(super) fn despedirse(&mut self) {
        self.centro.taller.guardar(); // los que trabajan se detienen con Orilla y quedan para seguirlos
        self.aplicar_barra_windows(false);
    }

    /// Cambió el tema o el aspecto: el fondo de Orilla también. Si justo se está poniendo o
    /// quitando, espera a que termine.
    pub(super) fn aplicar_fondo(&mut self) {
        let cual = fondo_de(&self.ajustes);
        if cual != self.conf.fondo && self.centro.presente && !self.conf.fondo_ocupado {
            self.conf.fondo = cual;
            if self.ajustes.config.fondo_orilla {
                self.pedir_fondo(Que::Actualizar(cual));
            }
        }
    }
    fn pedir_fondo(&self, que: Que) {
        fondo_orilla::pedir(que, self.ajustes.valor("fondoAnterior").clone(), &self.centro.buzon);
    }
    pub(super) fn fondo_puesto(&mut self, que: Que, r: std::result::Result<bool, String>) {
        let a_mano = !matches!(que, Que::Actualizar(_));
        if let Ok(si) = r
            && si != self.ajustes.config.fondo_orilla
        {
            self.ajustes.fijar("fondoOrilla", si.into());
        }
        if a_mano {
            self.conf.fondo_ocupado = false;
            self.en_ventana(|d| d.fondo_error = r.is_err());
            self.aplicar_fondo();
        }
        self.llenar_ajustes();
    }

    // --- La ventana ---

    /// Se abrió Orilla otra vez: sus piezas ya están en pantalla, así que se muestra esto.
    pub(super) fn abrir_de_afuera(&mut self) {
        if self.centro.presente { self.abrir_ajustes(None) } else { hay_otra() }
    }

    pub(super) fn abrir_ajustes(&mut self, donde: Option<Seccion>) {
        if !self.centro.presente {
            return;
        }
        self.isla.cerrar();
        self.isla.datos.foco = None;
        if self.conf.ventana.is_none() {
            let Ok(h) = ventana(w!("OrillaAjustes"), w!("Configuración de Orilla"), WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_APPWINDOW, Some(al_ajustes)) else { return };
            poner_icono(h);
            let mut v = VentanaAjustes::nueva(h, donde.unwrap_or(Seccion::Apariencia), &self.ajustes, &self.monitor);
            let foto = |b| self.dibujante.foto(&de_archivo(b, 512)?);
            v.datos.fondos = IMAGENES.iter().filter_map(|i| foto(i.chicas[0]).zip(foto(i.chicas[1]))).collect();
            self.conf.ventana = Some(v);
            self.llenar_ajustes();
            self.llenar_paginas();
            claude::mirar_sesion(&self.centro.buzon);
        } else if let Some(v) = &mut self.conf.ventana {
            if let Some(s) = donde {
                v.ir_a(s);
            }
            let _ = unsafe { SetWindowPos(v.ventana, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
            v.acciones.push(Accion::Enfocar);
        }
        self.hacer_isla();
        self.hacer_ajustes();
        self.refrescar();
    }

    pub(super) fn cerrar_ajustes(&mut self) {
        let Some(v) = &mut self.conf.ventana else { return };
        v.sale(); // lo que estaba a medio escribir se guarda
        for a in std::mem::take(&mut v.acciones) {
            if matches!(a, Accion::Nombrar(..) | Accion::Graba(_)) {
                self.hace_ajuste(a);
            }
        }
        self.conf.ventana = None;
    }

    /// Deja de estar encima, para no tapar lo que se abrió.
    fn ajustes_atras(&self) {
        if let Some(v) = &self.conf.ventana {
            let _ = unsafe { SetWindowPos(v.ventana, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
        }
    }

    pub(super) fn en_ventana(&mut self, f: impl FnOnce(&mut crate::vistas::ajustes::Datos)) {
        if let Some(v) = &mut self.conf.ventana {
            v.cambiar(f);
        }
    }

    /// Pone al día todo lo que muestra.
    pub(super) fn llenar_ajustes(&mut self) {
        if self.conf.ventana.is_none() {
            return;
        }
        let config = self.ajustes.config.clone();
        let elegidas = GRUPOS.map(|g| g.cual(self.ajustes.valor(g.clave()).as_str().unwrap_or_default()));
        let (sesion, fase, version, ocupado) = (self.isla.datos.sesion, self.conf.fase, self.conf.version.clone(), self.conf.fondo_ocupado);
        let (instalado, arranque, se_actualiza) = (claude::ejecutable().is_some(), arranque::estado(), self.conf.buscar.is_some());
        let (avisos, responde) = (avisos::conectado(), avisos::responde());
        self.en_ventana(|d| {
            (d.config, d.elegidas) = (config, elegidas);
            (d.sesion, d.fase, d.version, d.fondo_ocupado) = (sesion, fase, version, ocupado);
            (d.instalado, d.arranque, d.se_actualiza) = (instalado, arranque, se_actualiza);
            (d.avisos, d.responde) = (avisos, responde);
            if d.archivo.is_empty() {
                (d.archivo, d.vista_avisos, d.vista_responder) = (ganchos::archivo().to_string_lossy().into(), ganchos::vista(false), ganchos::vista(true));
            }
        });
        self.llenar_atajos();
    }

    fn llenar_atajos(&mut self) {
        if self.conf.ventana.as_ref().is_some_and(|v| v.datos.grabando.is_none()) {
            let l = self.centro.atajos.estado();
            self.en_ventana(|d| d.atajos = l);
        }
    }

    // --- Páginas ---

    fn llenar_paginas(&mut self) {
        let fijadas = self.fijadas();
        let l = self.barra.paginas.clone();
        let Some(v) = &mut self.conf.ventana else { return };
        v.cambiar(|d| {
            let mut antes = std::mem::take(&mut d.paginas);
            d.paginas = l.iter().map(|f| Pagina {
                url: match &f.origen { Origen::Web { url, .. } => corta(url), _ => String::new() },
                dibujo: antes.iter_mut().find(|p| p.ficha.id == f.id).and_then(|p| p.dibujo.take()),
                en_barra: fijadas.iter().any(|x| x.id == f.id),
                ficha: f.clone(),
            }).collect();
        });
        v.datos.paginas.iter().filter(|p| p.dibujo.is_none()).for_each(|p| self.apps.pedir_icono(&p.ficha));
    }

    pub(super) fn icono_de_ajustes(&mut self, id: &str, i: Option<&Icono>) {
        let Some(v) = self.conf.ventana.as_mut().filter(|v| v.datos.paginas.iter().any(|p| p.ficha.id == id)) else { return };
        let Some(dibujo) = i.and_then(|i| Some(Dibujo { foto: self.dibujante.foto(i)?, placa: i.placa, web: true })) else { return };
        v.cambiar(|d| {
            if let Some(p) = d.paginas.iter_mut().find(|p| p.ficha.id == id) {
                p.dibujo = Some(dibujo);
            }
        });
    }

    fn guardar_fijadas(&mut self, l: &[Ficha]) {
        self.ajustes.fijar("fijadas", catalogo::guardar(l));
        self.actualizar_apps();
        self.llenar_paginas();
    }
    /// false: no cabe.
    fn en_barra_o_no(&mut self, id: &str, si: bool) -> bool {
        let mut l = self.fijadas();
        if l.iter().any(|f| f.id == id) == si {
            return true;
        }
        if !si {
            l.retain(|f| f.id != id);
        } else if l.len() >= MAX_FIJADAS {
            return false;
        } else {
            let Some(f) = self.barra.paginas.iter().find(|f| f.id == id).cloned() else { return true };
            l.push(f);
        }
        self.guardar_fijadas(&l);
        true
    }

    pub(super) fn llego_pagina(&mut self, r: std::result::Result<String, String>) {
        let error = match &r {
            Ok(id) => {
                let cabe = self.en_barra_o_no(id, true);
                self.sonar(Sonido::Anotado);
                if cabe { "" } else { GUARDADA_AFUERA }
            }
            Err(t) => t,
        }.to_string();
        self.en_ventana(|d| {
            (d.agregando, d.error_paginas) = (false, error);
            if r.is_ok() {
                d.campos.get_mut(&Cuadro::Pagina).expect("está").limpiar();
            }
        });
        self.llenar_paginas();
    }

    // --- Cuenta de Claude ---

    /// false: falta Claude Code.
    pub(super) fn iniciar_sesion(&mut self) -> bool {
        let si = self.conf.sesion.iniciar(&self.centro.buzon);
        if si {
            self.ajustes_atras();
        }
        si
    }
    pub(super) fn llego_fase(&mut self, f: Fase) {
        self.conf.fase = f;
        if matches!(f, Fase::Quieta | Fase::Error) {
            self.conf.sesion.termino();
        }
        if f == Fase::Error {
            self.nota("No se pudo iniciar sesión. Inténtalo de nuevo.");
        } else if f == Fase::Quieta {
            self.nota("");
        }
        self.en_ventana(|d| {
            d.fase = f;
            d.codigo_malo = false;
            let campo = d.campos.get_mut(&Cuadro::Codigo).expect("está");
            if !f.en_curso() {
                campo.limpiar(); // es de un solo uso
                d.con_codigo = false;
                if d.foco == Some(Cuadro::Codigo) {
                    d.foco = None;
                }
            } else if f == Fase::Malo {
                campo.todo();
            }
        });
    }
    fn entregar_codigo(&mut self) {
        let Some(v) = &self.conf.ventana else { return };
        let codigo = v.datos.campos[&Cuadro::Codigo].texto();
        if codigo.trim().is_empty() || self.conf.fase == Fase::Revisando {
            return;
        }
        if self.conf.sesion.entregar(&codigo) {
            self.conf.fase = Fase::Revisando;
            self.en_ventana(|d| (d.fase, d.codigo_malo) = (Fase::Revisando, false));
        } else {
            self.en_ventana(|d| d.codigo_malo = true);
        }
    }

    /// Cambió la conexión con Claude Code: se lee de nuevo.
    fn con_ganchos(&mut self, r: std::result::Result<(), String>) {
        let error = r.err().map(|e| if e.starts_with("No se pudo") { e } else { format!("No se pudo cambiar la configuración de Claude Code: {e}") });
        self.en_ventana(|d| {
            if error.is_none() {
                (d.confirma_avisos, d.confirma_responder) = (false, false);
            }
            d.error_avisos = error.unwrap_or_default();
        });
        self.aplicar_isla();
        self.llenar_ajustes();
    }

    // --- Atajos ---

    fn fijar_atajo(&mut self, a: Atajo, teclas: String) {
        let todos = self.ajustes.config.atajos.clone();
        let malo = if teclas.is_empty() { None } else { problema(a, &teclas, &todos).or_else(|| (!self.centro.atajos.libre(a, &teclas)).then_some(YA_USADA)) };
        if let Some(t) = malo {
            return self.en_ventana(|d| d.error_atajos = t.into()); // sigue esperando otra
        }
        let mapa: serde_json::Map<String, Value> = todos.into_iter().map(|(x, t)| (clave_de_atajo(x).to_string(), json!(if x == a { teclas.clone() } else { t }))).collect();
        self.ajustes.fijar("atajos", mapa.into());
        if let Some(v) = &mut self.conf.ventana {
            v.datos.error_atajos.clear();
            v.soltar_atajo();
        }
        self.centro.atajos.poner(&self.ajustes.config.atajos);
    }

    // --- Versiones nuevas ---

    fn buscar_version(&mut self, a_mano: bool) {
        if self.conf.buscar.is_none() || self.conf.version.ocupada() {
            return;
        }
        if a_mano {
            self.conf.version_antes = std::mem::replace(&mut self.conf.version, Version::Buscando);
            self.pintar_version();
        }
        actualizacion::buscar(a_mano, &self.centro.buzon);
    }
    pub(super) fn instalar_version(&mut self) {
        if self.centro.taller.trabajan() {
            return self.toast_nota("Hay agentes trabajando", "Orilla se cierra para actualizarse. Espera a que terminen, o detenlos.");
        }
        if let Some(i) = self.conf.version.lista().cloned() {
            actualizacion::instalar(i, &self.centro.buzon);
        }
    }
    pub(super) fn llego_version(&mut self, v: Version, a_mano: bool) {
        if !a_mano && self.conf.version.ocupada() {
            return; // la persona ya está en eso
        }
        let nueva = match v {
            Version::SinBuscar if !a_mano => return,
            Version::SinBuscar if self.conf.version_antes.lista().is_some() => self.conf.version_antes.clone(),
            Version::AlDia if !a_mano => Version::Quieta,
            v => v,
        };
        let ofrece = if a_mano { None } else { nueva.lista().map(|i| i.version.clone()) };
        self.conf.version = nueva;
        self.pintar_version();
        if let Some(version) = ofrece {
            // Una vez al día por versión.
            let (a, m, d) = crate::modelos::calendario::civil(equipo::ahora().div_euclid(crate::modelos::limite::DIA));
            let clave = format!("{version} {a:04}-{m:02}-{d:02}");
            if self.ajustes.valor("actualizacionOfrecida") != clave.as_str() {
                self.ajustes.fijar("actualizacionOfrecida", clave.into());
                self.ofrecer_version();
            }
        }
        if self.conf.version == Version::Instalando {
            self.salir(); // el instalador la vuelve a abrir
        }
    }
    fn pintar_version(&mut self) {
        let v = self.conf.version.clone();
        self.en_ventana(|d| d.version = v);
        self.recuerdo_de_version();
    }

    fn salir(&self) {
        self.control.avisar(WM_CLOSE, 0, 0);
    }

    // --- Lo que se toca ---

    pub(super) fn latido_ajustes(&mut self, p: POINT) {
        if !self.centro.presente {
            return self.cerrar_ajustes();
        }
        if self.conf.buscar.is_some_and(|t| Instant::now() >= t) {
            self.conf.buscar = Some(Instant::now() + actualizacion::CADA);
            if self.ajustes.config.avisar_versiones {
                self.buscar_version(false);
            }
        }
        let Some(v) = &mut self.conf.ventana else { return };
        v.mirar(p, unsafe { WindowFromPoint(p) } == v.ventana);
        self.hacer_ajustes();
    }

    pub(super) fn hacer_ajustes(&mut self) {
        while let Some(v) = &mut self.conf.ventana
            && !v.acciones.is_empty()
        {
            for a in std::mem::take(&mut v.acciones) {
                self.hace_ajuste(a);
            }
        }
    }

    fn hace_ajuste(&mut self, a: Accion) {
        match a {
            Accion::Enfocar => {
                if let Some(v) = &self.conf.ventana {
                    ventanas::enfocar(v.ventana);
                }
            }
            Accion::Cerrar => self.cerrar_ajustes(),
            Accion::Toca(e) => self.toca_ajuste(e),
            Accion::Entro(Cuadro::Pagina) => {
                let Some(v) = self.conf.ventana.as_ref().filter(|v| !v.datos.agregando) else { return };
                let texto = v.datos.campos[&Cuadro::Pagina].texto();
                self.en_ventana(|d| (d.agregando, d.error_paginas) = (true, String::new()));
                paginas::agregar(&texto, &self.centro.buzon);
            }
            Accion::Entro(Cuadro::Codigo) => self.entregar_codigo(),
            Accion::Entro(_) => {}
            Accion::Nombrar(i, nombre) => {
                if let Some(id) = self.id_de_pagina(i) {
                    paginas::renombrar(&id, &nombre);
                    self.actualizar_apps();
                    self.llenar_paginas();
                }
            }
            Accion::Grabo(a, t) => self.fijar_atajo(a, t),
            Accion::Graba(si) => {
                self.centro.atajos.pausar(si);
                self.llenar_atajos();
            }
        }
    }
    fn id_de_pagina(&self, i: usize) -> Option<String> {
        self.conf.ventana.as_ref()?.datos.paginas.get(i).map(|p| p.ficha.id.clone())
    }

    fn toca_ajuste(&mut self, e: EnAjustes) {
        match e {
            EnAjustes::Salir => self.salir(),
            EnAjustes::Elige(g, i) => {
                self.ajustes.fijar(g.clave(), g.opciones()[i].0.into());
                if g == Grupo::Aspecto {
                    self.ajustes.fijar(Grupo::Acento.clave(), Grupo::Acento.opciones()[0].0.into()); // trae el suyo
                }
                self.aplicar_todo();
                match g { Grupo::Suenan => self.sonar(Sonido::Pregunta), Grupo::Estilo | Grupo::Fuerza => self.sonar(Sonido::Hecha), _ => {} }
            }
            EnAjustes::Cambia(c) => self.cambia_ajuste(c),
            EnAjustes::Fondo if !self.conf.fondo_ocupado => {
                self.conf.fondo_ocupado = true;
                self.en_ventana(|d| (d.fondo_ocupado, d.fondo_error) = (true, false));
                self.conf.fondo = fondo_de(&self.ajustes);
                self.pedir_fondo(if self.ajustes.config.fondo_orilla { Que::Quitar } else { Que::Poner(self.conf.fondo) });
            }
            EnAjustes::Windows => {
                self.ajustes_atras();
                equipo::abrir_enlace("ms-settings:");
            }
            EnAjustes::Chat => {
                self.ajustes_atras();
                equipo::abrir_enlace("https://claude.ai/");
            }
            EnAjustes::QuitarPagina(i) => {
                if let Some(id) = self.id_de_pagina(i) {
                    self.en_barra_o_no(&id, false);
                    paginas::quitar(&id);
                    self.sonar(Sonido::Borrar);
                    self.actualizar_apps();
                    self.en_ventana(|d| d.error_paginas.clear());
                    self.llenar_paginas();
                }
            }
            EnAjustes::Sesion => { self.iniciar_sesion(); }
            EnAjustes::CancelarSesion => {
                self.conf.sesion.cancelar();
                self.llego_fase(Fase::Quieta);
            }
            EnAjustes::ActivarAvisos(true) => {
                let r = ganchos::instalar(avisos::responde());
                self.con_ganchos(r);
            }
            EnAjustes::ActivarResponder(true) => {
                let r = ganchos::instalar(true);
                self.con_ganchos(r);
            }
            EnAjustes::RestablecerAtajos => {
                if let Some(v) = &mut self.conf.ventana {
                    v.soltar_atajo();
                    v.datos.error_atajos.clear();
                }
                self.hacer_ajustes();
                self.ajustes.fijar("atajos", json!({}));
                self.centro.atajos.poner(&self.ajustes.config.atajos);
                self.llenar_atajos();
            }
            EnAjustes::Actualizar if self.conf.version.lista().is_some() => self.instalar_version(),
            EnAjustes::Actualizar => self.buscar_version(true),
            _ => {} // lo resuelve la ventana
        }
    }

    fn cambia_ajuste(&mut self, c: Cambia) {
        let Some(si) = self.conf.ventana.as_ref().map(|v| !v.datos.prendido(c)) else { return };
        if let Some(k) = c.clave() {
            self.ajustes.fijar(k, si.into());
            return self.aplicar_todo();
        }
        if let Some(k) = c.pieza() {
            let p = &self.ajustes.config.piezas;
            let mut todas = json!({ "isla": p.isla, "volumen": p.volumen, "brillo": p.brillo, "barra": p.barra });
            todas[k] = si.into();
            self.ajustes.fijar("piezas", todas);
            return self.aplicar_todo();
        }
        match c {
            Cambia::Arranque => {
                arranque::fijar(si);
                self.llenar_ajustes();
            }
            // Para encenderlos, la ventana muestra antes qué se agrega.
            Cambia::Avisos => self.con_ganchos(ganchos::quitar()),
            Cambia::Responder => {
                let r = ganchos::instalar(false);
                self.con_ganchos(r);
            }
            Cambia::Pagina(i) => {
                let Some(id) = self.id_de_pagina(i) else { return };
                let error = if self.en_barra_o_no(&id, si) { "" } else { BARRA_LLENA };
                self.en_ventana(|d| d.error_paginas = error.into());
            }
            _ => {}
        }
    }

    // --- Lo que llega de Windows ---

    /// true: ya se atendió.
    fn en_ajustes(&mut self, m: u32, a: WPARAM, b: LPARAM) -> bool {
        let abajo = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
        let Some(v) = &mut self.conf.ventana else { return false };
        let (px, py) = (b.0 as i16 as i32, (b.0 >> 16) as i16 as i32);
        let (x, y) = v.adentro(px, py);
        let mut hecho = true;
        match m {
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                unsafe { SetCapture(v.ventana) };
                if v.aprieta(x, y, abajo(VK_SHIFT), m == WM_LBUTTONDBLCLK) {
                    v.lleva = Some((px, py));
                }
            }
            WM_MOUSEMOVE => {
                if let Some((dx, dy)) = v.lleva {
                    let mut p = POINT::default();
                    if unsafe { GetCursorPos(&mut p) }.is_ok() {
                        v.mover(p.x - dx, p.y - dy);
                    }
                } else {
                    v.mueve(x);
                }
            }
            WM_LBUTTONUP => {
                v.suelta(x, y);
                let _ = unsafe { ReleaseCapture() };
            }
            WM_CAPTURECHANGED => v.interrumpe(),
            WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                let mut p = POINT { x: px, y: py };
                let _ = unsafe { ScreenToClient(v.ventana, &mut p) };
                let (x, y) = v.adentro(p.x, p.y);
                let muescas = (a.0 >> 16) as i16 as f32 / WHEEL_DELTA as f32;
                let de_lado = m == WM_MOUSEHWHEEL || abajo(VK_SHIFT);
                v.rueda(if m == WM_MOUSEHWHEEL { muescas } else { -muescas }, de_lado, x, y);
            }
            WM_CHAR => {
                if let Some(c) = char::from_u32(a.0 as u32) {
                    v.escribe(c, equipo::pegar, equipo::copiar);
                }
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let con = Con { ctrl: abajo(VK_CONTROL), alt: abajo(VK_MENU), mayus: abajo(VK_SHIFT), windows: abajo(VK_LWIN) || abajo(VK_RWIN) };
                hecho = v.tecla(VIRTUAL_KEY(a.0 as u16), con, b.0 >> 30 & 1 == 1);
            }
            // Mientras se elige un atajo, Alt no es para Windows.
            WM_SYSCHAR | WM_SYSKEYUP => hecho = v.datos.grabando.is_some(),
            WM_ACTIVATE => {
                v.sale(); // se fue a otra ventana
                hecho = false;
            }
            WM_CLOSE => v.acciones.push(Accion::Cerrar),
            _ => {}
        }
        self.hacer_ajustes();
        self.refrescar();
        hecho
    }

    fn puntero_ajustes(&self) -> Option<PCWSTR> {
        let v = self.conf.ventana.as_ref()?;
        Some(match v.sobre {
            Some(Toca::Cuadro(_)) => IDC_IBEAM,
            Some(Toca::Ajuste(EnAjustes::Mascota)) | None => IDC_ARROW,
            _ => IDC_HAND,
        })
    }
}

/// Por si Orilla se cerró de golpe, y su guardián también.
pub fn devolver_windows() {
    let mut a = Ajustes::nuevos();
    let original = a.valor(DE_WINDOWS).as_i64().unwrap_or(0);
    crate::servicios::barra_windows::devolver(original as isize);
    a.fijar(DE_WINDOWS, Value::Null);
}

/// La abre el desinstalador: deja Windows y Claude Code como estaban.
pub fn desinstalar() {
    if avisos::conectado() || avisos::responde() {
        let _ = ganchos::quitar();
    }
    arranque::fijar(false);
    let a = Ajustes::nuevos();
    if a.config.fondo_orilla {
        let _ = fondo_orilla::hacer(Que::Quitar, a.valor("fondoAnterior").clone());
    }
    devolver_windows();
}

/// La isla y la barra las tiene la versión anterior: se dice, en vez de no mostrar nada.
pub(super) fn hay_otra() {
    crate::servicios::novedades::aparte(|| unsafe {
        MessageBoxW(None, w!("La versión anterior de Orilla está abierta.\n\nCiérrala con “Salir de Orilla”, en su Configuración, y esta toma su lugar sola."), w!("Orilla"), MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND);
    });
}

fn poner_icono(h: HWND) {
    unsafe {
        let Ok(propia) = GetModuleHandleW(None) else { return };
        for (cual, lado) in [(ICON_BIG, GetSystemMetrics(SM_CXICON)), (ICON_SMALL, GetSystemMetrics(SM_CXSMICON))] {
            if let Ok(i) = LoadImageW(Some(propia.into()), PCWSTR(1 as _), IMAGE_ICON, lado, lado, LR_SHARED) {
                SendMessageW(h, WM_SETICON, Some(WPARAM(cual as usize)), Some(LPARAM(i.0 as isize)));
            }
        }
    }
}

unsafe extern "system" fn al_ajustes(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match m {
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_LBUTTONUP | WM_MOUSEMOVE | WM_CAPTURECHANGED | WM_MOUSEWHEEL | WM_MOUSEHWHEEL | WM_CHAR | WM_KEYDOWN | WM_SYSKEYDOWN | WM_SYSKEYUP | WM_SYSCHAR | WM_CLOSE => {
            if con_app(|app| app.en_ajustes(m, a, b)) == Some(true) {
                return LRESULT(0);
            }
            if m == WM_CLOSE {
                return LRESULT(0); // la cierra Orilla, o quedaría anotada como abierta
            }
        }
        WM_ACTIVATE if a.0 & 0xFFFF == 0 => { con_app(|app| app.en_ajustes(m, a, b)); }
        WM_SETCURSOR => {
            if let Some(cual) = con_app(|app| app.puntero_ajustes()).flatten() {
                unsafe { SetCursor(LoadCursorW(None, cual).ok()) };
                return LRESULT(1);
            }
        }
        _ => {}
    }
    unsafe { DefWindowProcW(h, m, a, b) }
}
