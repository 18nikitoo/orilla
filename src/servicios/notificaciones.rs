//! Las notificaciones que guarda Windows. Solo se leen mientras Orilla las muestra: no se
//! guardan ni salen del equipo. Cerrado el panel, solo se cuentan, para el globito.
use super::equipo::a_local;
use super::esperar::esperar;
use super::novedades::{Buzon, Novedad, aparte};
use crate::modelos::notificacion::Notificacion;
use windows::UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus as Permiso};
use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds, UserNotification};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::core::Result;

const ESPERA: u64 = 8000;
/// De 1601, como cuenta Windows, a 1970.
const DE_1601: i64 = 11_644_473_600_000;

fn en_hilo(buzon: &Buzon, f: impl FnOnce(&Buzon) + Send + 'static) {
    let buzon = buzon.clone();
    aparte(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        f(&buzon);
    });
}

/// None: la persona no dio permiso.
fn oidor() -> Result<Option<UserNotificationListener>> {
    let o = UserNotificationListener::Current()?;
    let mut p = o.GetAccessStatus()?;
    if p == Permiso::Unspecified {
        p = esperar(o.RequestAccessAsync()?, ESPERA)?;
    }
    Ok((p == Permiso::Allowed).then_some(o))
}

pub fn contar(buzon: &Buzon) {
    en_hilo(buzon, |b| {
        let cuantas = || -> Result<u32> { oidor()?.map_or(Ok(0), |o| esperar(o.GetNotificationsAsync(NotificationKinds::Toast)?, ESPERA)?.Size()) };
        if let Ok(n) = cuantas() {
            b.mandar(Novedad::Cuenta(n));
        }
    });
}

pub fn leer(buzon: &Buzon) {
    en_hilo(buzon, |b| {
        let todas = || -> Result<Option<Vec<Notificacion>>> {
            let Some(o) = oidor()? else { return Ok(None) };
            Ok(Some(esperar(o.GetNotificationsAsync(NotificationKinds::Toast)?, ESPERA)?.into_iter().filter_map(|n| una(&n).ok()).collect()))
        };
        if let Ok(l) = todas() {
            b.mandar(Novedad::Notificaciones(l));
        }
    });
}

fn una(n: &UserNotification) -> Result<Notificacion> {
    // Si la app ya se desinstaló, no hay de quién decir que es.
    let app = n.AppInfo().ok();
    let id_app = app.as_ref().and_then(|a| a.AppUserModelId().ok()).unwrap_or_default();
    let nombre = app.and_then(|a| a.DisplayInfo().ok()?.DisplayName().ok()).unwrap_or_default();
    let visual = n.Notification()?.Visual()?;
    let textos: Vec<String> = visual.GetBinding(&KnownNotificationBindings::ToastGeneric()?).and_then(|b| b.GetTextElements())
        .map(|l| l.into_iter().filter_map(|t| t.Text().ok()).map(|t| t.to_string_lossy()).filter(|t| !t.trim().is_empty()).collect()).unwrap_or_default();
    let ms = n.CreationTime()?.universal_time / 10_000 - DE_1601;
    let titulo = textos.first().cloned().unwrap_or_default();
    Ok(Notificacion { id: n.Id()?, app: id_app.to_string_lossy(), nombre: nombre.to_string_lossy(), llego: ms, fecha: a_local(ms), titulo, texto: textos.get(1..).unwrap_or_default().join("\n") })
}

pub fn quitar(buzon: &Buzon, ids: Vec<u32>) {
    en_hilo(buzon, move |_| {
        if let Ok(Some(o)) = oidor() {
            ids.into_iter().for_each(|id| { let _ = o.RemoveNotification(id); });
        }
    });
}

pub fn limpiar(buzon: &Buzon) {
    en_hilo(buzon, |_| {
        if let Ok(Some(o)) = oidor() {
            let _ = o.ClearNotifications();
        }
    });
}
