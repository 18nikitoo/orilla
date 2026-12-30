//! Dibujo con Direct2D, por software: para piezas de este tamaño es inmediato y
//! no hace falta reservar memoria de la tarjeta de video.
use crate::modelos::config::Color;
use crate::modelos::medidas::Caja;
use crate::servicios::imagenes::Icono;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use windows::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};
use windows::core::{Interface, PCWSTR, Result, w};

pub type Foto = ID2D1Bitmap;
use windows_numerics::{Matrix3x2, Vector2};

/// Imagen en memoria que se puede dibujar y poner en una ventana.
/// Cada píxel es ARGB con el color ya multiplicado por su opacidad.
pub struct Lienzo {
    dc: HDC,
    mapa: HBITMAP,
    previo: HGDIOBJ,
    bits: *mut u32,
    pub ancho: usize,
    pub alto: usize,
}

impl Lienzo {
    pub fn nuevo(ancho: usize, alto: usize) -> Result<Lienzo> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: ancho as i32,
                    biHeight: -(alto as i32), // de arriba hacia abajo
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let mapa = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).inspect_err(|_| { let _ = DeleteDC(dc); })?;
            let previo = SelectObject(dc, mapa.into());
            Ok(Lienzo { dc, mapa, previo, bits: bits as *mut u32, ancho, alto })
        }
    }

    pub fn pixeles(&mut self) -> &mut [u32] {
        unsafe {
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, self.ancho * self.alto)
        }
    }

    /// Pone en la ventana solo las columnas [desde, desde + ancho), en esa posición.
    pub fn mostrar(&self, ventana: HWND, x: i32, y: i32, desde: i32, ancho: i32) {
        self.mostrar_parte(ventana, x, y, desde, ancho, self.alto as i32);
    }

    /// Igual, y solo las primeras filas.
    pub fn mostrar_parte(&self, ventana: HWND, x: i32, y: i32, desde: i32, ancho: i32, alto: i32) {
        self.mostrar_desde(ventana, x, y, (desde, 0), ancho, alto);
    }

    /// Un recorte que parte en ese punto del lienzo.
    pub fn mostrar_desde(&self, ventana: HWND, x: i32, y: i32, desde: (i32, i32), ancho: i32, alto: i32) {
        self.poner(ventana, x, y, desde, (ancho, alto), 255);
    }

    /// Entero, con esa opacidad (255: sólido).
    pub fn mostrar_con(&self, ventana: HWND, x: i32, y: i32, opacidad: u8) {
        self.poner(ventana, x, y, (0, 0), (self.ancho as i32, self.alto as i32), opacidad);
    }

    /// Lo que hay en esa caja, en px de diseño: así algo que se mueve no obliga a dibujar todo.
    pub fn recuerda(&mut self, c: &Caja, e: f32) -> Vec<u32> {
        let (ancho, (x, y)) = (self.ancho, self.tramo(c, e));
        let puntos = self.pixeles();
        y.flat_map(|y| puntos[y * ancho + x.start..y * ancho + x.end].to_vec()).collect()
    }
    /// Lo deja como estaba.
    pub fn repone(&mut self, c: &Caja, e: f32, antes: &[u32]) {
        let (ancho, (x, y)) = (self.ancho, self.tramo(c, e));
        let puntos = self.pixeles();
        for (fila, y) in antes.chunks_exact(x.len().max(1)).zip(y) {
            puntos[y * ancho + x.start..y * ancho + x.end].copy_from_slice(fila);
        }
    }
    fn tramo(&self, c: &Caja, e: f32) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
        let c = c.crecida(2.0);
        let en = |v: f32, tope: usize| ((v * e) as usize).min(tope);
        (en(c.x, self.ancho)..en(c.x + c.w, self.ancho), en(c.y, self.alto)..en(c.y + c.h, self.alto))
    }

    /// Para que Windows dibuje adentro.
    pub fn dc(&self) -> HDC {
        self.dc
    }

    fn poner(&self, ventana: HWND, x: i32, y: i32, desde: (i32, i32), (ancho, alto): (i32, i32), opacidad: u8) {
        let (donde, medida, origen) = (POINT { x, y }, SIZE { cx: ancho, cy: alto }, POINT { x: desde.0, y: desde.1 });
        let mezcla = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: opacidad, AlphaFormat: AC_SRC_ALPHA as u8 };
        let _ = unsafe { UpdateLayeredWindow(ventana, None, Some(&donde), Some(&medida), Some(self.dc), Some(&origen), Default::default(), Some(&mezcla), ULW_ALPHA) };
    }
}

