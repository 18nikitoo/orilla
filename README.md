<p align="center"><img src="docs/icono.png" width="96" alt="Ícono de Orilla"></p>
<h1 align="center">Orilla</h1>
<p align="center">Un escritorio para Windows 11 pensado para quienes trabajan con Claude Code.<br>Todo vive en los bordes de la pantalla: aparece cuando lo necesitas y se va solo.</p>
<p align="center"><a href="https://github.com/18nikitoo/orilla/releases/latest"><b>Descargar para Windows</b></a></p>

![Orilla de noche: menú de Claude arriba, volumen y brillo a los lados y barra de apps abajo](docs/noche.png)

## Qué trae

- **Menú superior:** hora, batería, Wi-Fi, Bluetooth, música, calendario y temporizador.
- **Claude a mano:** pregúntale desde cualquier app y recibe un aviso cuando Claude Code termina, pide permiso o espera tu respuesta. Cada aviso te lleva a su chat.
- **Agentes, si los quieres:** crea los tuyos con nombre, prompt y nivel de esfuerzo, y conversa con ellos desde un panel al costado. Desde que tienes dos, trabajan en equipo: comparten una carpeta, se consultan y se dejan pedidos. También puedes darle a Claude un encargo suelto. Orilla no trae ninguno hecho.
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
- **Clic derecho propio** en el escritorio, con el menú completo de Windows a un toque. Se puede apagar.
- **Seis aspectos:** Orilla, Bosque, Aurora, Marea, Cerezo y Ciudad. Cada uno cambia juntos el fondo de píxeles, el color y el vidrio, y tiene su noche y su día. Si usas tu propia foto de fondo, no se toca.
- **Tema claro y oscuro**, efecto vidrio y tres colores de acento más.
- **Liviana:** pesa poco más de 1 MB, instalada ocupa unos 3 y usa unos 80 MB de memoria.

![Agentes: tus encargos, una consulta entre dos agentes y las opciones de cada uno](docs/agentes.webp)

![Los seis aspectos, de noche y de día](docs/aspectos.png)

![Controles, música y calendario](docs/isla.png)

| Atajo | Qué hace |
| --- | --- |
| `Alt + Q` | Preguntarle a Claude |
| `Alt + C` | Preguntar sobre lo que copiaste |
| `Alt + J` | Abrir Claude Code en un proyecto |
| `Alt + A` | Ver tus agentes y dar encargos |
| `Alt + N` | Ver las notificaciones |
| `Alt + T` | Anotar una tarea |
| `Alt + P` | Ver tus pendientes |
| `Alt + K` | Ver el calendario |

Se cambian en Configuración, Atajos.

**¿Te llegan dos avisos?** Los de abajo a la derecha son de la app de Claude. Apágalos ahí, en Configuración, Notificaciones.

## Cómo instalarla

1. Descarga `Orilla-Instalador-0.8.1.exe` desde [la página de descargas](https://github.com/18nikitoo/orilla/releases/latest).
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
  Get-FileHash .\Orilla-Instalador-0.8.1.exe
  ```

  El resultado debe ser:

  ```
  71B8A21903859961EA153C228D0D4D65B7F6E6D0CCD450A136623A21393BC85D
  ```

- Si tu antivirus dice que encontró una amenaza concreta, no lo desactives: [avísame aquí](https://github.com/18nikitoo/orilla/issues).

Si tienes activado el **Control inteligente de aplicaciones** de Windows 11, puede bloquearla sin darte la opción de continuar.

## Qué toca en tu equipo

- **Barra de tareas de Windows:** se esconde mientras Orilla está abierta y vuelve al cerrarla. Puedes desactivarlo en Configuración, Piezas.
- **Claude Code:** solo si activas los avisos, agrega unas líneas a su configuración y guarda antes un respaldo. Se quitan con el mismo interruptor.
- **Agentes:** solo si los usas. Trabajan con tu Claude Code y gastan de tu plan. Orilla los hace trabajar en la carpeta `Orilla` de tu usuario o en la que elijas, y ahí crea lo que comparten: un `CLAUDE.md`, documentos centrales y bandejas de pedidos. Te preguntan antes de cambiar archivos o usar comandos; puedes dejar que busquen en internet o guarden archivos en su carpeta sin preguntar, pero viene apagado.
- **Fondo de pantalla:** solo si lo eliges, y puedes volver al tuyo.
- **Pantalla:** el efecto vidrio lee lo que hay detrás para desenfocarlo. La imagen no se guarda ni se envía. Se puede apagar.
- **Notificaciones:** las muestra en su panel si Windows le da permiso. No salen de tu equipo.
- **Actualizaciones:** le pregunta a GitHub cuál es la última versión. Antes de instalarla comprueba que el archivo sea el publicado, y no instala nada sin que lo pidas. El aviso se apaga en Configuración, Acerca de.
- **Avisos de Claude Code:** si los activas, Orilla deja una copia de sí misma, `orilla-aviso.exe`, en tu carpeta `.orilla`. Es la que Claude Code abre en cada aviso.

Orilla no tiene publicidad ni recopila estadísticas. Tus ajustes, tareas, notas y agentes quedan en la carpeta `.orilla` de tu usuario. El chat de claude.ai se abre en tu navegador. Lo que le preguntas a Claude, y lo que leen tus agentes para trabajar, se envía a Anthropic a través de Claude Code, con tu propia cuenta. Inicias sesión en la página oficial de Claude y Orilla no guarda tu contraseña.

## Cómo quitarla

Configuración de Windows, Aplicaciones, Orilla, Desinstalar. Devuelve la barra de tareas, el fondo y la configuración de Claude Code, y te pregunta si quieres borrar tus ajustes. Lo que hicieron tus agentes queda en su carpeta: Orilla no lo borra.

![Orilla de día, con tema claro](docs/dia.png)

## Para desarrollar

Necesitas [Rust](https://rustup.rs) con las herramientas de C++ de Visual Studio.

```powershell
cargo run --release
cargo test
```

En [`docs/desarrollo.md`](docs/desarrollo.md) está cómo se organiza el código y cómo se arma el instalador.

## Estado

Está en sus primeras versiones y se probó en un solo computador. Falta probarla con dos pantallas. Si algo falla, [cuéntalo aquí](https://github.com/18nikitoo/orilla/issues).

## Derechos

© 2026 18nikitoo. Todos los derechos reservados. Puedes usar Orilla gratis y revisar su código, pero no copiarlo, modificarlo ni distribuirlo sin permiso. [Lee las condiciones](LICENSE).

Orilla es un proyecto independiente. No está hecho ni respaldado por Anthropic. Claude y Claude Code son marcas de Anthropic.
