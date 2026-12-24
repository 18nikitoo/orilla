// Se carga en todas las vistas: cualquier botón suena suave al tocarlo. Las acciones con
// sonido propio lo piden con window.orilla.sonar(nombre) y reemplazan a este.
document.addEventListener('click', (e) => {
  if (e.isTrusted && e.target.closest?.('button, [role="button"], [role="option"], input[type="checkbox"]')) window.orilla?.sonar('toque');
}, true);
