// Alt + Tab y Windows + Tab de Orilla: reconoce esas combinaciones antes que Windows y
// avisa qué hacer. Solo mira Tab, Alt, Windows, Escape, Enter y las flechas: no guarda ni
// envía lo que se escribe. Si Orilla no contesta, vuelven a ser las de Windows.
using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading;

public static class OrillaSelector {
  delegate IntPtr AlTeclear(int codigo, IntPtr mensaje, IntPtr datos);
  delegate void AlEvento(IntPtr gancho, uint evento, IntPtr h, int objeto, int hijo, uint hilo, uint cuando);
  [StructLayout(LayoutKind.Sequential)] struct RECT { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential)] struct MSG { public IntPtr h; public uint m; public IntPtr w, l; public uint t; public int x, y; }
  [StructLayout(LayoutKind.Explicit, Size = 40)] struct TECLA { [FieldOffset(0)] public uint tipo; [FieldOffset(8)] public ushort vk; [FieldOffset(12)] public uint flags; [FieldOffset(24)] public IntPtr extra; }
  [DllImport("user32.dll")] static extern IntPtr SetWindowsHookEx(int tipo, AlTeclear fn, IntPtr m, uint hilo);
  [DllImport("user32.dll")] static extern bool UnhookWindowsHookEx(IntPtr g);
  [DllImport("user32.dll")] static extern IntPtr CallNextHookEx(IntPtr g, int codigo, IntPtr mensaje, IntPtr datos);
  [DllImport("user32.dll")] static extern IntPtr SetWinEventHook(uint desde, uint hasta, IntPtr m, AlEvento fn, uint pid, uint hilo, uint opciones);
  [DllImport("user32.dll")] static extern int GetMessage(out MSG m, IntPtr h, uint a, uint b);
  [DllImport("user32.dll")] static extern IntPtr DispatchMessage(ref MSG m);
  [DllImport("user32.dll")] static extern bool PostThreadMessage(uint hilo, uint m, IntPtr w, IntPtr l);
  [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern IntPtr GetModuleHandle(string n);
  [DllImport("user32.dll")] static extern short GetAsyncKeyState(int vk);
  [DllImport("user32.dll")] static extern uint SendInput(uint n, TECLA[] i, int t);
  [DllImport("shell32.dll")] static extern int SHQueryUserNotificationState(out int e);
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] static extern bool IsHungAppWindow(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h, int a, out RECT v, int t);

  [StructLayout(LayoutKind.Sequential)] struct LUGAR { public int tam, flags, estado, minX, minY, maxX, maxY; public RECT normal; }
  [StructLayout(LayoutKind.Sequential)] struct MONITORINFO { public int tam; public RECT todo, util; public uint flags; }
  [DllImport("user32.dll")] static extern bool GetWindowPlacement(IntPtr h, ref LUGAR l);
  [DllImport("user32.dll")] static extern bool GetMonitorInfo(IntPtr m, ref MONITORINFO i);
  [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr h);
  [DllImport("user32.dll")] static extern IntPtr MonitorFromWindow(IntPtr h, uint f);
  [DllImport("shcore.dll")] static extern int GetDpiForMonitor(IntPtr m, int tipo, out uint x, out uint y);

  const int TAB = 0x09, ENTER = 0x0D, ALT = 0x12, ESC = 0x1B, IZQ = 0x25, ARRIBA = 0x26, DER = 0x27, ABAJO = 0x28, ALT_IZQ = 0xA4, ALT_DER = 0xA5;
  const int NEUTRA = 0xE8; // tecla sin uso: evita que soltar Alt abra el menú de la app, o soltar Windows el de Inicio
  const int SIN_RESPUESTA = 1000; // ms que se espera a Orilla antes de devolver las teclas a Windows

  static Thread hilo;
  static uint idHilo;
  static volatile bool activo, conWindows; // interruptores de Configuración: Alt + Tab y Windows + Tab
  static volatile bool llamando; // se avisó de Windows + Tab y Orilla aún no contesta
  static volatile int llamada;
  static volatile bool abierto; // hay una elección en curso
  static volatile bool esperando; // se pidió abrir y Orilla aún no contesta
  static volatile int pedido;
  static readonly HashSet<int> tragadas = new HashSet<int>(); // su "soltar" tampoco llega a la app
  static readonly BlockingCollection<OrillaDatos> cola = new BlockingCollection<OrillaDatos>();
  static readonly List<IntPtr> recientes = new List<IntPtr>(); // de la última usada a la más antigua

  // Órdenes: vigilar <0|1> · vigilar-windows <0|1> · visto · panorama · escritorio <ir|crear|quitar> [n] · ventanas · fotos <ancho> <alto> <ids con coma> · traer <id> · cerrar · cerrar-ventana <id>
  public static OrillaDatos Atender(string[] p) {
    var ok = new OrillaDatos { { "ok", true } };
    switch (p[0]) {
      case "vigilar": activo = p[1] == "1"; if (!activo) Terminar(); Vigilar(); break;
      case "vigilar-windows": conWindows = p[1] == "1"; llamando = false; Vigilar(); break;
      case "visto": llamando = false; break;
      case "panorama":
        var todas = Ordenadas(true);
        foreach (var v in todas) Ubicar(v);
        OrillaEscritorios.Describir(ok, todas);
        ok["ventanas"] = todas;
        ok["frente"] = GetForegroundWindow().ToInt64().ToString();
        break;
      case "escritorio":
        ok["hecho"] = p[1] == "crear" ? OrillaEscritorios.Crear() : p[1] == "ir" ? OrillaEscritorios.Ir(int.Parse(p[2])) : OrillaEscritorios.Quitar(int.Parse(p[2]));
        break;
      case "ventanas":
        esperando = false;
        ok["ventanas"] = Ordenadas();
        ok["frente"] = GetForegroundWindow().ToInt64().ToString();
        break;
      case "fotos": Fotos(int.Parse(p[1]), int.Parse(p[2]), Array.ConvertAll(p[3].Split(','), h => new IntPtr(long.Parse(h)))); break;
      case "traer":
        Terminar();
        ok["hecho"] = OrillaVentanas.Traer(long.Parse(p[1]));
        if (Abajo(ALT)) Neutra(); // se eligió con el mouse, sin soltar Alt
        break;
      case "cerrar": Terminar(); break;
      case "cerrar-ventana": ok["hecho"] = OrillaVentanas.Cerrar(long.Parse(p[1])); break;
      default: throw new Exception("orden desconocida: " + p[0]);
    }
    return ok;
  }

  static void Terminar() { abierto = false; esperando = false; Interlocked.Increment(ref tanda); }

  // --- Teclado ---
  static void Vigilar() {
    if (hilo == null) {
      if (!activo && !conWindows) return;
      var listo = new ManualResetEvent(false);
      new Thread(Avisar, 512 * 1024) { IsBackground = true }.Start();
      hilo = new Thread(() => Escuchar(listo), 512 * 1024) { IsBackground = true, Priority = ThreadPriority.Highest };
      hilo.Start();
      listo.WaitOne();
    }
    PostThreadMessage(idHilo, 0x8001, IntPtr.Zero, IntPtr.Zero);
  }

  static void Escuchar(ManualResetEvent listo) {
    AlTeclear teclear = Gancho;
    AlEvento frente = (g, e, h, objeto, hijo, t, c) => Usada(h);
    MSG m;
    idHilo = GetCurrentThreadId();
    Usada(GetForegroundWindow());
    SetWinEventHook(3, 3, IntPtr.Zero, frente, 0, 0, 0); // cambió la ventana activa
    listo.Set();
    var gancho = IntPtr.Zero;
    while (GetMessage(out m, IntPtr.Zero, 0, 0) > 0) {
      if (m.m != 0x8001) { DispatchMessage(ref m); continue; }
      // Se pone de nuevo cada vez: Windows lo quita sin avisar si alguna vez tardó.
      if (gancho != IntPtr.Zero) UnhookWindowsHookEx(gancho);
      tragadas.Clear();
      gancho = activo || conWindows ? SetWindowsHookEx(13, teclear, GetModuleHandle(null), 0) : IntPtr.Zero;
    }
    GC.KeepAlive(teclear);
    GC.KeepAlive(frente);
  }

  static bool Abajo(int vk) { return GetAsyncKeyState(vk) < 0; }

  static IntPtr Gancho(int codigo, IntPtr mensaje, IntPtr datos) {
    if (codigo == 0) {
      var vk = Marshal.ReadInt32(datos);
      if (vk == TAB || abierto || tragadas.Count > 0) {
        var flags = Marshal.ReadInt32(datos, 8);
        var baja = (flags & 0x80) == 0;
        if (Tecla(vk, baja, (flags & 0x20) != 0, Abajo(0x11), Abajo(0x5B) || Abajo(0x5C), Abajo(0x10))) return new IntPtr(1);
      }
    }
    return CallNextHookEx(IntPtr.Zero, codigo, mensaje, datos);
  }

  // Devuelve true si la tecla es para Orilla y no debe llegar a nadie más.
  internal static bool Tecla(int vk, bool baja, bool alt, bool ctrl, bool windows, bool mayus) {
    if (!baja) {
      if (abierto && (vk == ALT || vk == ALT_IZQ || vk == ALT_DER)) { abierto = false; Encolar("soltar", 0); return false; }
      return tragadas.Remove(vk);
    }
    if (vk == TAB && windows && !alt && !ctrl && conWindows && !abierto) {
      if (tragadas.Contains(TAB)) return true; // sigue apretada
      if (llamando && unchecked(Environment.TickCount - llamada) >= SIN_RESPUESTA || JuegoCompleto()) return false;
      if (!llamando) llamada = Environment.TickCount;
      llamando = true;
      tragadas.Add(TAB);
      Encolar("panorama", 0);
      return true;
    }
    if (vk == TAB && alt && !ctrl && !windows && activo && !abierto && !SinRespuesta() && !JuegoCompleto()) {
      abierto = esperando = true;
      pedido = Environment.TickCount;
      tragadas.Add(vk);
      Encolar("abrir", mayus ? -1 : 1);
      return true;
    }
    if (!abierto || SinRespuesta()) return false;
    switch (vk) {
      case TAB: Encolar("mover", mayus ? -1 : 1); break;
      case DER: Encolar("mover", 1); break;
      case IZQ: Encolar("mover", -1); break;
      case ABAJO: Encolar("fila", 1); break;
      case ARRIBA: Encolar("fila", -1); break;
      case ENTER: abierto = false; Encolar("soltar", 0); break;
      case ESC: abierto = false; Encolar("cancelar", 0); break;
      default: return false;
    }
    tragadas.Add(vk);
    return true;
  }

  static bool SinRespuesta() {
    if (!esperando || unchecked(Environment.TickCount - pedido) < SIN_RESPUESTA) return false;
    abierto = false;
    return true;
  }

  // Un juego a pantalla completa no deja ver nada encima: que decida Windows.
  static bool JuegoCompleto() { int e; return SHQueryUserNotificationState(out e) == 0 && e == 3; }

  static void Encolar(string paso, int d) { cola.Add(new OrillaDatos { { "ok", true }, { "tipo", "selector" }, { "paso", paso }, { "d", d } }); }

  static void Neutra() { Pulsar(NEUTRA); }

  // Aprieta esas teclas en orden y las suelta al revés.
  internal static void Pulsar(params int[] teclas) {
    var bajan = teclas.Select(vk => new TECLA { tipo = 1, vk = (ushort)vk, flags = vk >= IZQ && vk <= ABAJO || vk == 0x5B ? 1u : 0u }).ToArray();
    var suben = bajan.Reverse().Select(t => { t.flags |= 2; return t; });
    SendInput((uint)bajan.Length * 2, bajan.Concat(suben).ToArray(), Marshal.SizeOf(typeof(TECLA)));
  }

  // Aparte del gancho, que tiene que contestarle a Windows al instante.
  static void Avisar() {
    while (true) {
      OrillaDatos e;
      if (cola.TryTake(out e, abierto ? 60 : Timeout.Infinite)) {
        if ((string)e["paso"] == "abrir" || (string)e["paso"] == "panorama") Neutra();
        OrillaPrograma.Responder("cambio", e);
      } else if (abierto && !Abajo(ALT)) {
        // Alt se soltó donde no se puede ver, como en la pantalla de bloqueo.
        abierto = false;
        Encolar("cancelar", 0);
      }
    }
  }

  // --- Ventanas, de la última usada a la más antigua; las minimizadas al final ---
  static void Usada(IntPtr h) {
    lock (recientes) {
      recientes.Remove(h);
      recientes.Insert(0, h);
      if (recientes.Count > 100) recientes.RemoveAt(100);
    }
  }

  static List<OrillaDatos> Ordenadas(bool todos = false) {
    var lista = OrillaVentanas.Lista(todos);
    lock (recientes) {
      return lista.Select((v, i) => {
        var r = recientes.IndexOf(new IntPtr(long.Parse((string)v["h"])));
        return new { v, puesto = r >= 0 ? r : 1000 + i + ((bool)v["encima"] ? 1000 : 0) };
      }).OrderBy(x => (bool)x.v["min"]).ThenBy(x => x.puesto).Select(x => x.v).ToList();
    }
  }

  // zona: qué parte de su monitor ocupa, de 0 a 1. forma: ancho dividido por alto.
  // De una minimizada, las que tendría al volver.
  static void Ubicar(OrillaDatos v) {
    var h = new IntPtr(long.Parse((string)v["h"]));
    var m = new MONITORINFO { tam = Marshal.SizeOf(typeof(MONITORINFO)) };
    RECT r;
    if (!GetMonitorInfo(MonitorFromWindow(h, 2), ref m)) return;
    if ((bool)v["min"]) {
      var l = new LUGAR { tam = Marshal.SizeOf(typeof(LUGAR)) };
      if (!GetWindowPlacement(h, ref l)) return;
      r = (l.flags & 2) != 0 ? m.util : l.normal; // 2: vuelve maximizada
    } else if (DwmGetWindowAttribute(h, 9, out r, 16) != 0 && !GetWindowRect(h, out r)) return;
    double w = m.todo.r - m.todo.l, a = m.todo.b - m.todo.t;
    if (r.r <= r.l || r.b <= r.t || w <= 0 || a <= 0) return;
    v["zona"] = new[] { (r.l - m.todo.l) / w, (r.t - m.todo.t) / a, (r.r - r.l) / w, (r.b - r.t) / a };
    v["forma"] = (double)(r.r - r.l) / (r.b - r.t);
  }

  // --- Miniaturas: se avisan de a una, sin guardarlas en disco ---
  static int tanda; // al cerrar o pedir otras, las que faltan ya no interesan
  static readonly HashSet<IntPtr> enCurso = new HashSet<IntPtr>(); // una app trabada no se vuelve a pedir

  static void Fotos(int ancho, int alto, IntPtr[] ventanas) {
    var mia = Interlocked.Increment(ref tanda);
    var faltan = new ConcurrentQueue<IntPtr>(ventanas);
    for (int i = 0; i < 3; i++) {
      new Thread(() => {
        IntPtr h;
        while (mia == tanda && faltan.TryDequeue(out h)) {
          lock (enCurso) if (!enCurso.Add(h)) continue;
          string jpg = null;
          try { jpg = Foto(h, ancho, alto); } catch { }
          lock (enCurso) enCurso.Remove(h);
          if (jpg != null) OrillaPrograma.Responder("cambio", new OrillaDatos { { "ok", true }, { "tipo", "selector" }, { "paso", "foto" }, { "h", h.ToInt64().ToString() }, { "jpg", jpg } });
        }
      }, 512 * 1024) { IsBackground = true }.Start();
    }
  }

  static readonly ImageCodecInfo codec = Array.Find(ImageCodecInfo.GetImageEncoders(), c => c.MimeType == "image/jpeg");

  // null si la ventana no se puede leer: queda el ícono.
  internal static string Foto(IntPtr h, int ancho, int alto) {
    RECT r, v;
    if (IsIconic(h) || IsHungAppWindow(h) || !GetWindowRect(h, out r)) return null;
    int w = r.r - r.l, a = r.b - r.t;
    if (w < 1 || a < 1 || w > 16000 || a > 16000) return null;
    // Sin el borde invisible que Windows deja alrededor.
    var visible = new Rectangle(0, 0, w, a);
    if (DwmGetWindowAttribute(h, 9, out v, 16) == 0) visible.Intersect(Rectangle.FromLTRB(v.l - r.l, v.t - r.t, v.r - r.l, v.b - r.t));
    // Las apps antiguas se dibujan chicas y Windows las agranda: aquí llegan sin agrandar.
    uint dx, dy;
    if (GetDpiForMonitor(MonitorFromWindow(h, 2), 0, out dx, out dy) == 0 && GetDpiForWindow(h) != dx) {
      var f = (double)GetDpiForWindow(h) / dx;
      visible = Rectangle.FromLTRB((int)Math.Ceiling(visible.Left * f), (int)Math.Ceiling(visible.Top * f), (int)(visible.Right * f), (int)(visible.Bottom * f));
    }
    if (visible.Width < 1 || visible.Height < 1) return null;
    using (var completa = new Bitmap(w, a, PixelFormat.Format32bppRgb)) {
      using (var g = Graphics.FromImage(completa)) {
        var dc = g.GetHdc();
        var ok = PrintWindow(h, dc, 2); // con lo que dibuja la tarjeta gráfica
        g.ReleaseHdc(dc);
        if (!ok) return null;
      }
      var escala = Math.Min(1, Math.Max((double)ancho / visible.Width, (double)alto / visible.Height));
      using (var chica = new Bitmap(Math.Max(1, (int)(visible.Width * escala)), Math.Max(1, (int)(visible.Height * escala)), PixelFormat.Format32bppRgb)) {
        using (var g = Graphics.FromImage(chica)) {
          g.InterpolationMode = InterpolationMode.HighQualityBilinear;
          g.PixelOffsetMode = PixelOffsetMode.Half;
          g.CompositingMode = CompositingMode.SourceCopy;
          g.DrawImage(completa, new Rectangle(0, 0, chica.Width, chica.Height), visible, GraphicsUnit.Pixel);
        }
        if (Vacia(chica)) return null;
        using (var s = new MemoryStream())
        using (var op = new EncoderParameters(1)) {
          op.Param[0] = new EncoderParameter(System.Drawing.Imaging.Encoder.Quality, 85L);
          chica.Save(s, codec, op);
          return Convert.ToBase64String(s.GetBuffer(), 0, (int)s.Length);
        }
      }
    }
  }

  // Todo negro: la app no se deja leer.
  static bool Vacia(Bitmap b) {
    for (int y = 0; y < b.Height; y += 4) for (int x = 0; x < b.Width; x += 4) if ((b.GetPixel(x, y).ToArgb() & 0xF8F8F8) != 0) return false;
    return true;
  }
}
