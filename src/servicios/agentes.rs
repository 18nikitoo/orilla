//! Echa a andar a los agentes: un Claude Code por encargo, en la carpeta del proyecto, sin
//! ventana. Orilla le escribe por su entrada y lee lo que cuenta por su salida; nada se
//! permite solo: cada permiso llega como una pregunta y espera a la persona.
use super::claude;
use super::novedades::{Buzon, Novedad, aparte};
use crate::modelos::agentes::{Agentes, Dicho, Suceso, entender, interrumpir, mensaje};
use crate::modelos::perfiles::{MAX_PROMPT, Perfil, Perfiles};
use crate::modelos::rutas::{Enlace, Indice, buscar};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::io::AsRawHandle;
use std::path::{Component, Path, PathBuf};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::GetDriveTypeW;
use windows::Win32::System::JobObjects::{AssignProcessToJobObject, CreateJobObjectW, TerminateJobObject};
use windows::core::HSTRING;

const DRIVE_FIXED: u32 = 3;
/// Cuánto se espera que pare por las buenas.
const PARA: Duration = Duration::from_millis(2500);
const INSTRUCCIONES: &str = "Haces un encargo en segundo plano: la persona no ve la conversación, solo los permisos que pides y tu mensaje final. Trabaja hasta terminarlo sin pedir confirmaciones innecesarias. Al final cuenta en una a tres frases, en el idioma del encargo y en texto plano sin Markdown, qué hiciste y qué falta o conviene revisar.";
/// Necesitan una conversación abierta: aquí no sirven.
const SIN_ESTAS: &str = "EnterPlanMode,ExitPlanMode,EnterWorktree,ExitWorktree,CronCreate,CronDelete,ScheduleWakeup";

/// El programa y todo lo que abrió: al detenerlo se cierra entero.
struct Grupo(HANDLE);
unsafe impl Send for Grupo {}
unsafe impl Sync for Grupo {}
impl Grupo {
    fn de(p: &impl AsRawHandle) -> Option<Grupo> {
        unsafe {
            let g = Grupo(CreateJobObjectW(None, None).ok()?);
            AssignProcessToJobObject(g.0, HANDLE(p.as_raw_handle())).ok().map(|_| g)
        }
    }
    fn cerrar(&self) {
        let _ = unsafe { TerminateJobObject(self.0, 1) };
    }
}
impl Drop for Grupo {
    /// Si terminó solo, lo que haya dejado abierto (una página, el editor) sigue abierto.
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

struct Vivo {
    vuelta: u32,
    /// Al soltarla se cierra su entrada y Claude Code termina.
    dice: Sender<String>,
    grupo: Arc<Grupo>,
}

#[derive(Default)]
pub struct Obreros {
    vivos: HashMap<u64, Vivo>,
    vueltas: u32,
}

/// Qué hay que hacer, y quién lo hace.
pub struct Encargo<'a> {
    pub ruta: &'a str,
    pub texto: &'a str,
    /// La conversación que sigue. Vacía: una nueva.
    pub sesion: &'a str,
    /// El agente de la persona, y dónde dejar su prompt para que Claude Code lo lea.
    pub perfil: Option<(&'a Perfil, &'a Path)>,
    /// Cómo trabaja con los demás. Vacío: va solo.
    pub equipo: &'a str,
}

