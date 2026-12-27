//! Inicio de sesión en Claude Code sin mostrar su consola. El programa oficial abre el
//! navegador y espera; Orilla solo muestra en qué va y, si la página da un código de un
//! uso, se lo entrega tal cual sin guardarlo.
use super::claude::{con_tope, cosechar, ejecutable, hay_sesion, matar, orden};
use super::equipo::{SIN_CONSOLA, abrir_enlace};
use super::novedades::{Buzon, Novedad, aparte};
use crate::modelos::ajustes::Fase;
use regex_lite::Regex;
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, ChildStdin, Stdio};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

const LIMITE: Duration = Duration::from_secs(600);

struct Curso {
    proceso: Arc<Mutex<Child>>,
    entrada: Option<ChildStdin>,
    enlace: Arc<Mutex<Option<String>>>,
}

#[derive(Default)]
pub struct Sesion {
    /// Sube con cada intento: lo que diga uno viejo no cuenta.
    turno: Arc<Mutex<u32>>,
    curso: Option<Curso>,
}

/// La página para entrar, si esa línea la trae. Solo de Claude.
fn enlace_en(linea: &str) -> Option<String> {
    static R: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"https://(?:[a-z0-9-]+\.)*(?:claude\.com|claude\.ai|anthropic\.com)/\S+").expect("regla bien escrita"));
    R.find(linea).map(|m| m.as_str().into())
}

impl Sesion {
    /// false: Claude Code no está instalado.
    pub fn iniciar(&mut self, buzon: &Buzon) -> bool {
        let Some(exe) = ejecutable() else { return false };
        if let Some(c) = &self.curso {
            // Ya hay uno en curso: basta con volver a abrir su página.
            if let Some(e) = c.enlace.lock().ok().and_then(|e| e.clone()) {
                abrir_enlace(&e);
            }
            return true;
        }
        let mio = self.turno.lock().map_or(0, |mut t| { *t += 1; *t });
        let turno = self.turno.clone();
        let vale = move || turno.lock().is_ok_and(|t| *t == mio);
        let buzon = buzon.clone();
        let Ok(mut p) = orden(&exe).args(["auth", "login", "--claudeai"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() else {
            buzon.mandar(Novedad::Fase(Fase::Error));
            return true;
        };
        let (entrada, salida, errores) = (p.stdin.take(), p.stdout.take(), p.stderr.take());
        let proceso = con_tope(p, LIMITE);
        let enlace = Arc::new(Mutex::new(None));
        self.curso = Some(Curso { proceso: proceso.clone(), entrada, enlace: enlace.clone() });
        buzon.mandar(Novedad::Fase(Fase::Esperando));
        {
            let (buzon, vale) = (buzon.clone(), vale.clone());
            aparte(move || {
                for l in errores.map(|e| BufReader::new(e).split(b'\n')).into_iter().flatten().map_while(Result::ok) {
                    if String::from_utf8_lossy(&l).to_lowercase().contains("invalid code") && vale() {
                        buzon.mandar(Novedad::Fase(Fase::Malo));
                    }
                }
            });
        }
        let empezo = Instant::now();
        aparte(move || {
            for l in salida.map(|s| BufReader::new(s).split(b'\n')).into_iter().flatten().map_while(Result::ok) {
                if let (Some(e), Ok(mut donde)) = (enlace_en(&String::from_utf8_lossy(&l)), enlace.lock()) {
                    donde.get_or_insert(e);
                }
            }
            cosechar(&proceso);
            if !vale() {
                return;
            }
            let (si, pidio) = (hay_sesion(), enlace.lock().is_ok_and(|e| e.is_some()));
            if !vale() {
                return;
            }
            let termina = |f, si| {
                buzon.mandar(Novedad::Sesion(si));
                buzon.mandar(Novedad::Fase(f));
            };
            if si || empezo.elapsed() >= LIMITE {
                termina(Fase::Quieta, si);
            } else if pidio {
                termina(Fase::Error, false);
            } else {
                // Alguna versión de Claude Code podría necesitar una consola a la vista.
                buzon.mandar(Novedad::Fase(Fase::Consola));
                if !con_consola(&exe) {
                    return termina(Fase::Error, false);
                }
                let hasta = Instant::now() + LIMITE;
                let mut si = false;
                while !si && Instant::now() < hasta {
                    std::thread::sleep(Duration::from_secs(4));
                    if !vale() {
                        return;
                    }
                    si = hay_sesion();
                }
                termina(Fase::Quieta, si);
            }
        });
        true
    }

    /// false: no parece un código.
    pub fn entregar(&mut self, codigo: &str) -> bool {
        let codigo = codigo.trim();
        let bien = (1..=2000).contains(&codigo.chars().count()) && !codigo.contains(char::is_whitespace);
        bien && self.curso.as_mut().and_then(|c| c.entrada.as_mut()).is_some_and(|e| e.write_all(format!("{codigo}\n").as_bytes()).and_then(|_| e.flush()).is_ok())
    }

    /// Terminó, bien o mal.
    pub fn termino(&mut self) {
        self.curso = None;
    }

    pub fn cancelar(&mut self) {
        if let Ok(mut t) = self.turno.lock() {
            *t += 1;
        }
        if let Some(c) = self.curso.take() {
            matar(&c.proceso);
        }
    }
}

impl Drop for Sesion {
    fn drop(&mut self) {
        self.cancelar();
    }
}

fn con_consola(exe: &Path) -> bool {
    let mut c = orden(Path::new("cmd.exe"));
    c.raw_arg(format!("/d /c start \"Iniciar sesion en Claude\" \"{}\" auth login --claudeai", exe.display()));
    c.creation_flags(SIN_CONSOLA).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().is_ok()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn solo_reconoce_paginas_de_claude() {
        assert_eq!(enlace_en("Visita: https://claude.com/cai/oauth?x=1 para entrar").as_deref(), Some("https://claude.com/cai/oauth?x=1"));
        assert!(enlace_en("https://platform.claude.com/a").is_some());
        for malo in ["https://claude.com.otro.cl/a", "http://claude.ai/a", "https://noclaude.ai/x", ""] {
            assert!(enlace_en(malo).is_none(), "{malo}");
        }
    }
}
