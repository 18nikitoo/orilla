// Las notificaciones que Windows tiene guardadas. Solo se leen cuando Orilla las
// muestra: no se guardan ni salen del equipo.
using System;
using System.Collections.Generic;
using System.Linq;
using Windows.Foundation;
using Windows.UI.Notifications;
using Windows.UI.Notifications.Management;

public static class OrillaNotificaciones {
  static T Esperar<T>(IAsyncOperation<T> o) { return o.Esperar(8000, "Windows no respondió a tiempo"); }

  static OrillaDatos Una(UserNotification n) {
    string app = "", nombre = "";
    try { app = n.AppInfo.AppUserModelId; nombre = n.AppInfo.DisplayInfo.DisplayName; } catch { } // app desinstalada
    var visual = n.Notification.Visual.GetBinding(KnownNotificationBindings.ToastGeneric);
    var textos = visual == null ? new List<string>() : visual.GetTextElements().Select(t => t.Text).Where(t => !string.IsNullOrWhiteSpace(t)).ToList();
    return new OrillaDatos {
      { "id", n.Id }, { "app", app }, { "nombre", nombre },
      { "fecha", (n.CreationTime.UtcTicks - 621355968000000000) / 10000 },
      { "titulo", textos.FirstOrDefault() ?? "" }, { "texto", string.Join("\n", textos.Skip(1)) }
    };
  }

  // Órdenes: leer | contar | quitar <id> | limpiar
  public static OrillaDatos Atender(string[] p) {
    var oidor = UserNotificationListener.Current;
    var permiso = oidor.GetAccessStatus();
    if (permiso == UserNotificationListenerAccessStatus.Unspecified) permiso = Esperar(oidor.RequestAccessAsync());
    var r = new OrillaDatos { { "ok", true }, { "permiso", permiso == UserNotificationListenerAccessStatus.Allowed } };
    if (permiso != UserNotificationListenerAccessStatus.Allowed) return r;
    switch (p[0]) {
      case "leer": r["lista"] = Esperar(oidor.GetNotificationsAsync(NotificationKinds.Toast)).Select(Una).ToList(); break;
      case "contar": r["total"] = Esperar(oidor.GetNotificationsAsync(NotificationKinds.Toast)).Count; break;
      case "quitar": oidor.RemoveNotification(uint.Parse(p[1])); break;
      case "limpiar": oidor.ClearNotifications(); break;
      default: throw new Exception("orden desconocida: " + p[0]);
    }
    return r;
  }
}
