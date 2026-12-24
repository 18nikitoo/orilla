using System;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;

// Barra de tareas de Windows: mientras Orilla corre queda desactivada.
// Se pone en ocultar automáticamente (no reserva espacio) y un vigilante la
// esconde cada vez que Windows intenta mostrarla. Corre como proceso aparte
// ("guardian") para devolverla también si Orilla se cierra de golpe.
public static class OrillaBarra {
  [StructLayout(LayoutKind.Sequential)] struct RECT { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential)] struct APPBARDATA {
    public int cbSize; public IntPtr hWnd; public uint uCallbackMessage; public uint uEdge; public RECT rc; public IntPtr lParam;
  }
  [DllImport("shell32.dll")] static extern IntPtr SHAppBarMessage(uint msg, ref APPBARDATA data);
  [DllImport("user32.dll")] static extern IntPtr FindWindow(string cls, string win);
  [DllImport("user32.dll")] static extern IntPtr FindWindowEx(IntPtr padre, IntPtr despues, string cls, string win);
  [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h, int cmd);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  const uint ABM_GETSTATE = 4, ABM_SETSTATE = 10;

  static Timer vigilante;
  static int original = -1; // -1 = Orilla no la tiene desactivada

  static APPBARDATA Datos() {
    var d = new APPBARDATA();
    d.cbSize = Marshal.SizeOf(typeof(APPBARDATA));
    d.hWnd = FindWindow("Shell_TrayWnd", null);
    return d;
  }
  public static int Estado() { var d = Datos(); return (int)SHAppBarMessage(ABM_GETSTATE, ref d); }
  static void FijarEstado(int estado) { var d = Datos(); d.lParam = (IntPtr)estado; SHAppBarMessage(ABM_SETSTATE, ref d); }

  static void Todas(Action<IntPtr> fn) {
    var h = FindWindow("Shell_TrayWnd", null);
    if (h != IntPtr.Zero) fn(h);
    IntPtr s = IntPtr.Zero;
    while ((s = FindWindowEx(IntPtr.Zero, s, "Shell_SecondaryTrayWnd", null)) != IntPtr.Zero) fn(s);
  }
  static void Esconder() { Todas(h => { if (IsWindowVisible(h)) ShowWindow(h, 0); }); }

  // Devuelve el estado que tenía la barra antes de desactivarla.
  // conocido: estado original guardado por Orilla en una sesión anterior (-1 si no hay).
  public static int Desactivar(int conocido) {
    if (original < 0) original = conocido >= 0 ? conocido : Estado();
    FijarEstado(1);
    Esconder();
    if (vigilante == null) vigilante = new Timer(_ => { try { Esconder(); } catch { } }, null, 0, 150);
    return original;
  }

  // Si algo la sacó de ocultar automáticamente, volvería a quitarle espacio a las ventanas.
  public static void Mantener() { if (original >= 0 && Estado() != 1) FijarEstado(1); }

  public static void Activar(int estado) {
    if (vigilante != null) { vigilante.Dispose(); vigilante = null; }
    if (estado < 0) {
      if (original < 0) return; // ya se devolvió
      estado = original;
    }
    FijarEstado(estado);
    Todas(h => ShowWindow(h, 5));
    original = -1;
  }

  // Al apagar, reiniciar o cerrar sesión, Windows mata al guardián: hay que
  // devolver la barra antes, o quedaría en ocultar automáticamente.
  public static void VigilarApagado() {
    Microsoft.Win32.SystemEvents.SessionEnding += (s, e) => { try { Activar(-1); } catch { } };
  }

  // Desactiva la barra hasta que Orilla termine o aparezca el archivo fin
  // (opción "Ocultar la barra de Windows" apagada). Luego la devuelve.
  public static int Vigilar(int pid, int conocido, string fin) {
    Process orilla;
    try { orilla = Process.GetProcessById(pid); } catch { return 1; }
    VigilarApagado();
    Desactivar(conocido);
    try {
      for (var vuelta = 0; !File.Exists(fin); vuelta++) {
        if (vuelta % 5 == 0) Mantener();
        if (orilla.WaitForExit(300)) break;
      }
    } finally {
      Activar(-1);
      try { File.Delete(fin); } catch { }
    }
    return 0;
  }
}
