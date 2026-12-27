//! Entiende fechas escritas en español dentro de una tarea:
//! "Grabar el video mañana a las 18:00" es "Grabar el video", para mañana a las 18:00.
//! Los momentos van en minutos de la hora local desde 1970.
use super::calendario::{MESES, civil, dia_semana, primero};
use super::limite::DIA;
#[cfg(test)]
use super::limite::dias;
use regex_lite::{Captures, Regex};
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Entendido {
    pub texto: String,
    pub fecha: Option<i64>,
    pub con_hora: bool,
}

const SEMANA: [&str; 7] = ["domingo", "lunes", "martes", "miercoles", "jueves", "viernes", "sabado"];
const NUMEROS: [(&str, i64); 14] = [
    ("una", 1), ("un", 1), ("dos", 2), ("tres", 3), ("cuatro", 4), ("cinco", 5), ("seis", 6), ("siete", 7), ("ocho", 8), ("nueve", 9), ("diez", 10),
    ("quince", 15), ("veinte", 20), ("treinta", 30),
];

fn numero(t: &str) -> i64 {
    NUMEROS.iter().find(|n| n.0 == t).map_or_else(|| t.parse().unwrap_or(0), |n| n.1)
}

/// Sin tildes y en minúsculas, letra por letra, para poder recortar el original.
fn plano(t: &str) -> Option<String> {
    t.chars().map(|c| {
        let mut m = c.to_lowercase();
        let uno = m.next()?;
        m.next().is_none().then_some(match uno { 'á' => 'a', 'é' => 'e', 'í' => 'i', 'ó' => 'o', 'ú' | 'ü' => 'u', 'ñ' => 'n', x => x })
    }).collect()
}

/// Un día del mes. Si ya pasó y no se dijo el año (o el mes), es el próximo.
fn fecha_de(ahora: i64, d: i64, mes: Option<i64>, anio: Option<i64>) -> Option<i64> {
    let hoy = ahora.div_euclid(DIA);
    let (a0, m0, _) = civil(hoy);
    let a = anio.map_or(a0, |a| if a < 100 { a + 2000 } else { a });
    let m = mes.unwrap_or(m0);
    let en = |a: i64, m: i64| {
        let f = primero(a, m) + d - 1;
        (d > 0 && civil(f).2 == d).then_some(f)
    };
    let f = en(a, m)?; // 31/02 no existe
    if f >= hoy || anio.is_some() { Some(f) } else if mes.is_none() { en(a, m + 1) } else { en(a + 1, m) }
}

#[derive(Clone, Copy, PartialEq)]
enum Parte {
    Am,
    Pm,
}

#[derive(Clone, Copy)]
enum Cuando {
    Dia(i64),
    /// "esta tarde": el día y a qué parte se refiere.
    ParteDe(i64, &'static str),
    Momento(i64),
}

#[derive(Clone, Copy)]
struct Hora {
    h: i64,
    min: i64,
    parte: Option<Parte>,
    exacta: bool,
    vaga: bool,
}

const fn a_las(h: i64, min: i64, parte: Option<Parte>, exacta: bool) -> Hora {
    Hora { h, min, parte, exacta, vaga: false }
}

fn parte_de(t: &str) -> Option<Parte> {
    match t { "manana" | "madrugada" | "am" | "a.m." => Some(Parte::Am), "tarde" | "noche" | "pm" | "p.m." => Some(Parte::Pm), _ => None }
}
/// "mañana en la tarde"
fn hora_de(t: &str) -> (i64, &'static str) {
    match t { "manana" => (9, "manana"), "tarde" => (15, "tarde"), _ => (21, "noche") }
}

/// Lo que hay antes y después de lo encontrado.
struct Alrededor<'a> {
    ahora: i64,
    antes: &'a str,
    despues: &'a str,
}

type Regla<T> = (Regex, fn(&Captures, &Alrededor) -> Option<T>);

