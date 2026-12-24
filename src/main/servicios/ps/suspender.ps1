# Suspende el equipo. Con -Consultar solo dice qué método usaría.
#  - Equipos con suspensión clásica (S3): SetSuspendState.
#  - Equipos con espera moderna (S0): ahí SetSuspendState puede hibernar, así que
#    se bloquea la sesión y se apaga la pantalla, que es lo que inicia la espera.
param([switch]$Consultar)
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class OrillaEnergia {
  [DllImport("powrprof.dll")] static extern bool GetPwrCapabilities(byte[] capacidades);
  [DllImport("powrprof.dll")] static extern bool SetSuspendState(bool hibernar, bool forzar, bool sinDespertar);
  [DllImport("user32.dll")] static extern bool LockWorkStation();
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  // SYSTEM_POWER_CAPABILITIES: el byte 5 indica si existe S3.
  public static bool Clasica() { var c = new byte[128]; return GetPwrCapabilities(c) && c[5] != 0; }
  public static void Suspender() {
    if (Clasica()) { SetSuspendState(false, false, false); return; }
    LockWorkStation();
    System.Threading.Thread.Sleep(1200);
    PostMessage((IntPtr)0xFFFF, 0x0112, (IntPtr)0xF170, (IntPtr)2); // SC_MONITORPOWER: apagar
  }
}
'@
if ($Consultar) { if ([OrillaEnergia]::Clasica()) { 'clasica' } else { 'moderna' }; exit 0 }
[OrillaEnergia]::Suspender()
