//! --fotos <imagen BGRA> <ancho> <alto> <escala> <carpeta>: dibuja cada estado con esa
//! imagen detrás. Sirve para comparar punto por punto con la versión anterior.
use crate::modelos::config::Color;
use crate::modelos::catalogo::{EnInicio, Ficha, MODELOS};
use crate::modelos::curva::Paso;
use crate::modelos::dock::{Ventana, armar};
use crate::modelos::limite::{Limite, Uso};
use crate::modelos::medidas::Lado;
use crate::modelos::plano::ZONA_ALTO;
use crate::servicios::ajustes::Ajustes;
use crate::servicios::aplicaciones::icono;
use crate::servicios::equipo::Energia;
use crate::servicios::pantalla::Imagen;
use crate::ventanas::barra::Barra;
use crate::ventanas::barra_toques::Flotante;
use crate::ventanas::pieza::{Monitor, foto};
use crate::vistas::barra::Hora;
use crate::vistas::borde::{Aspecto, Tipo};
use crate::vistas::lienzo::Dibujante;
use windows::Win32::Foundation::RECT;
use windows::core::Result;

/// Con el aspecto que diga ORILLA_ASPECTO, o el de siempre.
fn de_prueba() -> Ajustes {
    let mut a = Ajustes::nuevos();
    let cual = std::env::var("ORILLA_ASPECTO").unwrap_or_default();
    a.config.paisaje = crate::modelos::paisaje::PAISAJES.iter().position(|p| p.clave == cual).unwrap_or(0);
    a
}

/// Lo que diga ORILLA_<clave>, o el ejemplo de siempre: así el video cuenta su propia historia.
fn guion(clave: &str, normal: &str) -> String {
    std::env::var(format!("ORILLA_{clave}")).unwrap_or_else(|_| normal.into())
}

/// ORILLA_ESTADO=uno,otro deja solo esos estados. Sin la variable salen todos.
fn toca(estado: &str) -> bool {
    std::env::var("ORILLA_ESTADO").map_or(true, |v| v.split(',').any(|e| e == estado))
}

/// La pantalla de las fotos: 1920 x 1080, o la de ORILLA_ZONA=ancho,alto.
fn zona() -> RECT {
    let v: Vec<i32> = guion("ZONA", "1920,1080").split(',').map(|n| n.parse().unwrap()).collect();
    RECT { left: 0, top: 0, right: v[0], bottom: v[1] }
}

/// --fotos-barra <imagen BGRA> <ancho> <alto> <escala> <carpeta>: la barra con apps de
/// ejemplo, en cada estado.
pub fn barra() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(2).collect();
    let datos = std::fs::read(&a[0]).expect("imagen");
    let (ancho, alto, escala): (usize, usize, f32) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a[3].parse().unwrap());
    let d = Dibujante::nuevo()?;
    let mut ajustes = de_prueba();
    ajustes.config.acento = None;
    let monitor = Monitor { zona: zona(), trabajo: RECT::default(), escala };
    for estado in ["barra", "menu", "app", "limite", "energia", "confirmar", "buscar", "muchas", "agentes", "agentes1", "agentesmuchas"] {
        if !toca(estado) {
            continue;
        }
        for oscuro in [true, false] {
            for con_vidrio in [true, false] {
                ajustes.oscuro = oscuro;
                let zona = if matches!(estado, "menu" | "energia" | "confirmar" | "buscar") { alto } else { (ZONA_ALTO * escala) as usize };
                let img = con_vidrio.then(|| (Imagen::achicada(&datos[(alto - zona) * ancho * 4..], ancho, zona, ancho * 4), ancho as f32 / escala, zona as f32 / escala));
                let mut b = ejemplo(&d, match estado { "muchas" | "agentesmuchas" => 9, "barra" => 0, _ => 2 });
                match estado {
                    "menu" | "energia" | "confirmar" | "buscar" => {
                        b.abrir_menu(estado == "buscar");
                        b.abre_menu = Paso::quieto(1.0);
                        for c in if estado == "buscar" { "co" } else { "" }.chars() {
                            b.escribe(c, || None);
                        }
                        if estado == "energia" { b.abrir_flotante(Flotante::Energia) }
                        if estado == "confirmar" { b.abrir_flotante(Flotante::Confirmar(Energia::Apagar)) }
                    }
                    "app" => {
                        b.foto(&d, &ajustes, &monitor, None);
                        let c = b.plano.as_ref().unwrap().apps[1];
                        b.derecho(c.x + 9.0, c.y + 9.0);
                    }
                    "limite" => b.abrir_flotante(Flotante::Limite),
                    "agentes" | "agentesmuchas" => b.poner_agentes((2, 1)),
                    "agentes1" => b.poner_agentes((0, 1)),
                    _ => {}
                }
                std::thread::sleep(std::time::Duration::from_millis(260)); // lo que flota termina de entrar
                let (w, p) = b.foto(&d, &ajustes, &monitor, img);
                let nombre = format!("{estado}-{}-{}-{w}.raw", if oscuro { "oscuro" } else { "claro" }, if con_vidrio { "vidrio" } else { "liso" });
                std::fs::write(std::path::Path::new(&a[4]).join(nombre), p.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).expect("carpeta");
            }
        }
    }
    Ok(())
}

fn ejemplo(d: &Dibujante, sueltas: isize) -> Barra {
    let mut b = Barra::nueva(Default::default());
    let v = |id: isize, exe: String| Ventana { id, titulo: format!("Ventana número {id}"), programa: format!("Programa {id}"), exe, minimizada: id == 2, ..Default::default() };
    let mut ventanas = vec![v(1, "chrome.exe".into()), v(2, "chrome.exe".into()), v(3, "code.exe".into())];
    ventanas.extend((0..sueltas).map(|i| v(10 + i, format!("p{i}.exe"))));
    b.poner_apps(armar(MODELOS.iter().map(Ficha::de_modelo).collect(), ventanas, &[], &[]));
    b.todas = ["Bloc de notas", "Calculadora", "Cámara", "Configuración", "Correo", "Excel", "Paint", "Recortes", "Reloj", "Word", "Zoom"]
        .map(|n| EnInicio { nombre: n.into(), app_id: format!("{n}!A") }).to_vec();
    b.poner_hora(Hora { hora: guion("HORA", "09:41"), fecha: guion("FECHA", "Dom 27 Dic"), bateria: Some((82, true)) });
    b.poner_pantalla(false, false, true);
    let ahora = crate::servicios::equipo::ahora();
    let uso = |usado, falta| Some(Uso { usado, renueva: Some(ahora + falta), se_acaba: None });
    b.poner_limite(Some(Limite { sesion: uso(42, 130), semana: uso(86, 3000), leido: ahora }));
    for m in &MODELOS {
        b.poner_icono(d, m.id.into(), icono(&Ficha::de_modelo(m)));
    }
    std::thread::sleep(std::time::Duration::from_millis(330)); // el límite se hace lugar
    b
}

