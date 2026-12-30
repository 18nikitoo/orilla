//! La carpeta de los agentes que trabajan juntos: crea lo que falta, mantiene al día el acuerdo
//! (CLAUDE.md) y con qué se consulta a cada uno (.claude/agents). Nunca cambia un archivo que
//! no haya escrito Orilla.
use super::agentes::relativo;
use crate::modelos::companeros::*;
use crate::modelos::perfiles::{Perfil, Perfiles};
use std::io::Result;
use std::path::{Path, PathBuf};

fn orilla() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").map(|c| PathBuf::from(c).join("Orilla"))
}

/// Dónde trabajan juntos: la que ya se eligió, la de quien ya tiene cosas hechas, o una nueva.
pub fn carpeta(p: &Perfiles) -> Option<PathBuf> {
    if !p.equipo.is_empty() {
        return Some(p.equipo.clone().into());
    }
    let orilla = orilla()?;
    // Un proyecto de la persona no se llena de carpetas nuevas: solo una de las de Orilla.
    let suya = p.juntos().into_iter().map(|q| PathBuf::from(&q.ruta)).find(|r| r.starts_with(&orilla) && *r != orilla && r.is_dir());
    Some(suya.unwrap_or(orilla.join(CARPETA)))
}

fn hay(base: &Path) -> Vec<Cosa> {
    let mut l = vec![];
    for en in ["", CENTRAL, COMUNICACION] {
        l.extend(std::fs::read_dir(base.join(en)).into_iter().flatten().flatten().map(|e| {
            let nombre = e.file_name().to_string_lossy().into_owned();
            Cosa { ruta: if en.is_empty() { nombre } else { format!("{en}/{nombre}") }, es_carpeta: e.path().is_dir() }
        }));
    }
    l.sort_by(|a, b| a.ruta.cmp(&b.ruta));
    l
}
fn plan_de(base: &Path, equipo: &[&Perfil]) -> Plan {
    plan(equipo, &hay(base), equipo.iter().find(|q| Path::new(&q.ruta) == base).map(|q| q.id))
}

/// Solo si cambió, y de una vez: un agente puede estar leyéndolo.
fn escribir(ruta: &Path, texto: &str) -> Result<()> {
    if std::fs::read_to_string(ruta).is_ok_and(|t| t == texto) {
        return Ok(());
    }
    let nuevo = ruta.with_extension("md.nuevo");
    std::fs::write(&nuevo, texto)?;
    std::fs::rename(nuevo, ruta)
}

/// Deja todo listo para que ese equipo trabaje ahí. Devuelve la carpeta de cada uno.
pub fn preparar(base: &Path, equipo: &[&Perfil]) -> Result<Vec<String>> {
    std::fs::create_dir_all(base)?;
    let p = plan_de(base, equipo);
    for (ruta, inicio) in &p.crear {
        let r = base.join(ruta);
        let Some(texto) = inicio else {
            std::fs::create_dir_all(r)?;
            continue;
        };
        if let Some(c) = r.parent() {
            std::fs::create_dir_all(c)?;
        }
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&r) {
            Ok(mut f) => std::io::Write::write_all(&mut f, texto.as_bytes())?,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    let acuerdo_en = base.join("CLAUDE.md");
    let antes = match std::fs::read_to_string(&acuerdo_en) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e), // no se pudo leer: no se pisa
    };
    escribir(&acuerdo_en, &con_acuerdo(&antes, &acuerdo(equipo, &p)))?;

    let agentes = base.join(".claude").join("agents");
    std::fs::create_dir_all(&agentes)?;
    let nuestro = |r: &Path| std::fs::read_to_string(r).is_ok_and(|t| t.contains(MARCA));
    let mut van = vec![];
    for (q, area) in equipo.iter().zip(&p.areas) {
        let r = agentes.join(format!("{}.md", clave(q, equipo)));
        if !r.exists() || nuestro(&r) {
            escribir(&r, &para_consultar(q, equipo, area))?;
        }
        van.push(r);
    }
    // El que se fue, o cambió de nombre, ya no se consulta.
    for e in std::fs::read_dir(&agentes)?.flatten().map(|e| e.path()) {
        if !van.contains(&e) && e.extension().is_some_and(|x| x == "md") && nuestro(&e) {
            std::fs::remove_file(e)?;
        }
    }
    Ok(p.areas)
}

