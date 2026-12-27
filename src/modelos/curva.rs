//! Movimiento: la misma curva de las piezas anteriores, cubic-bezier(.2, .8, .2, 1).
use std::time::{Duration, Instant};

fn bezier(a: f32, b: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
}

/// avance: 0 a 1 en el tiempo. Devuelve 0 a 1 en el recorrido.
pub fn salida(avance: f32) -> f32 {
    cubica([0.2, 0.8, 0.2, 1.0], avance)
}

/// Lo mismo que cubic-bezier(x1, y1, x2, y2).
pub fn cubica([x1, y1, x2, y2]: [f32; 4], avance: f32) -> f32 {
    if avance <= 0.0 || avance >= 1.0 {
        return avance.clamp(0.0, 1.0);
    }
    let (mut menos, mut mas) = (0.0f32, 1.0f32);
    for _ in 0..20 {
        let t = (menos + mas) / 2.0;
        if bezier(x1, x2, t) < avance { menos = t } else { mas = t }
    }
    bezier(y1, y2, (menos + mas) / 2.0)
}

/// Un valor que va de un punto a otro en un rato.
#[derive(Clone, Copy)]
pub struct Paso {
    desde: f32,
    hasta: f32,
    inicio: Instant,
    dura: Duration,
}

impl Paso {
    pub fn quieto(v: f32) -> Paso {
        Paso { desde: v, hasta: v, inicio: Instant::now(), dura: Duration::ZERO }
    }
    pub fn avance(&self) -> f32 {
        if self.dura.is_zero() { 1.0 } else { (self.inicio.elapsed().as_secs_f32() / self.dura.as_secs_f32()).min(1.0) }
    }
    pub fn anda(&self) -> bool {
        self.avance() < 1.0
    }
    pub fn meta(&self) -> f32 {
        self.hasta
    }
    pub fn valor(&self, curva: fn(f32) -> f32) -> f32 {
        self.desde + (self.hasta - self.desde) * curva(self.avance())
    }
    pub fn ir(&mut self, hasta: f32, dura: Duration, curva: fn(f32) -> f32) {
        *self = Paso { desde: self.valor(curva), hasta, inicio: Instant::now(), dura };
    }
}

#[cfg(test)]
mod pruebas {
    use super::salida;

    #[test]
    fn parte_en_cero_y_termina_en_uno() {
        assert_eq!(salida(0.0), 0.0);
        assert_eq!(salida(1.0), 1.0);
        assert_eq!(salida(7.0), 1.0);
    }

    #[test]
    fn siempre_avanza_y_parte_rapido() {
        let pasos: Vec<f32> = (0..=50).map(|i| salida(i as f32 / 50.0)).collect();
        assert!(pasos.windows(2).all(|p| p[1] >= p[0]));
        assert!(salida(0.3) > 0.6);
    }
}
