// Lee un trozo de pantalla SIN las ventanas de Orilla, para el efecto vidrio.
// Usa la API de ampliación de Windows, que permite excluir ventanas.
// La imagen se achica al leerla y nunca se guarda en disco.
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;

public static class OrillaVidrio {
  [StructLayout(LayoutKind.Sequential)] struct RECT { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential)] struct CABECERA { public uint w, h; public Guid formato; public uint paso, inicio; public UIntPtr bytes; }
  delegate bool AlLeer(IntPtr h, IntPtr datos, CABECERA c, IntPtr destino, CABECERA cd, RECT a, RECT b, IntPtr sucio);
  [DllImport("magnification.dll")] static extern bool MagInitialize();
  [DllImport("magnification.dll")] static extern bool MagSetWindowSource(IntPtr h, RECT r);
  [DllImport("magnification.dll")] static extern bool MagSetWindowFilterList(IntPtr h, uint modo, int n, IntPtr[] lista);
  [DllImport("magnification.dll")] static extern bool MagSetImageScalingCallback(IntPtr h, AlLeer f);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr CreateWindowEx(int ex, string clase, string nombre, uint estilo, int x, int y, int w, int h, IntPtr madre, IntPtr menu, IntPtr inst, IntPtr p);
  [StructLayout(LayoutKind.Sequential)] struct MONITORINFO { public int cbSize; public RECT rcMonitor; public RECT rcWork; public uint dwFlags; }
  [DllImport("user32.dll")] static extern IntPtr MonitorFromRect(ref RECT r, uint f);
  [DllImport("user32.dll")] static extern bool GetMonitorInfo(IntPtr m, ref MONITORINFO i);
  [DllImport("user32.dll")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr c);
  [StructLayout(LayoutKind.Sequential)] struct MSG { public IntPtr h; public uint m; public IntPtr w, l; public uint t; public int x, y; }
  [DllImport("user32.dll")] static extern bool PeekMessage(out MSG m, IntPtr h, uint a, uint b, uint quitar);
  [DllImport("user32.dll")] static extern IntPtr DispatchMessage(ref MSG m);

  const int REDUCCION = 3;
  static AlLeer alLeer; // referencia viva: la llama Windows
  static IntPtr anfitriona;
  // Una lupa por tamaño de monitor, que lee la pantalla completa; el trozo se recorta
  // en Recibir. Nunca se redimensiona (hace caer el proceso) ni se suelta (Windows no
  // devuelve toda la memoria), por eso no hay una por pieza.
  static readonly Dictionary<string, IntPtr> lupas = new Dictionary<string, IntPtr>();
  static Rectangle recorte; // dentro del monitor
  static Bitmap leida;
  static readonly Dictionary<string, ulong> huellas = new Dictionary<string, ulong>();
  static readonly ImageCodecInfo codec = Array.Find(ImageCodecInfo.GetImageEncoders(), c => c.MimeType == "image/jpeg");

  static bool iniciado;
  // Orden: foto <clave> <x> <y> <ancho> <alto> <0|1 forzar> <ventanas a excluir, separadas por coma>
  public static OrillaDatos Atender(string[] p) {
    if (p[0] != "foto") throw new Exception("orden desconocida: " + p[0]);
    if (!iniciado) { Iniciar(); iniciado = true; }
    var fuera = Array.ConvertAll(p[7].Split(','), h => new IntPtr(long.Parse(h)));
    var r = Foto(p[1], int.Parse(p[2]), int.Parse(p[3]), int.Parse(p[4]), int.Parse(p[5]), fuera, p[6] == "1");
    if (r == null) throw new Exception("sin imagen");
    r["ok"] = true;
    return r;
  }

  static void Iniciar() {
    SetThreadDpiAwarenessContext(new IntPtr(-4)); // píxeles reales de la pantalla
    if (!MagInitialize()) throw new Exception("La ampliación de Windows no está disponible");
    // Ventana anfitriona invisible: nunca se muestra.
    anfitriona = CreateWindowEx(0x80000 | 0x80 | 0x8000000, "Static", "OrillaVidrio", 0x80000000, 0, 0, 10, 10, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero);
    alLeer = Recibir;
  }

  static IntPtr Lupa(int w, int h) {
    IntPtr l;
    var k = w + "x" + h;
    if (lupas.TryGetValue(k, out l)) return l;
    l = CreateWindowEx(0, "Magnifier", "OrillaVidrio", 0x50000000, 0, 0, w, h, anfitriona, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero);
    if (l == IntPtr.Zero || !MagSetImageScalingCallback(l, alLeer)) throw new Exception("No se pudo preparar la lectura de pantalla");
    return lupas[k] = l;
  }

  static bool Recibir(IntPtr h, IntPtr datos, CABECERA c, IntPtr destino, CABECERA cd, RECT a, RECT b, IntPtr sucio) {
    try {
      var z = Rectangle.Intersect(recorte, new Rectangle(0, 0, (int)c.w, (int)c.h));
      if (z != recorte) return true; // Windows entregó otro tamaño
      var inicio = new IntPtr(datos.ToInt64() + (long)z.Y * c.paso + z.X * 4);
      using (var completa = new Bitmap(z.Width, z.Height, (int)c.paso, PixelFormat.Format32bppRgb, inicio)) {
        var chica = new Bitmap(Math.Max(1, z.Width / REDUCCION), Math.Max(1, z.Height / REDUCCION), PixelFormat.Format32bppRgb);
        using (var g = Graphics.FromImage(chica)) {
          g.InterpolationMode = InterpolationMode.HighQualityBilinear;
          g.PixelOffsetMode = PixelOffsetMode.Half;
          g.CompositingMode = CompositingMode.SourceCopy;
          g.DrawImage(completa, 0, 0, chica.Width, chica.Height);
        }
        leida = chica;
      }
    } catch { }
    return true;
  }

  static byte[] bytes = new byte[0]; // se reutiliza entre lecturas

  // Devuelve null si Windows no entregó imagen; igual = true si no cambió desde la última.
  static OrillaDatos Foto(string clave, int x, int y, int w, int h, IntPtr[] fuera, bool forzar) {
    MSG m; while (PeekMessage(out m, IntPtr.Zero, 0, 0, 1)) DispatchMessage(ref m);
    var zonaPedida = new RECT { l = x, t = y, r = x + w, b = y + h };
    var mi = new MONITORINFO(); mi.cbSize = Marshal.SizeOf(typeof(MONITORINFO));
    GetMonitorInfo(MonitorFromRect(ref zonaPedida, 2), ref mi);
    var m0 = mi.rcMonitor;
    // Una ventana a medio salir de la pantalla: se corre hacia adentro.
    w = Math.Min(w, m0.r - m0.l); h = Math.Min(h, m0.b - m0.t);
    recorte = new Rectangle(Math.Max(0, Math.Min(x - m0.l, m0.r - m0.l - w)), Math.Max(0, Math.Min(y - m0.t, m0.b - m0.t - h)), w, h);
    var lupa = Lupa(m0.r - m0.l, m0.b - m0.t);
    MagSetWindowFilterList(lupa, 0, fuera.Length, fuera);
    leida = null;
    MagSetWindowSource(lupa, m0);
    if (leida == null) return null;
    using (leida) {
      var zona = new Rectangle(0, 0, leida.Width, leida.Height);
      var d = leida.LockBits(zona, ImageLockMode.ReadOnly, PixelFormat.Format32bppRgb);
      var largo = d.Stride * d.Height;
      if (bytes.Length < largo) bytes = new byte[largo];
      Marshal.Copy(d.Scan0, bytes, 0, largo);
      leida.UnlockBits(d);

      ulong huella = 14695981039346656037;
      var tonos = new int[256];
      for (int i = 0; i < largo; i += 4) {
        huella = (huella ^ (uint)(bytes[i] | bytes[i + 1] << 8 | bytes[i + 2] << 16)) * 1099511628211;
        tonos[(bytes[i] * 29 + bytes[i + 1] * 150 + bytes[i + 2] * 77) >> 8]++;
      }
      clave += "|" + x + "," + y + "," + w + "," + h;
      ulong antes;
      if (!forzar && huellas.TryGetValue(clave, out antes) && antes == huella) return new OrillaDatos { { "igual", true } };
      if (huellas.Count > 50) huellas.Clear();
      huellas[clave] = huella;

      // Tonos del 10% más oscuro y del 10% más claro: de ellos depende que se lea el texto.
      int total = largo / 4, suma = 0, p10 = -1, p90 = 255;
      for (int i = 0; i < 256; i++) {
        suma += tonos[i];
        if (p10 < 0 && suma >= total * .1) p10 = i;
        if (suma >= total * .9) { p90 = i; break; }
      }
      using (var s = new MemoryStream())
      using (var op = new EncoderParameters(1)) {
        op.Param[0] = new EncoderParameter(System.Drawing.Imaging.Encoder.Quality, 82L);
        leida.Save(s, codec, op);
        return new OrillaDatos { { "jpg", Convert.ToBase64String(s.GetBuffer(), 0, (int)s.Length) }, { "oscuro", Math.Round(p10 / 255.0, 3) }, { "claro", Math.Round(p90 / 255.0, 3) } };
      }
    }
  }
}
