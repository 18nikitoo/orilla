// Lo que suena en cualquier app, según los controles multimedia de Windows.
using System;
using System.Threading;
using Windows.Foundation;
using Windows.Media.Control;
using Windows.Storage.Streams;
using Sesion = Windows.Media.Control.GlobalSystemMediaTransportControlsSession;
using Gestor = Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager;
using Datos = Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties;
using Reproduccion = Windows.Media.Control.GlobalSystemMediaTransportControlsSessionPlaybackStatus;

public static class OrillaMusica {
  static Gestor gestor;
  // La carátula pesa: se manda al cambiar de canción y un par de veces más después,
  // porque algunas apps publican primero el título y luego la imagen.
  static string clave = "";
  static int lecturas;

  static T Esperar<T>(IAsyncOperation<T> o) { return o.Esperar(3000, "La app de música no respondió a tiempo"); }
  static bool Suena(Sesion s) { return s != null && s.GetPlaybackInfo().PlaybackStatus == Reproduccion.Playing; }

  // La que está sonando; si ninguna suena, la última que se usó.
  static Sesion Actual() {
    var actual = gestor.GetCurrentSession();
    if (Suena(actual)) return actual;
    foreach (var s in gestor.GetSessions()) if (Suena(s)) return s;
    return actual;
  }

  static string Caratula(Datos d) {
    if (d.Thumbnail == null) return null;
    using (var flujo = Esperar(d.Thumbnail.OpenReadAsync()))
    using (var lector = new DataReader(flujo)) {
      if (flujo.Size == 0 || flujo.Size > 8 << 20) return null;
      var bytes = new byte[Esperar(lector.LoadAsync((uint)flujo.Size))];
      lector.ReadBytes(bytes);
      return Convert.ToBase64String(bytes);
    }
  }

  static OrillaDatos Estado() {
    var s = Actual();
    if (s == null) { clave = ""; return new OrillaDatos { { "ok", true }, { "hay", false } }; }
    var d = Esperar(s.TryGetMediaPropertiesAsync());
    var info = s.GetPlaybackInfo();
    var linea = s.GetTimelineProperties();
    var suena = info.PlaybackStatus == Reproduccion.Playing;
    var dur = Math.Max(0, (linea.EndTime - linea.StartTime).TotalMilliseconds);
    var pos = (linea.Position - linea.StartTime).TotalMilliseconds;
    // Las apps informan la posición cada tanto: se suma lo que pasó desde entonces.
    if (suena && linea.LastUpdatedTime.Year > 2000) pos += (DateTimeOffset.Now - linea.LastUpdatedTime).TotalMilliseconds;
    var c = s.SourceAppUserModelId + "|" + d.Title + "|" + d.Artist + "|" + d.AlbumTitle;
    if (c != clave) { clave = c; lecturas = 0; }
    lecturas++;
    var puede = info.Controls;
    var r = new OrillaDatos {
      { "ok", true }, { "hay", true }, { "app", s.SourceAppUserModelId ?? "" }, { "clave", c },
      { "titulo", d.Title ?? "" }, { "artista", d.Artist ?? "" }, { "suena", suena },
      { "dur", (long)dur }, { "pos", (long)Math.Max(0, Math.Min(pos, dur)) },
      { "puede", new OrillaDatos {
        { "pausa", puede.IsPlayPauseToggleEnabled || puede.IsPauseEnabled || puede.IsPlayEnabled },
        { "siguiente", puede.IsNextEnabled }, { "anterior", puede.IsPreviousEnabled }, { "ir", puede.IsPlaybackPositionEnabled }
      } }
    };
    if (lecturas == 1 || lecturas == 3 || lecturas == 6) try { r["caratula"] = Caratula(d); } catch { }
    return r;
  }

  // Órdenes: leer | pausa | siguiente | anterior | ir <ms>. Siempre responde el estado.
  public static OrillaDatos Atender(string[] p) {
    if (gestor == null) gestor = Esperar(Gestor.RequestAsync());
    var s = p[0] == "leer" ? null : Actual();
    if (s != null) {
      switch (p[0]) {
        case "pausa": Esperar(s.TryTogglePlayPauseAsync()); break;
        case "siguiente": Esperar(s.TrySkipNextAsync()); break;
        case "anterior": Esperar(s.TrySkipPreviousAsync()); break;
        case "ir": Esperar(s.TryChangePlaybackPositionAsync(long.Parse(p[1]) * 10000 + s.GetTimelineProperties().StartTime.Ticks)); break;
        default: throw new Exception("orden desconocida: " + p[0]);
      }
      Thread.Sleep(120); // para leer ya el estado nuevo
    }
    return Estado();
  }
}