fn orden(exe: &Path, e: &Encargo) -> std::io::Result<Command> {
    let mut c = claude::orden(exe);
    c.args(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"]);
    // Aunque la persona use otro modo en su terminal, aquí todo se pregunta.
    c.args(["--permission-prompt-tool", "stdio", "--permission-mode", "default"]);
    c.args(["--disallowedTools", SIN_ESTAS]);
    // Lo que delega o consulta se espera: al terminar su turno ya no hay quién reciba la respuesta.
    c.env("CLAUDE_CODE_DISABLE_BACKGROUND_TASKS", "1");
    match e.perfil {
        // Por archivo: un prompt largo no cabe en la línea de comandos.
        Some((p, carpeta)) => {
            let prompt = carpeta.join(format!("agente-{}.md", p.id));
            std::fs::write(&prompt, p.instrucciones(e.equipo))?;
            c.arg("--append-system-prompt-file").arg(prompt).args(["--effort", p.esfuerzo.clave()]);
            if p.busca {
                c.args(["--allowedTools", "WebSearch"]);
            }
        }
        None => { c.args(["--append-system-prompt", INSTRUCCIONES]); }
    }
    if !e.sesion.is_empty() {
        c.args(["--resume", e.sesion]);
    }
    #[cfg(any(test, feature = "pruebas"))]
    if let Ok(m) = std::env::var("ORILLA_MODELO") {
        c.args(["--model", &m]);
    }
    c.current_dir(e.ruta);
    Ok(c)
}

fn escribir(mut entrada: ChildStdin, lineas: std::sync::mpsc::Receiver<String>) {
    for l in lineas {
        if writeln!(entrada, "{l}").and_then(|_| entrada.flush()).is_err() {
            return;
        }
    }
}

impl Obreros {
    /// Err: por qué no partió.
    pub fn lanzar(&mut self, id: u64, e: &Encargo, buzon: &Buzon) -> Result<(), &'static str> {
        if !Path::new(e.ruta).is_dir() {
            return Err("Esa carpeta ya no existe.");
        }
        let exe = claude::ejecutable().ok_or("Claude Code no está instalado en este equipo.")?;
        let no = "Claude Code no partió. Inténtalo de nuevo.";
        let mut p = orden(&exe, e).map_err(|_| no)?.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| no)?;
        let (Some(entrada), Some(salida), Some(quejas)) = (p.stdin.take(), p.stdout.take(), p.stderr.take()) else { return Err(no) };
        let Some(grupo) = Grupo::de(&p).map(Arc::new) else {
            let _ = p.kill();
            return Err(no);
        };
        self.vueltas += 1;
        let vuelta = self.vueltas;
        let (dice, lineas) = channel();
        let _ = dice.send(mensaje(e.texto));
        aparte(move || escribir(entrada, lineas));
        let queja = Arc::new(Mutex::new(String::new()));
        let anota = queja.clone();
        aparte(move || {
            for l in BufReader::new(quejas.take(1 << 20)).lines().map_while(Result::ok).filter(|l| !l.trim().is_empty()) {
                if let Ok(mut q) = anota.lock() {
                    *q = l; // la última es la que dice qué pasó
                }
            }
        });
        let buzon = buzon.clone();
        aparte(move || {
            let mut lector = BufReader::new(salida);
            let mut linea = Vec::new();
            while { linea.clear(); lector.read_until(b'\n', &mut linea).is_ok_and(|n| n > 0) } {
                for s in entender(&String::from_utf8_lossy(&linea)) {
                    buzon.mandar(Novedad::Agente(id, vuelta, s));
                }
            }
            let _ = p.wait();
            let q = queja.lock().map(|q| q.clone()).unwrap_or_default();
            buzon.mandar(Novedad::Agente(id, vuelta, Suceso::Cerro(q)));
        });
        self.vivos.insert(id, Vivo { vuelta, dice, grupo });
        Ok(())
    }

    /// ¿Es de la vez que está corriendo ahora?
    pub fn es_actual(&self, id: u64, vuelta: u32) -> bool {
        self.vivos.get(&id).is_some_and(|v| v.vuelta == vuelta)
    }

    pub fn decir(&self, id: u64, linea: String) {
        if let Some(v) = self.vivos.get(&id) {
            let _ = v.dice.send(linea);
        }
    }

    /// Ya terminó su encargo: se le cierra la entrada y se va solo.
    pub fn soltar(&mut self, id: u64) {
        self.vivos.remove(&id);
    }

    /// Primero se le pide que pare, para que su conversación quede entera.
    pub fn detener(&mut self, id: u64) {
        let Some(v) = self.vivos.remove(&id) else { return };
        let _ = v.dice.send(interrumpir());
        aparte(move || {
            std::thread::sleep(PARA);
            v.grupo.cerrar();
        });
    }
}

impl Drop for Obreros {
    /// Sin Orilla nadie respondería sus permisos: no quedan trabajando a escondidas.
    fn drop(&mut self) {
        self.vivos.values().for_each(|v| v.grupo.cerrar());
    }
}

