//! Sonidos hechos al momento, sin archivos de audio. Un hilo los mezcla y suelta
//! el audio apenas hay silencio, para no gastar batería ni memoria.
use crate::modelos::config::{Config, Estilo};
use std::f32::consts::TAU;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::core::Result;

const MUESTRAS: f32 = 48000.0;
const MISMO: Duration = Duration::from_millis(70); // el mismo sonido no se amontona
const REPOSO: f32 = 1.5; // segundos de silencio antes de soltar el audio

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sonido {
    Toque,
    Abrir,
    Cerrar,
    Nivel(i32),
    Pagina,
    /// Claude terminó.
    Listo,
    /// Claude pide algo.
    Pregunta,
    Recordatorio,
    Anotado,
    Hecha,
    Borrar,
    Deshacer,
}

impl Sonido {
    /// Suenan también con "solo avisos".
    fn es_aviso(self) -> bool {
        matches!(self, Sonido::Listo | Sonido::Pregunta | Sonido::Recordatorio)
    }
}

/// Un tono que se apaga, y que puede ir subiendo o bajando.
#[derive(Clone, Copy)]
struct Onda {
    f: f32,
    hasta: f32,
    dura: f32,
    fuerza: f32,
    ataque: f32,
    barrido: f32,
    t: f32,
    fase: f32,
}

impl Onda {
    fn siguiente(&mut self) -> f32 {
        if self.t < 0.0 {
            self.t += 1.0 / MUESTRAS; // todavía no parte
            return 0.0;
        }
        let avance = (self.t / self.barrido).min(1.0);
        let f = self.f * (self.hasta / self.f).powf(avance);
        let g = if self.t < self.ataque {
            self.fuerza * self.t / self.ataque
        } else {
            self.fuerza * (0.0001 / self.fuerza).powf((self.t - self.ataque) / (self.dura - self.ataque))
        };
        self.fase = (self.fase + f / MUESTRAS).fract();
        self.t += 1.0 / MUESTRAS;
        (self.fase * TAU).sin() * g
    }
    fn suena(&self) -> bool {
        self.t < self.dura
    }
}

fn ondas(sonido: Sonido, c: &Config) -> Vec<Onda> {
    // Cada golpe: frecuencia, segundo en que parte, fuerza y si el tono sube.
    let juntos = |l: &[(f32, f32, f32)]| l.iter().flat_map(|g| golpe(g.0, g.1, g.2, true, c)).collect();
    match sonido {
        Sonido::Toque => golpe(620.0, 0.0, 0.32, true, c),
        Sonido::Abrir => [golpe(392.0, 0.0, 0.5, true, c), golpe(587.0, 0.055, 0.5, true, c)].concat(),
        Sonido::Cerrar => [golpe(523.0, 0.0, 0.42, false, c), golpe(349.0, 0.055, 0.42, false, c)].concat(),
        Sonido::Nivel(v) => golpe(280.0 + v as f32 * 5.0, 0.0, 0.3, true, c),
        Sonido::Pagina => golpe(440.0, 0.0, 0.3, true, c),
        Sonido::Listo => juntos(&[(523.0, 0.0, 1.0), (659.0, 0.09, 1.0), (784.0, 0.18, 0.8), (1047.0, 0.3, 0.7)]),
        Sonido::Pregunta => juntos(&[(659.0, 0.0, 1.0), (988.0, 0.14, 0.85)]),
        Sonido::Recordatorio => juntos(&[(659.0, 0.0, 0.9), (880.0, 0.16, 1.0), (659.0, 0.55, 0.8), (880.0, 0.71, 1.0)]),
        Sonido::Anotado => juntos(&[(523.0, 0.0, 1.0), (784.0, 0.08, 0.6)]),
        Sonido::Borrar => [golpe(392.0, 0.0, 0.5, false, c), golpe(262.0, 0.07, 0.5, false, c)].concat(),
        Sonido::Deshacer => juntos(&[(330.0, 0.0, 0.5), (440.0, 0.07, 0.5)]),
        Sonido::Hecha => juntos(&[(587.0, 0.0, 1.0), (880.0, 0.07, 1.0), (1175.0, 0.14, 1.0)]),
    }
}