impl Drop for Lienzo {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previo);
            let _ = DeleteObject(self.mapa.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

pub struct Dibujante {
    fabrica: ID2D1Factory,
    destino: ID2D1DCRenderTarget,
    redondo: ID2D1StrokeStyle,
    numeros: IDWriteTextFormat,
    letras: IDWriteFactory,
    familia: PCWSTR,
    formatos: RefCell<HashMap<Letra, IDWriteTextFormat>>,
    /// Cuántas líneas ocupa cada párrafo ya medido: una conversación larga se mide una vez.
    medidos: RefCell<HashMap<u64, usize>>,
    base: Cell<Base>,
}

/// De px de diseño a píxeles: agrandar y correr.
#[derive(Clone, Copy)]
struct Base {
    e: f32,
    x: f32,
    y: f32,
    giro: Option<(f32, f32, f32)>, // alrededor de qué punto, en píxeles, y cuánto
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hacia {
    Izquierda,
    Centro,
    Derecha,
}

/// Tamaño en décimas de px, grosor (400 a 700) y hacia dónde se apoya.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Letra {
    pub tam: u32,
    pub peso: i32,
    pub hacia: Hacia,
    /// Si no cabe, sigue en otra línea. Si no, termina en puntos.
    pub sigue: bool,
    /// De ancho fijo, para código.
    pub fija: bool,
    /// Todas las cifras del mismo ancho: la hora no baila al cambiar.
    pub parejas: bool,
    /// Con una raya encima. Solo en párrafos.
    pub tachada: bool,
}

impl Letra {
    pub const fn nueva(tam: u32, peso: i32) -> Letra {
        Letra { tam: tam * 10, peso, hacia: Hacia::Izquierda, sigue: false, fija: false, parejas: false, tachada: false }
    }
    pub const fn al(self, hacia: Hacia) -> Letra {
        Letra { hacia, ..self }
    }
    pub const fn larga(self) -> Letra {
        Letra { sigue: true, ..self }
    }
    pub const fn codigo(self) -> Letra {
        Letra { fija: true, ..self }
    }
    pub const fn tachada(self) -> Letra {
        Letra { tachada: true, ..self }
    }
    pub const fn cifras(self) -> Letra {
        Letra { parejas: true, ..self }
    }
}

const fn punto(x: f32, y: f32) -> Vector2 {
    Vector2 { x, y }
}
fn marco(c: &Caja) -> D2D_RECT_F {
    D2D_RECT_F { left: c.x, top: c.y, right: c.x + c.w, bottom: c.y + c.h }
}
fn d2d(c: Color) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: c.r, g: c.g, b: c.b, a: c.a }
}

/// Una parte de un párrafo, contada de a 16 bits.
pub struct Tramo {
    pub desde: usize,
    pub largo: usize,
    pub color: Color,
    pub codigo: bool,
}

/// Los lugares se cuentan de a 16 bits, como hace Windows.
pub struct Tendido {
    t: IDWriteTextLayout,
    linea: f32,
}

impl Tendido {
    pub fn alto(&self) -> f32 {
        let mut m = DWRITE_TEXT_METRICS::default();
        let _ = unsafe { self.t.GetMetrics(&mut m) };
        m.lineCount as f32 * self.linea
    }
    /// Esquina de arriba del cursor en ese lugar.
    pub fn punto(&self, i: u32) -> (f32, f32) {
        let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
        let _ = unsafe { self.t.HitTestTextPosition(i, false, &mut x, &mut y, &mut m) };
        (x, (y / self.linea).round() * self.linea)
    }
    pub fn lugar(&self, x: f32, y: f32) -> u32 {
        let (mut despues, mut dentro, mut m) = (Default::default(), Default::default(), DWRITE_HIT_TEST_METRICS::default());
        let _ = unsafe { self.t.HitTestPoint(x, y, &mut despues, &mut dentro, &mut m) };
        m.textPosition + if despues.as_bool() { m.length } else { 0 }
    }
    /// Lo que ocupa un trozo elegido, una caja por línea.
    pub fn trozo(&self, desde: u32, largo: u32) -> Vec<Caja> {
        let mut n = 0;
        let mut m = vec![DWRITE_HIT_TEST_METRICS::default(); 8];
        unsafe {
            if self.t.HitTestTextRange(desde, largo, 0.0, 0.0, Some(&mut m), &mut n).is_err() {
                m = vec![DWRITE_HIT_TEST_METRICS::default(); n as usize];
                let _ = self.t.HitTestTextRange(desde, largo, 0.0, 0.0, Some(&mut m), &mut n);
            }
        }
        m.iter().take(n as usize).map(|c| Caja { x: c.left, y: c.top, w: c.width.max(4.0), h: c.height }).collect()
    }
}