/// ¿Ese archivo queda dentro del proyecto? Lo oculto (.git, .claude, .env) no cuenta: eso
/// siempre se pregunta.
pub fn dentro(proyecto: &str, archivo: &str) -> bool {
    relativo(proyecto, archivo).is_some()
}
/// Dónde queda adentro del proyecto. None: afuera, u oculto.
pub fn relativo(proyecto: &str, archivo: &str) -> Option<PathBuf> {
    let base = Path::new(proyecto).canonicalize().ok()?;
    let ruta = Path::new(proyecto).join(archivo);
    if ruta.components().any(|c| c == Component::ParentDir) {
        return None;
    }
    // El archivo puede no existir todavía: se mira la carpeta que sí existe.
    let mut falta = PathBuf::new();
    let mut van = ruta.as_path();
    let real = loop {
        if let Ok(r) = van.canonicalize() {
            break r.join(&falta);
        }
        let (Some(nombre), Some(padre)) = (van.file_name(), van.parent()) else { return None };
        falta = if falta.as_os_str().is_empty() { nombre.into() } else { Path::new(nombre).join(&falta) };
        van = padre;
    };
    // Los dos puntos abren otra cosa que el archivo que se ve.
    let r = real.strip_prefix(&base).ok()?;
    (r.components().next().is_some() && r.components().all(|c| { let n = c.as_os_str().to_string_lossy(); !n.starts_with('.') && !n.contains(':') })).then(|| r.into())
}

/// Lo que se puede abrir de cada mensaje. ruta: donde trabaja quien los escribió.
pub fn enlaces(ruta: &str, mensajes: &[Dicho]) -> Vec<Vec<Enlace>> {
    let base = Path::new(ruta);
    let mut i = Indice::nuevo(base);
    indexar(&mut i, base, Path::new(""), &mut 1500, 4);
    // Mirar una unidad de red que no responde dejaría todo esperando.
    let existe = |r: &Path| r.to_str().and_then(|t| t.get(..3)).is_some_and(|u| unsafe { GetDriveTypeW(&HSTRING::from(u)) } == DRIVE_FIXED) && r.exists();
    mensajes.iter().map(|d| buscar(&d.texto, &i, &existe)).collect()
}
fn indexar(i: &mut Indice, base: &Path, en: &Path, quedan: &mut usize, hondo: usize) {
    let mut carpetas = vec![];
    for e in std::fs::read_dir(base.join(en)).into_iter().flatten().flatten() {
        let nombre = e.file_name();
        if nombre.to_string_lossy().starts_with('.') || matches!(nombre.to_str(), Some("node_modules" | "target" | "dist" | "build")) {
            continue;
        }
        if *quedan == 0 {
            return;
        }
        *quedan -= 1;
        // Un acceso a otra carpeta no se sigue: puede dar vueltas.
        let Ok(tipo) = e.file_type() else { continue };
        let ruta = en.join(nombre);
        i.agregar(&ruta, tipo.is_dir());
        if tipo.is_dir() && hondo > 1 {
            carpetas.push(ruta);
        }
    }
    carpetas.iter().for_each(|c| indexar(i, base, c, quedan, hondo - 1));
}

// --- Lo que se guarda ---