pub fn sacar() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(2).collect();
    let datos = std::fs::read(&a[0]).expect("imagen");
    let (ancho, alto, escala): (usize, usize, f32) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a[3].parse().unwrap());
    let img = Imagen::achicada(&datos, ancho, alto, ancho * 4);
    let d = Dibujante::nuevo()?;
    let mut ajustes = de_prueba();
    let niveles: Vec<(i32, bool)> = guion("NIVELES", "64").split(',').map(|n| (n.parse().unwrap(), false)).collect();
    for (lado, tipo) in [(Lado::Izquierda, Tipo::Volumen), (Lado::Derecha, Tipo::Brillo)] {
        for oscuro in [true, false] {
            for con_vidrio in [true, false] {
                for (valor, silencio) in niveles.clone().into_iter().chain([(30, tipo == Tipo::Volumen)]) {
                    ajustes.oscuro = oscuro;
                    let aspecto = Aspecto { lado, tipo, nivel: valor as f32, valor, silencio, sobre_boton: false, oscuro, con_vidrio, acento: ajustes.acento() };
                    let (w, p) = foto(&d, con_vidrio.then_some(&img), &ajustes, aspecto, escala)?;
                    let nombre = format!("{tipo:?}-{}-{}-{valor}-{w}.raw", if oscuro { "oscuro" } else { "claro" }, if con_vidrio { "vidrio" } else { "liso" }).to_lowercase();
                    let bytes: Vec<u8> = p.iter().flat_map(|v| v.to_le_bytes()).collect();
                    std::fs::write(std::path::Path::new(&a[4]).join(nombre), bytes).expect("carpeta");
                }
            }
        }
    }
    Ok(())
}

/// --fotos-isla <imagen BGRA> <ancho> <alto> <escala> <carpeta> <carátula>: el menú de
/// arriba con datos de ejemplo, en cada página y con cada franja.
pub fn isla() -> Result<()> {
    use crate::modelos::isla::{Lista, Pagina};
    use crate::ventanas::isla::{ANOTAR, Isla, RECORDATORIO, SOLICITUD, TOAST};
    use crate::vistas::isla::Extra;
    let a: Vec<String> = std::env::args().skip(2).collect();
    let datos = std::fs::read(&a[0]).expect("imagen");
    let (ancho, alto, escala): (usize, usize, f32) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a[3].parse().unwrap());
    let caratula = crate::servicios::imagenes::de_archivo(&std::fs::read(&a[5]).expect("carátula"), 184).expect("carátula");
    let d = Dibujante::nuevo()?;
    let mut ajustes = de_prueba();
    ajustes.config.acento = None;
    let monitor = Monitor { zona: zona(), trabajo: RECT::default(), escala };
    let nombres = ["mini", "suena", "trabajando", "toast", "anotar", "recordar", "controles", "reinicio", "fondo", "nada", "corre", "musica", "volumen", "salidas", "calendario", "proyectos", "claude", "vacio", "chats", "respuesta", "copiado", "permiso", "pregunta", "version", "baja", "agente", "agentelargo"];
    for nombre in nombres.into_iter().filter(|n| toca(n)) {
        let (pagina, franja) = match nombre {
            "mini" | "suena" | "trabajando" => (None, None),
            "toast" => (None, Some(TOAST)),
            "anotar" => (None, Some(ANOTAR)),
            "recordar" | "version" | "baja" => (None, Some(RECORDATORIO)),
            "permiso" | "pregunta" | "agente" | "agentelargo" => (None, Some(SOLICITUD)),
            "controles" | "reinicio" => (Some(Pagina::Controles), None),
            "fondo" => (Some(Pagina::Fondo), None),
            "nada" | "musica" | "volumen" | "salidas" => (Some(Pagina::Musica), None),
            "corre" | "calendario" => (Some(Pagina::Calendario), None),
            "proyectos" => (Some(Pagina::Proyectos), None),
            _ => (Some(Pagina::Claude), None),
        };
        for oscuro in [true, false] {
            for con_vidrio in [true, false] {
                ajustes.oscuro = oscuro;
                let (zw, zh) = if pagina.is_some() || franja.is_some() { (ancho, alto) } else { (450, 72) };
                let img = con_vidrio.then(|| (Imagen::achicada(&datos[(ancho - zw) / 2 * 4..], zw, zh, ancho * 4), zw as f32 / escala, zh as f32 / escala));
                let mut i = Isla::nueva(Default::default());
                ejemplo_isla(&mut i.datos, nombre);
                if matches!(nombre, "suena" | "musica" | "volumen" | "salidas") {
                    i.datos.caratula = d.foto(&caratula);
                    i.datos.tonos = crate::servicios::musica::tonos(&caratula);
                }
                i.datos.con_musica = nombre == "suena";
                i.datos.trabaja = nombre == "trabajando";
                i.datos.rapido = nombre == "copiado";
                i.datos.reinicio = nombre == "reinicio";
                i.datos.extra = match nombre { "volumen" => Extra::Volumen, "salidas" => Extra::Salidas, _ => Extra::Nada };
                i.datos.bajan.remove(&Lista::Chats);
                i.visible = true;
                i.abierta = pagina.is_some();
                i.datos.pagina = pagina.unwrap_or(Pagina::Claude);
                if let Some(f) = franja {
                    i.franja[f] = true;
                }
                let (w, p) = i.foto(&d, &ajustes, &monitor, img);
                let nombre = format!("{nombre}-{}-{}-{w}.raw", if oscuro { "oscuro" } else { "claro" }, if con_vidrio { "vidrio" } else { "liso" });
                std::fs::write(std::path::Path::new(&a[4]).join(nombre), p.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).expect("carpeta");
            }
        }
    }
    Ok(())
}

