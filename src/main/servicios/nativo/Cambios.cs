// Avisa a Orilla cuando el volumen o el brillo cambian desde afuera: las teclas del
// notebook, unos audífonos, la Configuración de Windows. Lo que cambia Orilla no cuenta.
// Mientras tanto esconde el aviso del propio Windows, que diría lo mismo.
using System;
using System.Management;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

[ComVisible(true), Guid("657804FA-D6AD-4496-8A60-352752AF4F89"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
public interface IAudioEndpointVolumeCallback { [PreserveSig] int OnNotify(IntPtr datos); }

[ComVisible(true), ClassInterface(ClassInterfaceType.None)]
public class OrillaOidoVolumen : IAudioEndpointVolumeCallback {
  // datos: quién lo cambió (Guid), silencio (int), valor (float)
  public int OnNotify(IntPtr datos) {
    try {
      if ((Guid)Marshal.PtrToStructure(datos, typeof(Guid)) == OrillaAudio.Contexto) return 0;
      var valor = BitConverter.ToSingle(BitConverter.GetBytes(Marshal.ReadInt32(datos, 20)), 0);
      OrillaCambios.Avisar("volumen", (int)Math.Round(valor * 100), Marshal.ReadInt32(datos, 16) != 0);
    } catch { }
    return 0;
  }
}

public static class OrillaCambios {
  delegate void AlEvento(IntPtr gancho, uint evento, IntPtr h, int objeto, int hijo, uint hilo, uint cuando);
  [StructLayout(LayoutKind.Sequential)] struct RECT { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential)] struct MSG { public IntPtr h; public uint m; public IntPtr w, l; public uint t; public int x, y; }
  [StructLayout(LayoutKind.Sequential)] struct ENERGIA { public byte enchufe, bateria, pct, ahorro; public int resta, total; }
  [DllImport("user32.dll")] static extern int GetMessage(out MSG m, IntPtr h, uint a, uint b);
  [DllImport("user32.dll")] static extern IntPtr DispatchMessage(ref MSG m);
  [DllImport("user32.dll")] static extern IntPtr SetTimer(IntPtr h, IntPtr id, uint ms, IntPtr fn);
  [DllImport("user32.dll")] static extern IntPtr SetWinEventHook(uint desde, uint hasta, IntPtr m, AlEvento fn, uint pid, uint hilo, uint opciones);
  [DllImport("user32.dll")] static extern bool UnhookWinEvent(IntPtr g);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string c, string t);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool ShowWindowAsync(IntPtr h, int c);
  [DllImport("user32.dll")] static extern int GetSystemMetrics(int i);
  [DllImport("kernel32.dll")] static extern bool GetSystemPowerStatus(out ENERGIA e);

  const uint MOSTRADA = 0x8002, MOVIDA = 0x800B;
  const int VIGENCIA = 2500; // ms que un cambio justifica esconder el aviso de Windows

  static Thread hilo;
  static volatile bool ocultar;
  static volatile int ultimoCambio = Environment.TickCount - 60000;
  static IntPtr aviso; // la ventana del aviso de Windows, una vez que se vio

  static int Hace(int cuando) { return unchecked(Environment.TickCount - cuando); }

  // Orden: vigilar <0|1: esconder el aviso de Windows>
  public static OrillaDatos Atender(string[] p) {
    if (p[0] != "vigilar") throw new Exception("orden desconocida: " + p[0]);
    ocultar = p[1] == "1";
    if (hilo == null) {
      hilo = new Thread(Vigilar, 512 * 1024) { IsBackground = true };
      hilo.SetApartmentState(ApartmentState.MTA);
      hilo.Start();
    }
    return new OrillaDatos { { "ok", true } };
  }

  internal static void Avisar(string tipo, int valor, bool silencio) {
    ultimoCambio = Environment.TickCount;
    Esconder(aviso);
    OrillaPrograma.Responder("cambio", new OrillaDatos { { "ok", true }, { "tipo", tipo }, { "valor", valor }, { "silencio", silencio } });
  }

  static void Vigilar() {
    AlEvento fn = (g, e, h, objeto, hijo, t, c) => { if (objeto == 0 && EsAviso(h)) { aviso = h; Esconder(h); } };
    var ganchos = new IntPtr[2];
    uint explorador = 0;
    OirBrillo();
    // Cada tanto: ¿otra salida de audio?, ¿se reinició el Explorador?, ¿se enchufó?
    Action revisar = () => {
      try { OirVolumen(); } catch { } // sin salida de audio por ahora
      Enchufe();
      uint pid;
      GetWindowThreadProcessId(FindWindow("Shell_TrayWnd", null), out pid);
      if (pid == explorador) return;
      explorador = pid;
      foreach (var g in ganchos) if (g != IntPtr.Zero) UnhookWinEvent(g);
      ganchos[0] = pid == 0 ? IntPtr.Zero : SetWinEventHook(MOSTRADA, MOSTRADA, IntPtr.Zero, fn, pid, 0, 0);
      ganchos[1] = pid == 0 ? IntPtr.Zero : SetWinEventHook(MOVIDA, MOVIDA, IntPtr.Zero, fn, pid, 0, 0);
    };
    revisar();
    SetTimer(IntPtr.Zero, IntPtr.Zero, 2000, IntPtr.Zero);
    MSG m;
    while (GetMessage(out m, IntPtr.Zero, 0, 0) > 0) {
      if (m.m == 0x113) revisar(); // WM_TIMER
      else DispatchMessage(ref m);
    }
    GC.KeepAlive(fn);
  }

  // --- Volumen: Windows avisa por cada salida de audio ---
  static readonly OrillaOidoVolumen oido = new OrillaOidoVolumen();
  static IAudioEndpointVolume oyendo;
  static string salida;
  static void OirVolumen() {
    var id = OrillaAudio.IdActual();
    if (id == salida) return;
    if (oyendo != null) { try { oyendo.UnregisterControlChangeNotify(oido); } catch { } }
    oyendo = OrillaAudio.Vol();
    Marshal.ThrowExceptionForHR(oyendo.RegisterControlChangeNotify(oido));
    salida = id;
  }

  // --- Brillo ---
  static ManagementEventWatcher brillo;
  static void OirBrillo() {
    try {
      brillo = new ManagementEventWatcher(new ManagementScope("root\\WMI"), new EventQuery("SELECT * FROM WmiMonitorBrightnessEvent"));
      brillo.EventArrived += (s, e) => {
        Enchufe();
        // Orilla lo cambió, o Windows al enchufar o desenchufar.
        if (Hace(OrillaBrillo.UltimoPropio) < 1000 || Hace(cambioEnchufe) < 3000) return;
        Avisar("brillo", Convert.ToInt32(e.NewEvent["Brightness"]), false);
      };
      brillo.Start();
    } catch { } // pantalla sin control de brillo
  }
  static int enchufe = -1;
  static volatile int cambioEnchufe = Environment.TickCount - 60000;
  static void Enchufe() {
    ENERGIA e;
    if (!GetSystemPowerStatus(out e) || e.enchufe == enchufe) return;
    if (enchufe >= 0) cambioEnchufe = Environment.TickCount;
    enchufe = e.enchufe;
  }

  // --- El aviso de Windows: una ventana chica del Explorador, abajo al centro ---
  static bool EsAviso(IntPtr h) {
    if (h == aviso) return true;
    var s = new StringBuilder(64);
    GetClassName(h, s, 64);
    RECT r;
    if (s.ToString() != "XamlExplorerHostIslandWindow" || !GetWindowRect(h, out r)) return false;
    int ancho = GetSystemMetrics(0), alto = GetSystemMetrics(1);
    return r.r > r.l && r.r - r.l < ancho * 0.35 && r.b - r.t < alto * 0.2 && r.t > alto * 0.75 && Math.Abs((r.l + r.r) / 2 - ancho / 2) < ancho * 0.05;
  }
  // Solo si acaba de cambiar algo: esa ventana también puede mostrar otros avisos.
  static void Esconder(IntPtr h) {
    if (ocultar && h != IntPtr.Zero && Hace(ultimoCambio) < VIGENCIA && IsWindowVisible(h)) ShowWindowAsync(h, 0);
  }
}