fn archivo(carpeta: &Path) -> PathBuf {
    carpeta.join("agentes.json")
}
pub fn leer(carpeta: &Path, t: i64) -> Agentes {
    let v = std::fs::read_to_string(archivo(carpeta)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    Agentes::leer(&v, t)
}
pub fn guardar(carpeta: &Path, a: &Agentes) {
    let (final_, nuevo) = (archivo(carpeta), carpeta.join("agentes.json.nuevo"));
    let _ = std::fs::create_dir_all(carpeta);
    if std::fs::write(&nuevo, a.guardar().to_string()).is_ok() {
        let _ = std::fs::rename(nuevo, final_);
    }
}

// --- Los agentes de la persona ---

fn archivo_perfiles(carpeta: &Path) -> PathBuf {
    carpeta.join("mis-agentes.json")
}
pub fn leer_perfiles(carpeta: &Path) -> Perfiles {
    let ruta = archivo_perfiles(carpeta);
    let Ok(t) = std::fs::read_to_string(&ruta) else { return Perfiles::default() };
    match serde_json::from_str(&t) {
        Ok(v) => Perfiles::leer(&v),
        // Sus prompts pueden rescatarse a mano: no se pisan.
        Err(_) => {
            let _ = std::fs::copy(&ruta, carpeta.join("mis-agentes-respaldo.json"));
            Perfiles::default()
        }
    }
}
pub fn guardar_perfiles(carpeta: &Path, p: &Perfiles) -> bool {
    let nuevo = carpeta.join("mis-agentes.json.nuevo");
    let _ = std::fs::create_dir_all(carpeta);
    std::fs::write(&nuevo, format!("{:#}", p.guardar())).and_then(|_| std::fs::rename(nuevo, archivo_perfiles(carpeta))).is_ok()
}
pub fn olvidar_prompt(carpeta: &Path, perfil: u64) {
    let _ = std::fs::remove_file(carpeta.join(format!("agente-{perfil}.md")));
}

/// ~\Orilla\<su nombre>: ahí guarda lo suyo quien no trabaja en un proyecto.
pub fn carpeta_propia(p: &Perfil) -> Result<String, &'static str> {
    let no = "No se pudo crear su carpeta.";
    let c = PathBuf::from(std::env::var_os("USERPROFILE").ok_or(no)?).join("Orilla").join(p.carpeta());
    std::fs::create_dir_all(&c).map_err(|_| no)?;
    Ok(c.to_string_lossy().into_owned())
}

/// Un archivo de texto, como lo haya guardado el programa que lo escribió.
fn en_texto(b: &[u8]) -> Option<String> {
    let t = match b {
        [0xEF, 0xBB, 0xBF, r @ ..] => String::from_utf8_lossy(r).into_owned(),
        [0xFF, 0xFE, r @ ..] => String::from_utf16_lossy(&r.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>()),
        _ if b.contains(&0) => return None, // no es texto
        // Lo antiguo de Windows: cada byte es una letra.
        _ => std::str::from_utf8(b).map(String::from).unwrap_or_else(|_| b.iter().map(|c| *c as char).collect()),
    };
    Some(t).filter(|t| !t.trim().is_empty())
}

/// Pide un archivo con la ventana de Windows. La respuesta llega como Novedad::Prompt.
pub fn elegir_prompt(buzon: &Buzon) {
    let buzon = buzon.clone();
    // Esa ventana carga lo que otros programas le agregan: necesita un hilo completo.
    std::thread::spawn(move || {
        let ruta = unsafe { ventana_archivo() };
        buzon.mandar(Novedad::Prompt(ruta.map(|r| {
            let mut b = Vec::new();
            std::fs::File::open(r).and_then(|f| f.take(1 << 20).read_to_end(&mut b)).map_err(|_| "No se pudo leer ese archivo.")?;
            let t = en_texto(&b).ok_or("Ese archivo no es de texto. Sirve un .md o un .txt.")?;
            if t.chars().count() > MAX_PROMPT { Err("Ese archivo es demasiado largo para un prompt.") } else { Ok(t) }
        })));
    });
}
unsafe fn ventana_archivo() -> Option<PathBuf> {
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize};
    use windows::Win32::UI::Shell::{Common::COMDLG_FILTERSPEC, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH};
    use windows::core::w;
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().ok()?;
        let elegir = || -> windows::core::Result<PathBuf> {
            let v: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            v.SetTitle(w!("Elige el prompt del agente"))?;
            v.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: w!("Texto"), pszSpec: w!("*.md;*.txt;*.markdown") }, COMDLG_FILTERSPEC { pszName: w!("Todos los archivos"), pszSpec: w!("*.*") }])?;
            v.SetOptions(v.GetOptions()? | FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST)?;
            v.Show(None)?;
            let ruta = v.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let r = ruta.to_string().map(PathBuf::from);
            CoTaskMemFree(Some(ruta.0 as _));
            Ok(r?)
        };
        let r = elegir().ok();
        CoUninitialize();
        r
    }
}