fn re(t: &str) -> Regex {
    Regex::new(t).expect("regla")
}
fn g<'a>(m: &'a Captures, i: usize) -> Option<&'a str> {
    m.get(i).map(|x| x.as_str())
}
fn n(m: &Captures, i: usize) -> Option<i64> {
    g(m, i)?.parse().ok()
}
fn termina(a: &Alrededor, palabras: &[&str]) -> bool {
    a.antes.trim_end().rsplit(|c: char| !c.is_alphanumeric()).next().is_some_and(|p| a.antes.ends_with(' ') && palabras.contains(&p))
}

static REGLAS_DIA: LazyLock<Vec<Regla<Cuando>>> = LazyLock::new(|| {
    let numeros = NUMEROS.map(|n| n.0).join("|");
    let meses = MESES.join("|");
    vec![
        (re(&format!(r"\b(?:dentro de|en) (\d{{1,3}}|{numeros}) (minutos?|min|horas?|dias?|semanas?|meses|mes)\b")), |m, a| {
            let n = numero(&m[1]);
            let hoy = a.ahora.div_euclid(DIA);
            Some(match &m[2] {
                t if t.starts_with("min") => Cuando::Momento(a.ahora + n),
                t if t.starts_with("hora") => Cuando::Momento(a.ahora + n * 60),
                t if t.starts_with("mes") => {
                    let (y, mes, d) = civil(hoy);
                    Cuando::Dia(primero(y, mes + n) + d - 1)
                }
                t => Cuando::Dia(hoy + n * if t.starts_with("sem") { 7 } else { 1 }),
            })
        }),
        (re(r"\b(?:dentro de|en) media hora\b"), |_, a| Some(Cuando::Momento(a.ahora + 30))),
        (re(r"\bpasado manana\b"), |_, a| Some(Cuando::Dia(a.ahora.div_euclid(DIA) + 2))),
        // "mañana", pero no "en la mañana".
        (re(r"\bmanana\b"), |_, a| (!termina(a, &["la", "esta", "cada"])).then(|| Cuando::Dia(a.ahora.div_euclid(DIA) + 1))),
        (re(r"\bhoy\b"), |_, a| Some(Cuando::Dia(a.ahora.div_euclid(DIA)))),
        (re(r"\besta (manana|tarde|noche)\b"), |m, a| Some(Cuando::ParteDe(a.ahora.div_euclid(DIA), hora_de(&m[1]).1))),
        (re(&format!(r"\b(?:el |este |el proximo |proximo )?(\d{{1,2}}) de ({meses}|setiembre)(?: (?:de|del) (\d{{4}}))?\b")), |m, a| {
            let mes = MESES.iter().position(|x| *x == &m[2]).unwrap_or(8) as i64 + 1;
            fecha_de(a.ahora, n(m, 1)?, Some(mes), n(m, 3)).map(Cuando::Dia)
        }),
        // 28/12 solo si va con "el", con año, o al final: "1/2 kilo" no es una fecha.
        (re(r"\b(el )?(\d{1,2})[/-](\d{1,2})(?:[/-](\d{4}|\d{2}))?\b"), |m, a| {
            let mes = n(m, 3)?;
            let cierra = m.get(1).is_some() || m.get(4).is_some() || al_final(a.despues, &[]);
            (cierra && (1..=12).contains(&mes)).then(|| fecha_de(a.ahora, n(m, 2)?, Some(mes), n(m, 4)).map(Cuando::Dia))?
        }),
        // "todos los lunes" se repite: todavía no se entiende, así que se deja como texto.
        (re(&format!(r"\b(?:el |este |proximo |el proximo )?({})(?: que viene)?\b", SEMANA.join("|"))), |m, a| {
            let hoy = a.ahora.div_euclid(DIA);
            let faltan = (SEMANA.iter().position(|d| *d == &m[1])? as i64 - dia_semana(hoy) as i64).rem_euclid(7);
            (!termina(a, &["los", "cada"])).then_some(Cuando::Dia(hoy + if faltan == 0 { 7 } else { faltan }))
        }),
        (re(r"\bel (\d{1,2})( de este mes)?\b"), |m, a| (m.get(2).is_some() || al_final(a.despues, &[])).then(|| fecha_de(a.ahora, n(m, 1)?, None, None).map(Cuando::Dia))?),
    ]
});