fn ejemplo_isla(x: &mut crate::vistas::isla::Datos, nombre: &str) {
    use crate::modelos::charlas::{Clase, Haciendo};
    use crate::modelos::isla::Cuadro;
    use crate::modelos::solicitudes::{Opcion, Pregunta, Solicitud, Tipo as Que};
    use crate::servicios::{audio::Salida, equipo, musica::Suena, proyectos::Proyecto};
    use crate::vistas::isla::{Aviso, EnAviso, FilaAviso, FilaChat, Pide, Respuesta, Tile, Toast};
    x.hora = Hora { hora: guion("HORA", "09:41"), fecha: guion("FECHA", "Dom 27 Dic"), bateria: Some((82, true)) };
    (x.ms, x.ahora) = (equipo::ms(), equipo::a_local(equipo::ms()));
    let (anio, mes, _) = crate::modelos::calendario::civil(x.ahora.div_euclid(1440));
    x.mes = (anio, mes);
    let tile = |encendido, detalle: &str| Tile { hay: true, encendido, ocupado: false, detalle: detalle.into() };
    x.radios = [tile(true, "Casa"), if guion("BLUETOOTH", "").is_empty() { tile(false, "Apagado") } else { tile(true, &guion("BLUETOOTH", "")) }];
    x.isla = crate::modelos::config::Modo::Inteligente;
    (x.notificaciones, x.pendientes, x.volumen, x.brillo) = (7, 3, (64, false), Some(80));
    x.fondo = ["Discord", "Steam", "OneDrive", "Google Drive", "Spotify", "NVIDIA"].map(|n| (n.to_string(), None)).to_vec();
    if matches!(nombre, "suena" | "musica" | "volumen" | "salidas") {
        x.musica = Some(Suena { clave: "a".into(), app: "Spotify".into(), titulo: guion("CANCION", "Canción de ejemplo"), artista: guion("ARTISTA", "Artista"), suena: true, pos: 96_000, dur: 291_000, pausa: true, siguiente: true, anterior: true, ir: true });
    }
    x.salidas = vec![Salida { id: "1".into(), nombre: "Altavoces (Realtek Audio)".into(), actual: true }, Salida { id: "2".into(), nombre: "Audífonos".into(), actual: false }];
    if nombre == "corre" {
        x.tiempo.elegir(25);
        x.tiempo.tocar(x.ms - guion("CORRIDO", "600400").parse::<i64>().unwrap());
        x.cuenta = Some(x.tiempo.cuenta(x.ms));
        x.ahora = 9 * 60 + 41 + x.ahora.div_euclid(1440) * 1440;
    }
    (x.sesion, x.conectado, x.pista) = (true, nombre != "vacio", "Pregúntale a Claude… (Alt + Q)".into());
    let aviso = |id, clase, titulo: &str, detalle: &str, meta: &str| FilaAviso { id, clase, titulo: titulo.into(), detalle: detalle.into(), meta: meta.into() };
    if matches!(nombre, "claude" | "chats") {
        x.hay_avisos = true;
        x.avisos = vec![
            aviso(1, Clase::Permiso, "Claude necesita tu permiso", "Quiere ejecutar npm install", "orilla-escritorio · hace 1 min"),
            aviso(2, Clase::Listo, "Tarea terminada", "Agregó el menú de Inicio a la barra", "orilla-escritorio · hace 12 min"),
            aviso(3, Clase::Esperando, "Esperando tu respuesta", "¿Qué color prefieres para el acento?", "mi-portafolio · hace 1 h"),
        ];
    }
    if nombre == "chats" {
        let chat = |sesion: &str, nombre: &str, estado, detalle: &str| FilaChat { sesion: sesion.into(), nombre: nombre.into(), detalle: detalle.into(), estado, elegido: false, boton: "Abrir" };
        x.chats = vec![chat("s1", "Orilla en Rust", Haciendo::Trabajando, "Trabajando…"), chat("s2", "Página promocional", Haciendo::Pide, "Quiere ejecutar un comando"), chat("s3", "Portafolio", Haciendo::Listo, "Agregué el formulario de contacto.")];
    }
    if nombre == "respuesta" {
        x.respuesta = Some(Respuesta { pregunta: "¿Qué es un hook en Claude Code?".into(), texto: "Es un comando que Claude Code ejecuta solo cuando pasa algo: al terminar una tarea, al pedir permiso o al recibir un mensaje tuyo.\n\nOrilla los usa para saber cuándo mostrarte un aviso.".into(), ..Default::default() });
    }
    if nombre == "copiado" {
        x.contexto = Some(("Texto copiado · 95 caracteres".into(), crate::modelos::isla::seguido("TypeError: Cannot read properties of undefined (reading 'map')\n    at ListaProductos (productos.jsx:24)")));
    }
    x.proyectos = [("orilla-escritorio", 5), ("mi-portafolio", 190), ("pagina-web", 1500), ("barberia", 4400)]
        .map(|(n, m)| Proyecto { nombre: n.into(), ruta: n.into(), corta: format!("~\\proyectos\\{n}"), fecha: x.ms - m * 60_000 }).to_vec();
    x.toast = Toast { titulo: "Claude terminó".into(), detalle: "mi-proyecto · Agregué el formulario de contacto y pasaron todas las pruebas.".into(), contento: true, responder: false };
    x.pista_anotar = "Con una hora, Orilla te avisa".into();
    if let Ok(nota) = std::env::var("ORILLA_NOTA") {
        if let Some(f) = crate::modelos::fechas::entender(&nota, x.ahora, None).fecha {
            x.pista_anotar = crate::modelos::calendario::frase(f, crate::modelos::fechas::entender(&nota, x.ahora, None).con_hora, x.ahora);
        }
        x.campos.get_mut(&Cuadro::Anotar).unwrap().poner(&nota);
        x.foco = Some(Cuadro::Anotar);
    }
    x.recuerda = Aviso { titulo: guion("RECUERDA", "Llamar a la imprenta por los afiches"), detalle: guion("CUANDO", &format!("{} · quedan 2 más para hoy", crate::modelos::calendario::cuando(x.ahora, true, x.ahora))), clase: Default::default() };
    match nombre {
        "version" => x.recuerda = Aviso { titulo: "Actualización disponible".into(), detalle: "Orilla 0.6.0. Tienes la 0.5.0.".into(), clase: EnAviso::Version("Actualizar") },
        "baja" => x.recuerda = Aviso { titulo: "Bajando Orilla 0.6.0".into(), detalle: "45%".into(), clase: EnAviso::Baja(45) },
        _ => {}
    }
    let vacia = Solicitud { tipo: Que::Permiso, titulo: String::new(), nota: String::new(), contenido: String::new(), puede: true, preguntas: vec![] };
    let pide = |chat: &str, detalle: &str, solicitud| Some(Pide { id: 1, chat: chat.into(), detalle: detalle.into(), solicitud, parte: 0, marcadas: vec![], armando: false, agente: false, cambio: false, leida: false });
    if nombre == "permiso" {
        x.pide = pide("Página promocional", "Quiere ejecutar un comando · Instala las dependencias", Solicitud { contenido: "npm install\nnpm run build -- --modo produccion --carpeta C:\\Users\\persona\\proyectos\\pagina".into(), ..vacia });
    } else if nombre.starts_with("agente") {
        let largo = nombre == "agentelargo";
        let s = if largo { Solicitud { puede: false, ..vacia } } else { Solicitud { contenido: "C:\\proyectos\\portafolio\\portada.js\n\nAntes:\nconst tema = \"claro\";\n\nDespués:\nconst tema = leerTema();".into(), ..vacia } };
        x.pide = pide("Portafolio", if largo { "Quiere escribir este archivo" } else { "Quiere modificar este archivo" }, s).map(|q| Pide { agente: true, cambio: !largo, ..q });
    } else if nombre == "pregunta" {
        let opcion = |n: &str, d: &str| Opcion { nombre: n.into(), detalle: d.into() };
        let parte = Pregunta { texto: "¿Qué color prefieres para el acento?".into(), varias: true, opciones: vec![opcion("Terracota", "El de Claude"), opcion("Verde salvia", ""), opcion("Lavanda", "Más frío, combina con fondos oscuros")] };
        x.pide = pide("Orilla en Rust", "Tiene una pregunta", Solicitud { tipo: Que::Pregunta, preguntas: vec![parte.clone(), parte], ..vacia });
    }
}