impl Dibujante {
    pub fn nuevo() -> Result<Dibujante> {
        unsafe {
            let fabrica: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let destino = fabrica.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                ..Default::default()
            })?;
            destino.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let redondo = fabrica.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 10.0, ..Default::default()
            }, None)?;
            let letras: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            // Si no está esa letra (Windows 10), DirectWrite usa la del sistema.
            let mut coleccion = None;
            letras.GetSystemFontCollection(&mut coleccion, false)?;
            let (mut indice, mut existe) = (0, false.into());
            if let Some(c) = &coleccion {
                c.FindFamilyName(w!("Segoe UI Variable Text"), &mut indice, &mut existe)?;
            }
            let familia = if existe.as_bool() { w!("Segoe UI Variable Text") } else { w!("Segoe UI") };
            let numeros = letras.CreateTextFormat(familia, None, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, 12.0, w!("es"))?;
            numeros.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
            numeros.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            Ok(Dibujante { fabrica, destino, redondo, numeros, letras, familia, formatos: RefCell::default(), medidos: RefCell::default(), base: Cell::new(Base { e: 1.0, x: 0.0, y: 0.0, giro: None }) })
        }
    }

    /// Borra el lienzo y dibuja en px de diseño.
    pub fn pintar(&self, lienzo: &mut Lienzo, escala: f32, dibujo: impl FnOnce(&Dibujante)) -> Result<()> {
        lienzo.pixeles().fill(0);
        self.pintar_encima(lienzo, escala, dibujo)
    }

    /// Dibuja sobre lo que ya tiene el lienzo.
    pub fn pintar_encima(&self, lienzo: &mut Lienzo, escala: f32, dibujo: impl FnOnce(&Dibujante)) -> Result<()> {
        unsafe {
            let _ = GdiFlush();
            self.destino.BindDC(lienzo.dc, &RECT { left: 0, top: 0, right: lienzo.ancho as i32, bottom: lienzo.alto as i32 })?;
            self.destino.BeginDraw();
            self.fijar_base(Base { e: escala, x: 0.0, y: 0.0, giro: None });
            dibujo(self);
            self.destino.EndDraw(None, None)
        }
    }

    fn fijar_base(&self, b: Base) {
        self.base.set(b);
        let m = match b.giro {
            None => Matrix3x2 { m11: b.e, m12: 0.0, m21: 0.0, m22: b.e, m31: b.x, m32: b.y },
            Some((px, py, cuanto)) => {
                let (s, c) = cuanto.sin_cos();
                let (x, y) = (b.x - px, b.y - py);
                Matrix3x2 { m11: b.e * c, m12: b.e * s, m21: -b.e * s, m22: b.e * c, m31: px + x * c - y * s, m32: py + x * s + y * c }
            }
        };
        unsafe { self.destino.SetTransform(&m) }
    }

    /// Lo de adentro, girado alrededor de ese punto.
    pub fn girado(&self, grados: f32, cx: f32, cy: f32, dibujo: impl FnOnce()) {
        let b = self.base.get();
        self.fijar_base(Base { giro: Some((b.x + cx * b.e, b.y + cy * b.e, grados.to_radians())), ..b });
        dibujo();
        self.fijar_base(b);
    }

    /// Lo de adentro se dibuja agrandado y después corrido a (x, y).
    pub fn transformado(&self, agranda: f32, x: f32, y: f32, dibujo: impl FnOnce()) {
        let b = self.base.get();
        self.fijar_base(Base { e: b.e * agranda, x: b.x + x * b.e, y: b.y + y * b.e, ..b });
        dibujo();
        self.fijar_base(b);
    }

    /// Crece o se achica sin mover el punto (cx, cy), y después baja.
    pub fn crecido(&self, factor: f32, cx: f32, cy: f32, baja: f32, dibujo: impl FnOnce()) {
        if factor == 1.0 && baja == 0.0 {
            return dibujo();
        }
        self.transformado(factor, cx * (1.0 - factor), cy * (1.0 - factor) + baja, dibujo);
    }

    fn formato(&self, l: Letra) -> Option<IDWriteTextFormat> {
        if let Some(f) = self.formatos.borrow().get(&l) {
            return Some(f.clone());
        }
        let f = unsafe {
            let f = self.letras.CreateTextFormat(if l.fija { w!("Consolas") } else { self.familia }, None, DWRITE_FONT_WEIGHT(l.peso), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, l.tam as f32 / 10.0, w!("es")).ok()?;
            f.SetTextAlignment(match l.hacia { Hacia::Izquierda => DWRITE_TEXT_ALIGNMENT_LEADING, Hacia::Centro => DWRITE_TEXT_ALIGNMENT_CENTER, Hacia::Derecha => DWRITE_TEXT_ALIGNMENT_TRAILING }).ok()?;
            f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER).ok()?;
            f.SetWordWrapping(if l.sigue { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP }).ok()?;
            let puntos = self.letras.CreateEllipsisTrimmingSign(&f).ok()?;
            f.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &puntos).ok()?;
            f
        };
        self.formatos.borrow_mut().insert(l, f.clone());
        Some(f)
    }

    /// Texto centrado a lo alto de la caja.
    pub fn texto(&self, texto: &str, l: Letra, c: &Caja, color: Color) {
        let letras: Vec<u16> = texto.encode_utf16().collect();
        if let (Some(p), Some(f)) = (self.pincel(color), self.formato(l)) {
            if l.parejas {
                if let Some(t) = self.tendido(&letras, &f, l, c.w, c.h) {
                    unsafe { self.destino.DrawTextLayout(punto(c.x, c.y), &t, &p, D2D1_DRAW_TEXT_OPTIONS_CLIP) }
                }
                return;
            }
            unsafe { self.destino.DrawText(&letras, &f, &marco(c), &p, D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, DWRITE_MEASURING_MODE_NATURAL) }
        }
    }

    fn tendido(&self, letras: &[u16], f: &IDWriteTextFormat, l: Letra, ancho: f32, alto: f32) -> Option<IDWriteTextLayout> {
        unsafe {
            let t = self.letras.CreateTextLayout(letras, f, ancho.max(0.0), alto).ok()?;
            if l.parejas {
                let rasgos = self.letras.CreateTypography().ok()?;
                rasgos.AddFontFeature(DWRITE_FONT_FEATURE { nameTag: DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES, parameter: 1 }).ok()?;
                t.SetTypography(&rasgos, DWRITE_TEXT_RANGE { startPosition: 0, length: letras.len() as u32 }).ok()?;
            }
            Some(t)
        }
    }

    fn parrafo_armado(&self, texto: &str, l: Letra, ancho: f32, linea: f32, lineas: usize) -> Option<IDWriteTextLayout> {
        let letras: Vec<u16> = texto.encode_utf16().collect();
        // La línea va centrada en su alto, como en una página web.
        let baja = if l.fija { 0.33 } else { 0.414 };
        unsafe {
            let t = self.letras.CreateTextLayout(&letras, &self.formato(l.larga())?, ancho, (linea * lineas as f32).min(100_000.0) + 0.5).ok()?;
            t.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR).ok()?;
            t.SetWordWrapping(DWRITE_WORD_WRAPPING_EMERGENCY_BREAK).ok()?;
            t.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, linea, linea / 2.0 + baja * l.tam as f32 / 10.0).ok()?;
            if l.tachada {
                t.SetStrikethrough(true, DWRITE_TEXT_RANGE { startPosition: 0, length: letras.len() as u32 }).ok()?;
            }
            Some(t)
        }
    }

    /// Cuánto ocupa un texto de varias líneas, hasta ese tope de líneas.
    pub fn alto_parrafo(&self, texto: &str, l: Letra, ancho: f32, linea: f32, lineas: usize) -> f32 {
        let mut clave = std::hash::DefaultHasher::new();
        (texto, l, ancho.to_bits()).hash(&mut clave);
        let clave = clave.finish();
        let ya = self.medidos.borrow().get(&clave).copied();
        let caben = ya.unwrap_or_else(|| {
            let mut m = DWRITE_TEXT_METRICS::default();
            if let Some(t) = self.parrafo_armado(texto, l, ancho, linea, 5000) {
                let _ = unsafe { t.GetMetrics(&mut m) };
            }
            let mut medidos = self.medidos.borrow_mut();
            if medidos.len() >= 1000 {
                medidos.clear();
            }
            medidos.insert(clave, m.lineCount as usize);
            m.lineCount as usize
        });
        caben.min(lineas) as f32 * linea
    }

    /// Texto de varias líneas que parte en (x, y). Lo que no cabe termina en puntos.
    pub fn parrafo(&self, texto: &str, l: Letra, c: &Caja, linea: f32, lineas: usize, color: Color) {
        if let (Some(p), Some(t)) = (self.pincel(color), self.parrafo_armado(texto, l, c.w, linea, lineas)) {
            unsafe { self.destino.DrawTextLayout(punto(c.x, c.y), &t, &p, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT) }
        }
    }

    /// Un párrafo donde algunas partes van en otro color, y más gruesas o en letra de código.
    pub fn parrafo_con(&self, texto: &str, l: Letra, c: &Caja, linea: f32, color: Color, tramos: &[Tramo]) -> f32 {
        let Some(t) = self.parrafo_armado(texto, l, c.w, linea, 1000) else { return 0.0 };
        let mut m = DWRITE_TEXT_METRICS::default();
        unsafe {
            for x in tramos {
                let r = DWRITE_TEXT_RANGE { startPosition: x.desde as u32, length: x.largo as u32 };
                if let Some(p) = self.pincel(x.color) {
                    let _ = t.SetDrawingEffect(&p, r);
                }
                if x.codigo {
                    let _ = t.SetFontFamilyName(w!("Consolas"), r);
                } else {
                    let _ = t.SetFontWeight(DWRITE_FONT_WEIGHT(700), r);
                }
            }
            let _ = t.GetMetrics(&mut m);
            if color.a > 0.0 && let Some(p) = self.pincel(color) {
                self.destino.DrawTextLayout(punto(c.x, c.y), &t, &p, D2D1_DRAW_TEXT_OPTIONS_NONE);
            }
        }
        m.lineCount as f32 * linea
    }

    /// Un texto largo que se edita: se sabe dónde queda cada letra.
    pub fn tendido_largo(&self, texto: &str, l: Letra, ancho: f32, linea: f32) -> Option<Tendido> {
        self.parrafo_armado(texto, l, ancho, linea, 1_000_000).map(|t| Tendido { t, linea })
    }
    /// Un trozo en otro color. No cambia lo que ocupa.
    pub fn marcar(&self, t: &Tendido, desde: u32, largo: u32, color: Color, raya: bool) {
        let r = DWRITE_TEXT_RANGE { startPosition: desde, length: largo };
        if let Some(p) = self.pincel(color) {
            let _ = unsafe { t.t.SetDrawingEffect(&p, r) };
        }
        let _ = unsafe { t.t.SetUnderline(raya, r) };
    }
    pub fn poner(&self, t: &Tendido, x: f32, y: f32, color: Color) {
        if let Some(p) = self.pincel(color) {
            unsafe { self.destino.DrawTextLayout(punto(x, y), &t.t, &p, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT) }
        }
    }

    /// (ancho, alto) que ocupa.
    pub fn medir(&self, texto: &str, l: Letra, maximo: f32) -> (f32, f32) {
        let letras: Vec<u16> = texto.encode_utf16().collect();
        let mut m = DWRITE_TEXT_METRICS::default();
        if let Some(f) = self.formato(l) {
            let _ = self.tendido(&letras, &f, l, maximo, 1000.0).map(|t| unsafe { t.GetMetrics(&mut m) });
        }
        (m.widthIncludingTrailingWhitespace, m.height)
    }

    pub fn foto(&self, i: &Icono) -> Option<Foto> {
        let formato = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };
        unsafe {
            self.destino.CreateBitmap(D2D_SIZE_U { width: i.ancho, height: i.alto }, Some(i.puntos.as_ptr() as _), i.ancho * 4, &D2D1_BITMAP_PROPERTIES { pixelFormat: formato, dpiX: 96.0, dpiY: 96.0 }).ok()
        }
    }

    pub fn imagen(&self, f: &Foto, c: &Caja, radio: f32) {
        unsafe {
            if radio == 0.0 {
                return self.destino.DrawBitmap(f, Some(&marco(c)), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            }
        }
        self.imagen_en(f, c, c, radio);
    }

    /// Una parte de la imagen: puesta en `donde`, se ve solo lo que cae en `c`.
    pub fn imagen_en(&self, f: &Foto, donde: &Caja, c: &Caja, radio: f32) {
        unsafe {
            let t = f.GetPixelSize();
            let Ok(p) = self.destino.CreateBitmapBrush(f, None, None) else { return };
            p.SetInterpolationMode(D2D1_BITMAP_INTERPOLATION_MODE_LINEAR);
            p.SetTransform(&Matrix3x2 { m11: donde.w / t.width as f32, m12: 0.0, m21: 0.0, m22: donde.h / t.height as f32, m31: donde.x, m32: donde.y });
            self.destino.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: marco(c), radiusX: radio, radiusY: radio }, &p);
        }
    }

    /// Un dibujo pixelado, agrandado o achicado sin suavizarlo.
    pub fn imagen_pixelada(&self, f: &Foto, donde: &Caja) {
        unsafe { self.destino.DrawBitmap(f, Some(&marco(donde)), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None) }
    }

    /// Un cuadrado de dibujo pixelado: cae justo en los píxeles de la pantalla.
    pub fn pixel(&self, c: &Caja, color: Color) {
        let b = self.base.get();
        let justo = |v: f32, o: f32| (v * b.e + o).round();
        let r = D2D_RECT_F { left: justo(c.x, b.x), top: justo(c.y, b.y), right: justo(c.x + c.w, b.x), bottom: justo(c.y + c.h, b.y) };
        if let Some(p) = self.pincel(color) {
            self.fijar_base(Base { e: 1.0, x: 0.0, y: 0.0, giro: None });
            unsafe { self.destino.FillRectangle(&r, &p) };
            self.fijar_base(b);
        }
    }

    fn pincel(&self, c: Color) -> Option<ID2D1SolidColorBrush> {
        unsafe { self.destino.CreateSolidColorBrush(&d2d(c), None).ok() }
    }

    pub fn redondeado(&self, c: &Caja, radio: f32, color: Color) {
        if let Some(p) = self.pincel(color) {
            unsafe { self.destino.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: marco(c), radiusX: radio, radiusY: radio }, &p) }
        }
    }

    /// Relleno que va de un color a otro, de arriba hacia abajo.
    pub fn degradado(&self, c: &Caja, radio: f32, pasos: &[(f32, Color)]) {
        self.con_degradado(c, pasos, |p| unsafe { self.destino.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: marco(c), radiusX: radio, radiusY: radio }, p) });
    }

    /// Canto por dentro, que también puede apagarse hacia abajo.
    pub fn canto(&self, c: &Caja, radio: f32, grosor: f32, pasos: &[(f32, Color)]) {
        let adentro = c.crecida(-grosor / 2.0);
        let r = radio - grosor / 2.0;
        self.con_degradado(c, pasos, |p| unsafe { self.destino.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: marco(&adentro), radiusX: r, radiusY: r }, p, grosor, None) });
    }

    /// Mancha ovalada que se apaga hacia su canto.
    pub fn mancha(&self, cx: f32, cy: f32, rx: f32, ry: f32, color: Color) {
        let pasos = [(0.0, color), (1.0, color.con(0.0))].map(|(p, c)| D2D1_GRADIENT_STOP { position: p, color: d2d(c) });
        unsafe {
            let pincel = self.destino.CreateGradientStopCollection(&pasos, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).and_then(|g| {
                self.destino.CreateRadialGradientBrush(&D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: punto(cx, cy), gradientOriginOffset: punto(0.0, 0.0), radiusX: rx, radiusY: ry }, None, &g)
            });
            if let Ok(p) = pincel {
                self.destino.FillEllipse(&D2D1_ELLIPSE { point: punto(cx, cy), radiusX: rx, radiusY: ry }, &p);
            }
        }
    }

    /// Lo de adentro queda recortado por ese trazado, y después se transparenta.
    pub fn con_forma(&self, trazado: &str, opacidad: f32, dibujo: impl FnOnce()) {
        let Ok(g) = self.trazado(trazado) else { return };
        let b = self.base.get();
        let capa = D2D1_LAYER_PARAMETERS {
            contentBounds: D2D_RECT_F { left: f32::MIN, top: f32::MIN, right: f32::MAX, bottom: f32::MAX },
            geometricMask: std::mem::ManuallyDrop::new(Some(g)),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2 { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, m31: 0.0, m32: 0.0 },
            opacity: opacidad,
            ..Default::default()
        };
        unsafe { self.destino.PushLayer(&capa, None) };
        dibujo();
        self.fijar_base(b);
        unsafe { self.destino.PopLayer() };
        drop(std::mem::ManuallyDrop::into_inner(capa.geometricMask));
    }

    fn con_degradado(&self, c: &Caja, pasos: &[(f32, Color)], usar: impl FnOnce(&ID2D1LinearGradientBrush)) {
        let pasos: Vec<_> = pasos.iter().map(|(p, color)| D2D1_GRADIENT_STOP { position: *p, color: d2d(*color) }).collect();
        let pincel = unsafe {
            self.destino.CreateGradientStopCollection(&pasos, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).and_then(|g| {
                self.destino.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: punto(0.0, c.y), endPoint: punto(0.0, c.y + c.h) }, None, &g)
            })
        };
        if let Ok(p) = pincel {
            usar(&p);
        }
    }

    /// Todo lo que se dibuje adentro queda recortado a esa caja.
    pub fn recortado(&self, c: &Caja, dibujo: impl FnOnce()) {
        unsafe { self.destino.PushAxisAlignedClip(&marco(c), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE) };
        dibujo();
        unsafe { self.destino.PopAxisAlignedClip() };
    }

    /// Dibuja todo junto y recién después lo transparenta.
    pub fn con_opacidad(&self, opacidad: f32, dibujo: impl FnOnce()) {
        if opacidad >= 1.0 {
            return dibujo();
        }
        let capa = D2D1_LAYER_PARAMETERS {
            contentBounds: D2D_RECT_F { left: f32::MIN, top: f32::MIN, right: f32::MAX, bottom: f32::MAX },
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2 { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, m31: 0.0, m32: 0.0 },
            opacity: opacidad,
            ..Default::default()
        };
        unsafe { self.destino.PushLayer(&capa, None) };
        dibujo();
        unsafe { self.destino.PopLayer() };
    }

    pub fn numero(&self, texto: &str, c: &Caja, color: Color) {
        let letras: Vec<u16> = texto.encode_utf16().collect();
        if let Some(p) = self.pincel(color) {
            unsafe { self.destino.DrawText(&letras, &self.numeros, &marco(c), &p, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL) }
        }
    }

    /// Un trazado SVG relleno, corrido a (x, y).
    pub fn forma(&self, trazado: &str, x: f32, y: f32, color: Color) {
        if let (Ok(g), Some(p)) = (self.trazado(trazado), self.pincel(color)) {
            self.transformado(1.0, x, y, || unsafe { self.destino.FillGeometry(&g, &p, None) });
        }
    }

    /// El mismo relleno, de un color a otro a lo alto de esa caja.
    pub fn forma_degradada(&self, trazado: &str, c: &Caja, pasos: &[(f32, Color)]) {
        if let Ok(g) = self.trazado(trazado) {
            self.con_degradado(c, pasos, |p| unsafe { self.destino.FillGeometry(&g, p, None) });
        }
    }

    /// Solo el contorno de un trazado SVG.
    pub fn contorno(&self, trazado: &str, grosor: f32, color: Color) {
        if let (Ok(g), Some(p)) = (self.trazado(trazado), self.pincel(color)) {
            unsafe { self.destino.DrawGeometry(&g, &p, grosor, &self.redondo) };
        }
    }

    /// Un ícono de línea, hecho en una cuadrícula de 24 x 24, dentro de la caja.
    pub fn icono(&self, trazados: &[&str], c: &Caja, color: Color) {
        self.icono_de(trazados, 2.0, c, color);
    }
    pub fn icono_de(&self, trazados: &[&str], grosor: f32, c: &Caja, color: Color) {
        self.transformado(c.w / 24.0, c.x, c.y, || trazados.iter().for_each(|t| self.contorno(t, grosor, color)));
    }

    /// Convierte el atributo `d` de un <path> de SVG.
    fn trazado(&self, d: &str) -> Result<ID2D1Geometry> {
        unsafe {
            let g = self.fabrica.CreatePathGeometry()?;
            let lapiz = g.Open()?;
            lapiz.SetFillMode(D2D1_FILL_MODE_WINDING);
            let (mut x, mut y, mut abierta) = (0.0, 0.0, false);
            let (mut x0, mut y0) = (0.0, 0.0);
            let (mut tira, mut curva) = (punto(0.0, 0.0), false);
            for (orden, n) in ordenes(d) {
                let relativa = orden.is_ascii_lowercase();
                let (bx, by) = if relativa { (x, y) } else { (0.0, 0.0) };
                let venia_de_curva = std::mem::replace(&mut curva, matches!(orden.to_ascii_uppercase(), 'C' | 'S'));
                match orden.to_ascii_uppercase() {
                    'M' => {
                        if abierta {
                            lapiz.EndFigure(D2D1_FIGURE_END_OPEN);
                        }
                        (x, y) = (bx + n[0], by + n[1]);
                        (x0, y0) = (x, y);
                        lapiz.BeginFigure(punto(x, y), D2D1_FIGURE_BEGIN_FILLED);
                        abierta = true;
                        continue;
                    }
                    'Z' => {
                        lapiz.EndFigure(D2D1_FIGURE_END_CLOSED);
                        (x, y, abierta) = (x0, y0, false);
                        continue;
                    }
                    'L' => (x, y) = (bx + n[0], by + n[1]),
                    'H' => x = bx + n[0],
                    'V' => y = by + n[0],
                    'C' | 'S' => {
                        // S repite la curva anterior como en un espejo, si la hay.
                        if !venia_de_curva {
                            tira = punto(x, y);
                        }
                        let (p1, resto) = if n.len() == 6 { (punto(bx + n[0], by + n[1]), &n[2..]) } else { (punto(2.0 * x - tira.x, 2.0 * y - tira.y), &n[..]) };
                        tira = punto(bx + resto[0], by + resto[1]);
                        (x, y) = (bx + resto[2], by + resto[3]);
                        lapiz.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p1, point2: tira, point3: punto(x, y) });
                        continue;
                    }
                    'A' => {
                        (x, y) = (bx + n[5], by + n[6]);
                        lapiz.AddArc(&D2D1_ARC_SEGMENT {
                            point: punto(x, y),
                            size: D2D_SIZE_F { width: n[0], height: n[1] },
                            rotationAngle: n[2],
                            sweepDirection: if n[4] != 0.0 { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE },
                            arcSize: if n[3] != 0.0 { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                        });
                        continue;
                    }
                    _ => continue,
                }
                lapiz.AddLine(punto(x, y));
            }
            if abierta {
                lapiz.EndFigure(D2D1_FIGURE_END_OPEN);
            }
            lapiz.Close()?;
            g.cast()
        }
    }
}

