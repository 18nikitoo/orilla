//! Avisos de energía de Windows: el brillo cambió, se enchufó o se desenchufó.
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM};
use windows::Win32::System::Power::{GetSystemPowerStatus, POWERBROADCAST_SETTING, RegisterPowerSettingNotification, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemServices::GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS;
use windows::Win32::UI::WindowsAndMessaging::DEVICE_NOTIFY_WINDOW_HANDLE;

/// La ventana recibe un WM_POWERBROADCAST cada vez que cambia el brillo.
pub fn oir_brillo(ventana: HWND) {
    let _ = unsafe { RegisterPowerSettingNotification(HANDLE(ventana.0), &GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS, DEVICE_NOTIFY_WINDOW_HANDLE) };
}

/// El brillo que trae ese mensaje, si es de brillo.
pub fn brillo_avisado(datos: LPARAM) -> Option<i32> {
    let s = unsafe { (datos.0 as *const POWERBROADCAST_SETTING).as_ref() }?;
    if s.PowerSetting != GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS || s.DataLength < 4 {
        return None;
    }
    Some(unsafe { (s.Data.as_ptr() as *const u32).read_unaligned() }.min(100) as i32)
}

pub fn enchufado() -> u8 {
    let mut e = SYSTEM_POWER_STATUS::default();
    let _ = unsafe { GetSystemPowerStatus(&mut e) };
    e.ACLineStatus
}
