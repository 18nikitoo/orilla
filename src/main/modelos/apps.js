// Apps fijadas en la barra, en orden.
// tipo 'exe':   ruta al ejecutable (variables %ENTORNO% permitidas) y args opcionales.
// tipo 'store': paquete de Microsoft Store y su AppUserModelID para abrirla.
// corto:      nombre breve para el menú de Inicio (si falta, se usa nombre).
// appId:        su AppID en el menú Inicio (en las de Store es el aumid).
// procesos:     nombres de sus programas, para reconocer sus ventanas.
module.exports = [
  { id: 'explorador', nombre: 'Explorador de archivos', corto: 'Explorador', tipo: 'exe', ruta: '%WINDIR%\\explorer.exe', appId: 'Microsoft.Windows.Explorer', procesos: ['explorer.exe'] },
  { id: 'chrome', nombre: 'Google Chrome', corto: 'Chrome', tipo: 'exe', ruta: '%ProgramFiles%\\Google\\Chrome\\Application\\chrome.exe', appId: 'Chrome', procesos: ['chrome.exe'] },
  {
    id: 'whatsapp', nombre: 'WhatsApp', tipo: 'store',
    paquete: '5319275A.WhatsAppDesktop', aumid: '5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App',
    procesos: ['whatsapp.exe', 'whatsapp.root.exe']
  },
  {
    id: 'terminal', nombre: 'Terminal', tipo: 'store',
    paquete: 'Microsoft.WindowsTerminal', aumid: 'Microsoft.WindowsTerminal_8wekyb3d8bbwe!App',
    procesos: ['windowsterminal.exe']
  },
  { id: 'vscode', nombre: 'Visual Studio Code', corto: 'VS Code', tipo: 'exe', ruta: '%LOCALAPPDATA%\\Programs\\Microsoft VS Code\\Code.exe', appId: 'Microsoft.VisualStudioCode', procesos: ['code.exe'] },
  { id: 'spotify', nombre: 'Spotify', tipo: 'exe', ruta: '%APPDATA%\\Spotify\\Spotify.exe', procesos: ['spotify.exe'] },
  {
    id: 'discord', nombre: 'Discord', tipo: 'exe', ruta: '%LOCALAPPDATA%\\Discord\\Update.exe',
    icono: '%LOCALAPPDATA%\\Discord\\app.ico',
    args: ['--processStart', 'Discord.exe'], appId: 'com.squirrel.Discord.Discord', procesos: ['discord.exe']
  }
];