/// Abre lo que pide en el Bloc de notas, entero. true si se abrió.
pub fn mostrar_completo(carpeta: &Path, pedido: u64, texto: &str) -> bool {
    let ruta = para_leer(carpeta, pedido);
    std::fs::write(&ruta, texto).is_ok() && Command::new("notepad.exe").arg(&ruta).spawn().is_ok()
}
fn para_leer(carpeta: &Path, pedido: u64) -> PathBuf {
    carpeta.join(format!("permiso-{}.txt", pedido & 0xFFFF_FFFF))
}
pub fn olvidar_completo(carpeta: &Path, pedido: u64) {
    let _ = std::fs::remove_file(para_leer(carpeta, pedido));
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn sabe_que_queda_dentro_del_proyecto() {
        let casa = std::env::temp_dir().join(format!("orilla-dentro-{}", std::process::id()));
        let p = casa.join("web");
        std::fs::create_dir_all(p.join("src")).unwrap();
        std::fs::create_dir_all(casa.join("web2")).unwrap();
        let base = p.to_string_lossy().into_owned();
        let en = |r: &str| p.join(r).to_string_lossy().into_owned();
        for si in [en("a.js"), en("src/nuevo/b.js"), "src/a.js".into(), en("a.js").to_uppercase()] {
            assert!(dentro(&base, &si), "{si}");
        }
        for no in [en("../web2/a.js"), casa.join("web2/a.js").to_string_lossy().into(), en(".env"), en(".git/hooks/x"), en("src/.claude/a"), en("a.js:otro"), base.clone(), r"C:\Windows\x".into()] {
            assert!(!dentro(&base, &no), "{no}");
        }
        std::fs::remove_dir_all(casa).unwrap();
    }

    #[test]
    fn se_guarda_y_vuelve() {
        let c = std::env::temp_dir().join(format!("orilla-agentes-{}", std::process::id()));
        let mut a = Agentes::default();
        a.nuevo("Web", r"C:\web", "Hazlo", 5);
        guardar(&c, &a);
        assert_eq!(leer(&c, 9).todos[0].encargo, "Hazlo");
        std::fs::write(archivo(&c), "basura").unwrap();
        assert!(leer(&c, 9).todos.is_empty());
        std::fs::remove_dir_all(c).unwrap();
    }

    /// Atiende a un encargo hasta que termina o hasta que `para` lo dice. Permite los cambios
    /// dentro del proyecto y los ping; lo demás, no.
    fn atender(a: &mut Agentes, o: &mut Obreros, id: u64, ruta: &str, recibe: &std::sync::mpsc::Receiver<Novedad>, para: &dyn Fn(&Agentes) -> bool) {
        use crate::modelos::agentes::{Nuevo, archivo_que_cambia};
        while let Ok(Novedad::Agente(i, v, s)) = recibe.recv_timeout(Duration::from_secs(60)) {
            if !o.es_actual(i, v) {
                continue;
            }
            match a.suceso(i, s, 0) {
                Nuevo::Pide(p) => {
                    let q = a.peticion(p).unwrap().1;
                    println!("  pide {} {}", q.herramienta, q.solicitud.contenido.replace('\n', " | "));
                    let si = q.solicitud.contenido.contains("ping") || q.es_cambio() && dentro(ruta, archivo_que_cambia(&q.herramienta, &q.datos).unwrap());
                    let (_, l) = a.contestar(p, if si { crate::modelos::charlas::PERMITE } else { "{}" }).unwrap();
                    o.decir(i, l);
                }
                Nuevo::Termino => return println!("  {:?}: {}", a.de(id).unwrap().estado, a.de(id).unwrap().resumen),
                _ => {}
            }
            if para(a) {
                return;
            }
        }
        panic!("no contestó");
    }

    /// Con el Claude Code de este equipo: gasta un poco del plan.
    /// ORILLA_PROYECTO=<carpeta de prueba> ORILLA_MODELO=haiku
    #[test]
    #[ignore]
    fn un_encargo_de_verdad() {
        use crate::modelos::agentes::Estado;
        let ruta = std::env::var("ORILLA_PROYECTO").expect("ORILLA_PROYECTO");
        let (buzon, recibe) = Buzon::nuevo(crate::ventanas::control::Control::nuevo(Default::default()));
        let (mut a, mut o) = (Agentes::default(), Obreros::default());
        let encargo = "Lee LEEME.md, crea el archivo saludo.txt con la palabra burbuja y después ejecuta el comando: mkdir salida";
        let id = a.nuevo("Prueba", &ruta, encargo, 0);
        o.lanzar(id, &Encargo { ruta: &ruta, texto: encargo, sesion: "", perfil: None, equipo: "" }, &buzon).unwrap();
        atender(&mut a, &mut o, id, &ruta, &recibe, &|_| false);
        let x = a.de(id).unwrap().clone();
        println!("  {:?}", x.pasos.iter().map(|p| p.texto()).collect::<Vec<_>>());
        assert!(x.estado == Estado::Listo && !x.sesion.is_empty() && x.pasos.iter().any(|p| p.negado));
        assert!(std::fs::read_to_string(Path::new(&ruta).join("saludo.txt")).unwrap().contains("burbuja") && !Path::new(&ruta).join("salida").exists());
        o.soltar(id);
        // Seguir en la misma conversación.
        let mas = "¿Qué palabra escribiste en saludo.txt? Responde solo esa palabra, sin leer nada.";
        o.lanzar(id, &Encargo { ruta: &ruta, texto: mas, sesion: &x.sesion, perfil: None, equipo: "" }, &buzon).unwrap();
        a.seguir(id, mas, 0);
        atender(&mut a, &mut o, id, &ruta, &recibe, &|_| false);
        assert!(a.de(id).unwrap().resumen.to_lowercase().contains("burbuja"));
        o.soltar(id);
    }

    /// Un agente propio se presenta, pregunta y sigue la conversación siendo él. Además,
    /// ORILLA_PROMPT=<archivo con un prompt que diga su nombre>
    #[test]
    #[ignore]
    fn un_agente_propio_de_verdad() {
        use crate::modelos::perfiles::{EMPIEZA, Esfuerzo, nombre_en};
        let (ruta, prompt) = (std::env::var("ORILLA_PROYECTO").expect("ORILLA_PROYECTO"), std::env::var("ORILLA_PROMPT").expect("ORILLA_PROMPT"));
        let prompt = std::fs::read_to_string(prompt).unwrap();
        let p = Perfil { id: 1, nombre: nombre_en(&prompt).unwrap(), prompt, esfuerzo: Esfuerzo::Bajo, busca: true, ruta: ruta.clone(), ..Default::default() };
        let casa = std::env::temp_dir();
        let (buzon, recibe) = Buzon::nuevo(crate::ventanas::control::Control::nuevo(Default::default()));
        let (mut a, mut o) = (Agentes::default(), Obreros::default());
        let id = a.nuevo(&p.nombre, &ruta, EMPIEZA, 0);
        for (i, texto) in [EMPIEZA, "La revista se llama Cucharón. Antes de seguir: ¿cómo te llamas tú y cómo se llama mi revista? Responde solo eso, en una línea."].into_iter().enumerate() {
            let sesion = a.de(id).unwrap().sesion.clone();
            o.lanzar(id, &Encargo { ruta: &ruta, texto, sesion: &sesion, perfil: Some((&p, &casa)), equipo: "" }, &buzon).unwrap();
            if i > 0 { a.seguir(id, texto, 0); }
            atender(&mut a, &mut o, id, &ruta, &recibe, &|_| false);
            o.soltar(id);
        }
        olvidar_prompt(&casa, 1);
        let x = a.de(id).unwrap();
        assert!(x.dichos.len() == 4 && x.resumen.contains(&p.nombre) && x.resumen.contains("Cucharón"));
    }

    /// Un agente que ya conversaba entra a un equipo: sigue la misma conversación, consulta a su
    /// compañero y le deja un trabajo. ORILLA_PROYECTO=<carpeta vacía> ORILLA_MODELO=haiku
    #[test]
    #[ignore]
    fn un_equipo_de_verdad() {
        use crate::modelos::agentes::Hace;
        use crate::modelos::companeros::presentacion;
        use crate::servicios::companeros::{pedidos, preparar};
        let ruta = std::env::var("ORILLA_PROYECTO").expect("ORILLA_PROYECTO");
        let base = Path::new(&ruta);
        std::fs::create_dir_all(base.join("Documentos")).unwrap();
        std::fs::write(base.join("Documentos/P001_Pan.md"), "# P001 Pan de campo\nFuente: recetas.example\n").unwrap();
        let q = |id, nombre: &str, prompt: &str| Perfil { id, nombre: nombre.into(), prompt: prompt.into(), esfuerzo: crate::modelos::perfiles::Esfuerzo::Bajo, ..Default::default() };
        let (l, w) = (q(1, "Caza Temas", "Eres Caza Temas: buscas recetas para una revista."), q(2, "Revisor", "Eres Revisor: pruebas las recetas y guardas lo que encuentras."));
        let equipo = [&l, &w];
        let presenta = presentacion(&l, &equipo);
        let casa = std::env::temp_dir();
        let (buzon, recibe) = Buzon::nuevo(crate::ventanas::control::Control::nuevo(Default::default()));
        let (mut a, mut o) = (Agentes::default(), Obreros::default());
        let textos = [
            "La editora prefiere que lo llamen los martes. Recuérdalo y responde solo: listo.",
            "Consúltale a tu compañero cuántos minutos tarda en calentar el horno de P001 y dime el número y en qué archivo está. ¿Qué día prefiere la editora que lo llamen? Escribe también la ruta completa de la carpeta de fichas.",
            "Déjale a tu compañero el pedido de revisar la lista de ingredientes de P001. No lo consultes: es un trabajo para después.",
        ];
        let id = a.nuevo(&l.nombre, &ruta, textos[0], 0);
        for (i, texto) in textos.into_iter().enumerate() {
            if i == 1 {
                preparar(base, &equipo).unwrap();
                std::fs::write(base.join("11_REVISOR/P001.md"), "Horno de P001 medido el 2026-12-20: tarda 7,4 minutos en calentar.\n").unwrap();
            }
            let sesion = a.de(id).unwrap().sesion.clone();
            o.lanzar(id, &Encargo { ruta: &ruta, texto, sesion: &sesion, perfil: Some((&l, &casa)), equipo: if i > 0 { &presenta } else { "" } }, &buzon).unwrap();
            if i > 0 { a.seguir(id, texto, 0); }
            atender(&mut a, &mut o, id, &ruta, &recibe, &|_| false);
            let x = a.de(id).unwrap();
            println!("--- {}\n{:?}\n{}", i + 1, x.pasos.iter().map(|p| p.texto()).collect::<Vec<_>>(), x.resumen);
            if i == 1 {
                assert!(x.pasos.iter().any(|p| p.hace == Hace::Consulta && p.que.iter().any(|q| q == "revisor")) && x.resumen.contains("7,4") && x.resumen.to_lowercase().contains("martes"));
                assert!(enlaces(&ruta, &x.dichos)[3].iter().any(|e| e.destino == crate::modelos::rutas::Destino::Lugar(base.join("Documentos"))), "sin enlace a la carpeta");
            }
            o.soltar(id);
        }
        olvidar_prompt(&casa, 1);
        assert_eq!(pedidos(base, "revisor"), 1);
    }

    /// Detenerlo cierra también lo que abrió. Las mismas variables.
    #[test]
    #[ignore]
    fn detener_de_verdad() {
        let ruta = std::env::var("ORILLA_PROYECTO").expect("ORILLA_PROYECTO");
        let (buzon, recibe) = Buzon::nuevo(crate::ventanas::control::Control::nuevo(Default::default()));
        let (mut a, mut o) = (Agentes::default(), Obreros::default());
        let encargo = "Ejecuta exactamente este comando y espera a que termine: ping -n 40 127.0.0.1";
        let id = a.nuevo("Prueba", &ruta, encargo, 0);
        let pings = || String::from_utf8_lossy(&Command::new("tasklist").args(["/fi", "imagename eq PING.EXE", "/nh"]).output().unwrap().stdout).matches("PING.EXE").count();
        let antes = pings();
        o.lanzar(id, &Encargo { ruta: &ruta, texto: encargo, sesion: "", perfil: None, equipo: "" }, &buzon).unwrap();
        // Primero llega el paso y después el permiso: se espera el ping entre uno y otro.
        for _ in 0..3 {
            atender(&mut a, &mut o, id, &ruta, &recibe, &|a| a.de(id).is_some_and(|x| x.pide.is_empty() && x.pasos.iter().any(|p| !p.listo())));
            for _ in 0..12 {
                std::thread::sleep(Duration::from_millis(500));
                if pings() > antes { break; }
            }
            if pings() > antes { break; }
        }
        assert!(pings() > antes, "no alcanzó a partir");
        o.detener(id);
        std::thread::sleep(PARA + Duration::from_millis(1500));
        assert_eq!(pings(), antes);
    }

    #[test]
    fn todo_se_pregunta() {
        let args = |e: &Encargo| orden(Path::new("claude.exe"), e).unwrap().get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>();
        let l = args(&Encargo { ruta: r"C:\", texto: "x", sesion: "s1", perfil: None, equipo: "" });
        let tras = |k: &str| l[l.iter().position(|a| a == k).unwrap() + 1].clone();
        assert_eq!((tras("--permission-mode").as_str(), tras("--permission-prompt-tool").as_str(), tras("--resume").as_str()), ("default", "stdio", "s1"));
        assert!(!l.iter().any(|a| a.contains("skip-permissions") || a == "--effort" || a == "--allowedTools"));
        // Con un agente propio, igual: solo cambian su prompt, su esfuerzo y si busca solo.
        let casa = std::env::temp_dir().join(format!("orilla-prompt-{}", std::process::id()));
        std::fs::create_dir_all(&casa).unwrap();
        let mut p = Perfil { id: 4, nombre: "Ana".into(), prompt: "x".repeat(50_000), esfuerzo: crate::modelos::perfiles::Esfuerzo::Alto, ..Default::default() };
        let l = args(&Encargo { ruta: r"C:\", texto: "x", sesion: "", perfil: Some((&p, &casa)), equipo: "" });
        let tras = |k: &str| l[l.iter().position(|a| a == k).unwrap() + 1].clone();
        assert_eq!((tras("--permission-mode").as_str(), tras("--effort").as_str()), ("default", "high"));
        assert!(std::fs::read_to_string(tras("--append-system-prompt-file")).unwrap().starts_with("Te llamas Ana.") && l.iter().map(String::len).sum::<usize>() < 2000);
        assert!(!l.iter().any(|a| a == "--allowedTools" || a == "--resume"));
        p.busca = true;
        let l = args(&Encargo { ruta: r"C:\", texto: "x", sesion: "", perfil: Some((&p, &casa)), equipo: "" });
        assert_eq!(l[l.iter().position(|a| a == "--allowedTools").unwrap() + 1], "WebSearch");
        olvidar_prompt(&casa, 4);
        assert_eq!(std::fs::read_dir(&casa).unwrap().count(), 0);
        std::fs::remove_dir_all(casa).unwrap();
    }

    #[test]
    fn lee_prompts_de_cualquier_programa() {
        assert_eq!(en_texto("\u{feff}Tú".as_bytes()).as_deref(), Some("Tú"));
        assert_eq!(en_texto(&[0xFF, 0xFE, b'T', 0, 0xFA, 0]).as_deref(), Some("Tú"));
        assert_eq!(en_texto(&[b'T', 0xFA]).as_deref(), Some("Tú"));
        assert_eq!((en_texto(b"PK\x03\x04\0\0"), en_texto(b"  \n")), (None, None));
    }

    #[test]
    fn un_archivo_danado_no_se_pierde() {
        let casa = std::env::temp_dir().join(format!("orilla-perfiles-{}", std::process::id()));
        std::fs::create_dir_all(&casa).unwrap();
        let mut l = Perfiles::default();
        l.poner(Perfil { nombre: "Ana".into(), prompt: "x".into(), ..Default::default() }).unwrap();
        assert!(guardar_perfiles(&casa, &l) && leer_perfiles(&casa) == l);
        std::fs::write(archivo_perfiles(&casa), "{ a medias").unwrap();
        assert!(leer_perfiles(&casa).todos.is_empty());
        assert_eq!(std::fs::read_to_string(casa.join("mis-agentes-respaldo.json")).unwrap(), "{ a medias");
        std::fs::remove_dir_all(casa).unwrap();
    }
}
