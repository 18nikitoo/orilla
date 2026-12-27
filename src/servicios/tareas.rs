//! Tareas y recordatorios, guardados solo en este equipo (~/.orilla/tareas.json, el mismo
//! archivo de la versión anterior). Lo que no se conoce del archivo se conserva.
//!
//! Se lee cada vez antes de cambiar algo, para no pisar lo que otro haya guardado.
use super::equipo::{a_local, a_ms, ahora, id_nuevo, ms};
use crate::modelos::fechas::{Entendido, entender};
use crate::modelos::limite::DIA;
use crate::modelos::pendientes::{Nota, Tarea};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

pub const MAX_TAREA: usize = 500;
pub const MAX_NOTA: usize = 100_000;
const TARDE: i64 = 5 * 60_000; // pasado esto, el recordatorio dice a qué hora era
const RESUMEN_DESDE: i64 = 6 * 60;

#[derive(Clone, Debug, PartialEq)]
pub struct Recordatorio {
    pub id: String,
    pub texto: String,
    /// En minutos de la hora local.
    pub fecha: i64,
    pub tarde: bool,
    /// Cuántas más hay para hoy.
    pub quedan: usize,
}

pub struct Tareas {
    archivo: PathBuf,
    /// Lo último que se eliminó, por si se deshace.
    quitado: Option<(&'static str, Vec<Value>)>,
}

fn entero(v: &Value) -> Option<i64> {
    v.as_f64().map(|n| n as i64)
}
fn tarea(t: &Value) -> Option<Tarea> {
    let fecha = entero(&t["fecha"]).map(a_local);
    Some(Tarea { id: t["id"].as_str()?.into(), texto: t["texto"].as_str()?.into(), fecha, con_hora: t["conHora"] == true && fecha.is_some(), hecha: entero(&t["hecha"]), creada: entero(&t["creada"]).unwrap_or(0) })
}
fn nota(n: &Value) -> Option<Nota> {
    let editada = entero(&n["editada"]).unwrap_or(0);
    Some(Nota { id: n["id"].as_str()?.into(), texto: n["texto"].as_str()?.into(), editada, cuando: a_local(editada) })
}

fn vence(t: &Value) -> Option<i64> {
    t["fecha"].as_f64().map(|f| f as i64).filter(|_| t["hecha"].is_null())
}

impl Tareas {
    pub fn nuevas(carpeta: &Path) -> Tareas {
        Tareas { archivo: carpeta.join("tareas.json"), quitado: None }
    }

