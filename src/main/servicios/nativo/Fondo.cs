// Fondo de pantalla de Windows, por monitor. Las rutas viajan en base64 porque
// pueden tener espacios.
//   leer                          { posicion, monitores: [{ id, ruta }] }
//   poner <ruta> [<id>]           sin id: en todos los monitores
//   apagar                        sin imagen: queda el color de fondo
//   posicion <0-5>                cómo se ajusta (4 = rellenar)
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32;

[Guid("B92B56A9-8B55-4E14-9A89-0199BBB6F93B"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IDesktopWallpaper {
  void SetWallpaper([MarshalAs(UnmanagedType.LPWStr)] string monitor, [MarshalAs(UnmanagedType.LPWStr)] string ruta);
  [PreserveSig] int GetWallpaper([MarshalAs(UnmanagedType.LPWStr)] string monitor, [MarshalAs(UnmanagedType.LPWStr)] out string ruta);
  void GetMonitorDevicePathAt(uint i, [MarshalAs(UnmanagedType.LPWStr)] out string monitor);
  void GetMonitorDevicePathCount(out uint n);
  [PreserveSig] int GetMonitorRECT([MarshalAs(UnmanagedType.LPWStr)] string monitor, out RectFondo r);
  void SetBackgroundColor(uint color);
  void GetBackgroundColor(out uint color);
  void SetPosition(int p);
  void GetPosition(out int p);
  void SetSlideshow(IntPtr items);
  void GetSlideshow(out IntPtr items);
  void SetSlideshowOptions(int opciones, uint ms);
  void GetSlideshowOptions(out int opciones, out uint ms);
  void AdvanceSlideshow(IntPtr monitor, int direccion);
  void GetStatus(out int estado);
  void Enable([MarshalAs(UnmanagedType.Bool)] bool si);
}
[StructLayout(LayoutKind.Sequential)] struct RectFondo { public int x, y, x2, y2; }
[ComImport, Guid("C2CF3110-460E-4FC1-B9D0-8A1C0C9CC4BD")] class DesktopWallpaperClass { }

public static class OrillaFondo {
  static string Texto(string b64) { return Encoding.UTF8.GetString(Convert.FromBase64String(b64)); }

  // Windows no da la ruta si la imagen original se borró, aunque la siga mostrando.
  static string Perdida() {
    var tipo = Registry.GetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers", "BackgroundType", 0);
    if (tipo is int && (int)tipo == 1) return ""; // color sólido
    return Registry.GetValue(@"HKEY_CURRENT_USER\Control Panel\Desktop", "WallPaper", "") as string ?? "";
  }

  public static OrillaDatos Atender(string[] p) {
    var w = (IDesktopWallpaper)new DesktopWallpaperClass();
    try {
      if (p[0] == "poner") { w.SetWallpaper(p.Length > 2 ? Texto(p[2]) : null, Texto(p[1])); w.Enable(true); return new OrillaDatos { { "ok", true } }; }
      if (p[0] == "apagar") { w.SetWallpaper(null, ""); w.Enable(false); return new OrillaDatos { { "ok", true } }; }
      if (p[0] == "posicion") { w.SetPosition(int.Parse(p[1])); return new OrillaDatos { { "ok", true } }; }
      if (p[0] != "leer") throw new ArgumentException("orden desconocida: " + p[0]);
      var monitores = new List<OrillaDatos>();
      uint n; int posicion;
      w.GetMonitorDevicePathCount(out n);
      w.GetPosition(out posicion);
      for (uint i = 0; i < n; i++) {
        string id, ruta; RectFondo r;
        w.GetMonitorDevicePathAt(i, out id);
        if (w.GetMonitorRECT(id, out r) != 0) continue; // desconectado
        if (w.GetWallpaper(id, out ruta) < 0 || string.IsNullOrEmpty(ruta)) ruta = Perdida();
        monitores.Add(new OrillaDatos { { "id", id }, { "ruta", ruta ?? "" } });
      }
      return new OrillaDatos { { "ok", true }, { "posicion", posicion }, { "monitores", monitores } };
    } finally { Marshal.ReleaseComObject(w); }
  }
}