fn ejemplo_agentes(x: &mut crate::vistas::panel::Datos, estado: &str) {
    use crate::modelos::agentes::{Agentes, Hace, NO_PERMITIO, Suceso};
    use crate::modelos::charlas::Haciendo;
    use crate::modelos::isla::Cuadro;
    use crate::servicios::{equipo, proyectos::Proyecto};
    use crate::modelos::perfiles::{Esfuerzo, Perfil};
    use crate::vistas::panel::{Edita, Otro};
    use serde_json::json;
    let t = equipo::ms();
    let min = |m: i64| t - m * 60_000;
    (x.t, x.queda) = (t, Some(58));
    x.proyectos = [("Portafolio", 5), ("Barbería", 190), ("Tienda", 1500), ("Notas", 4400)].map(|(n, m)| Proyecto { nombre: n.into(), ruta: format!("C:\\{n}"), corta: format!("~\\proyectos\\{n}"), fecha: min(m) }).to_vec();
    x.proyecto = Some(x.proyectos[0].clone());
    x.eligiendo = estado == "agenteselige";
    if estado == "agentesvacios" {
        return;
    }
    let prompt = "Tu nombre es Caza Temas.\n\nEres quien busca temas nuevos para una revista de recetas.\n\nQué haces:\n- Encuentras platos de temporada.\n- Revisas si ya los publicamos y qué les falta.\n- Preparas una lista ordenada con tus fuentes.\n\nCómo trabajas:\n- Antes de empezar, pregunta lo que te falte, de a cinco preguntas como máximo.\n- Espera la respuesta antes de seguir.";
    let quien = |id, n: &str, esfuerzo, ruta: &str| Perfil { id, nombre: n.into(), esfuerzo, solo: !ruta.is_empty(), ruta: ruta.into(), ..Default::default() };
    x.perfiles = vec![quien(1, "Caza Temas", Esfuerzo::Alto, ""), quien(2, "Revisor", Esfuerzo::Medio, "C:\\Portafolio"), quien(3, "Redactora", Esfuerzo::Medio, ""), quien(4, "Diagramadora", Esfuerzo::MuyAlto, "")];
    x.equipo = Some("C:\\Orilla\\Equipo".into());
    if matches!(estado, "agentesnuevo" | "agentesperfil" | "agentesfalta") {
        let lleno = estado == "agentesperfil";
        x.edita = Some(Edita { id: lleno.then_some(1), esfuerzo: if lleno { Esfuerzo::Alto } else { Esfuerzo::Medio }, busca: lleno, guarda: lleno, falta: if estado == "agentesfalta" { "Falta su prompt: qué hace y cómo debe trabajar.".into() } else { String::new() }, ..Default::default() });
        if lleno {
            x.campos.get_mut(&Cuadro::NombreAgente).unwrap().poner("Caza Temas");
            x.campos.get_mut(&Cuadro::Prompt).unwrap().poner(prompt);
        }
        x.foco = (!lleno).then_some(Cuadro::NombreAgente);
        return;
    }
    let mut a = Agentes::default();
    if matches!(estado, "agentesabre" | "agentescarpeta") {
        (x.con, x.eligiendo) = (Some(3), estado == "agentescarpeta");
        return;
    }
    let paso = |a: &mut Agentes, id: u64, n: usize, hace, que: &str, fin: bool| {
        a.suceso(id, Suceso::Paso { id: n.to_string(), hace, que: que.into() }, t);
        if fin { a.suceso(id, Suceso::Resultado { id: n.to_string(), mal: false, negado: false }, t); }
    };
    if matches!(estado, "agentesequipo" | "agentescopia" | "agentespedidos") {
        use crate::modelos::rutas::{Indice, buscar};
        x.perfiles[1] = quien(2, "Revisor", Esfuerzo::Alto, "");
        let ruta = if estado == "agentespedidos" { "C:\\Revisor" } else { "C:\\Orilla\\Equipo" };
        let id = a.nuevo("Revisor", ruta, "¿Dónde quedó la revisión del pan de campo?", min(9));
        a.de_mut(id).unwrap().perfil = Some(2);
        a.suceso(id, Suceso::Parte("s".into()), t);
        a.suceso(id, Suceso::Fin { bien: true, texto: "Está en la carpeta de revisiones:\n\nC:\\Orilla\\Equipo\\Revisiones\\Panes\n\nCaza Temas confirmó que la receta sale de www.ejemplo.cl y que el horno va a 220 grados (Pan_de_campo.md). Le dejé a Redactora lo que conviene explicar mejor.".into() }, min(8));
        if estado == "agentesequipo" {
            a.seguir(id, "Revisa también la cazuela", min(1));
            paso(&mut a, id, 1, Hace::Lee, "Cazuela.md", true);
            paso(&mut a, id, 2, Hace::Consulta, "Caza Temas", false);
        }
        let base = std::path::Path::new("C:\\Orilla\\Equipo");
        let mut i = Indice::nuevo(base);
        i.agregar(std::path::Path::new("Pan_de_campo.md"), false);
        x.enlaces = a.todos[0].dichos.iter().map(|d| buscar(&d.texto, &i, &|r| r.ends_with("Panes"))).collect();
        (x.con, x.charla, x.agentes, x.hoy) = (Some(2), Some(id), a.todos, 2);
        if estado == "agentespedidos" { x.pedidos = [(2, 2)].into(); }
        if estado == "agentescopia" { x.marca = Some((1, 100, 188)); }
        return;
    }
    if estado == "agentes" { x.pedidos = [(3, 2)].into(); }
    let id = a.nuevo("Notas", "C:\\Notas", "Ordena mis notas", min(30));
    a.suceso(id, Suceso::Parte("s".into()), t);
    a.suceso(id, Suceso::Fin { bien: true, texto: "Ordené 24 notas por tema y junté las repetidas. Conviene revisar tres que no supe dónde poner: están en la carpeta Sin tema.".into() }, min(6));
    let id = a.nuevo("Caza Temas", "C:\\Caza Temas", "Preséntate y empecemos.", min(9));
    a.de_mut(id).unwrap().perfil = Some(1);
    a.suceso(id, Suceso::Parte("s".into()), t);
    a.suceso(id, Suceso::Fin { bien: true, texto: "Hola, soy Caza Temas. Voy a buscar temas para tu revista. Antes de empezar necesito conocerla:\n\n1. ¿Cómo se llama la revista?\n2. ¿Cada cuánto sale?\n3. ¿Quién la lee?\n4. ¿Cuántas recetas lleva cada número?\n5. ¿Tienen algún número hecho que pueda leer?".into() }, min(8));
    if matches!(estado, "agentesver" | "agentestrabaja") {
        (x.con, x.charla) = (Some(1), Some(id));
    }
    if estado == "agentestrabaja" {
        a.seguir(id, "Se llama Cucharón, sale una vez al mes y la lee gente que cocina en su casa. Lleva doce recetas por número.", min(2));
        paso(&mut a, id, 20, Hace::Cambia, "revista.md", true);
        paso(&mut a, id, 21, Hace::Busca, "recetas de verano", false);
    }
    if estado == "agentescharla" {
        // La conversación más larga que se guarda.
        (x.con, x.charla) = (Some(1), Some(id));
        for i in 0..20 {
            a.seguir(id, &format!("{i}. {}", "Cuéntame más de eso. ".repeat(20)), min(2));
            a.suceso(id, Suceso::Fin { bien: true, texto: format!("{i}.\n{}", "Esta receta ya salió, pero no dice cuánto tiempo va al horno ni para cuántos alcanza.\n".repeat(60)) }, min(1));
        }
        a.seguir(id, "Sigue", min(1));
    }
    if matches!(estado, "agentesver" | "agentestrabaja" | "agentescharla") {
        (x.agentes, x.hoy) = (a.todos, 2);
        return;
    }
    if estado == "agentesfines" {
        let id = a.nuevo("Apuntes", "C:\\Apuntes", "Haz un índice", min(200));
        a.suceso(id, Suceso::Fin { bien: false, texto: "You've hit your limit · resets 3am".into() }, min(150));
        let id = a.nuevo("Tienda", "C:\\Tienda", "Agrega un carro", min(90));
        a.detener(id, min(80));
    }
    let id = a.nuevo("Portafolio", "C:\\Portafolio", "Agrega modo oscuro a la portada", min(12));
    for i in 0..6 { paso(&mut a, id, i, Hace::Lee, &format!("{i}.js"), true); }
    paso(&mut a, id, 10, Hace::Cambia, "estilos.css", true);
    paso(&mut a, id, 11, Hace::Cambia, "portada.js", estado == "agentesfines");
    if estado == "agentesfines" { a.de_mut(id).unwrap().cambios = true; }
    let id = a.nuevo("Barbería", "C:\\Barbería", "Instala el calendario de reservas", min(5));
    if estado == "agentesfines" {
        (x.agentes, x.hoy) = (a.todos, 4);
        return;
    }
    let (herramienta, datos) = if estado == "agenteslargo" { ("Write", json!({ "file_path": "C:\\Barbería\\reservas.js", "content": "const horas = [];\n".repeat(30) })) } else if estado == "agentesedita" { ("Edit", json!({ "file_path": "reservas.js", "old_string": "const horas = [];", "new_string": "const horas = leerHoras();" })) } else { ("Bash", json!({ "command": "npm install calendario-simple", "description": "Instala el calendario" })) };
    a.suceso(id, Suceso::Pide { pide: "r".into(), herramienta: herramienta.into(), datos }, min(4));
    if estado == "agenteslargo" {
        let id = a.nuevo("Tienda", "C:\\Tienda", "Revisa las fotos y achica las que pesen más de lo necesario para el teléfono", min(1));
        paso(&mut a, id, 1, Hace::Ejecuta, "del fotos", false);
        a.suceso(id, Suceso::Resultado { id: "1".into(), mal: true, negado: true }, t);
        let _ = NO_PERMITIO;
        x.otros = vec![Otro { sesion: "c".into(), nombre: "Página promocional de Orilla".into(), donde: "En la app de Claude", estado: Haciendo::Pide }, Otro { sesion: "d".into(), nombre: "Orilla en Rust".into(), donde: "En una terminal", estado: Haciendo::Trabajando }];
    }
    (x.agentes, x.hoy) = (a.todos, 4);
    if estado == "agentesfreno" {
        (x.freno, x.insiste) = ("Ya hay un agente en Portafolio. Los dos podrían cambiar los mismos archivos.".into(), true);
    }
    let texto = match estado { "agentesfreno" | "agentes" => "Agrega modo oscuro a la portada y prueba que se vea bien en el teléfono", "agenteslargo" => "1\n2\n3\n4\n5\n6\n7\n8\n9\n10", _ => "" };
    x.campos.get_mut(&Cuadro::Encargo).unwrap().poner(texto);
    x.foco = (estado == "agentesfreno").then_some(Cuadro::Encargo);
}