/// Separa un trazado en órdenes con sus números: "M4 9v6" es [(M, 4 9), (v, 6)].
fn ordenes(d: &str) -> Vec<(char, Vec<f32>)> {
    let mut partes: Vec<(char, Vec<f32>)> = Vec::new();
    let mut resto = d;
    while let Some(c) = resto.chars().next() {
        if c.is_ascii_alphabetic() {
            partes.push((c, Vec::new()));
            resto = &resto[1..];
        } else if c.is_ascii_digit() || c == '.' || c == '-' {
            let mut punto = c == '.';
            let fin = resto[1..].find(|n: char| if n == '.' { std::mem::replace(&mut punto, true) } else { !n.is_ascii_digit() }).map_or(resto.len(), |i| i + 1);
            if let (Some(p), Ok(n)) = (partes.last_mut(), resto[..fin].parse()) {
                p.1.push(n);
            }
            resto = &resto[fin..];
        } else {
            resto = &resto[c.len_utf8()..];
        }
    }
    // "M4 9 8 9" es un salto y después una línea: cada orden queda con lo justo.
    partes.into_iter().flat_map(|(c, n)| {
        let cuantos = match c.to_ascii_uppercase() { 'A' => 7, 'C' => 6, 'S' => 4, 'M' | 'L' => 2, 'Z' => 0, _ => 1 };
        if cuantos == 0 {
            return vec![(c, n)];
        }
        let sigue = match c { 'M' => 'L', 'm' => 'l', otra => otra };
        n.chunks_exact(cuantos).enumerate().map(|(i, t)| (if i == 0 { c } else { sigue }, t.to_vec())).collect()
    }).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn dibuja_encima_de_lo_que_hay_y_respeta_la_opacidad() {
        let d = Dibujante::nuevo().unwrap();
        let mut l = Lienzo::nuevo(40, 40).unwrap();
        l.pixeles().fill(0x80400000); // rojo a medio transparentar
        l.pixeles()[..20].fill(0xFF0000FF);
        d.pintar_encima(&mut l, 1.0, |d| d.redondeado(&Caja { x: 0.0, y: 20.0, w: 40.0, h: 20.0 }, 0.0, Color::BLANCO.con(0.5))).unwrap();
        let p = l.pixeles();
        assert_eq!((p[0], p[5 * 40 + 5]), (0xFF0000FF, 0x80400000));
        assert_eq!(p[30 * 40 + 20] >> 24, 0xC0, "{:08X}", p[30 * 40 + 20]);
        let mut grande = Lienzo::nuevo(1600, 930).unwrap();
        let t = std::time::Instant::now();
        for _ in 0..10 { d.pintar_encima(&mut grande, 1.0, |d| d.redondeado(&Caja { x: 0.0, y: 20.0, w: 40.0, h: 20.0 }, 0.0, Color::BLANCO)).unwrap(); }
        println!("grande: {:?} cada uno", t.elapsed() / 10);
    }

    #[test]
    fn separa_trazados_svg() {
        assert_eq!(ordenes("M4 9v6h4l5 4V5L8 9z").len(), 7);
        assert_eq!(ordenes("M4.9 4.9l1.4-1.4"), vec![('M', vec![4.9, 4.9]), ('l', vec![1.4, -1.4])]);
        assert_eq!(ordenes("m16 9 5 6M21 9l-5 6"), vec![('m', vec![16.0, 9.0]), ('l', vec![5.0, 6.0]), ('M', vec![21.0, 9.0]), ('l', vec![-5.0, 6.0])]);
        assert_eq!(ordenes("a.5.5 0 0 1 0 7")[0].1, vec![0.5, 0.5, 0.0, 0.0, 1.0, 0.0, 7.0]);
    }
}
