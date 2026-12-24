// Lo ejecuta Claude Code en cada evento (ver servicios/hooks-claude.js). Pasa a Orilla,
// por HTTP local, los datos que recibe por la entrada estándar. Tres usos:
//   (evento)           avisa y termina.
//   PermissionRequest  espera a que la persona decida en Orilla y le devuelve la
//                      decisión a Claude Code. Sin decisión no escribe nada.
//   Esperar            queda en segundo plano cuando Claude termina, por si la persona
//                      le escribe desde Orilla. El mensaje despierta al chat (salida 2).
// Nunca falla: si Orilla no está abierta, Claude Code sigue como siempre.
using System;
using System.IO;
using System.Net;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;

[assembly: AssemblyTitle("Avisos de Claude Code para Orilla")]
[assembly: AssemblyProduct("Orilla")]

public static class OrillaAviso {
  const int LIMITE = 2500; // ms: Claude Code espera a que termine
  const int REINTENTO = 4000; // Orilla cerrada o reiniciándose
  // Solo dice de dónde viene: Claude decide cuánto confiar, como con cualquier hook.
  const string MENSAJE = "Mensaje escrito por la persona en Orilla (su app de escritorio, conectada a este chat con un hook de su configuración):\n\n";

  static byte[] datos;

  public static int Main(string[] args) {
    if (Variable("ORILLA_INTERNO") != "") return 0; // preguntas de la propia Orilla
    var uso = args.Length > 0 ? args[0] : "";
    var decide = uso == "PermissionRequest";
    var espera = uso == "Esperar";
    // Solo la app de escritorio muestra su cuadro a la vez: en la terminal, esperar la trabaría.
    if ((decide || espera) && Variable("CLAUDE_CODE_ENTRYPOINT") != "claude-desktop") return 0;
    Timer reloj = null;
    if (decide || espera) TerminarConClaude();
    else reloj = new Timer(_ => Environment.Exit(0), null, LIMITE, Timeout.Infinite);
    try {
      var entrada = new MemoryStream();
      using (var e = Console.OpenStandardInput()) e.CopyTo(entrada);
      datos = entrada.ToArray();
      if (decide) Escribir(Console.OpenStandardOutput(), Enviar("/decidir", Timeout.Infinite));
      else if (espera) return Esperar();
      else Enviar("/evento", LIMITE);
    } catch { }
    GC.KeepAlive(reloj);
    return 0;
  }

  static int Esperar() {
    for (;;) {
      try {
        var mensaje = Enviar("/esperar", Timeout.Infinite);
        if (mensaje == null) return 0; // siguió en Claude
        Escribir(Console.OpenStandardError(), MENSAJE + mensaje);
        return 2;
      } catch { Thread.Sleep(REINTENTO); }
    }
  }

  // Devuelve el cuerpo de la respuesta, o null si Orilla no tiene nada que decir.
  static string Enviar(string ruta, int limite) {
    var conexion = File.ReadAllText(Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "avisos.json"));
    var puerto = Regex.Match(conexion, "\"puerto\":(\\d+)").Groups[1].Value;
    var pedido = (HttpWebRequest)WebRequest.Create("http://127.0.0.1:" + puerto + ruta);
    pedido.Proxy = null; // sin buscar proxy: es este mismo equipo
    pedido.ServicePoint.Expect100Continue = false;
    pedido.Method = "POST";
    pedido.ContentType = "application/json";
    pedido.Timeout = pedido.ReadWriteTimeout = limite;
    pedido.Headers["x-orilla-clave"] = Regex.Match(conexion, "\"clave\":\"(\\w+)\"").Groups[1].Value;
    pedido.Headers["x-orilla-origen"] = Variable("CLAUDE_CODE_ENTRYPOINT"); // app de escritorio, terminal, VS Code…
    pedido.Headers["x-orilla-chat"] = Variable("CLAUDE_CODE_HOST_SESSION_ID"); // qué chat, en la app de escritorio
    pedido.ContentLength = datos.Length;
    using (var cuerpo = pedido.GetRequestStream()) cuerpo.Write(datos, 0, datos.Length);
    using (var respuesta = (HttpWebResponse)pedido.GetResponse())
    using (var texto = new StreamReader(respuesta.GetResponseStream(), Encoding.UTF8)) {
      var t = texto.ReadToEnd();
      return respuesta.StatusCode == HttpStatusCode.OK ? t : null;
    }
  }

  static void Escribir(Stream salida, string texto) {
    if (texto == null) return;
    var bytes = new UTF8Encoding(false).GetBytes(texto);
    salida.Write(bytes, 0, bytes.Length);
    salida.Flush();
  }

  static string Variable(string nombre) { return Environment.GetEnvironmentVariable(nombre) ?? ""; }

  // Si Claude Code se cierra, este programa no se queda solo.
  static void TerminarConClaude() {
    var info = new long[6];
    int largo;
    if (NtQueryInformationProcess(new IntPtr(-1), 0, info, 48, out largo) != 0) return;
    var padre = OpenProcess(0x00100000, false, (int)info[5]);
    if (padre == IntPtr.Zero) return;
    new Thread(() => { WaitForSingleObject(padre, 0xFFFFFFFF); Environment.Exit(0); }) { IsBackground = true }.Start();
  }
  [DllImport("ntdll.dll")] static extern int NtQueryInformationProcess(IntPtr proceso, int clase, long[] info, int largo, out int leido);
  [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(int acceso, bool heredar, int id);
  [DllImport("kernel32.dll")] static extern uint WaitForSingleObject(IntPtr h, uint ms);
}
