//! Alt + Tab: en qué orden van las ventanas, cómo se reparten y a cuál se pasa con cada tecla.
use super::dock::Ventana;
use super::medidas::Caja;

pub const TARJETA: (f32, f32) = (184.0, 146.0);
pub const ENTRE: f32 = 10.0;
const LADOS: f32 = 36.0; // relleno del panel
/// Lo que ocupan las curvas que lo unen al borde de la pantalla.
pub const CURVAS: f32 = 36.0;
pub const CABECERA: f32 = 40.0;
const ABAJO: f32 = 16.0;
const MINIMO: f32 = 420.0;
const MAX_COLUMNAS: usize = 6;
const MAX_FILAS: usize = 3;
/// La miniatura dentro de la tarjeta.
pub const FOTO: (f32, f32) = (168.0, 102.0);

/// Columnas y filas a la vista. ancho: el de la pantalla, en px de diseño.
pub fn rejilla(cuantas: usize, ancho: f32) -> (usize, usize) {
    let caben = ((ancho - LADOS - CURVAS + ENTRE) / (TARJETA.0 + ENTRE)).max(1.0) as usize;
    let tope = caben.min(MAX_COLUMNAS);
    // Dos filas parejas en vez de una llena y otra con una sola.
    let columnas = if cuantas <= tope { cuantas.max(1) } else if cuantas <= tope * 2 { cuantas.div_ceil(2) } else { tope };
    (columnas, cuantas.div_ceil(columnas).clamp(1, MAX_FILAS))
}

/// Lo que mide el panel, sin sus curvas.
pub fn medidas((columnas, filas): (usize, usize), ancho: f32) -> (f32, f32) {
    let w = (columnas as f32 * (TARJETA.0 + ENTRE) - ENTRE + LADOS).max(MINIMO).min(ancho - CURVAS);
    (w, CABECERA + filas as f32 * (TARJETA.1 + ENTRE) - ENTRE + ABAJO)
}

/// Dónde va esa tarjeta en un panel de ancho w. salta: filas que quedaron más arriba.
pub fn lugar(i: usize, columnas: usize, salta: usize, w: f32) -> Caja {
    let fila = (i / columnas) as f32 - salta as f32;
    let todas = columnas as f32 * (TARJETA.0 + ENTRE) - ENTRE;
    Caja { x: (w - todas) / 2.0 + (i % columnas) as f32 * (TARJETA.0 + ENTRE), y: CABECERA + fila * (TARJETA.1 + ENTRE), w: TARJETA.0, h: TARJETA.1 }
}

/// Lo justo para que esa tarjeta se vea.
pub fn saltar(salta: usize, indice: usize, columnas: usize, filas: usize) -> usize {
    let fila = indice / columnas;
    salta.min(fila).max((fila + 1).saturating_sub(filas))
}

pub fn vuelta(i: i32, n: usize) -> usize {
    i.rem_euclid(n.max(1) as i32) as usize
}

/// Arriba (-1) o abajo (1): misma columna de la otra fila. Sin otra fila no hace nada.
pub fn otra_fila(i: usize, d: i32, columnas: usize, n: usize) -> usize {
    let va = i as i32 + d * columnas as i32;
    if (0..n as i32).contains(&va) {
        va as usize
    } else if d > 0 && i / columnas < n.saturating_sub(1) / columnas {
        n - 1
    } else {
        i
    }
}

/// De la última usada a la más antigua; las minimizadas al final.
pub fn ordenar(lista: Vec<Ventana>, recientes: &[isize]) -> Vec<Ventana> {
    let mut con_puesto: Vec<_> = lista.into_iter().enumerate().map(|(i, v)| {
        let puesto = recientes.iter().position(|r| *r == v.id).unwrap_or(1000 + i + if v.encima { 1000 } else { 0 });
        ((v.minimizada, puesto), v)
    }).collect();
    con_puesto.sort_by_key(|x| x.0);
    con_puesto.into_iter().map(|x| x.1).collect()
}

/// El título sin el nombre de la app al final: "Nota - Bloc de notas" queda "Nota".
pub fn sin_app<'a>(titulo: &'a str, nombres: &[&str]) -> &'a str {
    let corto = nombres.iter().filter(|n| !n.is_empty()).find_map(|n| {
        let t = titulo.strip_suffix(n)?;
        let raya = t.trim_end();
        let sin = raya.strip_suffix(['-', '–', '—'])?;
        (raya.len() < t.len() && sin.ends_with(char::is_whitespace)).then(|| sin.trim_end())
    });
    corto.filter(|t| !t.is_empty()).unwrap_or(titulo)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn reparte_en_filas_parejas() {
        let r = |n| rejilla(n, 1280.0);
        assert_eq!([r(1), r(6), r(7), r(12), r(13), r(40)], [(1, 1), (6, 1), (4, 2), (6, 2), (6, 3), (6, 3)]);
        assert_eq!(rejilla(5, 600.0), (2, 3));
        assert_eq!(medidas((1, 1), 1280.0), (420.0, 202.0));
        assert_eq!(medidas((6, 2), 1280.0), (1190.0, 358.0));
    }

    #[test]
    fn da_la_vuelta_y_cambia_de_fila() {
        assert_eq!([vuelta(-1, 5), vuelta(5, 5), vuelta(3, 5)], [4, 0, 3]);
        assert_eq!(otra_fila(1, 1, 4, 7), 5);
        assert_eq!(otra_fila(3, 1, 4, 7), 6); // la de abajo es más corta
        assert_eq!(otra_fila(5, 1, 4, 7), 5);
        assert_eq!(otra_fila(5, -1, 4, 7), 1);
        assert_eq!(otra_fila(2, -1, 4, 7), 2);
        assert_eq!([saltar(0, 23, 6, 3), saltar(1, 0, 6, 3), saltar(1, 8, 6, 3)], [1, 0, 1]);
    }

    #[test]
    fn primero_las_ultimas_que_se_usaron() {
        let v = |id, minimizada, encima| Ventana { id, minimizada, encima, ..Default::default() };
        let o = ordenar(vec![v(1, false, true), v(2, true, false), v(3, false, false), v(4, false, false)], &[4, 2]);
        assert_eq!(o.iter().map(|v| v.id).collect::<Vec<_>>(), [4, 3, 1, 2]);
    }

    #[test]
    fn quita_el_nombre_de_la_app() {
        assert_eq!(sin_app("Nota - Bloc de notas", &["Notepad", "Bloc de notas"]), "Nota");
        assert_eq!(sin_app("a - b — Chrome", &["Chrome"]), "a - b");
        assert_eq!(sin_app("Chrome", &["Chrome"]), "Chrome");
        assert_eq!(sin_app("GoogleChrome", &["Chrome", ""]), "GoogleChrome");
    }
}
