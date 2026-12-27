//! Apps instaladas y páginas guardadas: listarlas, sus íconos y abrirlas.
//! Leer es lento, así que lo hace un hilo aparte y avisa a la ventana de control.
use super::imagenes::{self, Icono};
use crate::modelos::catalogo::{EnInicio, Ficha, Origen, modelo, ordenar_inicio};
use crate::ventanas::control::{Control, LEIDO};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, Result, w};

pub enum Leido {
    Inicio(Vec<EnInicio>),
    Icono(String, Option<Icono>),
}

pub struct Aplicaciones {
    pide: Sender<Ficha>,
    recibe: Receiver<Leido>,
}

impl Aplicaciones {
    pub fn nuevas(control: Control) -> Aplicaciones {
        let (pide, pedidos) = channel::<Ficha>();
        let (envia, recibe) = channel();
        std::thread::spawn(move || {
            let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            let dar = |l| {
                let _ = envia.send(l);
                control.avisar(LEIDO, 0, 0);
            };
            // Primero los íconos de la barra, que se ven altiro; después la lista completa.
            let mut listada = false;
            loop {
                match pedidos.try_recv() {
                    Ok(f) => dar(Leido::Icono(f.id.clone(), icono(&f))),
                    Err(_) if !listada => {
                        listada = true;
                        dar(Leido::Inicio(ordenar_inicio(instaladas().unwrap_or_default())));
                    }
                    Err(_) => match pedidos.recv() {
                        Ok(f) => dar(Leido::Icono(f.id.clone(), icono(&f))),
                        Err(_) => return,
                    },
                }
            }
        });
        Aplicaciones { pide, recibe }
    }

    pub fn pedir_icono(&self, f: &Ficha) {
        let _ = self.pide.send(f.clone());
    }
    pub fn leido(&self) -> Option<Leido> {
        self.recibe.try_recv().ok()
    }
}

fn expandir(ruta: &str) -> String {
    let mut partes = ruta.split('%');
    let mut salida = partes.next().unwrap_or("").to_string();
    while let (Some(variable), resto) = (partes.next(), partes.next()) {
        salida += &std::env::var(variable).unwrap_or_default();
        salida += resto.unwrap_or("");
    }
    salida
}

fn en_inicio(app_id: &str) -> String {
    format!(r"shell:AppsFolder\{app_id}")
}

pub fn icono(f: &Ficha) -> Option<Icono> {
    match &f.origen {
        Origen::Web { icono, .. } => imagenes::de_pagina(icono),
        Origen::Inicio(id) => imagenes::de_shell(&en_inicio(id)),
        Origen::Ruta(r) => imagenes::de_shell(r),
        Origen::Modelo => {
            let m = modelo(&f.id)?;
            [m.icono, m.ruta].iter().filter(|r| !r.is_empty()).map(|r| expandir(r)).filter(|r| Path::new(r).exists()).find_map(|r| imagenes::de_shell(&r))
                .or_else(|| (!m.app_id.is_empty()).then(|| imagenes::de_shell(&en_inicio(m.app_id))).flatten())
        }
    }
}

/// Todo lo que figura en el menú Inicio de Windows.
fn instaladas() -> Result<Vec<EnInicio>> {
    unsafe {
        let carpeta: IShellItem = SHCreateItemFromParsingName(w!("shell:AppsFolder"), None)?;
        let lista: IEnumShellItems = carpeta.BindToHandler(None, &BHID_EnumItems)?;
        let texto = |i: &IShellItem, cual| {
            i.GetDisplayName(cual).map_or(String::new(), |p| {
                let t = p.to_string().unwrap_or_default();
                CoTaskMemFree(Some(p.0 as _));
                t
            })
        };
        let mut apps = Vec::new();
        let mut uno = [None];
        while lista.Next(&mut uno, None).is_ok() {
            let Some(i) = uno[0].take() else { break };
            apps.push(EnInicio { nombre: texto(&i, SIGDN_NORMALDISPLAY), app_id: texto(&i, SIGDN_PARENTRELATIVEPARSING) });
        }
        Ok(apps)
    }
}

/// Abre algo como lo haría el Explorador. Puede tardar: va en otro hilo.
fn lanzar(que: String, argumentos: &'static str) {
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let carpeta = Path::new(&que).parent().filter(|_| !que.contains("://") && !que.starts_with("shell:")).map(|p| HSTRING::from(p.as_os_str()));
        let carpeta = carpeta.as_ref().map_or(PCWSTR::null(), |c| PCWSTR(c.as_ptr()));
        ShellExecuteW(None, w!("open"), &HSTRING::from(&que), &HSTRING::from(argumentos), carpeta, SW_SHOWNORMAL);
    });
}

pub fn abrir(f: &Ficha) {
    match &f.origen {
        // Solo páginas: la dirección viene de un archivo.
        Origen::Web { url, .. } if url.starts_with("https://") || url.starts_with("http://") => lanzar(url.clone(), ""),
        Origen::Web { .. } => {}
        Origen::Inicio(id) => lanzar(en_inicio(id), ""),
        Origen::Ruta(r) => lanzar(r.clone(), ""),
        Origen::Modelo => {
            let Some(m) = modelo(&f.id) else { return };
            let ruta = expandir(m.ruta);
            if !ruta.is_empty() && Path::new(&ruta).exists() { lanzar(ruta, m.argumentos) } else if !m.app_id.is_empty() { lanzar(en_inicio(m.app_id), "") }
        }
    }
}

pub fn carpeta() -> PathBuf {
    std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default().join(".orilla")
}

pub fn fecha_paginas() -> Option<std::time::SystemTime> {
    std::fs::metadata(carpeta().join("paginas.json")).and_then(|m| m.modified()).ok()
}

/// Las páginas que la persona guardó en Configuración.
pub fn paginas() -> Vec<Ficha> {
    let texto = std::fs::read_to_string(carpeta().join("paginas.json")).unwrap_or_default();
    let leidas: Value = serde_json::from_str(&texto).unwrap_or_default();
    leidas.as_array().into_iter().flatten().filter_map(|p| {
        let en = |k: &str| p[k].as_str().map(String::from);
        let (id, url, nombre) = (en("id")?, en("url")?, en("nombre")?);
        id.starts_with("web:").then(|| Ficha { corto: nombre.clone(), id, nombre, origen: Origen::Web { url, icono: en("icono").unwrap_or_default() } })
    }).collect()
}
