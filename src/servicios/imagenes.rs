//! Íconos: de una app instalada, de un programa o de una página guardada.
//! Quedan como píxeles ARGB con el color ya multiplicado por su opacidad.
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SHCreateMemStream, SIIGBF_ICONONLY};
use windows::core::{HSTRING, Result};

pub struct Icono {
    pub ancho: u32,
    pub alto: u32,
    pub puntos: Vec<u32>,
    pub placa: Placa,
}

/// Un dibujo transparente de un solo tono se pierde sobre un fondo parecido: lleva una
/// placa detrás.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Placa {
    No,
    SiOscuro,
    SiClaro,
}

const LADO: i32 = 64;

/// nombre: una ruta, o "shell:AppsFolder\<AppID>".
pub fn de_shell(nombre: &str) -> Option<Icono> {
    unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(nombre), None).ok()?;
        let mapa = f.GetImage(SIZE { cx: LADO, cy: LADO }, SIIGBF_ICONONLY).ok()?;
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: LADO, biHeight: -LADO, biPlanes: 1, biBitCount: 32, ..Default::default() },
            ..Default::default()
        };
        let mut puntos = vec![0u32; (LADO * LADO) as usize];
        let dc = GetDC(None);
        let filas = GetDIBits(dc, mapa, 0, LADO as u32, Some(puntos.as_mut_ptr() as _), &mut info, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(mapa.into());
        multiplicar(&mut puntos);
        (filas > 0 && puntos.iter().any(|p| p >> 24 != 0)).then_some(Icono { ancho: LADO as u32, alto: LADO as u32, puntos, placa: Placa::No })
    }
}

/// Windows entrega algunos íconos con el color sin multiplicar por su opacidad: dibujados
/// así quedan con un borde claro. Se nota en que el color pasa de la opacidad.
fn multiplicar(puntos: &mut [u32]) {
    let pasa = |p: &u32| (0..3).any(|i| (p >> (i * 8)) & 255 > p >> 24);
    if puntos.iter().any(pasa) {
        for p in puntos {
            let a = *p >> 24;
            *p = (0..3).fold(a << 24, |v, i| v | ((((*p >> (i * 8)) & 255) * a + 127) / 255) << (i * 8));
        }
    }
}

/// datos: "data:image/png;base64,…". Los dibujos SVG no se entienden: queda la inicial.
pub fn de_pagina(datos: &str) -> Option<Icono> {
    let (_, texto) = datos.strip_prefix("data:image/")?.split_once(";base64,")?;
    let bytes = base64(texto)?;
    let (ancho, alto, puntos) = abrir(&bytes, 72, 72).ok()?;
    let placa = placa(&puntos);
    Some(Icono { ancho, alto, puntos, placa })
}

/// Una carátula. lado: lo que mide el lado corto, si es más grande.
pub fn de_archivo(bytes: &[u8], lado: u32) -> Option<Icono> {
    let (ancho, alto, puntos) = abrir(bytes, lado, 0).ok()?;
    Some(Icono { ancho, alto, puntos, placa: Placa::No })
}

