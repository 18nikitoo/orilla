// Escritorios virtuales de Windows, para Windows + Tab: cuáles hay, en cuál está cada
// ventana y cambiar entre ellos. Windows no ofrece una forma oficial de cambiar, crear o
// quitar: se usan sus propios atajos de teclado.
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Threading;
using Microsoft.Win32;

public static class OrillaEscritorios {
  [ComImport, Guid("a5cd92ff-29be-454c-8d04-d82879fb3f1b"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
  interface IVirtualDesktopManager {
    [PreserveSig] int EnActual(IntPtr h, out int si);
    [PreserveSig] int De(IntPtr h, out Guid id);
  }
  const string CLAVE = @"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";
  const int CTRL = 0x11, WIN = 0x5B, IZQ = 0x25, DER = 0x27, D = 0x44, F4 = 0x73;
  const int ESPERA = 1500; // ms que puede tardar Windows en aplicar un cambio

  [ThreadStatic] static IVirtualDesktopManager administrador;

  // Guid.Empty: la ventana no pertenece a ninguno, como las piezas de Orilla.
  internal static Guid De(IntPtr h) {
    Guid id;
    for (int i = 0; i < 2; i++) {
      try {
        if (administrador == null) administrador = (IVirtualDesktopManager)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("aa509086-5ca9-4c25-8f95-589d3c07b48a")));
        return administrador.De(h, out id) == 0 ? id : Guid.Empty;
      } catch (Exception) { administrador = null; } // el Explorador se reinició
    }
    return Guid.Empty;
  }

  static Guid[] Guids(byte[] b) {
    var r = new Guid[b == null ? 0 : b.Length / 16];
    for (int i = 0; i < r.Length; i++) { var g = new byte[16]; Array.Copy(b, i * 16, g, 0, 16); r[i] = new Guid(g); }
    return r;
  }

  // Mientras no se haya creado otro, Windows no anota ninguno: hay uno solo.
  static List<Guid> Todos(out int actual) {
    using (var k = Registry.CurrentUser.OpenSubKey(CLAVE)) {
      var todos = new List<Guid>(Guids(k == null ? null : k.GetValue("VirtualDesktopIDs") as byte[]));
      var a = Guids(k == null ? null : k.GetValue("CurrentVirtualDesktop") as byte[]);
      actual = Math.Max(0, a.Length > 0 ? todos.IndexOf(a[0]) : 0);
      if (todos.Count == 0) todos.Add(Guid.Empty);
      return todos;
    }
  }

  static string Nombre(Guid id, int i) {
    using (var k = Registry.CurrentUser.OpenSubKey(CLAVE + @"\Desktops\" + id.ToString("B").ToUpperInvariant())) {
      var n = k == null ? null : k.GetValue("Name") as string;
      return string.IsNullOrWhiteSpace(n) ? "Escritorio " + (i + 1) : n;
    }
  }

  // Agrega los escritorios a la respuesta y a cada ventana, en cuál está.
  internal static void Describir(OrillaDatos r, List<OrillaDatos> ventanas) {
    int actual;
    var todos = Todos(out actual);
    var nombres = new List<string>();
    for (int i = 0; i < todos.Count; i++) nombres.Add(Nombre(todos[i], i));
    foreach (var v in ventanas) {
      var i = todos.IndexOf(De(new IntPtr(long.Parse((string)v["h"]))));
      v["escritorio"] = i < 0 ? actual : i;
    }
    r["escritorios"] = nombres;
    r["actual"] = actual;
  }

  static bool Esperar(Func<bool> listo) {
    for (int t = 0; t < ESPERA; t += 15) { if (listo()) return true; Thread.Sleep(15); }
    return listo();
  }
  static int Actual() { int a; Todos(out a); return a; }
  static int Cuantos() { int a; return Todos(out a).Count; }

  public static bool Ir(int destino) {
    if (destino < 0 || destino >= Cuantos()) return false;
    for (int a = Actual(); a != destino; a = Actual()) {
      var sigue = a + (destino > a ? 1 : -1);
      OrillaSelector.Pulsar(CTRL, WIN, destino > a ? DER : IZQ);
      if (!Esperar(() => Actual() == sigue)) return false;
    }
    return true;
  }

  // Queda en el nuevo.
  public static bool Crear() {
    var antes = Cuantos();
    OrillaSelector.Pulsar(CTRL, WIN, D);
    return Esperar(() => Cuantos() == antes + 1);
  }

  // Sus ventanas pasan al de al lado. Se vuelve a donde se estaba.
  public static bool Quitar(int cual) {
    int antes = Cuantos(), estaba = Actual();
    if (antes < 2 || !Ir(cual)) return false;
    OrillaSelector.Pulsar(CTRL, WIN, F4);
    if (!Esperar(() => Cuantos() == antes - 1)) return false;
    return cual == estaba || Ir(estaba > cual ? estaba - 1 : estaba);
  }
}
