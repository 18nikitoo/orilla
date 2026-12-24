// Lo ejecuta Claude Code en cada evento (ver servicios/hooks-claude.js). Pasa a Orilla,
// por HTTP local, los datos que recibe por la entrada estándar; servicios/avisos.js
// se queda solo con lo que muestra. Nunca escribe nada ni falla: si Orilla no está
// abierta, simplemente termina.
using System;
using System.IO;
using System.Net;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;

[assembly: AssemblyTitle("Avisos de Claude Code para Orilla")]
[assembly: AssemblyProduct("Orilla")]

public static class OrillaAviso {
  const int LIMITE = 2500; // ms: Claude Code espera a que termine

  public static int Main() {
    if (!string.IsNullOrEmpty(Environment.GetEnvironmentVariable("ORILLA_INTERNO"))) return 0; // preguntas de la propia Orilla
    var reloj = new Timer(_ => Environment.Exit(0), null, LIMITE, Timeout.Infinite);
    try { Enviar(); } catch { }
    GC.KeepAlive(reloj);
    return 0;
  }

  static void Enviar() {
    var conexion = File.ReadAllText(Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "avisos.json"));
    var puerto = Regex.Match(conexion, "\"puerto\":(\\d+)").Groups[1].Value;
    var datos = new MemoryStream();
    using (var entrada = Console.OpenStandardInput()) entrada.CopyTo(datos);

    var pedido = (HttpWebRequest)WebRequest.Create("http://127.0.0.1:" + puerto + "/evento");
    pedido.Proxy = null; // sin buscar proxy: es este mismo equipo
    pedido.ServicePoint.Expect100Continue = false;
    pedido.Method = "POST";
    pedido.ContentType = "application/json";
    pedido.Headers["x-orilla-clave"] = Regex.Match(conexion, "\"clave\":\"(\\w+)\"").Groups[1].Value;
    pedido.Headers["x-orilla-origen"] = Environment.GetEnvironmentVariable("CLAUDE_CODE_ENTRYPOINT") ?? ""; // app de escritorio, terminal, VS Code…
    pedido.Headers["x-orilla-chat"] = Environment.GetEnvironmentVariable("CLAUDE_CODE_HOST_SESSION_ID") ?? ""; // qué chat, en la app de escritorio
    pedido.ContentLength = datos.Length;
    using (var cuerpo = pedido.GetRequestStream()) datos.WriteTo(cuerpo);
    pedido.GetResponse().Close();
  }
}
