//! Wi-Fi y Bluetooth, con las funciones oficiales de Windows. Prender una radio tarda:
//! va en su propio hilo.
use super::esperar::esperar;
use super::novedades::{Buzon, Novedad, aparte};
use std::sync::mpsc::{Sender, channel};
use windows::Devices::Bluetooth::{BluetoothConnectionStatus, BluetoothDevice, BluetoothLEDevice};
use windows::Devices::Enumeration::DeviceInformation;
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
use windows::Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::core::Result;

const ESPERA: u64 = 10_000;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Una {
    pub hay: bool,
    pub encendida: bool,
    pub nombre: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Radios {
    pub wifi: Una,
    pub bt: Una,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cual {
    Wifi,
    Bluetooth,
}

enum Orden {
    Leer,
    Fijar(Cual, bool),
}

pub struct Mando(Sender<Orden>);

impl Mando {
    pub fn nuevo(buzon: Buzon) -> Mando {
        let (envia, recibe) = channel();
        aparte(move || {
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            let _ = Radio::RequestAccessAsync().and_then(|o| esperar(o, ESPERA));
            while let Ok(orden) = recibe.recv() {
                if let Orden::Fijar(cual, si) = orden {
                    let _ = fijar(cual, si);
                }
                buzon.mandar(Novedad::Radios(leer().ok()));
            }
        });
        Mando(envia)
    }
    pub fn leer(&self) {
        let _ = self.0.send(Orden::Leer);
    }
    /// Contesta el estado real, haya resultado o no.
    pub fn fijar(&self, cual: Cual, si: bool) {
        let _ = self.0.send(Orden::Fijar(cual, si));
    }
}

fn buscar(clase: RadioKind) -> Result<Option<Radio>> {
    Ok(esperar(Radio::GetRadiosAsync()?, ESPERA)?.into_iter().find(|r| r.Kind().is_ok_and(|k| k == clase)))
}

fn fijar(cual: Cual, si: bool) -> Result<bool> {
    let clase = if cual == Cual::Wifi { RadioKind::WiFi } else { RadioKind::Bluetooth };
    let Some(r) = buscar(clase)? else { return Ok(false) };
    Ok(esperar(r.SetStateAsync(if si { RadioState::On } else { RadioState::Off })?, ESPERA)? == RadioAccessStatus::Allowed)
}

fn leer() -> Result<Radios> {
    Ok(Radios { wifi: una(RadioKind::WiFi, nombre_wifi)?, bt: una(RadioKind::Bluetooth, nombre_bluetooth)? })
}

fn una(clase: RadioKind, nombrar: fn() -> Result<String>) -> Result<Una> {
    let radio = buscar(clase)?;
    let encendida = radio.as_ref().is_some_and(|r| r.State().is_ok_and(|s| s == RadioState::On));
    // El nombre es un extra: si falla, igual se informa el estado.
    let nombre = if encendida { nombrar().unwrap_or_default() } else { String::new() };
    Ok(Una { hay: radio.is_some(), encendida, nombre })
}

fn nombre_wifi() -> Result<String> {
    for p in NetworkInformation::GetConnectionProfiles()? {
        if p.IsWlanConnectionProfile()? && p.GetNetworkConnectivityLevel()? != NetworkConnectivityLevel::None {
            return Ok(p.ProfileName()?.to_string_lossy());
        }
    }
    Ok(String::new())
}

/// Un aparato: su nombre. Varios: cuántos son.
fn nombre_bluetooth() -> Result<String> {
    let mut nombres: Vec<String> = vec![];
    for filtro in [BluetoothDevice::GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus::Connected)?, BluetoothLEDevice::GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus::Connected)?] {
        for d in esperar(DeviceInformation::FindAllAsyncAqsFilter(&filtro)?, ESPERA)? {
            let n = d.Name()?.to_string_lossy();
            if !n.is_empty() && !nombres.iter().any(|x| x.to_lowercase() == n.to_lowercase()) {
                nombres.push(n);
            }
        }
    }
    Ok(if nombres.len() > 1 { format!("{} conectados", nombres.len()) } else { nombres.pop().unwrap_or_default() })
}