/// --fotos-paneles <pantalla BGRA de 1920 x 1080> <escala> <carpeta> <carpeta con
/// tareas.json y avisos.json>: los paneles de los bordes, en cada estado.
pub fn paneles() -> Result<()> {
    use crate::modelos::isla::Cuadro;
    use crate::modelos::notificacion::{Notificacion, agrupar};
    use crate::modelos::paneles::{Pestana, Vista};
    use crate::modelos::{calendario, fechas, limite::DIA};
    use crate::servicios::{equipo, tareas::Tareas};
    use crate::ventanas::panel::Panel;
    let a: Vec<String> = std::env::args().skip(2).collect();
    let pantalla = std::fs::read(&a[0]).expect("imagen");
    let escala: f32 = a[1].parse().unwrap();
    let carpeta = std::path::Path::new(&a[3]);
    let (tareas, notas) = Tareas::nuevas(carpeta).todo().expect("tareas");
    let avisos: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(carpeta.join("avisos.json")).expect("avisos")).expect("avisos");
    let t = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_string();
    let avisos: Vec<Notificacion> = avisos.as_array().unwrap().iter().map(|v| {
        let llego = v["fecha"].as_i64().unwrap();
        Notificacion { id: v["id"].as_u64().unwrap() as u32, app: t(&v["app"]), nombre: t(&v["nombre"]), llego, fecha: equipo::a_local(llego), titulo: t(&v["titulo"]), texto: t(&v["texto"]) }
    }).collect();
    let d = Dibujante::nuevo()?;
    let mut ajustes = de_prueba();
    ajustes.config.acento = None;
    let monitor = Monitor { zona: zona(), trabajo: RECT::default(), escala };
    let ahora = equipo::ahora();
    let hoy = ahora.div_euclid(DIA);
    let estados = ["notis", "notis2", "todas", "nada", "permiso", "tareas", "pocas", "escribe", "avisa", "hechas", "edita", "aclaude", "vacio", "notas", "notasvacias", "editor", "larga", "cal", "cal1", "cal3", "calantes", "calmes", "caledita", "calavisa", "calvacio", "calarrastra", "agentes", "agentesver", "agentesequipo", "agentescopia", "agentespedidos", "agentestrabaja", "agentescharla", "agentesfines", "agentesnuevo", "agentesfalta", "agentesperfil", "agentesabre", "agentescarpeta", "agentesedita", "agenteselige", "agentesfreno", "agentesvacios", "agenteslargo"];
    for e in estados.into_iter().filter(|e| toca(e)) {
        let vista = match e { _ if e.starts_with("agente") => Vista::Agentes, "notis" | "notis2" | "todas" | "nada" | "permiso" => Vista::Notificaciones, _ if e.starts_with("cal") => Vista::Calendario, _ => Vista::Pendientes };
        for oscuro in [true, false] {
            for con_vidrio in [true, false] {
                ajustes.oscuro = oscuro;
                let mut p = Panel::nuevo(Default::default(), vista, 0);
                let x = &mut p.datos;
                x.ahora = ahora;
                let vacio = e.contains("vaci");
                if !vacio {
                    (x.tareas, x.notas) = (if e == "pocas" { tareas[2..4].to_vec() } else { tareas.clone() }, notas.clone());
                }
                if vista == Vista::Agentes { ejemplo_agentes(x, e); }
                let grupos = agrupar(avisos.clone());
                x.permiso = e != "permiso";
                x.grupos = match e { "nada" | "permiso" => vec![], "notis2" => grupos[..2].to_vec(), _ => grupos };
                if e == "todas" { x.desplegados.insert("Correo".into()); }
                (x.todas_las_hechas, x.a_claude) = (e == "hechas", e == "aclaude");
                if matches!(e, "edita" | "aclaude") {
                    x.chats = [("a", "Orilla en Rust"), ("b", "Página promocional de Orilla"), ("c", "Portafolio")].map(|(a, b)| (a.to_string(), b.to_string())).to_vec();
                    x.editando = Some("t4".into());
                    x.campos.get_mut(&Cuadro::Editar).unwrap().poner(&tareas[3].texto);
                }
                if e == "caledita" {
                    x.editando = Some("t2".into());
                    x.campos.get_mut(&Cuadro::Editar).unwrap().poner(&tareas[1].texto);
                }
                if matches!(e, "notas" | "notasvacias" | "editor" | "larga") { x.pestana = Pestana::Notas; }
                if matches!(e, "editor" | "larga") {
                    x.en_nota = true;
                    let larga = (1..=40).map(|i| format!("Línea número {i}")).collect::<Vec<_>>().join("\n");
                    x.campos.get_mut(&Cuadro::Nota).unwrap().poner(if e == "larga" { &larga } else { &notas[0].texto });
                }
                let dia = match e { "cal1" => { let (a, m, n) = calendario::civil(hoy); calendario::primero(a, m) + n % 28 } "cal3" => hoy + 3, "calantes" => hoy - 1, _ => hoy };
                let (anio, mes, _) = calendario::civil(dia);
                (x.elegido, x.mes) = (dia, if e == "calmes" { if mes == 12 { (anio + 1, 1) } else { (anio, mes + 1) } } else { (anio, mes) });
                x.renuevan = vec![(hoy * DIA + 23 * 60 + 10, "Claude, sesión"), ((hoy + 3) * DIA + 15 * 60, "Claude, semana")];
                let texto = match e { "escribe" => "Llamar al banco mañana a las 10", "cal1" => "Llamar al banco a las 10", _ => "" };
                if !texto.is_empty() {
                    x.campos.get_mut(&Cuadro::Tarea).unwrap().poner(texto);
                    let n = fechas::entender(texto, ahora, (e == "cal1").then_some(dia));
                    x.pista = calendario::frase(n.fecha.unwrap(), n.con_hora, ahora);
                }
                x.aviso = match e { "avisa" => Some(("Tarea eliminada".into(), true)), "calavisa" => Some(("Queda para mañana".into(), false)), _ => None };
                if e == "calarrastra" { x.arrastre = Some(crate::vistas::panel::Arrastre { tarea: 1, x: 420.0, y: 300.0, hacia: Some(hoy + 1) }); }
                if e == "agentescopia" { p.sobre = Some(crate::modelos::isla::Toca::Panel(crate::modelos::paneles::EnPanel::Dicho(1))); }
                let (zx, zy, zw, zh) = p.zona_leida(&monitor);
                let img = con_vidrio.then(|| Imagen::achicada(&pantalla[((zy * monitor.zona.right + zx) * 4) as usize..], zw as usize, zh as usize, monitor.zona.right as usize * 4));
                let (px, py, w, puntos) = p.foto(&d, &ajustes, &monitor, img);
                if oscuro && con_vidrio && std::env::var_os("ORILLA_TIEMPOS").is_some() {
                    let t = std::time::Instant::now();
                    (0..10).for_each(|_| { p.foto(&d, &ajustes, &monitor, None); });
                    println!("{e} {:.1} ms por cuadro", t.elapsed().as_secs_f32() * 100.0);
                }
                let nombre = format!("{e}-{}-{}-{px}-{py}-{w}.raw", if oscuro { "oscuro" } else { "claro" }, if con_vidrio { "vidrio" } else { "liso" });
                std::fs::write(std::path::Path::new(&a[2]).join(nombre), puntos.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).expect("carpeta");
            }
        }
    }
    Ok(())
}