/// Lo que sigue es el final, un signo o "a las…".
fn al_final(t: &str, otras: &[&str]) -> bool {
    let t = t.trim_start();
    t.is_empty() || t.starts_with([',', '.', ';']) || ["a la ", "a las "].iter().chain(otras).any(|p| t.starts_with(p))
}

/// Palabras que pueden seguir a "a las 3". Otro plural ("a las 3 pruebas") no es una hora.
const SIGUEN: [&str; 19] = ["los", "las", "nos", "es", "sus", "mis", "antes", "despues", "lunes", "martes", "miercoles", "jueves", "viernes", "horas", "hrs", "hs", "menos", "s", "y"];

static REGLAS_HORA: LazyLock<Vec<Regla<Hora>>> = LazyLock::new(|| {
    vec![
        (re(r"\b(?:a|para|desde) las? (\d{1,2})(?:[:.](\d{2}))?(?: y (media|cuarto))?(?: ?(?:horas|hrs|hs|h)\b)?(?: ?(am\b|pm\b|a\.m\.|p\.m\.)| (?:de|en|por) la (manana|madrugada|tarde|noche)\b)?"), |m, a| {
            let sigue: String = a.despues.strip_prefix(' ').unwrap_or("").chars().take_while(char::is_ascii_lowercase).collect();
            if (2..=5).all(|i| m.get(i).is_none()) && sigue.ends_with('s') && !SIGUEN.contains(&sigue.as_str()) {
                return None;
            }
            let min = n(m, 2).unwrap_or(match g(m, 3) { Some("media") => 30, Some(_) => 15, None => 0 });
            Some(a_las(n(m, 1)?, min, g(m, 4).or(g(m, 5)).and_then(parte_de), false))
        }),
        (re(r"\b(\d{1,2}):(\d{2})\b(?: ?(?:horas|hrs|hs|h)\b)?(?: ?(am\b|pm\b|a\.m\.|p\.m\.))?"), |m, _| Some(a_las(n(m, 1)?, n(m, 2)?, g(m, 3).and_then(parte_de), true))),
        (re(r"\b(\d{1,2}) ?(am|pm)\b"), |m, _| Some(a_las(n(m, 1)?, 0, parte_de(&m[2]), false))),
        (re(r"\b(?:al |a )mediodia\b"), |_, _| Some(a_las(12, 0, Some(Parte::Pm), false))),
        (re(r"\ba (?:la )?medianoche\b"), |_, _| Some(a_las(23, 59, None, true))),
        (re(r"\b(?:en|por|a) la (manana|tarde|noche)\b"), |m, _| Some(Hora { vaga: true, ..a_las(hora_de(&m[1]).0, 0, None, true) })),
    ]
});

fn buscar<T>(texto: &str, reglas: &[Regla<T>], ahora: i64) -> Option<(T, (usize, usize))> {
    reglas.iter().find_map(|(regla, leer)| {
        regla.captures_iter(texto).find_map(|m| {
            let t = m.get(0)?;
            let r = leer(&m, &Alrededor { ahora, antes: &texto[..t.start()], despues: &texto[t.end()..] })?;
            Some((r, (t.start(), t.end())))
        })
    })
}

/// Hora de 24. Sin "am" o "pm", de 1 a 7 se entiende en la tarde.
fn hora24(x: &Hora) -> Option<i64> {
    if x.h > 23 || x.min > 59 {
        return None;
    }
    Some(match x.parte {
        Some(Parte::Pm) if x.h < 12 => x.h + 12,
        Some(Parte::Am) if x.h == 12 => 0,
        None if !x.exacta && (1..=7).contains(&x.h) => x.h + 12,
        _ => x.h,
    })
}

