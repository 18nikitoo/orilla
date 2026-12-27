//! Entiende la respuesta de `/usage` de Claude Code. El texto no es un formato estable:
//! lo que no se reconoce se ignora y Orilla simplemente no muestra el límite.
//! Los momentos van en minutos de la hora local desde 1970.

pub const DIA: i64 = 24 * 60;
const MESES: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
pub const DIAS: [&str; 7] = ["domingo", "lunes", "martes", "miércoles", "jueves", "viernes", "sábado"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Uso {
    pub usado: u32,
    pub renueva: Option<i64>,
    /// Si sigue gastando igual, cuándo se acaba. None: alcanza, o es pronto para saberlo.
    pub se_acaba: Option<i64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limite {
    pub sesion: Option<Uso>,
    pub semana: Option<Uso>,
    pub leido: i64,
}

/// Días desde 1970.
pub fn dias(anio: i64, mes: i64, dia: i64) -> i64 {
    let a = if mes <= 2 { anio - 1 } else { anio };
    let era = a.div_euclid(400);
    let ano_era = a - era * 400;
    let del_ano = (153 * (mes + if mes > 2 { -3 } else { 9 }) + 2) / 5 + dia - 1;
    era * 146097 + ano_era * 365 + ano_era / 4 - ano_era / 100 + del_ano - 719468
}

fn anio_de(minutos: i64) -> i64 {
    let d = minutos.div_euclid(DIA);
    let cerca = 1970 + d * 400 / 146097;
    if dias(cerca + 1, 1, 1) <= d { cerca + 1 } else if dias(cerca, 1, 1) > d { cerca - 1 } else { cerca }
}

/// "Dec 24, 5:30am (America/Santiago)", "Dec 27 at 3pm" o "5:30am". Claude Code lo da
/// en la zona horaria del equipo.
fn fecha(texto: &str, ahora: i64) -> Option<i64> {
    let t = texto.split('(').next()?.to_lowercase().replace(',', " ").replace(" at ", " ");
    let mut partes = t.split_whitespace().peekable();
    let mes = partes.peek().and_then(|p| MESES.iter().position(|m| p.starts_with(m)));
    let dia: Option<i64> = if mes.is_some() { partes.next(); partes.next()?.parse().ok() } else { None };
    let mut hora = partes.next()?.to_string();
    if let Some(sufijo) = partes.next().filter(|s| *s == "am" || *s == "pm") {
        hora += sufijo;
    }
    let tarde = hora.ends_with("pm");
    let numeros = hora.strip_suffix("pm").or(hora.strip_suffix("am"))?;
    let (h, m) = numeros.split_once(':').unwrap_or((numeros, "0"));
    let en_dia = (h.parse::<i64>().ok()? % 12 + if tarde { 12 } else { 0 }) * 60 + m.parse::<i64>().ok()?;
    if let Some(mes) = mes {
        // No trae el año: el más cercano a hoy.
        let anio = anio_de(ahora);
        let dia = dia?;
        return (anio - 1..=anio + 1).map(|a| dias(a, mes as i64 + 1, dia) * DIA + en_dia).min_by_key(|t| (t - ahora).abs());
    }
    let hoy = ahora.div_euclid(DIA) * DIA + en_dia;
    Some(if hoy > ahora { hoy } else { hoy + DIA })
}

fn se_acaba(dura: i64, usado: u32, renueva: Option<i64>, ahora: i64) -> Option<i64> {
    let renueva = renueva?;
    let pasado = ahora - (renueva - dura);
    if !(5..100).contains(&usado) || pasado * 100 < dura * 8 || ahora >= renueva {
        return None;
    }
    let fin = ahora + (100 - usado as i64) * pasado / usado as i64;
    (fin < renueva).then_some(fin)
}

pub fn leer(texto: &str, ahora: i64) -> Option<Limite> {
    let mut l = Limite { leido: ahora, ..Default::default() };
    for linea in texto.lines().map(str::trim) {
        let minuscula = linea.to_lowercase();
        let (cual, dura, resto) = if let Some(r) = minuscula.strip_prefix("current session") { (&mut l.sesion, 5 * 60, r) }
            else if let Some(r) = minuscula.strip_prefix("current week") { (&mut l.semana, 7 * DIA, r) }
            else { continue };
        let Some((antes, despues)) = resto.split_once(':') else { continue };
        if (antes.contains('(') && !antes.contains("all models")) || cual.is_some() {
            continue; // límites de un solo modelo
        }
        let Some((n, cola)) = despues.split_once("% used") else { continue };
        let Ok(usado) = n.trim().parse::<f32>() else { continue };
        let usado = usado.round().clamp(0.0, 100.0) as u32;
        let renueva = cola.split_once("resets ").and_then(|(_, f)| fecha(f, ahora));
        *cual = Some(Uso { usado, renueva, se_acaba: se_acaba(dura, usado, renueva, ahora) });
    }
    (l.sesion.is_some() || l.semana.is_some()).then_some(l)
}

pub fn hora(t: i64) -> String {
    let m = t.rem_euclid(DIA);
    format!("{:02}:{:02}", m / 60, m % 60)
}
pub fn dia(t: i64) -> &'static str {
    DIAS[(t.div_euclid(DIA) + 4).rem_euclid(7) as usize]
}

pub fn renueva(t: Option<i64>, ahora: i64) -> String {
    let Some(t) = t else { return String::new() };
    match t - ahora {
        ..=0 => "renovándose".into(),
        m @ 1..60 => format!("se renueva en {m} min"),
        m @ 60..DIA if m % 60 == 0 => format!("se renueva en {} h", m / 60),
        m @ 60..DIA => format!("se renueva en {} h {} min", m / 60, m % 60),
        _ => format!("se renueva el {} {}", dia(t), hora(t)),
    }
}

impl Limite {
    /// Una sola frase, lo más urgente primero. true: hay que mirarlo.
    pub fn nota(&self, ahora: i64) -> (String, bool) {
        let usado = |u: Option<Uso>| u.map_or(0, |u| u.usado);
        if usado(self.semana) >= 100 {
            return ("Llegaste al límite de la semana.".into(), true);
        }
        if usado(self.sesion) >= 100 {
            return ("Llegaste al límite de la sesión.".into(), true);
        }
        if let Some(t) = self.sesion.and_then(|u| u.se_acaba) {
            return (format!("A este ritmo, la sesión te alcanza hasta las {}.", hora(t)), true);
        }
        if let Some(t) = self.semana.and_then(|u| u.se_acaba) {
            let cuando = if t.div_euclid(DIA) == ahora.div_euclid(DIA) { format!("hoy a las {}", hora(t)) } else { format!("el {}", dia(t)) };
            return (format!("A este ritmo, la semana te alcanza hasta {cuando}."), true);
        }
        ("Vas bien: a este ritmo te alcanza.".into(), false)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn el(a: i64, m: i64, d: i64, h: i64, min: i64) -> i64 {
        dias(a, m, d) * DIA + h * 60 + min
    }

    #[test]
    fn cuenta_bien_los_dias() {
        assert_eq!((dias(1970, 1, 1), dias(2000, 3, 1), dias(2026, 12, 27)), (0, 11017, 20814));
        assert_eq!(dia(el(2026, 12, 27, 10, 0)), "domingo");
        assert_eq!((anio_de(el(2026, 1, 1, 0, 0)), anio_de(el(2026, 12, 31, 23, 59))), (2026, 2026));
    }

    #[test]
    fn lee_la_respuesta_de_claude() {
        let ahora = el(2026, 12, 27, 10, 0);
        let t = "Current session: 40% used · resets 12:30pm (America/Santiago)\nCurrent week (all models): 91% used · resets Jan 2 at 3pm (America/Santiago)\nCurrent week (Opus): 5% used";
        let l = leer(t, ahora).unwrap();
        assert_eq!(l.sesion.unwrap().renueva, Some(el(2026, 12, 27, 12, 30)));
        assert_eq!((l.semana.unwrap().usado, l.semana.unwrap().renueva), (91, Some(el(2027, 1, 2, 15, 0))));
        assert!(l.semana.unwrap().se_acaba.is_some());
        assert_eq!(leer("cualquier cosa", ahora), None);
        assert_eq!(leer("Current session: 3% used", ahora).unwrap().sesion, Some(Uso { usado: 3, renueva: None, se_acaba: None }));
    }

    #[test]
    fn explica_cuando_se_renueva() {
        let ahora = el(2026, 12, 27, 10, 0);
        assert_eq!(renueva(Some(ahora + 45), ahora), "se renueva en 45 min");
        assert_eq!(renueva(Some(ahora + 130), ahora), "se renueva en 2 h 10 min");
        assert_eq!(renueva(Some(ahora + 120), ahora), "se renueva en 2 h");
        assert_eq!(renueva(Some(ahora + 2 * DIA), ahora), "se renueva el martes 10:00");
    }
}