/// --fotos-selector <imagen BGRA> <escala> <carpeta de salida> <carpeta con miniaturas e
/// íconos de ejemplo>: Alt + Tab con distintas cantidades de ventanas.
pub fn selector() -> Result<()> {
    use crate::servicios::imagenes::de_archivo;
    use crate::ventanas::selector::Selector;
    use crate::vistas::barra::Dibujo;
    use crate::vistas::selector::Tarjeta;
    let a: Vec<String> = std::env::args().skip(2).collect();
    let pantalla = std::fs::read(&a[0]).expect("imagen");
    let escala: f32 = a[1].parse().unwrap();
    let d = Dibujante::nuevo()?;
    let mut ajustes = de_prueba();
    ajustes.config.acento = None;
    let monitor = Monitor { zona: zona(), trabajo: RECT::default(), escala };
    let abrir = |nombre: String| de_archivo(&std::fs::read(std::path::Path::new(&a[3]).join(nombre)).expect("ejemplo"), 4000).expect("imagen");
    let fotos: Vec<_> = (0..5).map(|i| abrir(format!("m{i}.png"))).map(|i| (d.foto(&i).unwrap(), i.ancho as f32, i.alto as f32)).collect();
    let iconos: Vec<_> = (0..4).map(|i| abrir(format!("i{i}.png"))).map(|i| Dibujo { foto: d.foto(&i).unwrap(), placa: i.placa, web: false }).collect();
    let titulos = ["Ideas para el video", "Orilla en Rust: selector de ventanas con miniaturas", "Documentos", "Lista de canciones", "Correo (3)"];
    for (nombre, n, avance) in [("1", 1, 1.0), ("2f", 2, 1.0), ("5f", 5, 1.0), ("8f", 8, 1.0), ("14f", 14, 1.0), ("20f", 20, 1.0), ("8abre2", 8, 0.2), ("8abre5", 8, 0.5)] {
        for oscuro in [true, false] {
            for con_vidrio in [true, false] {
                ajustes.oscuro = oscuro;
                let mut s = Selector::nuevo(Default::default());
                let tarjetas = (0..n).map(|i| Tarjeta {
                    id: i as isize, titulo: titulos[i % 5].into(), inicial: 'C', app: String::new(), dibujo: iconos.get(i % 5).cloned(), foto: None,
                }).collect();
                s.abrir(tarjetas, if n == 20 { 19 } else { 1.min(n - 1) }, guion("HORA", "02:12"), &monitor);
                for i in (0..n).filter(|i| i % 7 != 6 && n > 1) {
                    let (f, w, h) = fotos[i % 5].clone();
                    s.poner_foto(i as isize, f, w, h);
                }
                let fondo = con_vidrio.then_some((&pantalla[..], monitor.zona.right as usize));
                let (w, puntos) = s.foto(&d, &ajustes, &monitor, avance, fondo);
                if oscuro && con_vidrio && std::env::var_os("ORILLA_TIEMPOS").is_some() {
                    let t = std::time::Instant::now();
                    (0..10).for_each(|_| s.cuadro_de_prueba(&d, &ajustes, &monitor));
                    println!("{nombre} {:.1} ms por cuadro", t.elapsed().as_secs_f32() * 100.0);
                }
                let nombre = format!("{nombre}-{}-{}-{}-0-{w}.raw", if oscuro { "oscuro" } else { "claro" }, if con_vidrio { "vidrio" } else { "liso" }, (monitor.zona.right as usize - w) / 2);
                std::fs::write(std::path::Path::new(&a[2]).join(nombre), puntos.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).expect("carpeta");
            }
        }
    }
    Ok(())
}

