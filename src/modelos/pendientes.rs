//! Las tareas y las notas como las muestran los paneles: en qué orden y con qué palabras.
//! Las fechas van en minutos de la hora local; lo que marca un orden, en milisegundos.
use super::calendario::{cuando, dia, hora};
use super::limite::DIA;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Tarea {
    pub id: String,
    pub texto: String,
    pub fecha: Option<i64>,
    pub con_hora: bool,
    /// Cuándo se marcó.
    pub hecha: Option<i64>,
    pub creada: i64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Nota {
    pub id: String,
    pub texto: String,
    pub editada: i64,
    /// Lo mismo, en minutos de la hora local.
    pub cuando: i64,
}

impl Tarea {
    pub fn dia(&self) -> Option<i64> {
        self.fecha.map(|f| f.div_euclid(DIA))
    }
    /// Las que solo tienen día van después de las que tienen hora.
    pub fn orden(&self) -> i64 {
        self.fecha.map_or(i64::MAX, |f| if self.con_hora { f } else { (f.div_euclid(DIA) + 1) * DIA - 1 })
    }
    /// Se pasó su día, o su hora.
    pub fn tarde(&self, ahora: i64) -> bool {
        self.hecha.is_none() && self.fecha.is_some_and(|f| f.div_euclid(DIA) < ahora.div_euclid(DIA) || (self.con_hora && f <= ahora))
    }
    /// Lo que se dice al lado de la tarea: nada si es para hoy y sin hora.
    pub fn corta(&self, ahora: i64) -> String {
        let Some(f) = self.fecha.filter(|_| self.hecha.is_none()) else { return String::new() };
        match f.div_euclid(DIA) - ahora.div_euclid(DIA) {
            0 if self.con_hora => hora(f),
            0 => String::new(),
            ..0 => dia(f, ahora),
            _ => cuando(f, self.con_hora, ahora),
        }
    }
}

impl Nota {
    /// (primera línea, la que sigue)
    pub fn lineas(&self) -> (String, String) {
        let mut l = self.texto.split('\n').map(str::trim).filter(|l| !l.is_empty()).map(String::from);
        (l.next().unwrap_or("Nota vacía".into()), l.next().unwrap_or_default())
    }
    pub fn fecha(&self, ahora: i64) -> String {
        if self.cuando.div_euclid(DIA) == ahora.div_euclid(DIA) { hora(self.cuando) } else { dia(self.cuando, ahora) }
    }
}

/// Qué tareas van en cada grupo: hoy (con las atrasadas), después, sin fecha y hechas.
pub fn grupos(tareas: &[Tarea], ahora: i64) -> [Vec<usize>; 4] {
    let hoy = ahora.div_euclid(DIA);
    let mut g: [Vec<usize>; 4] = Default::default();
    for (i, t) in tareas.iter().enumerate() {
        g[match t.dia() { _ if t.hecha.is_some() => 3, None => 2, Some(d) if d <= hoy => 0, _ => 1 }].push(i);
    }
    g[..3].iter_mut().for_each(|l| l.sort_by_key(|i| (tareas[*i].orden(), tareas[*i].creada)));
    g[3].sort_by_key(|i| std::cmp::Reverse(tareas[*i].hecha));
    g
}

/// Lo de un día: las atrasadas (solo si es hoy), las que faltan y las hechas.
pub fn del_dia(tareas: &[Tarea], el_dia: i64, hoy: i64) -> [Vec<usize>; 3] {
    let mut g: [Vec<usize>; 3] = Default::default();
    for (i, t) in tareas.iter().enumerate() {
        let Some(d) = t.dia() else { continue };
        if d == el_dia {
            g[if t.hecha.is_some() { 2 } else { 1 }].push(i);
        } else if el_dia == hoy && d < hoy && t.hecha.is_none() {
            g[0].push(i);
        }
    }
    g[0].sort_by_key(|i| tareas[*i].fecha);
    g[1..].iter_mut().for_each(|l| l.sort_by_key(|i| tareas[*i].orden()));
    g
}

/// "1 tarea", "3 tareas"
pub fn cuantas(n: usize) -> String {
    if n == 1 { "1 tarea".into() } else { format!("{n} tareas") }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn t(texto: &str, fecha: Option<i64>, con_hora: bool, hecha: Option<i64>) -> Tarea {
        Tarea { texto: texto.into(), fecha, con_hora, hecha, ..Default::default() }
    }

    #[test]
    fn se_ordenan_por_fecha_y_las_hechas_por_la_ultima() {
        let hoy = 20_000 * DIA;
        let ahora = hoy + 600;
        let l = [
            t("día", Some(hoy), false, None), t("hora", Some(hoy + 900), true, None), t("ayer", Some(hoy - DIA), false, None), t("suelta", None, false, None),
            t("vieja", None, false, Some(5)), t("nueva", Some(hoy), false, Some(9)), t("mañana", Some(hoy + DIA + 540), true, None),
        ];
        assert_eq!(grupos(&l, ahora), [vec![2, 1, 0], vec![6], vec![3], vec![5, 4]]);
        assert_eq!(del_dia(&l, 20_000, 20_000), [vec![2], vec![1, 0], vec![5]]);
        assert_eq!(del_dia(&l, 20_001, 20_000), [vec![], vec![6], vec![]]);
        assert_eq!(l.iter().map(|t| t.corta(ahora)).collect::<Vec<_>>(), ["", "15:00", "ayer", "", "", "", "mañana, 09:00"]);
        assert_eq!(l.iter().map(|t| t.tarde(ahora)).collect::<Vec<_>>(), [false, false, true, false, false, false, false]);
        assert!(l[1].tarde(hoy + 900) && !l[0].tarde(hoy + 1439));
    }

    #[test]
    fn una_nota_se_presenta_con_sus_primeras_lineas() {
        let n = |texto: &str| Nota { texto: texto.into(), ..Default::default() }.lineas();
        assert_eq!(n("\n  Compras \n\n leche\npan"), ("Compras".into(), "leche".into()));
        assert_eq!(n("  "), ("Nota vacía".into(), String::new()));
    }
}
