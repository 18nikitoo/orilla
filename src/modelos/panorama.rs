//! Windows + Tab: cómo se reparten las ventanas en la pantalla y qué hay en cada punto.
use super::medidas::Caja;

const ENTRE: f32 = 28.0; // entre una y otra
const PIE: f32 = 36.0; // ícono y título
const ENTRE_FILAS: f32 = 20.0;
const MINIMO: f32 = 104.0; // más chicas no se distinguen: ahí se desliza
const FORMAS: (f32, f32) = (0.75, 2.4); // las muy angostas o muy anchas se recortan

/// Lo que rodea a las ventanas: izquierda, arriba, derecha y abajo. AIRE: lo que se deja para
/// que la marca de la elegida no se corte.
const MARGEN: [f32; 4] = [256.0, 64.0, 48.0, 96.0];
const AIRE: f32 = 8.0;

pub const PANEL_W: f32 = 208.0;
const ENTRE_ESCRITORIOS: f32 = 10.0;
pub const MINI_H: f32 = 97.0;
const BUSCAR: (f32, f32) = (320.0, 44.0);

/// Todas quedan del mismo alto.
#[derive(Default, Debug)]
pub struct Reparto {
    pub filas: Vec<Vec<usize>>,
    pub alto: f32,
    pub anchos: Vec<f32>,
}

/// El lugar para las ventanas en una pantalla de ese tamaño.
pub fn espacio(w: f32, h: f32) -> (f32, f32) {
    (w - MARGEN[0] - MARGEN[2], h - MARGEN[1] - MARGEN[3])
}

/// En qué filas quedan si ninguna pasa de ese ancho. entre: lo que ocupa cada separación.
fn repartir(formas: &[f32], tope: f32, entre: f32) -> Vec<Vec<usize>> {
    let mut filas = vec![vec![]];
    let mut va = 0.0;
    for (i, f) in formas.iter().enumerate() {
        if filas.last().is_some_and(|l: &Vec<usize>| !l.is_empty()) {
            if va + entre + f > tope + 1e-4 {
                filas.push(vec![]);
                va = 0.0;
            } else {
                va += entre;
            }
        }
        va += f;
        filas.last_mut().unwrap().push(i);
    }
    filas
}

/// La repartición más pareja en n filas: la de menor ancho que cabe.
fn parejas(formas: &[f32], n: usize) -> Vec<Vec<usize>> {
    let (mut bajo, mut alto) = (formas.iter().copied().fold(0.0, f32::max), formas.iter().sum::<f32>());
    for _ in 0..24 {
        let medio = (bajo + alto) / 2.0;
        if repartir(formas, medio, 0.0).len() <= n { alto = medio } else { bajo = medio }
    }
    repartir(formas, alto, 0.0)
}

