<p align="center"><img src="src/static/icono/orilla-256.png" width="96" alt="Ícono de Orilla"></p>
<h1 align="center">Orilla</h1>
<p align="center">Un escritorio para Windows 11 pensado para quienes trabajan con Claude Code.<br>Todo vive en los bordes de la pantalla: aparece cuando lo necesitas y se va solo.</p>
<p align="center"><a href="https://github.com/18nikitoo/orilla/releases/latest"><b>Descargar para Windows</b></a> · <a href="#ubuntu-versión-de-prueba">Ubuntu, versión de prueba</a></p>

![Orilla de noche: menú de Claude arriba, volumen y brillo a los lados y barra de apps abajo](docs/noche.png)

## Qué trae

- **Menú superior:** hora, batería, Wi-Fi, Bluetooth, música, calendario y temporizador.
- **Claude a mano:** pregúntale desde cualquier app y recibe un aviso cuando Claude Code termina, pide permiso o espera tu respuesta. Cada aviso te lleva a su chat.
- **Tareas y notas:** anota con un atajo, escribe la fecha como la dirías y recibe el recordatorio a su hora.
- **Calendario** del mes con tus tareas, que puedes arrastrar de un día a otro.
- **Tu límite de Claude** en la barra: cuánto llevas usado y cuándo se renueva.
- **Responder a Claude Code** desde el menú superior: permisos, preguntas y mensajes. Viene apagado.
- **Accesos directos a páginas web** en la barra.
- **Sonidos** suaves, en tres estilos o apagados.
- **Volumen y brillo** en los bordes izquierdo y derecho.
- **Barra de apps** flotante con menú de Inicio y buscador.
- **Alt + Tab propio:** tus ventanas en miniatura, desde el menú superior. Se puede apagar.
- **Windows + Tab propio:** todas tus ventanas y escritorios en pantalla completa. Escribe para buscar una.
- **Fondo de pantalla** de píxeles que cambia entre noche y día según el tema.
- **Tema claro y oscuro**, efecto vidrio y cuatro colores de acento.

![Controles, música y calendario](docs/isla.png)

| Atajo | Qué hace |
| --- | --- |
| `Alt + Q` | Preguntarle a Claude |
| `Alt + C` | Preguntar sobre lo que copiaste |
| `Alt + J` | Abrir Claude Code en un proyecto |
| `Alt + N` | Ver las notificaciones |
| `Alt + T` | Anotar una tarea |
| `Alt + P` | Ver tus pendientes |
| `Alt + K` | Ver el calendario |

Se cambian en Configuración, Atajos.

**¿Te llegan dos avisos?** Los de abajo a la derecha son de la app de Claude. Apágalos ahí, en Configuración, Notificaciones.

## Cómo instalarla