/// --fotos-panorama <escala> <carpeta de salida> <carpeta con el fondo, miniaturas e íconos de
/// ejemplo>: Windows + Tab con distintas cantidades de ventanas.
pub fn panorama() -> Result<()> {
    use crate::modelos::catalogo::llano;
    use crate::modelos::panorama::Parte;
    use crate::servicios::fondo;
    use crate::servicios::imagenes::de_archivo;
    use crate::ventanas::panorama::Panorama;
    use crate::vistas::barra::Dibujo;
    use crate::vistas::panorama::{Abierta, Datos};
    use crate::vistas::selector::Tarjeta;
    let a: Vec<String> = std::env::args().skip(2).collect();
    let escala: f32 = a[0].parse().unwrap();
    let carpeta = std::path::Path::new(&a[2]);
    let d = Dibujante::nuevo()?;
    let mut ajustes = de_prueba();
    ajustes.config.acento = None;
    let monitor = Monitor { zona: zona(), trabajo: RECT::default(), escala };
    let abrir = |nombre: String| de_archivo(&std::fs::read(carpeta.join(nombre)).expect("ejemplo"), 4000).expect("imagen");
    let fotos: Vec<_> = (0..5).map(|i| abrir(format!("m{i}.png"))).map(|i| (d.foto(&i).unwrap(), i.ancho as f32, i.alto as f32)).collect();
    let iconos: Vec<_> = (0..4).map(|i| abrir(format!("i{i}.png"))).map(|i| Dibujo { foto: d.foto(&i).unwrap(), placa: i.placa, web: false }).collect();
    let titulos = ["Ideas para el video", "Orilla en Rust: selector de ventanas con miniaturas", "Documentos", "Lista de canciones", "Correo (3)"];
    let zonas = [[0.0, 0.0, 1.0, 1.0], [0.05, 0.1, 0.3, 0.8], [0.2, 0.3, 0.7, 0.25], [0.5, 0.0, 0.5, 1.0], [0.6, 0.5, 0.35, 0.4]];
    let imagen = fondo::achicada(&carpeta.join("fondo.png")).expect("fondo");
    let borrosa = fondo::borrosa(&imagen, (monitor.zona.right as f32 / escala, monitor.zona.bottom as f32 / escala));
    let muestra = fondo::Muestra { clave: fondo::Clave::default(), imagen, borrosa };
    // Nombre, ventanas, escritorios, dónde está el mouse, qué se busca y cuánto abrió.
    let estados = [
        ("1", 1, 1, None, "", 1.0), ("5f", 5, 2, None, "", 1.0), ("5cerrar", 5, 2, Some(Parte::Cerrar(2)), "", 1.0), ("5quitar", 5, 3, Some(Parte::Quitar(1)), "", 1.0), ("9f", 9, 1, None, "", 1.0),
        ("60f", 60, 7, None, "", 1.0), ("9busca", 9, 2, None, "or", 1.0), ("9nada", 9, 2, None, "xyz", 1.0), ("0", 0, 1, None, "", 1.0), ("9abre", 9, 1, None, "", 0.2),
    ];
    for (nombre, n, escritorios, sobre, busca, avance) in estados {
        for oscuro in [true, false] {
            for con_vidrio in [true, false] {
                (ajustes.oscuro, ajustes.config.vidrio) = (oscuro, con_vidrio);
                let mut v = Panorama::nuevo(Default::default());
                let ventanas = (0..n).map(|i| Abierta {
                    t: Tarjeta { id: i as isize + 1, titulo: titulos[i % 5].into(), inicial: 'C', app: String::new(), dibujo: iconos.get(i % 5).cloned(), foto: None },
                    minimizada: i % 7 == 6, zona: Some(zonas[i % 5]), forma: fotos[i % 5].1 / fotos[i % 5].2, escritorio: if i % 4 == 3 { escritorios - 1 } else { 0 }, busca: llano(&format!("{} Correo", titulos[i % 5])),
                }).collect();
                v.abrir(Datos { escritorios: (1..=escritorios).map(|i| format!("Escritorio {i}")).collect(), ventanas, frente: 1, ..Default::default() }, &d, &monitor);
                v.poner_fondo(Some(&muestra), &d, &ajustes, &monitor);
                for i in (0..n).filter(|i| i % 7 != 6 && nombre != "1") {
                    let (f, w, h) = fotos[i % 5].clone();
                    v.poner_foto(i as isize + 1, f, w, h);
                }
                busca.chars().for_each(|c| v.escribe(c, || None, |_| ()));
                v.sobre = sobre;
                if let Some(Parte::Cerrar(i)) = sobre {
                    v.datos.elegida = i;
                }
                if let Some(Parte::Quitar(i)) = sobre {
                    v.mirar_de_prueba(i);
                }
                let (w, puntos) = v.foto(&d, &ajustes, &monitor, avance);
                if oscuro && con_vidrio && std::env::var_os("ORILLA_TIEMPOS").is_some() {
                    let t = std::time::Instant::now();
                    (0..10).for_each(|_| v.cuadro_de_prueba(&d, &ajustes, &monitor));
                    println!("{nombre} {:.1} ms por cuadro", t.elapsed().as_secs_f32() * 100.0);
                }
                let nombre = format!("{nombre}-{}-{}-{w}.raw", if oscuro { "oscuro" } else { "claro" }, if con_vidrio { "vidrio" } else { "liso" });
                std::fs::write(std::path::Path::new(&a[1]).join(nombre), puntos.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).expect("carpeta");
            }
        }
    }
    Ok(())
}