/// ¿Es de lo que decide la persona? Eso se pregunta siempre.
pub fn es_central(base: &str, archivo: &str, equipo: &[&Perfil]) -> bool {
    let Some(r) = relativo(base, archivo) else { return true };
    let r = r.to_string_lossy().replace('\\', "/").to_lowercase();
    let igual = |c: &str| r == c.to_lowercase();
    // Los que Claude Code obedece, estén en la subcarpeta que estén.
    matches!(r.rsplit('/').next(), Some("claude.md" | "claude.local.md" | "agents.md")) || r.starts_with(&format!("{}/", CENTRAL.to_lowercase())) || (equipo.len() > 1 && plan_de(Path::new(base), equipo).central.iter().any(|c| igual(c)))
}

/// Cuántos pedidos de los demás le quedan por hacer: los que no tienen su respuesta.
pub fn pedidos(base: &Path, clave: &str) -> usize {
    let nombres = |c: PathBuf| -> Vec<String> { std::fs::read_dir(c).into_iter().flatten().flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().to_lowercase()).filter(|n| !n.starts_with('.')).collect() };
    let hechos = nombres(base.join(SALIDA));
    nombres(base.join(ENTRADA).join(clave)).iter().filter(|n| !hechos.contains(n)).count()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn q(id: u64, nombre: &str, prompt: &str) -> Perfil {
        Perfil { id, nombre: nombre.into(), prompt: prompt.into(), ..Default::default() }
    }

    #[test]
    fn prepara_la_carpeta_sin_tocar_lo_que_habia() {
        let base = std::env::temp_dir().join(format!("orilla-equipo-{}", std::process::id()));
        std::fs::create_dir_all(base.join("Recetas")).unwrap();
        let pon = |r: &str, t: &str| std::fs::write(base.join(r), t).unwrap();
        let lee = |r: &str| std::fs::read_to_string(base.join(r)).unwrap();
        pon("Ficha_Revista.txt", "Una revista");
        pon("CLAUDE.md", "Lo mío.\n");
        let (a, b, c) = (q(1, "Caza Temas", "Buscas recetas"), q(2, "Revisor", "Corriges"), q(3, "Redactora", "Escribes"));
        preparar(&base, &[&a, &b]).unwrap();
        assert!(lee("CLAUDE.md").starts_with("Lo mío.\n") && lee("CLAUDE.md").contains("clave `revisor`") && !base.join("10_CAZA_TEMAS").exists());
        // Llega otro y uno cambia de nombre. Lo que escribieron sigue igual, y lo ajeno también.
        pon("00_CENTRAL/permisos.md", "cambiado");
        pon(".claude/agents/mio.md", "de la persona");
        pon(".claude/agents/redactora.md", "también de la persona");
        let b = Perfil { nombre: "Analista".into(), ..b };
        preparar(&base, &[&a, &b, &c]).unwrap();
        let antes = std::fs::metadata(base.join("CLAUDE.md")).unwrap().modified().unwrap();
        preparar(&base, &[&a, &b, &c]).unwrap();
        assert_eq!(std::fs::metadata(base.join("CLAUDE.md")).unwrap().modified().unwrap(), antes);
        assert!(lee("00_CENTRAL/permisos.md") == "cambiado" && lee(".claude/agents/mio.md") == "de la persona" && lee(".claude/agents/redactora.md") == "también de la persona");
        assert!(!base.join(".claude/agents/revisor.md").exists() && lee(".claude/agents/analista.md").contains("Corriges") && lee("CLAUDE.md").contains("Redactora (clave `redactora`)"));

        // Lo central se pregunta siempre.
        let en = |r: &str| base.join(r).to_string_lossy().into_owned();
        let l = [&a, &b, &c];
        for si in ["00_CENTRAL/otro.md", "claude.md", "Ficha_Revista.txt", "Recetas/CLAUDE.md", ".claude/agents/x.md", "../fuera.md"] {
            assert!(es_central(&en(""), &en(si), &l), "{si}");
        }
        for no in ["11_ANALISTA/a.md", "Recetas/P1.txt", "05_COMUNICACION/registro_actividad.md"] {
            assert!(!es_central(&en(""), &en(no), &l), "{no}");
        }

        pon("05_COMUNICACION/bandeja_entrada/analista/2026-01-02_caza-temas_a.md", "x");
        pon("05_COMUNICACION/bandeja_entrada/analista/2026-01-02_caza-temas_b.md", "x");
        pon("05_COMUNICACION/bandeja_salida/2026-01-02_caza-temas_a.md", "x");
        assert_eq!((pedidos(&base, "analista"), pedidos(&base, "nadie")), (1, 0));
        std::fs::remove_dir_all(base).unwrap();
    }
}
