//! Volumen de Windows. Avisa por mensaje a la ventana de control cuando lo cambia
//! otro (las teclas, unos audífonos) o cuando se empieza a escuchar por otra salida.
use crate::ventanas::control::{Control, SALIDA, VOLUMEN};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::Endpoints::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::core::{GUID, HRESULT, HSTRING, IUnknown, PCWSTR, Result, implement, interface};

const NOMBRE: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xA45C254E_DF1C_4EFD_8020_67D146A850E0), pid: 14 };

/// Firma los cambios que hace Orilla, para no avisarse a sí misma.
const PROPIO: GUID = GUID::from_u128(0x6f72696c_6c61_4a1b_9c02_1f0a7d5e33c1);

#[implement(IAudioEndpointVolumeCallback)]
struct Oido(Control);

impl IAudioEndpointVolumeCallback_Impl for Oido_Impl {
    fn OnNotify(&self, datos: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        let Some(d) = (unsafe { datos.as_ref() }) else { return Ok(()) };
        if d.guidEventContext != PROPIO {
            self.0.avisar(VOLUMEN, (d.fMasterVolume * 100.0).round() as usize, d.bMuted.as_bool() as isize);
        }
        Ok(())
    }
}

#[implement(IMMNotificationClient)]
struct Salidas(Control);

impl IMMNotificationClient_Impl for Salidas_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> { Ok(()) }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn OnDefaultDeviceChanged(&self, flujo: EDataFlow, rol: ERole, _: &PCWSTR) -> Result<()> {
        if flujo == eRender && rol == eMultimedia {
            self.0.avisar(SALIDA, 0, 0);
        }
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> { Ok(()) }
}

/// Lo que usa la propia Configuración de Windows para elegir la salida de audio.
#[interface("F8679F50-850A-41CF-9C72-430F290290C8")]
unsafe trait IPolicyConfig: IUnknown {
    fn _a(&self) -> HRESULT;
    fn _b(&self) -> HRESULT;
    fn _c(&self) -> HRESULT;
    fn _d(&self) -> HRESULT;
    fn _e(&self) -> HRESULT;
    fn _f(&self) -> HRESULT;
    fn _g(&self) -> HRESULT;
    fn _h(&self) -> HRESULT;
    fn _i(&self) -> HRESULT;
    fn _j(&self) -> HRESULT;
    fn elegir(&self, id: PCWSTR, rol: ERole) -> HRESULT;
}
const ELECTOR: GUID = GUID::from_u128(0x870AF99C_171D_4F9E_AF0D_E63DF40C2BC9);

/// Parlantes, audífonos…
#[derive(Clone, Debug, PartialEq)]
pub struct Salida {
    pub id: String,
    pub nombre: String,
    pub actual: bool,
}

pub struct Audio {
    aparatos: IMMDeviceEnumerator,
    /// Windows no guarda su propia referencia: si se suelta, avisa a memoria liberada y el programa se cae.
    salidas: IMMNotificationClient,
    oido: IAudioEndpointVolumeCallback,
    volumen: Option<IAudioEndpointVolume>,
}

impl Audio {
    pub fn nuevo(control: Control) -> Result<Audio> {
        unsafe {
            let aparatos: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let salidas: IMMNotificationClient = Salidas(control).into();
            aparatos.RegisterEndpointNotificationCallback(&salidas)?;
            let mut a = Audio { aparatos, salidas, oido: Oido(control).into(), volumen: None };
            a.conectar();
            Ok(a)
        }
    }

    /// Se engancha a la salida de audio de ahora. Puede no haber ninguna.
    pub fn conectar(&mut self) {
        unsafe {
            if let Some(v) = self.volumen.take() {
                let _ = v.UnregisterControlChangeNotify(&self.oido);
            }
            self.volumen = self.aparatos.GetDefaultAudioEndpoint(eRender, eMultimedia).and_then(|d| d.Activate(CLSCTX_ALL, None)).ok();
            if let Some(v) = &self.volumen {
                let _ = v.RegisterControlChangeNotify(&self.oido);
            }
        }
    }

    /// Por dónde se puede escuchar ahora.
    pub fn salidas(&self) -> Vec<Salida> {
        let id = |d: &IMMDevice| unsafe { d.GetId().ok().map(|p| { let t = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as _)); t }) }.unwrap_or_default();
        let nombre = |d: &IMMDevice| unsafe {
            let mut v = d.OpenPropertyStore(STGM_READ)?.GetValue(&NOMBRE)?;
            let t = PropVariantToStringAlloc(&v).map(|p| { let t = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as _)); t });
            let _ = PropVariantClear(&mut v);
            t
        };
        let todas = || -> Result<Vec<Salida>> {
            unsafe {
                let actual = self.aparatos.GetDefaultAudioEndpoint(eRender, eMultimedia).map(|d| id(&d)).unwrap_or_default();
                let l = self.aparatos.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
                (0..l.GetCount()?).map(|i| {
                    let d = l.Item(i)?;
                    let id = id(&d);
                    Ok(Salida { nombre: nombre(&d).unwrap_or_default(), actual: id == actual, id })
                }).collect()
            }
        };
        todas().unwrap_or_default()
    }

    pub fn elegir(&self, id: &str) {
        let id = HSTRING::from(id);
        unsafe {
            if let Ok(p) = CoCreateInstance::<_, IPolicyConfig>(&ELECTOR, None, CLSCTX_ALL) {
                for rol in [eConsole, eMultimedia, eCommunications] {
                    let _ = p.elegir(PCWSTR(id.as_ptr()), rol);
                }
            }
        }
    }

    /// (0 a 100, silenciado)
    pub fn leer(&self) -> Option<(i32, bool)> {
        let v = self.volumen.as_ref()?;
        unsafe { Some(((v.GetMasterVolumeLevelScalar().ok()? * 100.0).round() as i32, v.GetMute().ok()?.as_bool())) }
    }

    /// Subirlo también quita el silencio.
    pub fn fijar(&self, valor: i32) {
        let Some(v) = &self.volumen else { return };
        unsafe {
            let _ = v.SetMasterVolumeLevelScalar(valor as f32 / 100.0, &PROPIO);
            if valor > 0 && v.GetMute().is_ok_and(|m| m.as_bool()) {
                let _ = v.SetMute(false, &PROPIO);
            }
        }
    }

    pub fn silenciar(&self, si: bool) {
        if let Some(v) = &self.volumen {
            let _ = unsafe { v.SetMute(si, &PROPIO) };
        }
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        unsafe {
            if let Some(v) = &self.volumen {
                let _ = v.UnregisterControlChangeNotify(&self.oido);
            }
            let _ = self.aparatos.UnregisterEndpointNotificationCallback(&self.salidas);
        }
    }
}
