// Ventanas abiertas de Windows para el dock: listarlas, traerlas al frente,
// minimizarlas y cerrarlas.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;

public static class OrillaVentanas {
  delegate bool Recorrer(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(Recorrer fn, IntPtr l);
  [DllImport("user32.dll")] static extern bool IsWindow(IntPtr h);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] static extern IntPtr GetWindow(IntPtr h, uint c);
  [DllImport("user32.dll")] static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] static extern bool ShowWindowAsync(IntPtr h, int c);
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] static extern uint SendInput(uint n, INPUT[] i, int t);
  [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h, int a, out int v, int t);
  [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint a, bool her, uint pid);
  [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern bool QueryFullProcessImageName(IntPtr p, uint f, StringBuilder s, ref int n);
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern int GetApplicationUserModelId(IntPtr p, ref int n, StringBuilder s);

  [StructLayout(LayoutKind.Sequential)] struct MOUSEINPUT { public int dx, dy; public uint datos, flags, tiempo; public IntPtr extra; }
  [StructLayout(LayoutKind.Sequential)] struct INPUT { public uint tipo; public MOUSEINPUT raton; }

  // --- AppUserModelID de una ventana ---
  [StructLayout(LayoutKind.Sequential, Pack = 4)] internal struct PROPERTYKEY { public Guid id; public uint pid; }
  [StructLayout(LayoutKind.Sequential)] internal struct PROPVARIANT { public ushort vt, r1, r2, r3; public IntPtr p; public IntPtr p2; }
  [ComImport, Guid("886d8eeb-8cf2-4446-8d02-cdba1dbdcf99"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
  internal interface IPropertyStore {
    [PreserveSig] int GetCount(out uint n);
    [PreserveSig] int GetAt(uint i, out PROPERTYKEY k);
    [PreserveSig] int GetValue(ref PROPERTYKEY k, out PROPVARIANT v);
  }
  [DllImport("shell32.dll")] static extern int SHGetPropertyStoreForWindow(IntPtr h, ref Guid iid, [MarshalAs(UnmanagedType.Interface)] out IPropertyStore s);
  [DllImport("ole32.dll")] static extern int PropVariantClear(ref PROPVARIANT v);

  static string AppIdVentana(IntPtr h) {
    IPropertyStore s;
    var iid = new Guid("886d8eeb-8cf2-4446-8d02-cdba1dbdcf99");
    if (SHGetPropertyStoreForWindow(h, ref iid, out s) != 0 || s == null) return "";
    return Texto(s, "9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3", 5);
  }

  // Una propiedad de texto. Suelta el almacén al terminar.
  internal static string Texto(IPropertyStore s, string id, uint pid) {
    try {
      var k = new PROPERTYKEY { id = new Guid(id), pid = pid };
      PROPVARIANT v;
      if (s.GetValue(ref k, out v) != 0) return "";
      var t = v.vt == 31 ? Marshal.PtrToStringUni(v.p) : "";
      PropVariantClear(ref v);
      return t ?? "";
    } finally { Marshal.ReleaseComObject(s); }
  }

  static readonly Dictionary<string, string> programas = new Dictionary<string, string>();
  static string Programa(string exe) {
    string n;
    lock (programas) if (programas.TryGetValue(exe, out n)) return n;
    try { n = FileVersionInfo.GetVersionInfo(exe).FileDescription; } catch { }
    if (string.IsNullOrWhiteSpace(n)) n = Path.GetFileNameWithoutExtension(exe);
    lock (programas) return programas[exe] = n.Trim();
  }

  // ¿Es una ventana de verdad, de las que irían en la barra de tareas? ex: su estilo.
  // todos: también las de otros escritorios virtuales, que Windows mantiene ocultas.
  static bool EsDeApp(IntPtr h, out int ex, bool todos = false) {
    ex = 0;
    if (!IsWindowVisible(h)) return false;
    ex = GetWindowLong(h, -20);
    bool deApp = (ex & 0x40000) != 0; // WS_EX_APPWINDOW
    if (!deApp && ((ex & 0x80) != 0 || GetWindow(h, 4) != IntPtr.Zero)) return false; // herramienta o secundaria
    if ((ex & 0x8000000) != 0) return false; // WS_EX_NOACTIVATE
    int oculta;
    if (DwmGetWindowAttribute(h, 14, out oculta, 4) == 0 && oculta != 0 && !(todos && oculta == 2 && OrillaEscritorios.De(h) != Guid.Empty)) return false;
    var c = new StringBuilder(128); GetClassName(h, c, 128);
    var clase = c.ToString();
    return clase != "Progman" && clase != "WorkerW" && clase != "Shell_TrayWnd";
  }

  // Programa y AppUserModelID de un proceso ("" si no se puede saber).
  static void DeProceso(uint pid, out string exe, out string appId) {
    exe = appId = "";
    var p = OpenProcess(0x1000, false, pid);
    if (p == IntPtr.Zero) return;
    int n = 1024; var s = new StringBuilder(n);
    if (QueryFullProcessImageName(p, 0, s, ref n)) exe = s.ToString();
    n = 512; s = new StringBuilder(n);
    if (GetApplicationUserModelId(p, ref n, s) == 0) appId = s.ToString();
    CloseHandle(p);
  }

  [StructLayout(LayoutKind.Sequential)] struct RECT { public int l, t, r, b; }
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);

  // Para cada zona de la pantalla (en píxeles): ¿hay una ventana encima?
  // Las de Orilla (propio) no cuentan, ni las capas transparentes de otras apps.
  public static bool[] Tapadas(uint propio, Rectangle[] zonas) {
    var r = new bool[zonas.Length];
    EnumWindows((h, l) => {
      int ex; RECT v; uint pid;
      if (!EsDeApp(h, out ex) || IsIconic(h) || (ex & 0x80008) == 0x80008) return true;
      GetWindowThreadProcessId(h, out pid);
      if (pid == propio || !GetWindowRect(h, out v)) return true;
      var rect = Rectangle.FromLTRB(v.l, v.t, v.r, v.b);
      for (int i = 0; i < zonas.Length; i++) r[i] |= rect.IntersectsWith(zonas[i]);
      return true;
    }, IntPtr.Zero);
    return r;
  }

  [DllImport("shell32.dll", CharSet = CharSet.Unicode)] static extern int SHGetKnownFolderPath(ref Guid id, uint f, IntPtr t, out IntPtr ruta);

  // "{id de carpeta}\\algo.exe" -> ruta completa.
  static string Ruta(string guardada) {
    Guid id; IntPtr p;
    var fin = guardada.IndexOf('}');
    if (fin < 0 || !Guid.TryParse(guardada.Substring(0, fin + 1), out id) || SHGetKnownFolderPath(ref id, 0, IntPtr.Zero, out p) != 0) return guardada;
    var carpeta = Marshal.PtrToStringUni(p);
    Marshal.FreeCoTaskMem(p);
    return carpeta + guardada.Substring(fin + 1);
  }

  // Apps que corren de fondo: las que ponen un ícono junto al reloj de Windows.
  public static List<OrillaDatos> DeFondo() {
    var conIcono = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
    using (var k = Microsoft.Win32.Registry.CurrentUser.OpenSubKey("Control Panel\\NotifyIconSettings"))
      if (k != null) foreach (var n in k.GetSubKeyNames())
        using (var s = k.OpenSubKey(n)) {
          var ruta = s.GetValue("ExecutablePath") as string;
          if (!string.IsNullOrEmpty(ruta)) conIcono.Add(Ruta(ruta));
        }
    // Los íconos del propio Windows no son apps que se abran.
    conIcono.Remove(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows), "explorer.exe"));
    conIcono.Remove(Path.Combine(Environment.SystemDirectory, "SecurityHealthSystray.exe"));
    var lista = new List<OrillaDatos>();
    foreach (var p in Process.GetProcesses()) {
      string exe, appId;
      DeProceso((uint)p.Id, out exe, out appId);
      p.Dispose();
      if (!conIcono.Remove(exe)) continue; // una vez por programa
      lista.Add(new OrillaDatos { { "exe", exe }, { "appId", appId }, { "programa", Programa(exe) } });
    }
    return lista;
  }

  // De la más reciente a la más antigua (orden en que están apiladas).
  // encima: "siempre visible".
  public static List<OrillaDatos> Lista(bool todos = false) {
    var lista = new List<OrillaDatos>();
    EnumWindows((h, l) => {
      int ex;
      if (!EsDeApp(h, out ex, todos)) return true;
      var t = new StringBuilder(300); GetWindowText(h, t, 300);
      if (t.Length == 0) return true;
      uint pid; GetWindowThreadProcessId(h, out pid);
      string exe, appId, propio = AppIdVentana(h);
      DeProceso(pid, out exe, out appId);
      if (propio != "") appId = propio;
      lista.Add(new OrillaDatos { { "h", h.ToInt64().ToString() }, { "titulo", t.ToString() }, { "exe", exe }, { "appId", appId },
        { "programa", exe == "" ? t.ToString() : Programa(exe) }, { "min", IsIconic(h) }, { "encima", (ex & 8) != 0 } });
      return true;
    }, IntPtr.Zero);
    return lista;
  }

  // La ventana activa ahora mismo.
  public static string AlFrente() { return GetForegroundWindow().ToInt64().ToString(); }

  public static bool Traer(long id) {
    var h = new IntPtr(id);
    if (!IsWindow(h)) return false;
    if (IsIconic(h)) ShowWindowAsync(h, 9);
    // Windows solo deja cambiar la ventana activa a quien recibió la última
    // entrada: un movimiento de mouse de 0 px cumple ese requisito.
    SendInput(1, new[] { new INPUT() }, Marshal.SizeOf(typeof(INPUT)));
    SetForegroundWindow(h);
    for (int i = 0; i < 15 && GetForegroundWindow() != h; i++) { System.Threading.Thread.Sleep(20); SetForegroundWindow(h); }
    return GetForegroundWindow() == h;
  }
  public static bool Minimizar(long id) { var h = new IntPtr(id); return IsWindow(h) && ShowWindowAsync(h, 6); }
  // Cierre normal: la app puede preguntar si hay cambios sin guardar.
  public static bool Cerrar(long id) { var h = new IntPtr(id); return IsWindow(h) && PostMessage(h, 0x10, IntPtr.Zero, IntPtr.Zero); }

  // --- Ícono de una app del menú Inicio, por su AppID ---
  [StructLayout(LayoutKind.Sequential)] struct SIZE { public int cx, cy; }
  [ComImport, Guid("bcc18b79-ba16-442f-80c4-8a59c30c463b"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
  interface IShellItemImageFactory { [PreserveSig] int GetImage(SIZE t, int f, out IntPtr bmp); }
  [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
  static extern int SHCreateItemFromParsingName(string n, IntPtr c, ref Guid iid, [MarshalAs(UnmanagedType.Interface)] out IShellItemImageFactory f);
  [StructLayout(LayoutKind.Sequential)] struct BITMAPINFOHEADER { public int tam, ancho, alto; public short planos, bits; public int comp, bytes, xp, yp, usados, imp; }
  [DllImport("gdi32.dll")] static extern int GetDIBits(IntPtr dc, IntPtr bmp, uint ini, uint n, byte[] datos, ref BITMAPINFOHEADER i, uint uso);
  [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr o);
  [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr h);
  [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr h, IntPtr dc);

  public static string Icono(string appId) {
    IShellItemImageFactory f;
    var iid = new Guid("bcc18b79-ba16-442f-80c4-8a59c30c463b");
    if (SHCreateItemFromParsingName("shell:AppsFolder\\" + appId, IntPtr.Zero, ref iid, out f) != 0) return "";
    const int T = 64;
    IntPtr bmp;
    if (f.GetImage(new SIZE { cx = T, cy = T }, 4, out bmp) != 0) return ""; // solo ícono
    try {
      var info = new BITMAPINFOHEADER { tam = 40, ancho = T, alto = -T, planos = 1, bits = 32 };
      var datos = new byte[T * T * 4];
      var dc = GetDC(IntPtr.Zero);
      GetDIBits(dc, bmp, 0, T, datos, ref info, 0);
      ReleaseDC(IntPtr.Zero, dc);
      using (var img = new Bitmap(T, T, PixelFormat.Format32bppPArgb))
      using (var ms = new MemoryStream()) {
        var b = img.LockBits(new Rectangle(0, 0, T, T), ImageLockMode.WriteOnly, PixelFormat.Format32bppPArgb);
        Marshal.Copy(datos, 0, b.Scan0, datos.Length);
        img.UnlockBits(b);
        img.Save(ms, ImageFormat.Png);
        return Convert.ToBase64String(ms.ToArray());
      }
    } finally { DeleteObject(bmp); }
  }
}