1. Descarga `Orilla-Instalador-0.4.0.exe` desde [la página de descargas](https://github.com/18nikitoo/orilla/releases/latest).
2. Ábrelo. Windows mostrará el aviso **"Windows protegió su PC"**.
3. Toca **Más información** y luego **Ejecutar de todas formas**.

Desde la 0.2.1, Orilla te avisa cuando hay una versión nueva y se actualiza con un botón. Si tienes una anterior, instala esta encima: tus ajustes se conservan.

No pide permisos de administrador. Necesitas Windows 11 de 64 bits; las funciones de Claude necesitan además [Claude Code](https://code.claude.com) con tu cuenta.

### ¿Por qué aparece ese aviso?

Windows lo muestra con programas nuevos que no tienen firma digital, que es un certificado pagado. Orilla todavía no lo tiene. El aviso significa que Windows no conoce al autor, no que haya encontrado un virus.

No tienes que confiar a ciegas:

- **El código completo está en esta página**, para que lo revises tú o alguien de confianza.
- **Descárgala solo desde aquí.** Si te llegó por otro lado, no la abras.
- **Comprueba que el archivo es el original.** En PowerShell, dentro de la carpeta Descargas:

  ```powershell
  Get-FileHash .\Orilla-Instalador-0.4.0.exe
  ```

  El resultado debe ser:

  ```
  630E648C6C256C67CCB2E24823882CD4791584D3803DA8EDBD2F74ACBF5ABA66
  ```

- Si tu antivirus dice que encontró una amenaza concreta, no lo desactives: [avísame aquí](https://github.com/18nikitoo/orilla/issues).

Si tienes activado el **Control inteligente de aplicaciones** de Windows 11, puede bloquearla sin darte la opción de continuar.

## Ubuntu, versión de prueba

Para **Ubuntu 26.04** con su escritorio normal (GNOME 50). No es una copia de la de Windows: es una extensión que se integra al escritorio de Ubuntu y usa sus propios controles.

- **Dock a la izquierda:** tus apps, la papelera y los escritorios.
- **Isla arriba:** Claude, hora, calendario y notificaciones.
- **Sistema a la derecha:** el panel de Ubuntu, con Wi-Fi, Bluetooth, volumen, brillo y batería.
- **Atajos:** Super + C para preguntarle a Claude y Super + J para abrir Claude Code. Puedes cambiarlos.
- **Avisos de Claude Code** cuando termina, te espera o pide permiso. Vienen apagados.

Todavía faltan las tareas y notas, el efecto vidrio, el Alt + Tab propio y las actualizaciones automáticas.

1. Descarga `orilla_0.5.0_ubuntu.deb` desde [la página de descargas](https://github.com/18nikitoo/orilla/releases/latest).
2. En la terminal, dentro de la carpeta donde quedó:

   ```bash
   sudo apt install ./orilla_0.5.0_ubuntu.deb
   ```

3. Abre **Orilla** desde tus apps, cierra sesión y vuelve a entrar. Se enciende sola.

Si tenías la 0.4.0, instala esta encima. Al abrir Orilla de nuevo aparece su Configuración.

Esconde la barra y el dock de Ubuntu mientras está encendida, y vuelven al apagarla con `gnome-extensions disable orilla@18nikitoo.github.io`. Para quitarla, apágala y usa `sudo apt remove orilla`.

SHA-256: `78007153e7af1c98da72513359b63bd42688ff1a2e23b74ad69df70b41ba74de`

El código está en la carpeta [`ubuntu`](ubuntu).

## Qué toca en tu equipo

- **Barra de tareas de Windows:** se esconde mientras Orilla está abierta y vuelve al cerrarla. Puedes desactivarlo en Configuración, Piezas.
- **Claude Code:** solo si activas los avisos, agrega unas líneas a su configuración y guarda antes un respaldo. Se quitan con el mismo interruptor.
- **Fondo de pantalla:** solo si lo eliges, y puedes volver al tuyo.
- **Pantalla:** el efecto vidrio lee lo que hay detrás para desenfocarlo. La imagen no se guarda ni se envía. Se puede apagar.
- **Notificaciones:** las muestra en su panel si Windows le da permiso. No salen de tu equipo.
- **Actualizaciones:** le pregunta a GitHub cuál es la última versión. Antes de instalarla comprueba que el archivo sea el publicado, y no instala nada sin que lo pidas. El aviso se apaga en Configuración, Acerca de.
- **Un programa auxiliar:** la primera vez, Orilla prepara con las herramientas de Windows un pequeño programa para manejar volumen, brillo y ventanas. Su código está en [`src/main/servicios/nativo`](src/main/servicios/nativo).

Orilla no tiene publicidad ni recopila estadísticas. Tus ajustes, tus tareas y notas, y la sesión de claude.ai si abres el chat dentro de Orilla, quedan en la carpeta `.orilla` de tu usuario. Lo que le preguntas a Claude se envía a Anthropic a través de Claude Code, con tu propia cuenta. Inicias sesión en la página oficial de Claude y Orilla no guarda tu contraseña.

## Cómo quitarla

Configuración de Windows, Aplicaciones, Orilla, Desinstalar. Devuelve la barra de tareas, el fondo y la configuración de Claude Code, y te pregunta si quieres borrar tus ajustes.

![Orilla de día, con tema claro](docs/dia.png)

## Para desarrollar

Necesitas [Node.js](https://nodejs.org).

```powershell
npm install
npm start
```

`npm run instalador` deja el instalador en `dist`. Si la ruta de la carpeta es muy larga, falla: usa una corta.

## Estado

Está en sus primeras versiones y se probó en un solo computador. Falta probarla con dos pantallas. Si algo falla, [cuéntalo aquí](https://github.com/18nikitoo/orilla/issues).

## Derechos

© 2026 18nikitoo. Todos los derechos reservados. Puedes usar Orilla gratis y revisar su código, pero no copiarlo, modificarlo ni distribuirlo sin permiso. [Lee las condiciones](LICENSE).

Orilla es un proyecto independiente. No está hecho ni respaldado por Anthropic. Claude y Claude Code son marcas de Anthropic.
