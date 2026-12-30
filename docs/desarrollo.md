# Cómo está hecha

Orilla está escrita en Rust, sin navegador adentro. Hasta la 0.4.0 usaba Electron.

- `cargo build --release`: el programa queda en `target/release/orilla.exe`. Abrirlo de nuevo muestra Configuración; se cierra con "Salir de Orilla".
- `cargo test`: pruebas.
- `cargo run --features pruebas -- --fotos <imagen BGRA> <ancho> <alto> <escala> <carpeta>`: dibuja
  cada estado para comparar con la versión de Electron. `--fotos-barra`, `--fotos-isla`, `--fotos-paneles`, `--fotos-selector`, `--fotos-panorama` y `--fotos-ajustes` hacen lo mismo con las otras piezas.

| Carpeta | Qué hay |
|---|---|
| `src/app` | Lo que une la isla y los paneles con el resto: controles, chats de Claude, avisos, tareas, agentes, el viaje de la hora y Configuración |
| `src/modelos` | Configuración, medidas, curvas de movimiento, apps de la barra, páginas, versiones y límite de Claude |
| `src/servicios` | Windows: audio, brillo, energía, lectura de pantalla, sonidos, ventanas abiertas, escritorios, apps e íconos; además la red, los avisos de Claude Code, el inicio de sesión y las actualizaciones |
| `src/vistas` | Dibujo: Direct2D por software y el efecto vidrio |
| `src/ventanas` | Las ventanas de cada pieza y su comportamiento |

Los ajustes, tareas, notas y páginas están en `~/.orilla`, en los mismos archivos que usaba la versión de Electron
(`config.json`, `tareas.json`...). Lo que un archivo traiga de más se conserva.
Mientras la versión de Electron esté abierta, esta espera sin mostrar nada y toma su lugar al cerrarla.
Los agentes de la persona van en `mis-agentes.json` y sus conversaciones en `agentes.json`, con los últimos 40 mensajes.
Cada uno es un Claude Code sin ventana (`src/servicios/agentes.rs`): sus permisos llegan a la isla y al panel, y ninguno
se aprueba solo salvo lo que la persona encienda. Desde que hay dos, `src/modelos/companeros.rs` decide qué carpeta tiene
cada uno y escribe el acuerdo que todos leen; aprovecha lo que ya existe y crea solo lo que falta.
Las miniaturas de las ventanas solo viven en memoria. Windows no ofrece una forma oficial de cambiar, crear o quitar
escritorios: se usan sus propios atajos de teclado.

El mismo programa hace otras tareas según cómo se lo llame:

- `--guardian`: lo abre Orilla para devolver la barra de Windows si se corta de golpe.
- `--cerrar`, `--limpiar`, `--desinstalar` y `--borrar-todo`: los usa el instalador. `--restaurar-barra` devuelve la barra de Windows a mano.
- Con el nombre `orilla-aviso.exe` (una copia en `~/.orilla`): lo llama Claude Code y le pasa los avisos a Orilla.

Arrancar con Windows y las actualizaciones solo aparecen en la versión instalada.

## Instalador

`powershell -File instalador/armar.ps1` compila y deja `dist/Orilla-Instalador-<versión>.exe` (1 MB). Usa NSIS (ver el comienzo de ese archivo).

- Reemplaza a la versión de Electron en su misma carpeta y con el mismo registro: Orilla 0.4.0 puede actualizarse a esta.
- Cierra la que esté abierta, conserva ajustes, tareas y notas, y borra lo que solo usaba el navegador interno.
- Al desinstalar quita los avisos de Claude Code y el inicio con Windows, devuelve la barra y pregunta por los ajustes.
- `instalador/licencias.txt`: las de las bibliotecas que van adentro. Hay que rehacerlo si cambian.
