//! Fondo de pantalla de Orilla: el del aspecto elegido, de noche con el tema oscuro y de día
//! con el claro.
//! Antes de ponerlo se guarda el de la persona (la ruta y una copia de la imagen) para
//! devolverlo igual. Si después lo cambia por su cuenta, Orilla ya no lo toca.
use super::aplicaciones;
use super::novedades::{Buzon, Novedad, aparte};
use crate::modelos::paisaje::PAISAJES;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use std::{fs, io};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::UI::Shell::{DESKTOP_WALLPAPER_POSITION, DesktopWallpaper, IDesktopWallpaper};
use windows::core::{HSTRING, PCWSTR, PWSTR, Result, w};

const RELLENAR: i64 = 4;
/// De noche y de día. Las chicas son la muestra de Configuración.
pub struct Imagenes {
    grandes: [&'static [u8]; 2],
    pub chicas: [&'static [u8]; 2],
}
macro_rules! imagenes {
    ($($clave:literal),*) => {
        [$(Imagenes {
            grandes: [include_bytes!(concat!("../../recursos/", $clave, "-noche.png")), include_bytes!(concat!("../../recursos/", $clave, "-dia.png"))],
            chicas: [include_bytes!(concat!("../../recursos/", $clave, "-noche-chico.png")), include_bytes!(concat!("../../recursos/", $clave, "-dia-chico.png"))],
        }),*]
    };
}
/// En el orden de `PAISAJES`.
pub const IMAGENES: [Imagenes; PAISAJES.len()] = imagenes!["orilla", "bosque", "aurora", "marea", "cerezo", "ciudad"];
const NO_CONFIRMO: &str = "Windows no confirmó el cambio de fondo";

/// Lo que se le pide a Windows.
trait Escritorio {
    /// Cómo se ajusta, y qué imagen tiene cada monitor. Vacía: un color.
    fn leer(&self) -> Result<(i64, Vec<(String, String)>)>;
    /// monitor None: en todos.
    fn poner(&self, imagen: &Path, monitor: Option<&str>) -> Result<()>;
    fn apagar(&self) -> Result<()>;
    fn posicion(&self, p: i64) -> Result<()>;
}

struct Windows(IDesktopWallpaper);
impl Windows {
    fn nuevo() -> Result<Windows> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL).map(Windows)
        }
    }
}
fn texto(p: PWSTR) -> String {
    unsafe {
        let t = if p.is_null() { String::new() } else { p.to_string().unwrap_or_default() };
        CoTaskMemFree(Some(p.0 as _));
        t
    }
}
/// Windows no da la ruta si la imagen original se borró, aunque la siga mostrando.
fn perdida() -> String {
    unsafe {
        let (mut tipo, mut largo) = (0u32, 4u32);
        let _ = RegGetValueW(HKEY_CURRENT_USER, w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers"), w!("BackgroundType"), RRF_RT_REG_DWORD, None, Some(&mut tipo as *mut u32 as _), Some(&mut largo));
        if tipo == 1 {
            return String::new(); // un color
        }
        let mut t = [0u16; 1024];
        let mut largo = size_of_val(&t) as u32;
        let bien = RegGetValueW(HKEY_CURRENT_USER, w!(r"Control Panel\Desktop"), w!("WallPaper"), RRF_RT_REG_SZ, None, Some(t.as_mut_ptr() as _), Some(&mut largo)).is_ok();
        if bien { String::from_utf16_lossy(&t[..(largo as usize / 2).saturating_sub(1)]) } else { String::new() }
    }
}
impl Escritorio for Windows {
    fn leer(&self) -> Result<(i64, Vec<(String, String)>)> {
        unsafe {
            let mut l = vec![];
            for i in 0..self.0.GetMonitorDevicePathCount()? {
                let id = texto(self.0.GetMonitorDevicePathAt(i)?);
                let h = HSTRING::from(&id);
                if self.0.GetMonitorRECT(&h).is_err() {
                    continue; // desconectado
                }
                let ruta = self.0.GetWallpaper(&h).map(texto).unwrap_or_default();
                l.push((id, if ruta.is_empty() { perdida() } else { ruta }));
            }
            Ok((self.0.GetPosition()?.0 as i64, l))
        }
    }
    fn poner(&self, imagen: &Path, monitor: Option<&str>) -> Result<()> {
        let m = monitor.map(HSTRING::from);
        unsafe {
            self.0.SetWallpaper(m.as_ref().map_or(PCWSTR::null(), |m| PCWSTR(m.as_ptr())), &HSTRING::from(imagen.as_os_str()))?;
            self.0.Enable(true)
        }
    }
    fn apagar(&self) -> Result<()> {
        unsafe {
            self.0.SetWallpaper(PCWSTR::null(), w!(""))?;
            self.0.Enable(false)
        }
    }
    fn posicion(&self, p: i64) -> Result<()> {
        unsafe { self.0.SetPosition(DESKTOP_WALLPAPER_POSITION(p as i32)) }
    }
}

/// Qué imagen: la de ese aspecto, de noche o de día.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cual {
    pub paisaje: usize,
    pub oscuro: bool,
}
impl Cual {
    /// Todas empiezan con "orilla-": así se reconocen, también desde otra versión.
    fn archivo(self) -> (String, &'static [u8]) {
        let clave = PAISAJES[self.paisaje].clave;
        let hora = if self.oscuro { "noche" } else { "dia" };
        let nombre = if self.paisaje == 0 { format!("orilla-{hora}.png") } else { format!("orilla-{clave}-{hora}.png") };
        (nombre, IMAGENES[self.paisaje].grandes[if self.oscuro { 0 } else { 1 }])
    }
}

