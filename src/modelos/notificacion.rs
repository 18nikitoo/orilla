//! Las notificaciones de Windows, juntas por app y con lo más nuevo primero.
use super::calendario::{civil, dia_semana, hora, mes_corto};
use super::limite::{DIA, DIAS};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Notificacion {
    pub id: u32,
    /// Con qué se identifica la app en Windows. Vacío si ya no está instalada.
    pub app: String,
    pub nombre: String,
    /// Para ordenar.
    pub llego: i64,
    /// En minutos de la hora local.
    pub fecha: i64,
    pub titulo: String,
    pub texto: String,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Grupo {
    pub app: String,
    pub nombre: String,
    pub avisos: Vec<Notificacion>,
}

pub fn agrupar(mut lista: Vec<Notificacion>) -> Vec<Grupo> {
    lista.sort_by_key(|n| std::cmp::Reverse(n.llego));
    let mut grupos: Vec<Grupo> = vec![];
    for n in lista {
        match grupos.iter_mut().find(|g| g.app == n.app) {
            Some(g) => g.avisos.push(n),
            None => grupos.push(Grupo { app: n.app.clone(), nombre: if n.nombre.is_empty() { "Otra app".into() } else { n.nombre.clone() }, avisos: vec![n] }),
        }
    }
    grupos
}

/// "18:05", "ayer", "lunes" o "3 dic"
pub fn cuando(fecha: i64, ahora: i64) -> String {
    let d = fecha.div_euclid(DIA);
    match ahora.div_euclid(DIA) - d {
        ..=0 => hora(fecha),
        1 => "ayer".into(),
        2..7 => DIAS[dia_semana(d)].into(),
        _ => {
            let (_, m, n) = civil(d);
            format!("{n} {}", mes_corto(m))
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn se_juntan_por_app_con_lo_nuevo_primero() {
        let n = |id, app: &str, llego| Notificacion { id, app: app.into(), nombre: app.into(), llego, ..Default::default() };
        let g = agrupar(vec![n(1, "a", 10), n(2, "b", 30), n(3, "a", 40), n(4, "", 5)]);
        assert_eq!(g.iter().map(|g| (g.nombre.as_str(), g.avisos.iter().map(|a| a.id).collect::<Vec<_>>())).collect::<Vec<_>>(), [("a", vec![3, 1]), ("b", vec![2]), ("Otra app", vec![4])]);
    }

    #[test]
    fn la_hora_solo_si_es_de_hoy() {
        let ahora = super::super::limite::dias(2026, 12, 27) * DIA + 900;
        assert_eq!([600, 600 - DIA, 600 - 3 * DIA, 600 - 9 * DIA].map(|m| cuando(ahora - 900 + m, ahora)), ["10:00", "ayer", "jueves", "18 dic"]);
    }
}