    /// None: está pero no se puede leer. No se escribe encima.
    fn leer(&self) -> Option<Value> {
        match fs::read_to_string(&self.archivo) {
            Ok(t) => serde_json::from_str(&t).ok().filter(|v: &Value| v["tareas"].is_array()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(json!({ "tareas": [], "notas": [], "resumen": "" })),
            Err(_) => None,
        }
    }

    /// Se escribe aparte y se cambia de nombre: un corte a medias no daña lo guardado.
    fn escribir(&self, v: &Value) -> bool {
        let nuevo = self.archivo.with_extension("json.tmp");
        let _ = self.archivo.parent().map(fs::create_dir_all);
        serde_json::to_string_pretty(v).is_ok_and(|t| fs::write(&nuevo, t).and_then(|_| fs::rename(&nuevo, &self.archivo)).is_ok())
    }

    fn cambiar(&self, id: &str, f: impl FnOnce(&mut Value)) -> bool {
        let Some(mut v) = self.leer() else { return false };
        let Some(t) = v["tareas"].as_array_mut().and_then(|l| l.iter_mut().find(|t| t["id"] == id)) else { return false };
        f(t);
        self.escribir(&v)
    }

    /// Cuándo cambió el archivo por última vez.
    pub fn fecha(&self) -> Option<std::time::SystemTime> {
        fs::metadata(&self.archivo).and_then(|m| m.modified()).ok()
    }

    pub fn todo(&self) -> Option<(Vec<Tarea>, Vec<Nota>)> {
        let v = self.leer()?;
        let lista = |c: &str| v[c].as_array().cloned().unwrap_or_default();
        let mut notas: Vec<Nota> = lista("notas").iter().filter_map(nota).collect();
        notas.sort_by_key(|n| std::cmp::Reverse(n.editada));
        Some((lista("tareas").iter().filter_map(tarea).collect(), notas))
    }

    /// Lo que quedó anotado. None: no se pudo. dia: a cuál va si el texto no dice ninguno.
    pub fn agregar(&self, texto: &str, dia: Option<i64>) -> Option<Entendido> {
        let e = entender(&texto.chars().take(MAX_TAREA).collect::<String>(), ahora(), dia);
        let mut v = self.leer().filter(|_| !e.texto.is_empty())?;
        let t = json!({ "id": id_nuevo(), "texto": e.texto, "fecha": e.fecha.map(a_ms), "conHora": e.con_hora, "avisada": false, "hecha": null, "creada": ms() });
        v["tareas"].as_array_mut()?.push(t);
        self.escribir(&v).then_some(e)
    }

    pub fn hecha(&self, id: &str) {
        self.cambiar(id, |t| t["hecha"] = ms().into());
    }

    pub fn posponer(&self, id: &str, minutos: i64) {
        self.cambiar(id, |t| {
            t["fecha"] = (ms() + minutos * 60_000).into();
            t["conHora"] = true.into();
            t["avisada"] = false.into();
        });
    }

    /// Pasa a otro día, a la misma hora si tenía. None: queda sin fecha.
    pub fn mover(&self, id: &str, dia: Option<i64>) {
        self.cambiar(id, |t| {
            let con_hora = t["conHora"] == true && dia.is_some();
            let hora = if con_hora { entero(&t["fecha"]).map_or(0, |f| a_local(f).rem_euclid(DIA)) } else { 0 };
            let fecha = dia.map(|d| d * DIA + hora);
            t["fecha"] = fecha.map(a_ms).into();
            t["conHora"] = con_hora.into();
            // Si a esa hora ya pasó, no hay nada que recordar.
            t["avisada"] = (con_hora && fecha.is_some_and(|f| f <= ahora())).into();
        });
    }
    pub fn a_manana(&self, id: &str) {
        self.mover(id, Some(ahora().div_euclid(DIA) + 1));
    }

    /// Si el texto nuevo trae una fecha, la tarea pasa a esa fecha.
    pub fn cambiar_texto(&self, id: &str, texto: &str) {
        let e = entender(&texto.chars().take(MAX_TAREA).collect::<String>(), ahora(), None);
        self.cambiar(id, |t| {
            if !e.texto.is_empty() {
                t["texto"] = e.texto.into();
            }
            if let Some(f) = e.fecha {
                t["fecha"] = a_ms(f).into();
                t["conHora"] = e.con_hora.into();
                t["avisada"] = false.into();
            }
        });
    }
    pub fn desmarcar(&self, id: &str) {
        self.cambiar(id, |t| t["hecha"] = Value::Null);
    }

    // --- Notas ---

    /// Con id None crea una; en blanco no se crea. Devuelve su id.
    pub fn guardar_nota(&self, id: Option<&str>, texto: &str) -> Option<String> {
        let mut v = self.leer()?;
        if !v["notas"].is_array() {
            v["notas"] = json!([]);
        }
        let notas = v["notas"].as_array_mut()?;
        let texto: String = texto.chars().take(MAX_NOTA).collect();
        let id = match id.and_then(|id| notas.iter_mut().find(|n| n["id"] == id)) {
            Some(n) if n["texto"] == texto.as_str() => return n["id"].as_str().map(String::from),
            Some(n) => {
                n["texto"] = texto.into();
                n["editada"] = ms().into();
                n["id"].as_str()?.to_string()
            }
            None if texto.trim().is_empty() => return None,
            None => {
                let nuevo = id_nuevo();
                notas.push(json!({ "id": nuevo, "texto": texto, "editada": ms() }));
                nuevo
            }
        };
        self.escribir(&v).then_some(id)
    }

    // --- Eliminar y deshacer ---

    fn sacar(&mut self, lista: &'static str, cuales: impl Fn(&Value) -> bool) -> usize {
        let Some(mut v) = self.leer() else { return 0 };
        let Some(l) = v[lista].as_array_mut() else { return 0 };
        let (fuera, quedan): (Vec<Value>, Vec<Value>) = l.drain(..).partition(cuales);
        *l = quedan;
        if fuera.is_empty() || !self.escribir(&v) {
            return 0;
        }
        let n = fuera.len();
        self.quitado = Some((lista, fuera));
        n
    }
    pub fn quitar_tarea(&mut self, id: &str) -> bool {
        self.sacar("tareas", |t| t["id"] == id) > 0
    }
    pub fn quitar_nota(&mut self, id: &str) -> bool {
        self.sacar("notas", |n| n["id"] == id) > 0
    }
    pub fn quitar_hechas(&mut self) -> usize {
        self.sacar("tareas", |t| !t["hecha"].is_null())
    }
    pub fn deshacer(&mut self) {
        let Some((lista, fuera)) = self.quitado.take() else { return };
        let Some(mut v) = self.leer() else { return };
        if let Some(l) = v[lista].as_array_mut() {
            let faltan: Vec<Value> = fuera.into_iter().filter(|x| !l.iter().any(|y| y["id"] == x["id"])).collect();
            l.extend(faltan);
            self.escribir(&v);
        }
    }

    /// Cuántas hay para hoy, con las atrasadas.
    pub fn hoy(&self) -> usize {
        self.leer().map_or(0, |v| Tareas::para_hoy(&v))
    }
    /// Sigue pendiente y para el mismo momento.
    pub fn sigue(&self, r: &Recordatorio) -> bool {
        self.leer().is_none_or(|v| v["tareas"].as_array().into_iter().flatten().any(|t| t["id"] == r.id.as_str() && vence(t).is_some_and(|f| a_local(f) == r.fecha)))
    }

    fn para_hoy(v: &Value) -> usize {
        let fin = a_ms((ahora().div_euclid(DIA) + 1) * DIA);
        v["tareas"].as_array().into_iter().flatten().filter(|t| vence(t).is_some_and(|f| f < fin)).count()
    }

    /// (lo que hay que recordar ahora, cuántas hay para hoy si toca el resumen del día).
    /// en_uso: la persona está frente al equipo.
    pub fn revisar(&self, en_uso: bool) -> (Vec<Recordatorio>, Option<usize>) {
        let Some(mut v) = self.leer() else { return (vec![], None) };
        let t = ms();
        let mut vencidas: Vec<Recordatorio> = Vec::new();
        for x in v["tareas"].as_array_mut().into_iter().flatten() {
            if let Some(f) = vence(x).filter(|f| x["conHora"] == true && x["avisada"] != true && *f <= t) {
                x["avisada"] = true.into();
                vencidas.push(Recordatorio { id: x["id"].as_str().unwrap_or("").into(), texto: x["texto"].as_str().unwrap_or("").into(), fecha: a_local(f), tarde: t - f > TARDE, quedan: 0 });
            }
        }
        let hoy = Tareas::para_hoy(&v);
        vencidas.iter_mut().for_each(|r| r.quedan = hoy.saturating_sub(1));
        // Resumen: una vez al día, cuando la persona empieza a usar el equipo.
        let (a, m, d) = crate::modelos::calendario::civil(ahora().div_euclid(DIA));
        let fecha = format!("{a:04}-{m:02}-{d:02}");
        let toca = v["resumen"] != fecha.as_str() && ahora().rem_euclid(DIA) >= RESUMEN_DESDE && en_uso && self.archivo.exists();
        if toca {
            v["resumen"] = fecha.into();
        }
        if (toca || !vencidas.is_empty()) && !self.escribir(&v) {
            return (vec![], None); // se intenta de nuevo en la próxima
        }
        let resumen = (toca && hoy > 0 && vencidas.is_empty()).then_some(hoy);
        (vencidas, resumen)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn en(nombre: &str) -> Tareas {
        let c = std::env::temp_dir().join(format!("orilla-prueba-{nombre}-{}", id_nuevo()));
        fs::create_dir_all(&c).unwrap();
        Tareas::nuevas(&c)
    }

    #[test]
    fn anota_recuerda_una_vez_y_marca() {
        let t = en("anota");
        assert!(t.revisar(true).0.is_empty() && !t.archivo.exists());
        let e = t.agregar("Regar en 1 minuto", None).unwrap();
        assert!(e.con_hora && e.texto == "Regar");
        // Se adelanta la hora para que ya haya vencido.
        let id = t.leer().unwrap()["tareas"][0]["id"].as_str().unwrap().to_string();
        t.cambiar(&id, |x| x["fecha"] = (ms() - 1000).into());
        let (r, resumen) = t.revisar(false);
        assert!(r.len() == 1 && r[0].texto == "Regar" && !r[0].tarde && r[0].quedan == 0 && resumen.is_none());
        assert!(t.revisar(false).0.is_empty());
        t.posponer(&id, 10);
        assert_eq!(t.leer().unwrap()["tareas"][0]["avisada"], false);
        let r = Recordatorio { id: id.clone(), texto: String::new(), fecha: a_local(ms() + 600_000), tarde: false, quedan: 0 };
        t.cambiar(&id, |x| x["fecha"] = a_ms(r.fecha).into());
        assert!(t.sigue(&r));
        t.a_manana(&id);
        assert!(!t.sigue(&r) && t.hoy() == 0);
        assert_eq!(a_local(t.leer().unwrap()["tareas"][0]["fecha"].as_f64().unwrap() as i64).rem_euclid(DIA), r.fecha.rem_euclid(DIA));
        t.hecha(&id);
        assert!(!t.leer().unwrap()["tareas"][0]["hecha"].is_null());
        let _ = fs::remove_dir_all(t.archivo.parent().unwrap());
    }

    #[test]
    fn se_mueven_cambian_borran_y_vuelven() {
        let mut t = en("mueve");
        let hoy = ahora().div_euclid(DIA);
        assert_eq!(t.agregar("Pan", Some(hoy + 3)).unwrap().fecha, Some((hoy + 3) * DIA));
        t.agregar("Dentista mañana a las 9:30", Some(hoy + 3)).unwrap();
        let ver = |t: &Tareas, i: usize| t.todo().unwrap().0[i].clone();
        let (pan, cita) = (ver(&t, 0), ver(&t, 1));
        assert_eq!((cita.texto.as_str(), cita.fecha, cita.con_hora), ("Dentista", Some((hoy + 1) * DIA + 570), true));
        t.mover(&cita.id, Some(hoy + 5));
        assert_eq!(ver(&t, 1).fecha, Some((hoy + 5) * DIA + 570));
        t.mover(&cita.id, None);
        assert!(ver(&t, 1).fecha.is_none() && !ver(&t, 1).con_hora);
        t.cambiar_texto(&pan.id, "Pan integral");
        assert_eq!((ver(&t, 0).texto, ver(&t, 0).fecha), ("Pan integral".into(), pan.fecha));
        t.cambiar_texto(&pan.id, "Pan mañana");
        assert_eq!((ver(&t, 0).texto, ver(&t, 0).dia()), ("Pan".into(), Some(hoy + 1)));
        t.hecha(&pan.id);
        assert_eq!((t.quitar_hechas(), t.todo().unwrap().0.len()), (1, 1));
        t.deshacer();
        assert!(ver(&t, 1).hecha.is_some());
        t.desmarcar(&pan.id);
        assert!(ver(&t, 1).hecha.is_none() && t.quitar_tarea(&cita.id) && !t.quitar_tarea("otra"));
        let _ = fs::remove_dir_all(t.archivo.parent().unwrap());
    }

    #[test]
    fn las_notas_se_guardan_y_en_blanco_no_nacen() {
        let mut t = en("notas");
        assert!(t.guardar_nota(None, "  \n").is_none() && !t.archivo.exists());
        let id = t.guardar_nota(None, "Ideas\nuna").unwrap();
        assert_eq!(t.guardar_nota(Some(&id), "Ideas\ndos").unwrap(), id);
        let n = t.todo().unwrap().1;
        assert!(n.len() == 1 && n[0].texto == "Ideas\ndos" && n[0].editada > 0);
        assert!(t.quitar_nota(&id) && t.todo().unwrap().1.is_empty());
        t.deshacer();
        assert_eq!(t.todo().unwrap().1.len(), 1);
        let _ = fs::remove_dir_all(t.archivo.parent().unwrap());
    }

    #[test]
    fn conserva_lo_que_no_conoce_y_no_pisa_lo_ilegible() {
        let t = en("conserva");
        fs::write(&t.archivo, r#"{"tareas":[],"notas":[{"id":"n","texto":"hola"}],"otra":1}"#).unwrap();
        t.agregar("Pan", None).unwrap();
        let v = t.leer().unwrap();
        assert!(v["otra"] == 1 && v["notas"][0]["texto"] == "hola" && v["tareas"][0]["fecha"].is_null());
        fs::write(&t.archivo, "{ rota").unwrap();
        assert!(t.agregar("Leche", None).is_none());
        assert_eq!(fs::read_to_string(&t.archivo).unwrap(), "{ rota");
        let _ = fs::remove_dir_all(t.archivo.parent().unwrap());
    }
}
