// Wi-Fi y Bluetooth (API oficial de radios de Windows, sin administrador).
using System;
using System.Linq;
using System.Threading;
using Windows.Devices.Bluetooth;
using Windows.Devices.Enumeration;
using Windows.Devices.Radios;
using Windows.Foundation;
using Windows.Networking.Connectivity;

public static class OrillaEspera {
  public static T Esperar<T>(this IAsyncOperation<T> operacion, int ms, string error) {
    var fin = new ManualResetEventSlim();
    operacion.Completed = (o, estado) => fin.Set(); // si ya terminó, avisa de inmediato
    if (!fin.Wait(ms)) throw new Exception(error);
    return operacion.GetResults();
  }
}

public static class OrillaRadios {
  static bool permiso;

  static T Esperar<T>(IAsyncOperation<T> o) { return o.Esperar(10000, "Windows no respondió a tiempo"); }

  static Radio Buscar(RadioKind clase) { return Esperar(Radio.GetRadiosAsync()).FirstOrDefault(r => r.Kind == clase); }

  static string NombreWifi() {
    foreach (var p in NetworkInformation.GetConnectionProfiles())
      if (p.IsWlanConnectionProfile && p.GetNetworkConnectivityLevel() != NetworkConnectivityLevel.None) return p.ProfileName;
    return "";
  }

  // Un aparato: su nombre. Varios: cuántos son.
  static string NombreBluetooth() {
    var nombres = new[] {
      BluetoothDevice.GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus.Connected),
      BluetoothLEDevice.GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus.Connected)
    }.SelectMany(f => Esperar(DeviceInformation.FindAllAsync(f))).Select(d => d.Name)
      .Where(n => !string.IsNullOrEmpty(n)).Distinct(StringComparer.CurrentCultureIgnoreCase).ToList();
    return nombres.Count > 1 ? nombres.Count + " conectados" : nombres.FirstOrDefault() ?? "";
  }

  static OrillaDatos Estado(RadioKind clase, Func<string> nombrar) {
    var radio = Buscar(clase);
    var encendida = radio != null && radio.State == RadioState.On;
    var nombre = "";
    // El nombre es un extra: si falla, igual se informa el estado.
    if (encendida) try { nombre = nombrar(); } catch { }
    return new OrillaDatos { { "hay", radio != null }, { "encendida", encendida }, { "nombre", nombre } };
  }

  static void Fijar(RadioKind clase, string nombre, bool encender) {
    var radio = Buscar(clase);
    if (radio == null) throw new Exception("Este equipo no tiene " + nombre);
    var r = Esperar(radio.SetStateAsync(encender ? RadioState.On : RadioState.Off));
    if (r != RadioAccessStatus.Allowed) throw new Exception("Windows no permitió cambiar " + nombre + " (" + r + ")");
  }

  // Órdenes: leer | wifi <si|no> | bt <si|no>. Siempre responde el estado real.
  public static OrillaDatos Atender(string[] p) {
    if (!permiso) { Esperar(Radio.RequestAccessAsync()); permiso = true; }
    switch (p[0]) {
      case "leer": break;
      case "wifi": Fijar(RadioKind.WiFi, "Wi-Fi", p[1] == "si"); break;
      case "bt": Fijar(RadioKind.Bluetooth, "Bluetooth", p[1] == "si"); break;
      default: throw new Exception("orden desconocida: " + p[0]);
    }
    return new OrillaDatos { { "ok", true }, { "wifi", Estado(RadioKind.WiFi, NombreWifi) }, { "bt", Estado(RadioKind.Bluetooth, NombreBluetooth) } };
  }
}
