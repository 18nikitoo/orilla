//! Lo que suena en cualquier app (Spotify, Chrome…), por los controles multimedia de
//! Windows. No se conecta a ninguna cuenta ni a internet.
use super::esperar::esperar;
use super::imagenes::{self, Icono};
use super::novedades::{Buzon, Novedad, aparte};
use crate::modelos::tono::{self, Tonos};
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Sesion, GlobalSystemMediaTransportControlsSessionManager as Gestor,
    GlobalSystemMediaTransportControlsSessionMediaProperties as Datos, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Reproduccion,
};
use windows::Storage::Streams::DataReader;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::core::Result;

const ESPERA: u64 = 3000;
const LADO: u32 = 160; // px de la carátula
const MAX: u64 = 8 << 20;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Suena {
    pub clave: String,
    pub app: String,
    pub titulo: String,
    pub artista: String,
    pub suena: bool,
    pub pos: i64,
    pub dur: i64,
    pub pausa: bool,
    pub siguiente: bool,
    pub anterior: bool,
    pub ir: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Orden {
    Leer,
    Pausa,
    Siguiente,
    Anterior,
    Ir(i64),
}

pub struct Musica(Sender<Orden>);

impl Musica {
    pub fn nueva(buzon: Buzon) -> Musica {
        let (envia, recibe) = channel::<Orden>();
        aparte(move || {
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            let mut gestor: Option<Gestor> = None;
            // La carátula pesa: se lee al cambiar de canción y un par de veces más después,
            // porque algunas apps publican primero el título y luego la imagen.
            let (mut clave, mut lecturas) = (String::new(), 0);
            while let Ok(orden) = recibe.recv() {
                // Varias lecturas pedidas mientras se atendía otra cosa son una sola.
                let ordenes: Vec<Orden> = std::iter::once(orden).chain(recibe.try_iter()).collect();
                if gestor.is_none() {
                    gestor = Gestor::RequestAsync().and_then(|o| esperar(o, ESPERA)).ok();
                }
                let Some(g) = &gestor else {
                    buzon.mandar(Novedad::Musica(None));
                    continue;
                };
                for o in ordenes.into_iter().filter(|o| *o != Orden::Leer) {
                    let _ = hacer(g, o);
                    std::thread::sleep(Duration::from_millis(120)); // para leer ya el estado nuevo
                }
                let Ok(Some((s, datos))) = leer(g) else {
                    clave.clear();
                    buzon.mandar(Novedad::Musica(None));
                    continue;
                };
                if s.clave != clave {
                    (clave, lecturas) = (s.clave.clone(), 0);
                }
                lecturas += 1;
                buzon.mandar(Novedad::Musica(Some(s)));
                if matches!(lecturas, 1 | 3 | 6) {
                    let c = caratula(&datos).ok().flatten();
                    if lecturas == 1 || c.is_some() {
                        buzon.mandar(Novedad::Caratula(clave.clone(), c));
                    }
                }
            }
        });
        Musica(envia)
    }
    pub fn pedir(&self, o: Orden) {
        let _ = self.0.send(o);
    }
}

fn suena(s: &Sesion) -> bool {
    s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|e| e == Reproduccion::Playing)
}

/// La que está sonando; si ninguna suena, la última que se usó.
fn actual(g: &Gestor) -> Option<Sesion> {
    let a = g.GetCurrentSession().ok();
    if a.as_ref().is_some_and(suena) {
        return a;
    }
    g.GetSessions().ok()?.into_iter().find(suena).or(a)
}

fn hacer(g: &Gestor, o: Orden) -> Result<()> {
    let Some(s) = actual(g) else { return Ok(()) };
    let op = match o {
        Orden::Leer => return Ok(()),
        Orden::Pausa => s.TryTogglePlayPauseAsync()?,
        Orden::Siguiente => s.TrySkipNextAsync()?,
        Orden::Anterior => s.TrySkipPreviousAsync()?,
        Orden::Ir(ms) => s.TryChangePlaybackPositionAsync(ms.max(0) * 10_000 + s.GetTimelineProperties()?.StartTime()?.duration)?,
    };
    esperar(op, ESPERA).map(|_| ())
}

