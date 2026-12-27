//! El menú de clic derecho del escritorio: qué tiene y dónde va cada parte. Todo en px de diseño.
use super::medidas::Caja;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Orden {
    Nombre,
    Tamano,
    Tipo,
    Fecha,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hace {
    /// Tamaño de los íconos, en píxeles.
    Iconos(i32),
    Organizar,
    Alinear,
    Mostrar,
    Ordenar(Orden),
    Actualizar,
    Pegar,
    Carpeta,
    Texto,
    Terminal,
    Pantalla,
    Personalizar,
    /// El menú de Windows, con lo que agregan los otros programas.
    Mas,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sub {
    Ver,
    Ordenar,
    Nuevo,
}
pub const SUBS: [Sub; 3] = [Sub::Ver, Sub::Ordenar, Sub::Nuevo];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Que {
    Hace(Hace),
    Abre(Sub),
}

/// Cómo está el escritorio al abrir el menú.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Estado {
    pub iconos: i32,
    pub organiza: bool,
    pub alinea: bool,
    pub muestra: bool,
    pub orden: Option<Orden>,
    /// Hay archivos copiados.
    pub pega: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item {
    Raya,
    Opcion { texto: &'static str, que: Que, marcada: bool, apagada: bool },
}

fn op(texto: &'static str, que: Que) -> Item {
    Item::Opcion { texto, que, marcada: false, apagada: false }
}
fn con_marca(texto: &'static str, hace: Hace, marcada: bool) -> Item {
    Item::Opcion { texto, que: Que::Hace(hace), marcada, apagada: false }
}

pub fn principal(e: &Estado) -> Vec<Item> {
    use Hace::*;
    vec![
        op("Ver", Que::Abre(Sub::Ver)),
        op("Ordenar por", Que::Abre(Sub::Ordenar)),
        op("Actualizar", Que::Hace(Actualizar)),
        Item::Raya,
        Item::Opcion { texto: "Pegar", que: Que::Hace(Pegar), marcada: false, apagada: !e.pega },
        op("Nuevo", Que::Abre(Sub::Nuevo)),
        Item::Raya,
        op("Abrir en Terminal", Que::Hace(Terminal)),
        op("Pantalla", Que::Hace(Pantalla)),
        op("Personalizar", Que::Hace(Personalizar)),
        Item::Raya,
        op("Más opciones de Windows", Que::Hace(Mas)),
    ]
}

pub fn de_sub(s: Sub, e: &Estado) -> Vec<Item> {
    use Hace::*;
    match s {
        Sub::Ver => vec![
            con_marca("Íconos grandes", Iconos(96), e.iconos > 72),
            con_marca("Íconos medianos", Iconos(48), (40..=72).contains(&e.iconos)),
            con_marca("Íconos pequeños", Iconos(32), e.iconos < 40),
            Item::Raya,
            con_marca("Organizar automáticamente", Organizar, e.organiza),
            con_marca("Alinear a la cuadrícula", Alinear, e.alinea),
            Item::Raya,
            con_marca("Mostrar íconos", Mostrar, e.muestra),
        ],
        Sub::Ordenar => [("Nombre", Orden::Nombre), ("Tamaño", Orden::Tamano), ("Tipo de elemento", Orden::Tipo), ("Fecha de modificación", Orden::Fecha)]
            .map(|(t, o)| con_marca(t, Ordenar(o), e.orden == Some(o))).to_vec(),
        Sub::Nuevo => vec![op("Carpeta", Que::Hace(Carpeta)), op("Documento de texto", Que::Hace(Texto)), Item::Raya, op("Otros…", Que::Hace(Mas))],
    }
}

pub const ANCHO: f32 = 248.0;
const FILA: f32 = 34.0;
const RAYA: f32 = 11.0;
const MARGEN: f32 = 7.0;
const JUNTO: f32 = 6.0; // entre el menú y el que se abre al lado
/// Lo que sobra alrededor, para la luz del canto.
const AIRE: f32 = 4.0;

pub fn alto(l: &[Item]) -> f32 {
    2.0 * MARGEN + l.iter().map(alto_de).sum::<f32>()
}
fn alto_de(i: &Item) -> f32 {
    if *i == Item::Raya { RAYA } else { FILA }
}
/// La caja de cada uno, también de las rayas.
pub fn cajas(l: &[Item], c: &Caja) -> Vec<Caja> {
    let mut y = c.y + MARGEN;
    l.iter().map(|i| {
        let caja = Caja { x: c.x + MARGEN, y, w: c.w - 2.0 * MARGEN, h: alto_de(i) };
        y += caja.h;
        caja
    }).collect()
}

/// `marco` está en la pantalla; lo demás, dentro del marco.
#[derive(Clone, Copy, Debug)]
pub struct Plano {
    pub marco: Caja,
    pub principal: Caja,
    pub subs: [Caja; 3],
}

/// Nace en el mouse y nunca se sale de `area`.
pub fn plano(x: f32, y: f32, area: &Caja, e: &Estado) -> Plano {
    let items = principal(e);
    let h = alto(&items);
    let (derecha, abajo) = (area.x + area.w, area.y + area.h);
    let entra = |v: f32, desde: f32, hasta: f32| v.min(hasta).max(desde);
    let px = entra(if x + ANCHO > derecha { x - ANCHO } else { x }, area.x, derecha - ANCHO);
    let menu = Caja { x: px, y: entra(y, area.y, abajo - h), w: ANCHO, h };
    let al_lado = if menu.x + 2.0 * ANCHO + JUNTO <= derecha { menu.x + ANCHO + JUNTO } else { menu.x - ANCHO - JUNTO };
    let filas = cajas(&items, &menu);
    let subs = SUBS.map(|s| {
        let i = items.iter().position(|i| matches!(i, Item::Opcion { que: Que::Abre(o), .. } if *o == s)).unwrap_or(0);
        let h = alto(&de_sub(s, e));
        Caja { x: al_lado, y: entra(filas[i].y - MARGEN, area.y, abajo - h), w: ANCHO, h }
    });
    let todas = || subs.iter().chain([&menu]);
    let (x0, y0) = (todas().map(|c| c.x).fold(f32::MAX, f32::min) - AIRE, todas().map(|c| c.y).fold(f32::MAX, f32::min) - AIRE);
    let (x1, y1) = (todas().map(|c| c.x + c.w).fold(f32::MIN, f32::max) + AIRE, todas().map(|c| c.y + c.h).fold(f32::MIN, f32::max) + AIRE);
    let mete = |c: Caja| Caja { x: c.x - x0, y: c.y - y0, ..c };
    Plano { marco: Caja { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }, principal: mete(menu), subs: subs.map(mete) }
}

/// El siguiente que se puede elegir con el teclado.
pub fn siguiente(l: &[Item], desde: Option<usize>, sentido: i32) -> Option<usize> {
    let n = l.len() as i32;
    let parte = desde.map_or(if sentido > 0 { -1 } else { n }, |i| i as i32);
    (1..=n).map(|k| (parte + sentido * k).rem_euclid(n) as usize).find(|i| matches!(l[*i], Item::Opcion { apagada: false, .. }))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const E: Estado = Estado { iconos: 48, organiza: false, alinea: true, muestra: true, orden: Some(Orden::Tipo), pega: false };

    #[test]
    fn nunca_se_sale_de_la_pantalla() {
        let area = Caja { x: 0.0, y: 0.0, w: 1280.0, h: 720.0 };
        for (x, y) in [(0.0, 0.0), (1279.0, 719.0), (640.0, 700.0), (1000.0, 10.0), (0.0, 719.0)] {
            let p = plano(x, y, &area, &E);
            for c in p.subs.iter().chain([&p.principal]) {
                let (x, y) = (c.x + p.marco.x, c.y + p.marco.y);
                assert!(x >= 0.0 && y >= 0.0 && x + c.w <= 1280.0 && y + c.h <= 720.0, "{c:?}");
            }
            assert!(p.subs.iter().all(|s| s.x >= p.principal.x + ANCHO || s.x + ANCHO <= p.principal.x));
        }
    }

    #[test]
    fn el_teclado_salta_rayas_y_apagadas() {
        let l = principal(&E);
        assert_eq!(siguiente(&l, None, 1), Some(0));
        assert_eq!(siguiente(&l, Some(2), 1), Some(5)); // ni la raya ni Pegar
        assert_eq!(siguiente(&l, Some(0), -1), Some(11));
    }

    #[test]
    fn marca_solo_lo_que_esta_puesto() {
        let marcadas = |s| de_sub(s, &E).iter().filter_map(|i| match i { Item::Opcion { texto, marcada: true, .. } => Some(*texto), _ => None }).collect::<Vec<_>>();
        assert_eq!(marcadas(Sub::Ver), ["Íconos medianos", "Alinear a la cuadrícula", "Mostrar íconos"]);
        assert_eq!(marcadas(Sub::Ordenar), ["Tipo de elemento"]);
    }
}