fn golpe(f: f32, en: f32, fuerza: f32, sube: bool, c: &Config) -> Vec<Onda> {
    let onda = |f: f32, hasta: f32, dura: f32, parte: f32, ataque: f32, barrido: f32| Onda { f, hasta, dura, fuerza: fuerza * parte * c.fuerza, ataque, barrido, t: -en, fase: 0.0 };
    let fija = |f: f32, dura, parte, ataque| onda(f, f, dura, parte, ataque, dura);
    match c.estilo {
        // Una burbuja es un tono que sube rápido mientras se apaga.
        Estilo::Burbujas if !sube => vec![onda(f * 1.25, f * 0.6, 0.15, 1.0, 0.006, 0.09), onda(f * 2.0, f * 1.2, 0.05, 0.16, 0.004, 0.05)],
        Estilo::Burbujas => vec![onda(f * 0.62, f * 1.35, 0.15, 1.0, 0.006, 0.09), onda(f * 1.2, f * 2.4, 0.05, 0.16, 0.004, 0.05)],
        // Marimba: golpe seco y cálido.
        Estilo::Madera => vec![fija(f, 0.28, 1.0, 0.002), fija(f * 3.93, 0.07, 0.28, 0.001), fija(f * 9.2, 0.025, 0.08, 0.001)],
        // Campanita: ataque suave y cola larga.
        Estilo::Cristal => vec![fija(f * 2.0, 0.7, 0.55, 0.008), fija(f * 5.4, 0.32, 0.14, 0.004), fija(f * 2.006, 0.55, 0.22, 0.008)],
    }
}

pub struct Sonidos {
    envia: Sender<Vec<Onda>>,
    ultimo: Option<(std::mem::Discriminant<Sonido>, Instant)>,
}

impl Sonidos {
    pub fn nuevos() -> Sonidos {
        let (envia, recibe) = channel();
        let _ = std::thread::Builder::new().stack_size(128 * 1024).spawn(move || {
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            while let Ok(primeras) = recibe.recv() {
                let _ = tocar(primeras, &recibe); // sin parlantes no hay nada que hacer
            }
        });
        Sonidos { envia, ultimo: None }
    }

    pub fn tocar(&mut self, sonido: Sonido, c: &Config) {
        let cual = std::mem::discriminant(&sonido);
        if !(c.sonidos || c.sonidos_aviso && sonido.es_aviso()) || self.ultimo.is_some_and(|(s, cuando)| s == cual && cuando.elapsed() < MISMO) {
            return;
        }
        self.ultimo = Some((cual, Instant::now()));
        let _ = self.envia.send(ondas(sonido, c));
    }
}

fn tocar(mut voces: Vec<Onda>, recibe: &Receiver<Vec<Onda>>) -> Result<()> {
    unsafe {
        let aparatos: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let cliente: IAudioClient = aparatos.GetDefaultAudioEndpoint(eRender, eMultimedia)?.Activate(CLSCTX_ALL, None)?;
        let formato = WAVEFORMATEX {
            wFormatTag: 3, // decimales de 32 bits
            nChannels: 1,
            nSamplesPerSec: MUESTRAS as u32,
            nAvgBytesPerSec: MUESTRAS as u32 * 4,
            nBlockAlign: 4,
            wBitsPerSample: 32,
            cbSize: 0,
        };
        cliente.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, 400_000, 0, &formato, None)?;
        let total = cliente.GetBufferSize()?;
        let salida: IAudioRenderClient = cliente.GetService()?;
        let mut callado = 0.0;
        let mut andando = false;
        while callado < REPOSO {
            voces.extend(recibe.try_iter().flatten());
            let libres = total - cliente.GetCurrentPadding()?;
            if libres > 0 {
                let destino = std::slice::from_raw_parts_mut(salida.GetBuffer(libres)? as *mut f32, libres as usize);
                for m in destino {
                    *m = voces.iter_mut().filter(|o| o.suena()).map(Onda::siguiente).sum();
                }
                salida.ReleaseBuffer(libres, 0)?;
                voces.retain(Onda::suena);
                callado = if voces.is_empty() { callado + libres as f32 / MUESTRAS } else { 0.0 };
            }
            if !andando {
                cliente.Start()?;
                andando = true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        cliente.Stop()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_sonidos_parten_y_terminan_en_silencio_sin_saturar() {
        for estilo in [Estilo::Burbujas, Estilo::Madera, Estilo::Cristal] {
            let c = &Config { estilo, fuerza: 0.34, ..Config::default() };
            for s in [Sonido::Toque, Sonido::Abrir, Sonido::Cerrar, Sonido::Nivel(0), Sonido::Nivel(100), Sonido::Listo, Sonido::Pregunta, Sonido::Recordatorio, Sonido::Hecha] {
                let mut voces = ondas(s, c);
                let mut suena: Vec<f32> = Vec::new();
                while voces.iter().any(Onda::suena) {
                    suena.push(voces.iter_mut().filter(|o| o.suena()).map(Onda::siguiente).sum());
                }
                assert!(suena[0].abs() < 0.01 && suena.last().unwrap().abs() < 0.01);
                let pico = suena.iter().fold(0.0f32, |m, v| m.max(v.abs()));
                assert!(pico > 0.02 && pico < 0.5, "pico {pico}");
            }
        }
    }
}
