//! Le pone al programa su ícono, su versión y su manifiesto. Escribe el archivo de recursos
//! a mano: así no hace falta otra herramienta para compilar.
use std::{env, fs, path::Path};

fn alinear(v: &mut Vec<u8>) {
    v.resize(v.len().next_multiple_of(4), 0);
}

/// Un recurso, tal como los guarda Windows en un .res.
fn recurso(sale: &mut Vec<u8>, tipo: u16, id: u16, datos: &[u8]) {
    alinear(sale);
    sale.extend((datos.len() as u32).to_le_bytes());
    sale.extend(32u32.to_le_bytes());
    for n in [0xFFFF, tipo, 0xFFFF, id, 0, 0, 0x1030, if tipo == 16 { 0x340A } else { 0 }, 0, 0, 0, 0] {
        sale.extend(n.to_le_bytes());
    }
    sale.extend(datos);
}

/// Un bloque de la versión: su nombre, su valor y los que lleva adentro.
fn bloque(nombre: &str, valor: &[u8], es_texto: bool, dentro: &[Vec<u8>]) -> Vec<u8> {
    let largo = if es_texto { valor.len() / 2 } else { valor.len() };
    let mut v = [0u8, 0].to_vec();
    v.extend((largo as u16).to_le_bytes());
    v.extend((es_texto as u16).to_le_bytes());
    v.extend(ancho(nombre));
    alinear(&mut v);
    v.extend(valor);
    for d in dentro {
        alinear(&mut v);
        v.extend(d);
    }
    let total = v.len() as u16;
    v[..2].copy_from_slice(&total.to_le_bytes());
    v
}
fn ancho(t: &str) -> Vec<u8> {
    t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

fn version() -> Vec<u8> {
    let texto = env::var("CARGO_PKG_VERSION").unwrap();
    let n: Vec<u32> = texto.split('.').map(|n| n.parse().unwrap()).collect();
    let (alta, baja) = (n[0] << 16 | n[1], n[2] << 16);
    let fija: Vec<u8> = [0xFEEF04BD, 0x10000, alta, baja, alta, baja, 0x3F, 0, 0x40004, 1, 0, 0, 0].iter().flat_map(|n: &u32| n.to_le_bytes()).collect();
    let datos = [("FileDescription", "Orilla"), ("ProductName", "Orilla"), ("CompanyName", "Orilla"), ("OriginalFilename", "Orilla.exe"), ("FileVersion", &texto), ("ProductVersion", &texto)];
    let datos: Vec<Vec<u8>> = datos.iter().map(|(k, v)| bloque(k, &ancho(v), true, &[])).collect();
    let textos = bloque("StringFileInfo", &[], true, &[bloque("340A04B0", &[], true, &datos)]);
    let lengua = bloque("VarFileInfo", &[], true, &[bloque("Translation", &[0x0A, 0x34, 0xB0, 0x04], false, &[])]);
    bloque("VS_VERSION_INFO", &fija, false, &[textos, lengua])
}

const MANIFIESTO: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application></compatibility>
</assembly>
"#;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=recursos/orilla.ico");
    let ico = fs::read("recursos/orilla.ico").unwrap();
    let mut sale = vec![0u8; 32];
    sale[4] = 32;
    (sale[8], sale[9], sale[12], sale[13]) = (0xFF, 0xFF, 0xFF, 0xFF);
    let cuantos = u16::from_le_bytes([ico[4], ico[5]]);
    // El grupo es el encabezado del .ico, con el número de cada imagen en vez de su lugar.
    let mut grupo = ico[..6].to_vec();
    for i in 0..cuantos {
        let e = &ico[6 + i as usize * 16..][..16];
        let n = |de: usize| u32::from_le_bytes(e[de..de + 4].try_into().unwrap()) as usize;
        recurso(&mut sale, 3, i + 1, &ico[n(12)..][..n(8)]);
        grupo.extend(&e[..12]);
        grupo.extend((i + 1).to_le_bytes());
    }
    recurso(&mut sale, 14, 1, &grupo);
    recurso(&mut sale, 16, 1, &version());
    recurso(&mut sale, 24, 1, MANIFIESTO.as_bytes());
    let archivo = Path::new(&env::var("OUT_DIR").unwrap()).join("orilla.res");
    fs::write(&archivo, sale).unwrap();
    println!("cargo:rustc-link-arg-bins={}", archivo.display());
}