struct Fondo<'a> {
    windows: &'a dyn Escritorio,
    /// Donde quedan las imágenes.
    carpeta: PathBuf,
    /// La copia que Windows hace de la que está en uso.
    en_uso: PathBuf,
    /// Lo que guardó la versión anterior, por si fue ella quien lo puso.
    de_antes: Value,
}

fn igual(a: &str, b: &Path) -> bool {
    a.to_lowercase() == b.to_string_lossy().to_lowercase()
}

impl Fondo<'_> {
    fn es_nuestro(&self, ruta: &str) -> bool {
        let p = Path::new(ruta);
        p.parent().is_some_and(|c| igual(&c.to_string_lossy(), &self.carpeta)) && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("orilla-"))
    }
    fn anotado(&self) -> PathBuf {
        self.carpeta.join("anterior.json")
    }

    /// Windows aplica el cambio un momento después de aceptarlo.
    fn confirmar(&self, listo: impl Fn(&(String, String)) -> bool) -> std::result::Result<(), String> {
        for _ in 0..40 {
            if self.windows.leer().map_err(|e| e.message())?.1.iter().all(&listo) {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Err(NO_CONFIRMO.into())
    }

    fn imagen(&self, cual: Cual) -> io::Result<PathBuf> {
        let (nombre, datos) = cual.archivo();
        let destino = self.carpeta.join(nombre);
        fs::create_dir_all(&self.carpeta)?;
        if !fs::read(&destino).is_ok_and(|b| b == datos) {
            fs::write(&destino, datos)?;
        }
        Ok(destino)
    }

    fn guardar(&self, posicion: i64, monitores: &[(String, String)]) -> io::Result<()> {
        fs::create_dir_all(&self.carpeta)?;
        let mut l = vec![];
        for (i, (id, ruta)) in monitores.iter().enumerate() {
            // Si la imagen original ya no está, Windows muestra una copia suya.
            let fuente = [Path::new(ruta), &self.en_uso].into_iter().find(|p| !ruta.is_empty() && p.is_file());
            let Some(fuente) = fuente else {
                l.push(json!({ "id": id, "ruta": ruta }));
                continue;
            };
            let fin = fuente.extension().map_or("jpg".into(), |e| e.to_string_lossy());
            let copia = self.carpeta.join(format!("anterior-{i}.{fin}"));
            fs::copy(fuente, &copia)?;
            // La copia de Windows pasa a ser la imagen de Orilla: no sirve como ruta para volver.
            l.push(json!({ "id": id, "ruta": if igual(ruta, &self.en_uso) { "" } else { ruta }, "copia": copia }));
        }
        fs::write(self.anotado(), json!({ "posicion": posicion, "monitores": l }).to_string())
    }

    fn poner(&self, cual: Cual) -> std::result::Result<(), String> {
        let (posicion, monitores) = self.windows.leer().map_err(|e| e.message())?;
        if !monitores.iter().any(|m| self.es_nuestro(&m.1)) {
            self.guardar(posicion, &monitores).map_err(|e| e.to_string())?;
        }
        let nueva = self.imagen(cual).map_err(|e| e.to_string())?;
        self.windows.poner(&nueva, None).and_then(|_| self.windows.posicion(RELLENAR)).map_err(|e| e.message())?;
        self.confirmar(|m| igual(&m.1, &nueva))
    }

    fn quitar(&self) -> std::result::Result<(), String> {
        let (_, monitores) = self.windows.leer().map_err(|e| e.message())?;
        // Solo donde sigue el de Orilla.
        let suyos: Vec<_> = monitores.iter().filter(|m| self.es_nuestro(&m.1)).collect();
        if !suyos.is_empty() {
            let antes: Value = fs::read_to_string(self.anotado()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(self.de_antes.clone());
            let de = |m: &Value| ["ruta", "copia"].iter().filter_map(|k| m[k].as_str()).map(PathBuf::from).find(|p| p.is_file());
            let guardados: Vec<&Value> = antes["monitores"].as_array().into_iter().flatten().collect();
            let hace = || -> Result<()> {
                match guardados.iter().find_map(|m| de(m)) {
                    None => self.windows.apagar()?, // tenía un color
                    Some(alguna) => {
                        for (id, _) in &suyos {
                            let suya = guardados.iter().find(|m| m["id"] == id.as_str()).and_then(|m| de(m));
                            self.windows.poner(suya.as_ref().unwrap_or(&alguna), Some(id))?;
                        }
                    }
                }
                self.windows.posicion(antes["posicion"].as_i64().unwrap_or(RELLENAR))
            };
            hace().map_err(|e| e.message())?;
            self.confirmar(|m| !self.es_nuestro(&m.1))?;
        }
        let _ = fs::remove_file(self.anotado());
        Ok(())
    }

    /// Al cambiar el tema o el aspecto cambia la imagen. false: la persona puso otro.
    fn actualizar(&self, cual: Cual) -> std::result::Result<bool, String> {
        let (_, monitores) = self.windows.leer().map_err(|e| e.message())?;
        let suyos: Vec<_> = monitores.iter().filter(|m| self.es_nuestro(&m.1)).collect();
        if suyos.is_empty() {
            return Ok(false);
        }
        let nueva = self.imagen(cual).map_err(|e| e.to_string())?;
        for (id, _) in suyos.iter().filter(|m| !igual(&m.1, &nueva)) {
            self.windows.poner(&nueva, Some(id)).map_err(|e| e.message())?;
        }
        Ok(true)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Que {
    Poner(Cual),
    Quitar,
    Actualizar(Cual),
}

/// Un cambio a la vez.
static COLA: Mutex<()> = Mutex::new(());

/// Si quedó puesto el de Orilla, o por qué no se pudo.
pub fn hacer(que: Que, de_antes: Value) -> std::result::Result<bool, String> {
    let en_uso = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(r"Microsoft\Windows\Themes\TranscodedWallpaper");
    let windows = Windows::nuevo().map_err(|e| e.message())?;
    let f = Fondo { windows: &windows, carpeta: aplicaciones::carpeta().join("fondos"), en_uso, de_antes };
    match que {
        Que::Poner(c) => f.poner(c).map(|_| true),
        Que::Quitar => f.quitar().map(|_| false),
        Que::Actualizar(c) => f.actualizar(c),
    }
}
/// Llega después una Novedad::FondoPuesto.
pub fn pedir(que: Que, de_antes: Value, buzon: &Buzon) {
    static PEDIDOS: AtomicU32 = AtomicU32::new(0);
    let numero = PEDIDOS.fetch_add(1, Ordering::AcqRel) + 1;
    let buzon = buzon.clone();
    aparte(move || {
        let _turno = COLA.lock();
        // Al probar varios aspectos seguidos, solo importa el último.
        if matches!(que, Que::Actualizar(_)) && PEDIDOS.load(Ordering::Acquire) != numero {
            return;
        }
        buzon.mandar(Novedad::FondoPuesto(que, hacer(que, de_antes)));
    });
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::cell::RefCell;

    struct DeMentira(RefCell<(i64, Vec<(String, String)>)>);
    impl Escritorio for DeMentira {
        fn leer(&self) -> Result<(i64, Vec<(String, String)>)> {
            Ok(self.0.borrow().clone())
        }
        fn poner(&self, i: &Path, m: Option<&str>) -> Result<()> {
            for x in self.0.borrow_mut().1.iter_mut().filter(|x| m.is_none_or(|m| m == x.0)) {
                x.1 = i.to_string_lossy().into();
            }
            Ok(())
        }
        fn apagar(&self) -> Result<()> {
            self.poner(Path::new(""), None)
        }
        fn posicion(&self, p: i64) -> Result<()> {
            self.0.borrow_mut().0 = p;
            Ok(())
        }
    }

    #[test]
    fn devuelve_el_de_cada_monitor() {
        let casa = std::env::temp_dir().join(format!("orilla-fondo-{}", crate::servicios::equipo::id_nuevo()));
        fs::create_dir_all(&casa).unwrap();
        let (a, b, uso) = (casa.join("a.png"), casa.join("b.jpg"), casa.join("uso"));
        for f in [&a, &b, &uso] {
            fs::write(f, f.to_string_lossy().as_bytes()).unwrap();
        }
        let ruta = |p: &Path| p.to_string_lossy().to_string();
        let w = DeMentira(RefCell::new((2, vec![("1".into(), ruta(&a)), ("2".into(), ruta(&b))])));
        let f = Fondo { windows: &w, carpeta: casa.join("fondos"), en_uso: uso, de_antes: Value::Null };
        let cual = |paisaje, oscuro| Cual { paisaje, oscuro };
        f.poner(cual(0, true)).unwrap();
        f.poner(cual(0, true)).unwrap(); // dos veces no pierde el de la persona
        assert!(w.0.borrow().0 == 4 && w.0.borrow().1.iter().all(|m| m.1.ends_with("orilla-noche.png")));
        assert_eq!(f.actualizar(cual(0, false)), Ok(true));
        assert!(w.0.borrow().1[1].1.ends_with("orilla-dia.png"));
        assert_eq!(f.actualizar(cual(3, true)), Ok(true)); // otro aspecto
        assert!(w.0.borrow().1.iter().all(|m| m.1.ends_with("orilla-marea-noche.png")));
        f.poner(cual(4, true)).unwrap(); // sigue sin perder el de la persona
        fs::remove_file(&b).unwrap(); // ya no está: vuelve la copia
        f.quitar().unwrap();
        assert_eq!(*w.0.borrow(), (2, vec![("1".into(), ruta(&a)), ("2".into(), ruta(&casa.join("fondos").join("anterior-1.jpg")))]));
        // Si la persona puso otro, no se toca.
        assert_eq!(f.actualizar(cual(0, true)), Ok(false));
        // Un color vuelve a ser un color.
        w.apagar().unwrap();
        f.poner(cual(1, false)).unwrap();
        f.quitar().unwrap();
        assert!(w.0.borrow().1.iter().all(|m| m.1.is_empty()));
        fs::remove_dir_all(casa).unwrap();
    }
}