/// Quita lo entendido y los conectores que quedan sueltos ("para el", "a").
fn recortar(original: &str, plano: &str, mut trozos: Vec<(usize, usize)>) -> String {
    static SUELTOS: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)(?:\s+(?:para|desde|antes del|antes de|del|el|este))+\s*$"));
    // De un lugar en el texto sin tildes al mismo lugar en el original.
    let lugar = |b: usize| original.char_indices().nth(plano[..b].chars().count()).map_or(original.len(), |c| c.0);
    trozos.sort_by_key(|t| std::cmp::Reverse(t.0));
    let mut t = original.to_string();
    for (desde, hasta) in trozos {
        let antes = SUELTOS.replace(&t[..lugar(desde)], " ").into_owned();
        t = format!("{antes} {}", &t[lugar(hasta)..]);
    }
    let mut t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    for s in [",", ".", ";", ":", "!", "?"] {
        t = t.replace(&format!(" {s}"), s);
    }
    t.trim_start_matches([' ', ',', '.', ';', ':', '-']).trim_end_matches([' ', ',', ';', ':', '-']).to_string()
}

/// el_dia: a qué día va si el texto no dice ninguno (el elegido en el calendario).
pub fn entender(original: &str, ahora: i64, el_dia: Option<i64>) -> Entendido {
    let crudo = original.split_whitespace().collect::<Vec<_>>().join(" ");
    let nada = |crudo: String| Entendido { texto: crudo, fecha: el_dia.map(|d| d * DIA), con_hora: false };
    let Some(t) = plano(&crudo) else { return nada(crudo) }; // letras que cambian de largo: mejor no recortar
    let d = buscar(&t, &REGLAS_DIA, ahora);
    // Se tapa el día para que no se lea dos veces.
    let sin_dia = d.as_ref().map_or(t.clone(), |(_, (a, b))| format!("{}{}{}", &t[..*a], "\u{1}".repeat(b - a), &t[*b..]));
    let momento = matches!(d, Some((Cuando::Momento(_), _)));
    // "en la tarde" sin día puede ser parte del texto: solo cuenta junto a un día.
    let mut hora = if momento { None } else { buscar(&sin_dia, &REGLAS_HORA, ahora).filter(|h| d.is_some() || !h.0.vaga) };
    if let (Some((Cuando::ParteDe(_, p), _)), Some((h, _))) = (&d, &mut hora)
        && h.parte.is_none()
        && !h.exacta
    {
        h.parte = parte_de(p);
    }
    let hora = hora.and_then(|(h, donde)| Some((h, hora24(&h)?, donde)));
    if d.is_none() && hora.is_none() {
        return nada(crudo);
    }

    let hoy = ahora.div_euclid(DIA);
    let (mut fecha, mut con_hora);
    con_hora = true;
    if let Some((Cuando::Momento(m), _)) = d {
        fecha = m.max(ahora + 1);
    } else {
        let dia = match d { Some((Cuando::Dia(x) | Cuando::ParteDe(x, _), _)) => x, _ => el_dia.unwrap_or(hoy) };
        if let Some((h, h24, _)) = &hora {
            fecha = dia * DIA + h24 * 60 + h.min;
            if fecha <= ahora && dia == hoy {
                // "a las 8" dicho a las 10 de la mañana es a las 20.
                if h.parte.is_none() && !h.exacta && *h24 < 12 && fecha + 720 > ahora {
                    fecha += 720;
                } else if d.is_none() {
                    fecha += DIA;
                }
            }
        } else if let Some((Cuando::ParteDe(_, p), _)) = d {
            fecha = dia * DIA + hora_de(p).0 * 60;
        } else {
            (fecha, con_hora) = (dia * DIA, false);
        }
    }
    let trozos = d.iter().map(|x| x.1).chain(hora.iter().map(|x| x.2)).collect();
    let texto = recortar(&crudo, &t, trozos);
    Entendido { texto: if texto.is_empty() { crudo } else { texto }, fecha: Some(fecha), con_hora }
}