fn leer(g: &Gestor) -> Result<Option<(Suena, Datos)>> {
    let Some(s) = actual(g) else { return Ok(None) };
    let d = esperar(s.TryGetMediaPropertiesAsync()?, ESPERA)?;
    let (info, linea) = (s.GetPlaybackInfo()?, s.GetTimelineProperties()?);
    let suena = info.PlaybackStatus()? == Reproduccion::Playing;
    let inicio = linea.StartTime()?.duration;
    let dur = ((linea.EndTime()?.duration - inicio) / 10_000).max(0);
    let mut pos = (linea.Position()?.duration - inicio) / 10_000;
    // Las apps informan la posición cada tanto: se suma lo que pasó desde entonces.
    let anotada = linea.LastUpdatedTime()?.universal_time;
    if suena && anotada > 126_227_808_000_000_000 {
        let t = unsafe { GetSystemTimeAsFileTime() };
        pos += (((t.dwHighDateTime as i64) << 32 | t.dwLowDateTime as i64) - anotada) / 10_000;
    }
    let texto = |r: Result<windows::core::HSTRING>| r.map(|h| h.to_string_lossy()).unwrap_or_default();
    let (app, titulo, artista) = (texto(s.SourceAppUserModelId()), texto(d.Title()), texto(d.Artist()));
    let c = info.Controls()?;
    let si = |r: Result<bool>| r.unwrap_or(false);
    let suena = Suena {
        clave: format!("{app}|{titulo}|{artista}|{}", texto(d.AlbumTitle())), app, titulo, artista, suena, dur, pos: pos.clamp(0, dur),
        pausa: si(c.IsPlayPauseToggleEnabled()) || si(c.IsPauseEnabled()) || si(c.IsPlayEnabled()),
        siguiente: si(c.IsNextEnabled()), anterior: si(c.IsPreviousEnabled()), ir: si(c.IsPlaybackPositionEnabled()),
    };
    Ok(Some((suena, d)))
}

fn caratula(d: &Datos) -> Result<Option<(Icono, Tonos)>> {
    let Ok(imagen) = d.Thumbnail() else { return Ok(None) };
    let flujo = esperar(imagen.OpenReadAsync()?, ESPERA)?;
    let largo = flujo.Size()?;
    if largo == 0 || largo > MAX {
        return Ok(None);
    }
    let lector = DataReader::CreateDataReader(&flujo)?;
    let (envia, recibe) = channel();
    lector.LoadAsync(largo as u32)?.when(move |r| {
        let _ = envia.send(r);
    })?;
    let leidos = recibe.recv_timeout(Duration::from_millis(ESPERA)).unwrap_or(Ok(0))?;
    let mut bytes = vec![0u8; leidos as usize];
    lector.ReadBytes(&mut bytes)?;
    Ok(imagenes::de_archivo(&bytes, LADO).map(|i| {
        let t = tonos(&i);
        (i, t)
    }))
}

/// Se mira achicada a 32 x 32.
pub fn tonos(i: &Icono) -> Tonos {
    let (w, h) = (i.ancho as usize, i.alto as usize);
    let punto = |x: usize, y: usize| {
        let (mut s, mut n) = ([0f32; 3], 0f32);
        for fy in y * h / 32..((y + 1) * h / 32).max(y * h / 32 + 1).min(h) {
            for fx in x * w / 32..((x + 1) * w / 32).max(x * w / 32 + 1).min(w) {
                let p = i.puntos[fy * w + fx];
                for (c, s) in s.iter_mut().enumerate() {
                    *s += ((p >> (16 - 8 * c)) & 255) as f32 / 255.0;
                }
                n += 1.0;
            }
        }
        s.map(|v| v / n.max(1.0))
    };
    tono::de_imagen(&(0..32 * 32).map(|i| punto(i % 32, i / 32)).collect::<Vec<_>>())
}
