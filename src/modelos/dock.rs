//! Junta las apps fijadas con las ventanas abiertas.
use super::catalogo::{EnInicio, Ficha, MODELOS};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Ventana {
    pub id: isize,
    pub titulo: String,
    pub exe: String,
    pub app_id: String,
    /// Nombre del programa, por si no está en el menú Inicio.
    pub programa: String,
    pub minimizada: bool,
    /// "Siempre visible".
    pub encima: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub ficha: Ficha,
    pub fijada: bool,
    pub activa: bool,
    pub ventanas: Vec<Ventana>,
}

/// A qué app pertenece una ventana.
pub fn de_ventana(v: &Ventana, inicio: &[EnInicio]) -> Option<Ficha> {
    if let Some(a) = inicio.iter().find(|a| !v.app_id.is_empty() && a.app_id == v.app_id) {
        return Some(Ficha::de_inicio(&a.app_id, &a.nombre));
    }
    let exe = v.exe.to_lowercase();
    let programa = exe.rsplit('\\').next().unwrap_or("");
    // Las webs instaladas desde Chrome comparten programa, pero son otra app.
    if let Some(m) = MODELOS.iter().find(|m| m.procesos.contains(&programa)).filter(|_| !v.app_id.to_lowercase().contains("_crx_")) {
        return Some(Ficha::de_modelo(m));
    }
    if exe.is_empty() {
        return None;
    }
    // Muchas apps clásicas figuran en Inicio con su ruta ("{carpeta}\app.exe").
    let por_ruta = inicio.iter().find(|a| {
        let id = a.app_id.to_lowercase();
        let ruta = if id.starts_with('{') { id.split_once('}').map_or("", |(_, r)| r) } else { &id };
        ruta.ends_with(".exe") && exe.ends_with(ruta)
    });
    Some(match por_ruta {
        Some(a) => Ficha::de_inicio(&a.app_id, &a.nombre),
        None => Ficha::de_ruta(&v.exe, &v.programa),
    })
}

/// ventanas: de la más reciente a la más antigua. antes: el estado anterior, para que
/// las que no están fijadas no cambien de lugar a cada rato.
pub fn armar(fijadas: Vec<Ficha>, ventanas: Vec<Ventana>, inicio: &[EnInicio], antes: &[App]) -> Vec<App> {
    let activa = ventanas.iter().find(|v| !v.minimizada && !v.encima).or(ventanas.iter().find(|v| !v.minimizada)).map(|v| v.id);
    let mut lista: Vec<App> = fijadas.into_iter().map(|ficha| App { ficha, fijada: true, activa: false, ventanas: vec![] }).collect();
    for v in ventanas {
        let Some(ficha) = de_ventana(&v, inicio) else { continue };
        let i = lista.iter().position(|a| a.ficha.id == ficha.id).unwrap_or_else(|| {
            lista.push(App { ficha, fijada: false, activa: false, ventanas: vec![] });
            lista.len() - 1
        });
        lista[i].activa |= Some(v.id) == activa;
        lista[i].ventanas.push(v);
    }
    let lugar = |a: &App| if a.fijada { 0 } else { 1 + antes.iter().filter(|x| !x.fijada).position(|x| x.ficha.id == a.ficha.id).unwrap_or(99) };
    lista.sort_by_key(lugar);
    lista
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Toque {
    Abrir,
    Traer(isize),
    Minimizar(isize),
}

/// Tocar una app: la abre, la trae al frente o, si ya estaba al frente, la minimiza.
pub fn al_tocar(a: &App) -> Toque {
    match a.ventanas.iter().find(|v| !v.minimizada).or(a.ventanas.first()) {
        None => Toque::Abrir,
        Some(v) if a.activa => Toque::Minimizar(v.id),
        Some(v) => Toque::Traer(v.id),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn v(id: isize, exe: &str, app_id: &str) -> Ventana {
        Ventana { id, titulo: format!("v{id}"), exe: exe.into(), app_id: app_id.into(), programa: "Programa".into(), ..Default::default() }
    }
    fn inicio() -> Vec<EnInicio> {
        vec![EnInicio { nombre: "Paint".into(), app_id: "Paint!App".into() }, EnInicio { nombre: "7-Zip".into(), app_id: r"{6D80}\7-Zip\7zFM.exe".into() }]
    }

    #[test]
    fn reconoce_de_quien_es_cada_ventana() {
        let de = |exe: &str, id: &str| de_ventana(&v(1, exe, id), &inicio()).map(|f| f.id);
        assert_eq!(de(r"C:\x\chrome.exe", "").as_deref(), Some("chrome"));
        assert_eq!(de(r"C:\x\chrome.exe", "Chrome._crx_abc").as_deref(), Some(r"exe:c:\x\chrome.exe"));
        assert_eq!(de(r"C:\x\mspaint.exe", "Paint!App").as_deref(), Some("app:Paint!App"));
        assert_eq!(de(r"C:\Program Files\7-Zip\7zFM.exe", "").as_deref(), Some(r"app:{6D80}\7-Zip\7zFM.exe"));
        assert_eq!(de("", ""), None);
    }

    #[test]
    fn las_sueltas_no_se_cambian_de_lugar() {
        let fijas = vec![Ficha::de_modelo(&MODELOS[1])];
        let a = armar(fijas.clone(), vec![v(1, "a.exe", ""), v(2, "b.exe", ""), v(3, "chrome.exe", "")], &[], &[]);
        assert_eq!(a.iter().map(|x| x.ficha.id.as_str()).collect::<Vec<_>>(), ["chrome", "exe:a.exe", "exe:b.exe"]);
        assert!(a[1].activa && !a[0].activa && a[0].fijada);
        let b = armar(fijas, vec![v(2, "b.exe", ""), v(1, "a.exe", ""), v(4, "c.exe", "")], &[], &a);
        assert_eq!(b.iter().map(|x| x.ficha.id.as_str()).collect::<Vec<_>>(), ["chrome", "exe:a.exe", "exe:b.exe", "exe:c.exe"]);
    }

    #[test]
    fn tocar_abre_trae_o_minimiza() {
        let mut a = armar(vec![Ficha::de_modelo(&MODELOS[1])], vec![], &[], &[]).remove(0);
        assert_eq!(al_tocar(&a), Toque::Abrir);
        a.ventanas = vec![Ventana { minimizada: true, ..v(5, "", "") }, v(6, "", "")];
        assert_eq!(al_tocar(&a), Toque::Traer(6));
        a.activa = true;
        assert_eq!(al_tocar(&a), Toque::Minimizar(6));
    }
}
