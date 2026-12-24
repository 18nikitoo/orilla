// Oído de Orilla: el reconocimiento de voz que trae Windows, sin internet.
// El micrófono se abre al pedir "escuchar" y se cierra al terminar la frase; el
// audio no se guarda ni se envía.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Speech.Recognition;
using System.Text;
using System.Threading;

public static class OrillaVoz {
  const int SIN_HABLAR = 6000, PAUSA = 1100, TOPE = 45000; // ms

  class Turno {
    public string Id;
    public SpeechRecognitionEngine Motor;
    public string Parcial = "";
    public int UltimoNivel;
    public bool Listo;
  }
  static readonly object llave = new object();
  static Turno actual;

  // Órdenes:
  //   escuchar <turno> <vocabulario> [<archivo .wav>]   en base64; "-" es sin vocabulario
  //   terminar                                          se queda con lo dicho hasta ahora
  //   cancelar
  // Lo que oye sale como { tipo: "voz", turno, paso: "nivel"|"parcial"|"fin", ... }.
  public static OrillaDatos Atender(string[] p) {
    if (p[0] == "escuchar") return Escuchar(p[1], Leer(p[2]), p.Length > 3 ? Leer(p[3]) : null);
    var t = actual;
    if (p[0] == "cancelar") { if (t != null) Cerrar(t, null); }
    else if (p[0] == "terminar") { if (t != null) Terminar(t, 2000); }
    else throw new Exception("orden desconocida: " + p[0]);
    return new OrillaDatos { { "ok", true } };
  }
  static string Leer(string base64) { return base64 == "-" ? "" : Encoding.UTF8.GetString(Convert.FromBase64String(base64)); }

  static RecognizerInfo Espanol() {
    var suyo = CultureInfo.CurrentUICulture.Name;
    return SpeechRecognitionEngine.InstalledRecognizers()
      .Where(r => r.Culture.TwoLetterISOLanguageName == "es")
      .OrderByDescending(r => r.Culture.Name == suyo).FirstOrDefault();
  }

  static OrillaDatos Escuchar(string id, string vocabulario, string archivo) {
    if (actual != null) Cerrar(actual, null);
    var info = Espanol();
    if (info == null) return new OrillaDatos { { "ok", true }, { "falta", "idioma" } };
    var motor = new SpeechRecognitionEngine(info);
    var t = new Turno { Id = id, Motor = motor };
    try {
      try { motor.UpdateRecognizerSetting("AdaptationOn", 0); } catch { } // que no aprenda de lo que oye
      motor.InitialSilenceTimeout = TimeSpan.FromMilliseconds(SIN_HABLAR);
      motor.EndSilenceTimeout = motor.EndSilenceTimeoutAmbiguous = TimeSpan.FromMilliseconds(PAUSA);
      foreach (var g in Gramaticas(info.Culture, vocabulario)) motor.LoadGrammar(g);
      motor.AudioLevelUpdated += (s, e) => {
        if (unchecked(Environment.TickCount - t.UltimoNivel) < 60) return;
        t.UltimoNivel = Environment.TickCount;
        Contar(t, "nivel", new OrillaDatos { { "nivel", e.AudioLevel } });
      };
      motor.SpeechHypothesized += (s, e) => {
        t.Parcial = e.Result.Text;
        Contar(t, "parcial", new OrillaDatos { { "texto", t.Parcial } });
      };
      motor.RecognizeCompleted += (s, e) => ThreadPool.QueueUserWorkItem(x => Cerrar(t, Resultado(e.Result)));
      try {
        if (string.IsNullOrEmpty(archivo)) motor.SetInputToDefaultAudioDevice();
        else motor.SetInputToWaveFile(archivo);
      } catch (Exception) {
        motor.Dispose();
        return new OrillaDatos { { "ok", true }, { "falta", "microfono" } };
      }
      actual = t;
      motor.RecognizeAsync(RecognizeMode.Single);
    } catch {
      actual = null;
      motor.Dispose();
      throw;
    }
    ThreadPool.QueueUserWorkItem(x => { Thread.Sleep(TOPE); Terminar(t, 2000); });
    return new OrillaDatos { { "ok", true } };
  }

  // Lo que dice el vocabulario pesa más que el dictado libre.
  static IEnumerable<Grammar> Gramaticas(CultureInfo cultura, string vocabulario) {
    var v = vocabulario.Split('\n').Select(l => l.Split('\t')).Where(l => l.Length == 2).ToLookup(l => l[0], l => l[1]);
    Func<string, Choices> opciones = k => new Choices(v[k].ToArray());
    Func<string, bool> hay = k => v[k].Any();
    if (hay("frase")) yield return Nueva("frase", new GrammarBuilder(opciones("frase")), cultura);
    if (hay("verbo") && hay("app")) {
      var g = new GrammarBuilder(opciones("verbo"));
      g.Append(opciones("app"));
      yield return Nueva("app", g, cultura);
    }
    if (hay("prefijo")) {
      var g = new GrammarBuilder(opciones("prefijo"));
      g.AppendDictation();
      yield return Nueva("libre", g, cultura);
    }
    yield return new DictationGrammar { Name = "dictado" };
  }
  static Grammar Nueva(string nombre, GrammarBuilder g, CultureInfo cultura) {
    g.Culture = cultura;
    return new Grammar(g) { Name = nombre, Priority = 1 };
  }

  static OrillaDatos Resultado(RecognitionResult r) {
    if (r == null) return new OrillaDatos { { "texto", "" } };
    return new OrillaDatos { { "texto", r.Text }, { "confianza", r.Confidence }, { "regla", r.Grammar.Name } };
  }

  // Deja de oír y espera el resultado; si no llega, sirve lo último que se entendió.
  static void Terminar(Turno t, int espera) {
    if (t.Listo) return;
    try { t.Motor.RecognizeAsyncStop(); } catch { }
    ThreadPool.QueueUserWorkItem(x => { Thread.Sleep(espera); Cerrar(t, new OrillaDatos { { "texto", t.Parcial }, { "confianza", 0 } }); });
  }

  // Una sola vez por turno: cierra el micrófono y cuenta el resultado (null: cancelado).
  static void Cerrar(Turno t, OrillaDatos resultado) {
    lock (llave) {
      if (t.Listo) return;
      t.Listo = true;
      if (actual == t) actual = null;
    }
    try { t.Motor.RecognizeAsyncCancel(); } catch { }
    try { t.Motor.Dispose(); } catch { }
    if (resultado != null) Emitir(t, "fin", resultado);
  }
  static void Contar(Turno t, string paso, OrillaDatos datos) { if (!t.Listo) Emitir(t, paso, datos); }
  static void Emitir(Turno t, string paso, OrillaDatos datos) {
    var r = new OrillaDatos { { "ok", true }, { "tipo", "voz" }, { "turno", t.Id }, { "paso", paso } };
    foreach (var par in datos) r[par.Key] = par.Value;
    OrillaPrograma.Responder("cambio", r);
  }
}