/// corto y largo: a cuánto se achica cada lado. 0: sin tope.
fn abrir(bytes: &[u8], corto: u32, largo: u32) -> Result<(u32, u32, Vec<u32>)> {
    unsafe {
        let fabrica: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_ALL)?;
        let flujo = SHCreateMemStream(Some(bytes)).ok_or_else(windows::core::Error::empty)?;
        let lector = fabrica.CreateDecoderFromStream(&flujo, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?;
        // Un .ico trae varios tamaños: el más chico que alcance, o el más grande.
        let mut mejor: Option<(u32, IWICBitmapFrameDecode)> = None;
        for i in 0..lector.GetFrameCount()? {
            let cuadro = lector.GetFrame(i)?;
            let (mut w, mut h) = (0, 0);
            cuadro.GetSize(&mut w, &mut h)?;
            let gana = mejor.as_ref().is_none_or(|(m, _)| if *m < LADO as u32 { w > *m } else { w >= LADO as u32 && w < *m });
            if gana {
                mejor = Some((w, cuadro));
            }
        }
        let cuadro = mejor.ok_or_else(windows::core::Error::empty)?.1;
        let (mut w, mut h) = (0, 0);
        cuadro.GetSize(&mut w, &mut h)?;
        // Las muy grandes se achican una sola vez, con buena calidad.
        let (tope, lado) = if largo > 0 { (largo, w.max(h)) } else { (corto, w.min(h)) };
        let (nw, nh) = if lado > tope { (w * tope / lado, h * tope / lado) } else { (w, h) };
        let conversor = fabrica.CreateFormatConverter()?;
        conversor.Initialize(&cuadro, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let chica = fabrica.CreateBitmapScaler()?;
        chica.Initialize(&conversor, nw.max(1), nh.max(1), WICBitmapInterpolationModeFant)?;
        let mut datos = vec![0u8; (nw.max(1) * nh.max(1) * 4) as usize];
        chica.CopyPixels(std::ptr::null(), nw.max(1) * 4, &mut datos)?;
        Ok((nw.max(1), nh.max(1), datos.as_chunks::<4>().0.iter().map(|p| u32::from_le_bytes(*p)).collect()))
    }
}

fn placa(puntos: &[u32]) -> Placa {
    let (mut claros, mut oscuros, mut vacios) = (0usize, 0usize, 0usize);
    for p in puntos {
        let a = (p >> 24) as f32;
        if a < 128.0 {
            vacios += 1;
            continue;
        }
        let c = |i: u32| ((p >> i) & 255) as f32 * 255.0 / a;
        match 0.3 * c(16) + 0.59 * c(8) + 0.11 * c(0) {
            l if l < 75.0 => oscuros += 1,
            l if l > 215.0 => claros += 1,
            _ => {}
        }
    }
    let dibujo = puntos.len() - vacios;
    if vacios * 10 < puntos.len() || dibujo == 0 {
        Placa::No // ya trae su fondo
    } else if oscuros * 100 > dibujo * 85 {
        Placa::SiOscuro
    } else if claros * 100 > dibujo * 85 {
        Placa::SiClaro
    } else {
        Placa::No
    }
}

fn base64(t: &str) -> Option<Vec<u8>> {
    let mut salida = Vec::with_capacity(t.len() * 3 / 4);
    let (mut junta, mut bits) = (0u32, 0);
    for b in t.bytes().filter(|b| !b.is_ascii_whitespace() && *b != b'=') {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        junta = junta << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            salida.push((junta >> bits) as u8);
        }
    }
    Some(salida)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn descifra_base64() {
        assert_eq!(base64("T3JpbGxh").unwrap(), b"Orilla");
        assert_eq!(base64("T3JpbGw=").unwrap(), b"Orill");
        assert!(base64("<svg>").is_none());
    }

    #[test]
    fn multiplica_solo_lo_que_viene_sin_multiplicar() {
        let mut p = [0x80FFFFFF, 0xFF336699, 0];
        multiplicar(&mut p);
        assert_eq!(p, [0x80808080, 0xFF336699, 0]);
        multiplicar(&mut p);
        assert_eq!(p[0], 0x80808080);
    }

    #[test]
    fn pone_placa_a_los_dibujos_de_un_tono() {
        let mitad = |c: u32| (0..100).map(|i| if i % 2 == 0 { c } else { 0 }).collect::<Vec<_>>();
        assert_eq!(placa(&mitad(0xFF101010)), Placa::SiOscuro);
        assert_eq!(placa(&mitad(0xFFFFFFFF)), Placa::SiClaro);
        assert_eq!(placa(&mitad(0xFFD97757)), Placa::No);
        assert_eq!(placa(&[0xFF101010; 100]), Placa::No);
    }
}