#[cfg(test)]
fn momento(anio: i64, mes: i64, dia: i64, h: i64, m: i64) -> i64 {
    dias(anio, mes, dia) * DIA + h * 60 + m
}

#[cfg(test)]
mod pruebas {
    use super::*;

    // Domingo 27 de diciembre de 2026, 10:00.
    fn ver(t: &str) -> (String, Option<i64>, bool) {
        let e = entender(t, momento(2026, 12, 27, 10, 0), None);
        (e.texto, e.fecha, e.con_hora)
    }
    fn es(t: &str, texto: &str, f: (i64, i64, i64, i64, i64), con: bool) {
        assert_eq!(ver(t), (texto.to_string(), Some(momento(f.0, f.1, f.2, f.3, f.4)), con), "{t}");
    }

    #[test]
    fn entiende_dias_y_horas() {
        es("Grabar el video mañana a las 18:00", "Grabar el video", (2026, 12, 28, 18, 0), true);
        es("Llamar a Ana en 20 minutos", "Llamar a Ana", (2026, 12, 27, 10, 20), true);
        es("Regar dentro de dos horas", "Regar", (2026, 12, 27, 12, 0), true);
        es("Pagar la luz pasado mañana", "Pagar la luz", (2026, 12, 29, 0, 0), false);
        es("Pagar la luz el 5 de enero", "Pagar la luz", (2027, 1, 5, 0, 0), false);
        es("Pagar el 30", "Pagar", (2026, 12, 30, 0, 0), false);
        es("Pagar el 5", "Pagar", (2027, 1, 5, 0, 0), false);
        es("Entregar el 28/12", "Entregar", (2026, 12, 28, 0, 0), false);
        es("Reunión el lunes a las 3 y media", "Reunión", (2026, 12, 28, 15, 30), true);
        es("Cenar esta noche", "Cenar", (2026, 12, 27, 21, 0), true);
        es("Cenar esta noche a las 9", "Cenar", (2026, 12, 27, 21, 0), true);
        es("Correr mañana en la mañana", "Correr", (2026, 12, 28, 9, 0), true);
        es("Ir a las 8", "Ir", (2026, 12, 27, 20, 0), true);
        es("Ir a las 8 am", "Ir", (2026, 12, 28, 8, 0), true);
        es("Renovar en un mes", "Renovar", (2027, 1, 27, 0, 0), false);
        es("Mañana, comprar pan", "comprar pan", (2026, 12, 28, 0, 0), false);
        es("Almorzar a mediodía", "Almorzar", (2026, 12, 27, 12, 0), true);
    }

    #[test]
    fn deja_como_texto_lo_que_no_es_una_fecha() {
        for t in ["Comprar 1/2 kilo de pan", "Sacar la basura todos los lunes", "Responder a las 3 pruebas", "Trabajar en la mañana", "Leer el 5 capítulo", "", "Ir el 31/02"] {
            assert_eq!(ver(t), (t.to_string(), None, false), "{t}");
        }
    }

    #[test]
    fn sin_fecha_va_al_dia_elegido() {
        let dia = dias(2027, 1, 3);
        let e = entender("Comprar pan", momento(2026, 12, 27, 10, 0), Some(dia));
        assert_eq!((e.fecha, e.con_hora), (Some(dia * DIA), false));
        let e = entender("Comprar pan a las 9", momento(2026, 12, 27, 10, 0), Some(dia));
        assert_eq!((e.texto.as_str(), e.fecha), ("Comprar pan", Some(dia * DIA + 540)));
    }

    #[test]
    fn nunca_se_cae() {
        for t in ["İstanbul mañana", "ñandú el 99", "a las 99:99", "el 0", "😀 mañana 😀", "en 999 meses", "0/0", "el 0/0/0000"] {
            ver(t);
        }
        assert_eq!(ver("😀 mañana 😀").0, "😀 😀");
    }
}