/// --fotos-ajustes <imagen BGRA del tamaño de la ventana> <escala> <carpeta de salida>
/// <carpeta con íconos de ejemplo>: la Configuración, sección por sección.
pub fn ajustes() -> Result<()> {
    use crate::modelos::ajustes::{Cambia, EnAjustes, Fase, GRUPOS, Grupo, Seccion, Version};
    use crate::modelos::catalogo::Origen;
    use crate::modelos::config::{ATAJOS, Atajo};
    use crate::modelos::isla::{Cuadro, Toca};
    use crate::modelos::version::Instalador;
    use crate::servicios::imagenes::de_archivo;
    use crate::ventanas::ajustes::VentanaAjustes;
    use crate::vistas::ajustes::Pagina;
    use crate::vistas::barra::Dibujo;
    let a: Vec<String> = std::env::args().skip(2).collect();
    let datos = std::fs::read(&a[0]).expect("imagen");
    let escala: f32 = a[1].parse().unwrap();
    let carpeta = std::path::Path::new(&a[3]);
    let (ancho, alto) = ((760.0 * escala) as usize, (540.0 * escala) as usize);
    let d = Dibujante::nuevo()?;
    let mut ajustes = de_prueba();
    let monitor = Monitor { zona: zona(), trabajo: RECT::default(), escala };
    let foto = |b: &[u8]| { let i = de_archivo(b, 4000).expect("imagen"); (d.foto(&i).unwrap(), i.placa) };
    let fondos: Vec<_> = crate::servicios::fondo_orilla::IMAGENES.iter().map(|i| (foto(i.chicas[0]).0, foto(i.chicas[1]).0)).collect();
    let nombres = [("YouTube", "youtube.com"), ("Correo", "mail.google.com/mail/u/0"), ("Sin ícono", "ejemplo.cl"), ("Una página con un nombre muy largo de ver", "ejemplo.com/una/direccion/bien/larga/que/no/cabe/entera")];
    let estados = [
        "apariencia", "apariencia2", "fondo", "piezas", "piezas2", "piezas9", "paginas", "paginas0", "paginasmal", "sonidos", "claude", "claude9", "falta", "esperando", "codigo", "malo", "conectada", "avisos", "avisos9", "responder9", "atajos", "atajos9", "graba",
        "ocupado", "acerca", "acerca9", "bajando",
    ];
    for e in estados {
        for oscuro in [true, false] {
            for con_vidrio in [true, false] {
                (ajustes.oscuro, ajustes.config.vidrio) = (oscuro, true);
                ajustes.config.piezas.volumen = false;
                ajustes.config.acento = (e == "sonidos").then_some(Color::rgb(0x8BA888));
                let seccion = match e.trim_end_matches(|c: char| c.is_ascii_digit()) {
                    "apariencia" | "fondo" => Seccion::Apariencia, "piezas" => Seccion::Piezas, "paginas" | "paginasmal" => Seccion::Paginas, "sonidos" => Seccion::Sonidos, "atajos" | "graba" | "ocupado" => Seccion::Atajos,
                    "acerca" | "bajando" => Seccion::Acerca, _ => Seccion::Claude,
                };
                let mut v = VentanaAjustes::nueva(Default::default(), seccion, &ajustes, &monitor);
                let x = &mut v.datos;
                x.config = ajustes.config.clone();
                x.config.vidrio = con_vidrio;
                x.config.fondo_orilla = e == "fondo";
                x.elegidas = GRUPOS.map(|g| match g { Grupo::Aspecto => ajustes.config.paisaje, Grupo::Tamano => 1, Grupo::Tema => if oscuro { 1 } else { 2 }, Grupo::Isla => 1, Grupo::Barra => 2, Grupo::Fuerza => 2, Grupo::Acento if e == "sonidos" => 2, _ => 0 });
                x.fondos = fondos.clone();
                x.arranque = Some(true);
                x.cursor = false;
                x.instalado = e != "falta";
                (x.sesion, x.avisos) = (e == "conectada", matches!(e, "conectada" | "responder9"));
                x.fase = match e { "esperando" | "codigo" => Fase::Esperando, "malo" => Fase::Malo, _ => Fase::Quieta };
                x.con_codigo = matches!(e, "codigo" | "malo");
                (x.confirma_avisos, x.confirma_responder) = (e.starts_with("avisos"), e == "responder9");
                x.archivo = r"C:\Users\Persona\.claude\settings.json".into();
                x.vista_avisos = std::fs::read_to_string(carpeta.join("vista.json")).expect("vista");
                x.vista_responder = std::fs::read_to_string(carpeta.join("vista2.json")).expect("vista");
                if e != "paginas0" && e != "paginasmal" {
                    x.paginas = nombres.iter().enumerate().map(|(i, (n, u))| Pagina {
                        ficha: Ficha { id: format!("web:{i}"), nombre: n.to_string(), corto: n.to_string(), origen: Origen::Web { url: u.to_string(), icono: String::new() } }, url: u.to_string(),
                        dibujo: (i != 2).then(|| { let (foto, placa) = foto(&std::fs::read(carpeta.join(format!("i{i}.png"))).expect("ícono")); Dibujo { foto, placa, web: true } }), en_barra: i % 2 == 0,
                    }).collect();
                }
                if e == "paginasmal" {
                    x.error_paginas = "Escribe la dirección de una página, por ejemplo youtube.com.".into();
                    x.campos.get_mut(&Cuadro::Pagina).unwrap().poner("no es página");
                }
                x.atajos = ATAJOS.iter().map(|(a, _, t)| (*a, if *a == Atajo::Pendientes { "" } else if *a == Atajo::Calendario { "Ctrl+Shift+PageUp" } else { t }.to_string(), !(e == "ocupado" && *a == Atajo::Copiado))).collect();
                if e == "graba" {
                    x.grabando = Some(Atajo::Copiado);
                    x.error_atajos = "Alt + F4 cierra ventanas en Windows.".into();
                }
                let i = Instalador { version: "0.6.0".into(), url: String::new(), huella: String::new(), tamano: 1 };
                x.version = if e == "bajando" { Version::Bajando(i, 42) } else { Version::Disponible(i) };
                x.se_actualiza = true;
                if e.ends_with('9') { x.baja = 1e6 } else if e.ends_with('2') { x.baja = 180.0 }
                if e == "sonidos" { v.sobre = Some(Toca::Ajuste(EnAjustes::Elige(Grupo::Estilo, 1))) }
                if e == "piezas" { v.sobre = Some(Toca::Ajuste(EnAjustes::Cambia(Cambia::Vidrio))) }
                let img = || con_vidrio.then(|| Imagen::achicada(&datos, ancho, alto, ancho * 4));
                v.foto(&d, &ajustes, img()); // la primera acomoda lo deslizado
                let t = std::time::Instant::now();
                let (w, puntos) = v.foto(&d, &ajustes, img());
                if std::env::var_os("ORILLA_TIEMPOS").is_some() {
                    println!("{e} {:.1} ms", t.elapsed().as_secs_f32() * 1000.0);
                }
                let nombre = format!("{e}-{}-{}-{w}.raw", if oscuro { "oscuro" } else { "claro" }, if con_vidrio { "vidrio" } else { "liso" });
                std::fs::write(std::path::Path::new(&a[2]).join(nombre), puntos.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).expect("carpeta");
            }
        }
    }
    Ok(())
}

/// --fotos-escritorio <imagen BGRA> <ancho> <alto> <escala> <carpeta>: el menú de clic derecho.
pub fn escritorio() -> Result<()> {
    use crate::modelos::escritorio::{Estado, Orden, Sub};
    use crate::ventanas::escritorio::{Lugar, Menu};
    use windows::Win32::Foundation::POINT;
    let a: Vec<String> = std::env::args().skip(2).collect();
    let pantalla = std::fs::read(&a[0]).expect("imagen");
    let (ancho, alto, escala): (usize, i32, f32) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a[3].parse().unwrap());
    let d = Dibujante::nuevo()?;
    let mut ajustes = de_prueba();
    let zona = RECT { left: 0, top: 0, right: ancho as i32, bottom: alto };
    let e = Estado { iconos: 48, organiza: false, alinea: true, muestra: true, orden: Some(Orden::Nombre), pega: false };
    for (nombre, p, sub, al_lado, i) in [("menu", (300, 200), None, false, 2), ("ver", (300, 200), Some(Sub::Ver), true, 4), ("ordenar", (300, 200), Some(Sub::Ordenar), true, 1), ("esquina", (ancho as i32 - 5, alto - 5), Some(Sub::Nuevo), true, 0)] {
        for oscuro in [true, false] {
            for con_vidrio in [true, false] {
                ajustes.oscuro = oscuro;
                let mut m = Menu::nuevo(Default::default());
                m.abrir(POINT { x: p.0, y: p.1 }, e, Monitor { zona, trabajo: zona, escala }, false);
                let (x, y, w, puntos) = m.foto(&d, &ajustes, sub, Some(Lugar { al_lado, i }), con_vidrio.then_some((&pantalla[..], ancho)));
                let archivo = format!("{nombre}_{}_{}_{x}_{y}_{w}.raw", if oscuro { "oscuro" } else { "claro" }, if con_vidrio { "vidrio" } else { "liso" });
                std::fs::write(std::path::Path::new(&a[4]).join(archivo), puntos.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).expect("carpeta");
            }
        }
    }
    Ok(())
}
