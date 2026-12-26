// Volumen, brillo, pantalla completa y ventanas abiertas.
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Management;
using System.Runtime.InteropServices;

public static class OrillaSistema {
  static int Porcentaje(string s) { return Math.Max(0, Math.Min(100, int.Parse(s))); }

  // Órdenes: vol-get | vol-set <0-100> | vol-mute | bri-get | bri-set <0-100>
  //          salidas | salida <id>: por dónde suena
  //          pantalla <pid de Orilla> (<x> <y> <ancho> <alto>)...
  //          ventanas | v-frente | v-traer <h> | v-minimizar <h> | v-cerrar <h> | icono <AppID> | fondo
  public static OrillaDatos Atender(string[] p) {
    var r = new OrillaDatos { { "ok", true } };
    switch (p[0]) {
      case "vol-get": r["valor"] = (int)Math.Round(OrillaAudio.Volumen * 100); r["silencio"] = OrillaAudio.Silencio; break;
      case "vol-set":
        var v = Porcentaje(p[1]);
        OrillaAudio.Volumen = v / 100f;
        if (v > 0 && OrillaAudio.Silencio) OrillaAudio.Silencio = false;
        break;
      case "vol-mute": OrillaAudio.Silencio = !OrillaAudio.Silencio; r["silencio"] = OrillaAudio.Silencio; break;
      case "bri-get": r["valor"] = OrillaBrillo.Leer(); break;
      case "bri-set": OrillaBrillo.Fijar(Porcentaje(p[1])); break;
      case "salidas": r["salidas"] = OrillaAudio.Salidas(); break;
      case "salida": OrillaAudio.ElegirSalida(p[1]); break;
      case "pantalla":
        var zonas = new Rectangle[(p.Length - 2) / 4];
        for (int i = 0; i < zonas.Length; i++) zonas[i] = new Rectangle(int.Parse(p[2 + i * 4]), int.Parse(p[3 + i * 4]), int.Parse(p[4 + i * 4]), int.Parse(p[5 + i * 4]));
        r["completa"] = OrillaPantalla.Completa(uint.Parse(p[1]));
        r["tapadas"] = OrillaVentanas.Tapadas(uint.Parse(p[1]), zonas);
        break;
      case "fondo": r["apps"] = OrillaVentanas.DeFondo(); break;
      case "ventanas": r["ventanas"] = OrillaVentanas.Lista(); break;
      case "v-frente": r["h"] = OrillaVentanas.AlFrente(); break;
      case "v-traer": r["hecho"] = OrillaVentanas.Traer(long.Parse(p[1])); break;
      case "v-minimizar": r["hecho"] = OrillaVentanas.Minimizar(long.Parse(p[1])); break;
      case "v-cerrar": r["hecho"] = OrillaVentanas.Cerrar(long.Parse(p[1])); break;
      case "icono": r["png"] = OrillaVentanas.Icono(string.Join(" ", p, 1, p.Length - 1)); break;
      default: throw new Exception("orden desconocida: " + p[0]);
    }
    return r;
  }
}

public static class OrillaBrillo {
  static ManagementObject metodos;
  internal static volatile int UltimoPropio = Environment.TickCount - 60000; // cuándo lo cambió Orilla

  static ManagementObject Primero(string clase) {
    using (var b = new ManagementObjectSearcher("root\\WMI", "SELECT * FROM " + clase))
    using (var lista = b.Get())
      foreach (ManagementObject o in lista) return o;
    throw new Exception("Esta pantalla no permite cambiar el brillo");
  }
  public static int Leer() { using (var o = Primero("WmiMonitorBrightness")) return Convert.ToInt32(o["CurrentBrightness"]); }
  public static void Fijar(int valor) {
    UltimoPropio = Environment.TickCount;
    if (metodos == null) metodos = Primero("WmiMonitorBrightnessMethods");
    try { metodos.InvokeMethod("WmiSetBrightness", new object[] { (uint)0, (byte)valor }); }
    catch { metodos = null; throw; } // cambió la pantalla: la próxima vez se busca de nuevo
  }
}

[Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IAudioEndpointVolume {
  int RegisterControlChangeNotify(IAudioEndpointVolumeCallback c);
  int UnregisterControlChangeNotify(IAudioEndpointVolumeCallback c);
  int _c(); int _d();
  int SetMasterVolumeLevelScalar(float fLevel, ref Guid pguidEventContext);
  int _e();
  int GetMasterVolumeLevelScalar(out float pfLevel);
  int _f(); int _g(); int _h(); int _i();
  int SetMute([MarshalAs(UnmanagedType.Bool)] bool bMute, ref Guid pguidEventContext);
  int GetMute(out bool pbMute);
}
[Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDevice {
  int Activate(ref Guid id, int clsCtx, int activationParams, out IAudioEndpointVolume aev);
  int OpenPropertyStore(int acceso, out OrillaVentanas.IPropertyStore s);
  int GetId([MarshalAs(UnmanagedType.LPWStr)] out string id);
}
[Guid("0BD7A1BE-7A1A-44DB-8397-CC5392387B5E"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDeviceCollection {
  int GetCount(out uint n);
  int Item(uint i, out IMMDevice d);
}
[Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDeviceEnumerator {
  int EnumAudioEndpoints(int dataFlow, int estados, out IMMDeviceCollection lista);
  int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice endpoint);
}
[ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class MMDeviceEnumeratorComObject { }
// Lo que usa la propia Configuración de Windows para elegir la salida de audio.
[Guid("F8679F50-850A-41CF-9C72-430F290290C8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IPolicyConfig {
  int _a(); int _b(); int _c(); int _d(); int _e(); int _f(); int _g(); int _h(); int _i(); int _j();
  int SetDefaultEndpoint([MarshalAs(UnmanagedType.LPWStr)] string id, int rol);
}
[ComImport, Guid("870AF99C-171D-4F9E-AF0D-E63DF40C2BC9")] class PolicyConfigClient { }

public static class OrillaAudio {
  internal static Guid Contexto = Guid.NewGuid(); // firma los cambios que hace Orilla
  static IMMDevice Actual() {
    IMMDevice dev;
    Marshal.ThrowExceptionForHR(((IMMDeviceEnumerator)new MMDeviceEnumeratorComObject()).GetDefaultAudioEndpoint(0, 1, out dev));
    return dev;
  }
  static string Id(IMMDevice d) { string id; Marshal.ThrowExceptionForHR(d.GetId(out id)); return id; }

  internal static string IdActual() { return Id(Actual()); }

  // Parlantes, audífonos… conectados ahora.
  public static List<OrillaDatos> Salidas() {
    var actual = Id(Actual());
    IMMDeviceCollection todas; uint n;
    Marshal.ThrowExceptionForHR(((IMMDeviceEnumerator)new MMDeviceEnumeratorComObject()).EnumAudioEndpoints(0, 1, out todas));
    todas.GetCount(out n);
    var lista = new List<OrillaDatos>();
    for (uint i = 0; i < n; i++) {
      IMMDevice d; OrillaVentanas.IPropertyStore s;
      if (todas.Item(i, out d) != 0 || d.OpenPropertyStore(0, out s) != 0) continue;
      var id = Id(d);
      lista.Add(new OrillaDatos { { "id", id }, { "nombre", OrillaVentanas.Texto(s, "A45C254E-DF1C-4EFD-8020-67D146A850E0", 14) }, { "actual", id == actual } });
    }
    return lista;
  }
  public static void ElegirSalida(string id) {
    var p = (IPolicyConfig)new PolicyConfigClient();
    for (int rol = 0; rol < 3; rol++) Marshal.ThrowExceptionForHR(p.SetDefaultEndpoint(id, rol));
  }

  internal static IAudioEndpointVolume Vol() {
    var dev = Actual();
    IAudioEndpointVolume epv = null;
    var id = typeof(IAudioEndpointVolume).GUID;
    Marshal.ThrowExceptionForHR(dev.Activate(ref id, 23, 0, out epv));
    return epv;
  }
  public static float Volumen {
    get { float v; Marshal.ThrowExceptionForHR(Vol().GetMasterVolumeLevelScalar(out v)); return v; }
    set { Marshal.ThrowExceptionForHR(Vol().SetMasterVolumeLevelScalar(value, ref Contexto)); }
  }
  public static bool Silencio {
    get { bool m; Marshal.ThrowExceptionForHR(Vol().GetMute(out m)); return m; }
    set { Marshal.ThrowExceptionForHR(Vol().SetMute(value, ref Contexto)); }
  }
}


// ¿La ventana activa ocupa toda la pantalla? (video, juego, presentación)
public static class OrillaPantalla {
  [StructLayout(LayoutKind.Sequential)] struct RECT { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential)] struct MONITORINFO { public int cbSize; public RECT rcMonitor; public RECT rcWork; public uint dwFlags; }
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern IntPtr MonitorFromWindow(IntPtr h, uint f);
  [DllImport("user32.dll")] static extern bool GetMonitorInfo(IntPtr m, ref MONITORINFO i);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, System.Text.StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool IsZoomed(IntPtr h);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] static extern int GetWindowLong(IntPtr h, int i);
  const int GWL_STYLE = -16, WS_CAPTION = 0xC00000, WS_THICKFRAME = 0x40000;

  // Las de Orilla (propio) no cuentan: Windows + Tab también cubre todo.
  public static bool Completa(uint propio) {
    var h = GetForegroundWindow();
    uint pid;
    if (h == IntPtr.Zero || GetWindowThreadProcessId(h, out pid) == 0 || pid == propio) return false;
    // Una ventana maximizada también cubre la pantalla, pero conserva su marco.
    if (IsZoomed(h) && (GetWindowLong(h, GWL_STYLE) & (WS_CAPTION | WS_THICKFRAME)) != 0) return false;
    var c = new System.Text.StringBuilder(128); GetClassName(h, c, 128);
    var clase = c.ToString();
    // El escritorio y las pantallas del sistema también miden toda la pantalla.
    if (clase == "Progman" || clase == "WorkerW" || clase == "Windows.UI.Core.CoreWindow" || clase == "XamlExplorerHostIslandWindow" || clase == "ForegroundStaging") return false;
    var m = new MONITORINFO(); m.cbSize = Marshal.SizeOf(typeof(MONITORINFO));
    var mon = MonitorFromWindow(h, 2);
    GetMonitorInfo(mon, ref m);
    if ((m.dwFlags & 1) == 0) return false; // solo la pantalla principal
    RECT r; GetWindowRect(h, out r);
    return r.l <= m.rcMonitor.l && r.t <= m.rcMonitor.t && r.r >= m.rcMonitor.r && r.b >= m.rcMonitor.b;
  }
}
