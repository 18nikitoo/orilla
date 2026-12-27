//! Fechas sueltas, el mes en pantalla y cómo se dicen en palabras.
//! Los momentos van en minutos de la hora local desde 1970; los días, en días desde 1970.
use super::limite::{DIA, DIAS, dias};

pub const MESES: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
const CORTOS: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic"];

/// "sept"
pub fn mes_corto(mes: i64) -> &'static str {
    CORTOS[mes as usize - 1]
}

/// (año, mes de 1 a 12, día) de un día contado desde 1970.
pub fn civil(dia: i64) -> (i64, i64, i64) {
    let z = dia + 719468;
    let era = z.div_euclid(146097);
    let en_era = z - era * 146097;
    let anio_era = (en_era - en_era / 1460 + en_era / 36524 - en_era / 146096) / 365;
    let del_anio = en_era - (365 * anio_era + anio_era / 4 - anio_era / 100);
    let m = (5 * del_anio + 2) / 153;
    let (d, mes) = (del_anio - (153 * m + 2) / 5 + 1, if m < 10 { m + 3 } else { m - 9 });
    (anio_era + era * 400 + (mes <= 2) as i64, mes, d)
}

/// 0 es domingo.
pub fn dia_semana(dia: i64) -> usize {
    (dia + 4).rem_euclid(7) as usize
}

/// Primer día del mes. mes puede pasarse de 12 o bajar de 1.
pub fn primero(anio: i64, mes: i64) -> i64 {
    dias(anio + (mes - 1).div_euclid(12), (mes - 1).rem_euclid(12) + 1, 1)
}

/// Los 42 días que se ven de un mes, de lunes a domingo.
pub fn cuadricula(anio: i64, mes: i64) -> i64 {
    let uno = primero(anio, mes);
    uno - (dia_semana(uno) as i64 + 6) % 7
}

/// "Diciembre 2026"
pub fn titulo(anio: i64, mes: i64) -> String {
    let (a, m, _) = civil(primero(anio, mes));
    let nombre = MESES[m as usize - 1];
    format!("{}{} {a}", nombre[..1].to_uppercase(), &nombre[1..])
}

pub fn hora(minutos: i64) -> String {
    let m = minutos.rem_euclid(DIA);
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// "hoy", "mañana", "lunes", "28 dic"
pub fn dia(minutos: i64, ahora: i64) -> String {
    let (d, hoy) = (minutos.div_euclid(DIA), ahora.div_euclid(DIA));
    match d - hoy {
        0 => "hoy".into(),
        1 => "mañana".into(),
        -1 => "ayer".into(),
        2..=6 => DIAS[dia_semana(d)].into(),
        _ => {
            let (a, m, n) = civil(d);
            let corta = format!("{n} {}", CORTOS[m as usize - 1]);
            if a == civil(hoy).0 { corta } else { format!("{corta} {a}") }
        }
    }
}

/// "Te aviso mañana a las 18:00" o "Queda para el lunes".
pub fn frase(fecha: i64, con_hora: bool, ahora: i64) -> String {
    let d = dia(fecha, ahora);
    let lejos = (fecha.div_euclid(DIA) - ahora.div_euclid(DIA)).abs() > 1;
    let d = if lejos { format!("el {d}") } else { d };
    if con_hora { format!("Te aviso {d} a las {}", hora(fecha)) } else { format!("Queda para {d}") }
}

/// "ahora", "hace 5 min", "hace 2 h", "hace 3 d"
pub fn hace(minutos: i64) -> String {
    match minutos {
        ..1 => "ahora".into(),
        1..60 => format!("hace {minutos} min"),
        60..1440 => format!("hace {} h", minutos / 60),
        _ => format!("hace {} d", minutos / 1440),
    }
}

/// Lo mismo, con los días como se dicen: "ayer", "hace 3 días".
pub fn hace_dias(minutos: i64) -> String {
    match (minutos + 720) / 1440 {
        _ if minutos < 1440 => hace(minutos),
        1 => "ayer".into(),
        n => format!("hace {n} días"),
    }
}

/// "hoy, 18:00" o "lunes"
pub fn cuando(fecha: i64, con_hora: bool, ahora: i64) -> String {
    if con_hora { format!("{}, {}", dia(fecha, ahora), hora(fecha)) } else { dia(fecha, ahora) }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn va_y_vuelve() {
        for d in (-20000..40000).step_by(7) {
            let (a, m, n) = civil(d);
            assert_eq!(dias(a, m, n), d);
        }
        assert_eq!(dia_semana(dias(2026, 12, 27)), 0);
    }

    #[test]
    fn el_mes_parte_en_lunes_y_trae_el_dia_uno() {
        for m in 1..=12 {
            let c = cuadricula(2026, m);
            assert_eq!(dia_semana(c), 1);
            assert!((c..c + 7).contains(&primero(2026, m)));
        }
        assert_eq!(titulo(2026, 13), "Enero 2027");
        assert_eq!(titulo(2026, 0), "Diciembre 2025");
    }

    #[test]
    fn se_dice_en_palabras() {
        let ahora = dias(2026, 12, 27) * DIA + 600;
        assert_eq!(frase(ahora + DIA, true, ahora), "Te aviso mañana a las 10:00");
        assert_eq!(frase(ahora + 3 * DIA, false, ahora), "Queda para el miércoles");
        assert_eq!(dia(dias(2027, 1, 20) * DIA, ahora), "20 ene 2027");
    }
}