/// En filas, en orden, lo más grandes que se pueda sin deformarlas. originales: ancho dividido
/// por alto de cada una (0: no se sabe).
pub fn acomodar(originales: &[f32], (w, h): (f32, f32)) -> Reparto {
    let formas: Vec<f32> = originales.iter().map(|f| if *f > 0.0 { *f } else { 16.0 / 9.0 }.clamp(FORMAS.0, FORMAS.1)).collect();
    if formas.is_empty() {
        return Reparto::default();
    }
    let (mut filas, mut alto) = (vec![], 0.0f32);
    for n in 1..=formas.len() {
        let f = parejas(&formas, n);
        let por_ancho = f.iter().map(|l| (w - ENTRE * (l.len() - 1) as f32) / l.iter().map(|i| formas[*i]).sum::<f32>()).fold(f32::MAX, f32::min);
        let por_alto = (h - ENTRE_FILAS * (f.len() - 1) as f32) / f.len() as f32 - PIE;
        let a = por_ancho.min(por_alto).min(h * 0.55);
        if a > alto + 0.5 {
            (filas, alto) = (f, a);
        }
    }
    if alto < MINIMO {
        alto = MINIMO;
        filas = repartir(&formas, w / MINIMO, ENTRE / MINIMO);
    }
    let alto = alto.floor();
    Reparto { filas, alto, anchos: formas.iter().map(|f| (f * alto).floor()).collect() }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Parte {
    /// El panel de los escritorios, donde no hay nada.
    Panel,
    Escritorio(usize),
    Quitar(usize),
    Nuevo,
    Buscar,
    /// Su lugar en la lista que se está mostrando.
    Ventana(usize),
    Cerrar(usize),
}

/// Lo que depende de la letra: alto del título del panel, del nombre de un escritorio y del
/// botón Nuevo, y lo que miden los botones Cerrar y Quitar.
#[derive(Clone, Copy, Default, Debug)]
pub struct Letras {
    pub titulo: f32,
    pub nombre: f32,
    pub nuevo: f32,
    pub cerrar: (f32, f32),
    pub quitar: (f32, f32),
}

/// Dónde va cada cosa, en px de diseño.
#[derive(Default)]
pub struct Plano {
    pub panel: Caja,
    pub titulo: Caja,
    /// Por donde se deslizan los escritorios, y cuánto.
    pub lista: Caja,
    pub tope_panel: f32,
    pub escritorios: Vec<Caja>,
    pub nuevo: Caja,
    /// Por donde se deslizan las ventanas, y cuánto.
    pub zona: Caja,
    pub tope: f32,
    /// El punto desde el que crecen al aparecer.
    pub centro: (f32, f32),
    pub ventanas: Vec<Caja>,
    pub alto: f32,
    pub buscar: Caja,
    letras: Letras,
}

impl Plano {
    /// baja: cuánto se deslizaron las ventanas y los escritorios.
    pub fn nuevo((w, h): (f32, f32), escritorios: usize, r: &Reparto, letras: Letras, baja: (f32, f32)) -> Plano {
        let cada = MINI_H + 6.0 + letras.nombre;
        let todos = 4.0 + escritorios as f32 * (cada + ENTRE_ESCRITORIOS) - ENTRE_ESCRITORIOS;
        let fijo = 32.0 + letras.titulo + letras.nuevo + 24.0;
        let caben = todos.min(h - 80.0 - fijo).max(0.0);
        let panel = Caja { x: 0.0, y: (h - fijo - caben) / 2.0, w: PANEL_W, h: fijo + caben };
        let titulo = Caja { x: 18.0, y: panel.y + 16.0, w: PANEL_W - 36.0, h: letras.titulo };
        let lista = Caja { x: 0.0, y: titulo.y + titulo.h + 12.0, w: PANEL_W, h: caben };
        let tope_panel = todos - caben;
        let y0 = lista.y + 2.0 - baja.1.clamp(0.0, tope_panel);

        let (zw, zh) = espacio(w, h);
        let zona = Caja { x: MARGEN[0] - AIRE, y: MARGEN[1] - AIRE, w: zw + 2.0 * AIRE, h: zh + 2.0 * AIRE };
        let fila = r.alto + PIE;
        let total = (r.filas.len() as f32 * (fila + ENTRE_FILAS) - ENTRE_FILAS).max(0.0);
        let tope = (total - zh).max(0.0);
        let arriba = MARGEN[1] - baja.0.clamp(0.0, tope);
        let mut ventanas = vec![Caja::default(); r.anchos.len()];
        let mut y = arriba + (zh - total).max(0.0) / 2.0;
        for f in &r.filas {
            let ancho = f.iter().map(|i| r.anchos[*i] + ENTRE).sum::<f32>() - ENTRE;
            let mut x = MARGEN[0] + (zw - ancho) / 2.0;
            for i in f {
                ventanas[*i] = Caja { x, y, w: r.anchos[*i], h: fila };
                x += r.anchos[*i] + ENTRE;
            }
            y += fila + ENTRE_FILAS;
        }
        Plano {
            panel, titulo, lista, tope_panel,
            escritorios: (0..escritorios).map(|i| Caja { x: 16.0, y: y0 + i as f32 * (cada + ENTRE_ESCRITORIOS), w: PANEL_W - 32.0, h: cada }).collect(),
            nuevo: Caja { x: 18.0, y: lista.y + lista.h + 12.0, w: PANEL_W - 36.0, h: letras.nuevo },
            zona, tope, centro: (MARGEN[0] + zw / 2.0, arriba + total.max(zh) / 2.0), ventanas, alto: r.alto,
            buscar: Caja { x: w / 2.0 + 104.0 - BUSCAR.0 / 2.0, y: 0.0, w: BUSCAR.0, h: BUSCAR.1 },
            letras,
        }
    }

    /// El botón que aparece en la esquina de una ventana.
    pub fn cerrar(&self, i: usize) -> Caja {
        esquina(&self.ventanas[i], 8.0, self.letras.cerrar)
    }
    /// El de un escritorio.
    pub fn quitar(&self, i: usize) -> Caja {
        esquina(&self.escritorios[i], 6.0, self.letras.quitar)
    }

    /// Qué hay en ese punto.
    pub fn en(&self, x: f32, y: f32, buscando: bool) -> Option<Parte> {
        if buscando && self.buscar.tiene(x, y) {
            return Some(Parte::Buscar);
        }
        if self.panel.tiene(x, y) {
            if self.nuevo.tiene(x, y) {
                return Some(Parte::Nuevo);
            }
            let cual = self.escritorios.iter().position(|c| c.tiene(x, y)).filter(|_| self.lista.tiene(x, y));
            return Some(match cual {
                Some(i) if self.escritorios.len() > 1 && self.quitar(i).tiene(x, y) => Parte::Quitar(i),
                Some(i) => Parte::Escritorio(i),
                None => Parte::Panel,
            });
        }
        let i = self.ventanas.iter().position(|c| c.tiene(x, y)).filter(|_| self.zona.tiene(x, y))?;
        Some(if self.cerrar(i).tiene(x, y) { Parte::Cerrar(i) } else { Parte::Ventana(i) })
    }

    /// Cuánto hay que deslizar para que esa ventana se vea entera.
    pub fn a_la_vista(&self, i: usize, baja: f32) -> f32 {
        let Some(c) = self.ventanas.get(i) else { return baja };
        let (arriba, abajo) = (self.zona.y + AIRE - c.y, c.y + c.h + AIRE - self.zona.y - self.zona.h); // con su contorno
        let va = if arriba > 0.0 { baja - arriba } else if abajo > 0.0 { baja + abajo } else { baja };
        va.clamp(0.0, self.tope)
    }

    /// La más cercana en la fila de arriba (-1) o de abajo (1).
    pub fn otra_fila(&self, r: &Reparto, i: usize, d: i32) -> usize {
        let Some(f) = r.filas.iter().position(|f| f.contains(&i)) else { return i };
        let Some(otra) = f.checked_add_signed(d as isize).and_then(|f| r.filas.get(f)) else { return i };
        let medio = |i: usize| self.ventanas[i].x + self.ventanas[i].w / 2.0;
        let lejos = |k: usize| (medio(k) - medio(i)).abs();
        otra.iter().copied().reduce(|a, b| if lejos(b) < lejos(a) { b } else { a }).unwrap_or(i)
    }
}

fn esquina(c: &Caja, aire: f32, (w, h): (f32, f32)) -> Caja {
    Caja { x: c.x + c.w - aire - w, y: c.y + aire, w, h }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const LETRAS: Letras = Letras { titulo: 20.0, nombre: 16.0, nuevo: 37.0, cerrar: (60.0, 26.0), quitar: (50.0, 21.0) };
    const PANTALLA: (f32, f32) = (1280.0, 720.0);

    fn con(formas: &[f32], baja: f32) -> (Reparto, Plano) {
        let r = acomodar(formas, espacio(PANTALLA.0, PANTALLA.1));
        let p = Plano::nuevo(PANTALLA, 2, &r, LETRAS, (baja, 0.0));
        (r, p)
    }

    #[test]
    fn pocas_quedan_grandes_y_nunca_se_salen() {
        assert_eq!(con(&[1.6], 0.0).0.alto, 308.0); // 55 % del alto
        for n in 1..30 {
            let formas: Vec<f32> = (0..n).map(|i| [1.78, 0.5, 3.0, 1.2, 0.0][i % 5]).collect();
            let (r, p) = con(&formas, 0.0);
            assert_eq!(r.filas.iter().flatten().copied().collect::<Vec<_>>(), (0..n).collect::<Vec<_>>());
            assert!(p.ventanas.iter().all(|c| c.x >= 256.0 && c.x + c.w <= 1232.5), "{n}");
            assert!(p.tope > 0.0 || p.ventanas.iter().all(|c| c.y >= 64.0 && c.y + c.h <= 624.5), "{n}");
            assert!(r.alto >= 104.0);
        }
    }

    #[test]
    fn con_muchas_se_desliza_hasta_la_elegida() {
        let (r, p) = con(&[1.78; 40], 0.0);
        assert!(r.alto == 104.0 && p.tope > 0.0);
        assert_eq!(p.a_la_vista(0, 0.0), 0.0);
        let baja = p.a_la_vista(39, 0.0);
        assert!((baja - p.tope).abs() <= AIRE, "{baja} {}", p.tope);
        let (_, p) = con(&[1.78; 40], baja);
        assert!(p.a_la_vista(0, baja) < AIRE);
    }

    #[test]
    fn sabe_que_hay_en_cada_punto() {
        let (r, p) = con(&[1.6; 5], 0.0);
        let c = p.ventanas[3];
        assert_eq!(p.en(c.x + 5.0, c.y + 50.0, false), Some(Parte::Ventana(3)));
        assert_eq!(p.en(c.x + c.w - 20.0, c.y + 20.0, false), Some(Parte::Cerrar(3)));
        let e = p.escritorios[1];
        assert_eq!(p.en(e.x + 5.0, e.y + 50.0, false), Some(Parte::Escritorio(1)));
        assert_eq!(p.en(e.x + e.w - 20.0, e.y + 15.0, false), Some(Parte::Quitar(1)));
        assert_eq!(p.en(5.0, p.panel.y + 5.0, false), Some(Parte::Panel));
        assert_eq!((p.en(700.0, 5.0, false), p.en(700.0, 5.0, true)), (None, Some(Parte::Buscar)));
        assert_eq!(p.en(230.0, 360.0, false), None);
        // Cinco van en dos filas: 3 y 2.
        assert_eq!(r.filas.iter().map(Vec::len).collect::<Vec<_>>(), [3, 2]);
        assert_eq!([p.otra_fila(&r, 0, 1), p.otra_fila(&r, 2, 1), p.otra_fila(&r, 4, -1), p.otra_fila(&r, 0, -1)], [3, 4, 1, 0]);
    }
}
