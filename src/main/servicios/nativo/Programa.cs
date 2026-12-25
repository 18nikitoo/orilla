// Programa auxiliar de Orilla: hace en Windows lo que Electron no puede.
// Uno solo para todo, con un hilo por canal para que ninguno trabe a los demás.
//   (sin argumentos)                    atiende órdenes de Orilla hasta que se cierre
//   guardian <pid> <original> <fin>     ver Barra.cs
//   restaurar <original>                devuelve la barra de Windows y termina
// Entrada: una línea "<id> <canal> <orden>". Salida: una línea JSON con ese id.
// Lo que pasa sin que Orilla pregunte sale con el id "cambio" (ver Cambios.cs).
// Lo compila servicios/nativo.js con el compilador que trae Windows (C# 5).
using System;
using System.Collections;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public class OrillaDatos : Dictionary<string, object> { }

public static class OrillaPrograma {
  [DllImport("user32.dll")] static extern bool SetProcessDpiAwarenessContext(IntPtr c);

  static StreamWriter salida;
  static readonly Dictionary<string, BlockingCollection<string[]>> canales = new Dictionary<string, BlockingCollection<string[]>>();

  [MTAThread]
  public static int Main(string[] args) {
    if (args.Length == 4 && args[0] == "guardian") {
      // Hilo MTA: así Windows avisa del apagado por un hilo propio (ver VigilarApagado).
      var codigo = 0;
      var hilo = new Thread(() => { codigo = OrillaBarra.Vigilar(int.Parse(args[1]), int.Parse(args[2]), args[3]); });
      hilo.SetApartmentState(ApartmentState.MTA);
      hilo.Start();
      hilo.Join();
      return codigo;
    }
    if (args.Length == 2 && args[0] == "restaurar") { OrillaBarra.Activar(int.Parse(args[1])); return 0; }

    SetProcessDpiAwarenessContext(new IntPtr(-4)); // píxeles reales de la pantalla
    var utf8 = new UTF8Encoding(false);
    salida = new StreamWriter(Console.OpenStandardOutput(), utf8) { AutoFlush = true };
    var entrada = new StreamReader(Console.OpenStandardInput(), utf8);
    Abrir("sistema", ApartmentState.STA, OrillaSistema.Atender);
    Abrir("radios", ApartmentState.MTA, OrillaRadios.Atender);
    Abrir("musica", ApartmentState.MTA, OrillaMusica.Atender);
    Abrir("notificaciones", ApartmentState.MTA, OrillaNotificaciones.Atender);
    Abrir("cambios", ApartmentState.MTA, OrillaCambios.Atender);
    Abrir("fondo", ApartmentState.STA, OrillaFondo.Atender);
    Abrir("vidrio", ApartmentState.STA, OrillaVidrio.Atender);
    Abrir("selector", ApartmentState.STA, OrillaSelector.Atender);
    Responder("0", new OrillaDatos { { "ok", true } }); // listo

    string linea;
    while ((linea = entrada.ReadLine()) != null) {
      var p = linea.Trim().Split(new[] { ' ' }, 3);
      BlockingCollection<string[]> cola;
      if (p.Length == 3 && canales.TryGetValue(p[1], out cola)) cola.Add(p);
      else if (p[0] != "") Responder(p[0], Error("orden desconocida: " + linea));
    }
    Environment.Exit(0); // Orilla se cerró
    return 0;
  }

  static void Abrir(string canal, ApartmentState tipo, Func<string[], OrillaDatos> atender) {
    var cola = canales[canal] = new BlockingCollection<string[]>();
    var hilo = new Thread(() => {
      foreach (var p in cola.GetConsumingEnumerable()) {
        OrillaDatos r;
        try { r = atender(p[2].Split(' ')); } catch (Exception e) { r = Error(e.GetBaseException().Message); }
        Responder(p[0], r);
      }
    }, 512 * 1024);
    hilo.IsBackground = true;
    hilo.SetApartmentState(tipo);
    hilo.Start();
  }

  static OrillaDatos Error(string mensaje) { return new OrillaDatos { { "ok", false }, { "error", mensaje } }; }

  internal static void Responder(string id, OrillaDatos r) {
    var s = new StringBuilder("{\"id\":");
    Json(s, id);
    foreach (var par in r) { s.Append(','); Json(s, par.Key); s.Append(':'); Json(s, par.Value); }
    s.Append('}');
    lock (salida) salida.WriteLine(s.ToString());
  }

  static void Json(StringBuilder s, object v) {
    if (v == null) s.Append("null");
    else if (v is bool) s.Append((bool)v ? "true" : "false");
    else if (v is string) {
      s.Append('"');
      foreach (var c in (string)v) {
        if (c == '"' || c == '\\') s.Append('\\').Append(c);
        else if (c < ' ' || c == '\u2028' || c == '\u2029' || char.IsSurrogate(c)) s.Append("\\u").Append(((int)c).ToString("x4"));
        else s.Append(c);
      }
      s.Append('"');
    } else if (v is IDictionary<string, object>) {
      s.Append('{');
      var i = 0;
      foreach (var par in (IDictionary<string, object>)v) { if (i++ > 0) s.Append(','); Json(s, par.Key); s.Append(':'); Json(s, par.Value); }
      s.Append('}');
    } else if (v is IEnumerable) {
      s.Append('[');
      var i = 0;
      foreach (var x in (IEnumerable)v) { if (i++ > 0) s.Append(','); Json(s, x); }
      s.Append(']');
    } else s.Append(Convert.ToString(v, CultureInfo.InvariantCulture));
  }
}
