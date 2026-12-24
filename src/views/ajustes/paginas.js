// Sección Páginas: accesos directos a sitios web.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const cont = $('#paginas-lista');
  const campo = $('#pagina-direccion');
  const boton = $('#pagina-agregar');
  const error = $('#paginas-error');
  const mensaje = (t = '') => {
    error.textContent = t;
    error.hidden = !t;
  };

  // Los nombres vienen de cada sitio: siempre como texto plano.
  function fila(p) {
    const li = document.createElement('div');
    li.className = 'fila pagina';
    const icono = document.createElement(p.icono ? 'img' : 'span');
    icono.className = 'pagina-icono';
    if (p.icono) {
      icono.src = p.icono;
      icono.alt = '';
      window.IconoWeb.revisar(icono);
    } else icono.textContent = p.nombre[0].toUpperCase();
    const nombre = document.createElement('input');
    nombre.type = 'text';
    nombre.maxLength = 40;
    nombre.value = p.nombre;
    nombre.dataset.id = p.id;
    nombre.spellcheck = false;
    nombre.setAttribute('aria-label', `Nombre de ${p.nombre}`);
    nombre.addEventListener('change', () => (nombre.value.trim() ? window.orilla?.paginas.renombrar(p.id, nombre.value) : (nombre.value = p.nombre)));
    nombre.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') nombre.blur();
      if (e.key !== 'Escape') return;
      e.stopPropagation(); // cancela el cambio, no cierra la ventana
      nombre.value = p.nombre;
      nombre.blur();
    });
    const url = document.createElement('small');
    url.textContent = p.url.replace(/^https?:\/\/(www\.)?/, '').replace(/\/$/, '');
    url.title = p.url;
    const textos = document.createElement('span');
    textos.className = 'pagina-textos';
    textos.append(nombre, url);
    const quitar = document.createElement('button');
    quitar.className = 'secundario';
    quitar.textContent = 'Eliminar';
    quitar.setAttribute('aria-label', `Eliminar ${p.nombre}`);
    quitar.addEventListener('click', () => window.orilla?.paginas.quitar(p.id));
    const enBarra = document.createElement('input');
    enBarra.type = 'checkbox';
    enBarra.className = 'interruptor';
    enBarra.checked = p.enBarra;
    enBarra.setAttribute('aria-label', `Mostrar ${p.nombre} en la barra`);
    enBarra.title = 'Mostrar en la barra';
    enBarra.addEventListener('change', async () => {
      mensaje();
      const si = enBarra.checked;
      if ((await window.orilla?.paginas.enBarra(p.id, si)) === false && si) {
        enBarra.checked = false;
        mensaje('La barra está llena. Quita una app o una página para agregar otra.');
      }
    });
    li.append(icono, textos, quitar, enBarra);
    return li;
  }

  function pintar(lista) {
    if (!lista) return;
    const activo = document.activeElement?.dataset?.id;
    if (activo && cont.contains(document.activeElement)) return; // está cambiando un nombre
    cont.replaceChildren(...lista.map(fila));
    $('#paginas-guardadas').hidden = !lista.length;
  }
  const leer = () => window.orilla?.paginas.lista().then(pintar);

  $('#pagina-forma').addEventListener('submit', async (e) => {
    e.preventDefault();
    if (boton.disabled || !campo.value.trim()) return;
    mensaje();
    boton.disabled = true;
    boton.textContent = 'Buscando…';
    const r = await window.orilla?.paginas.agregar(campo.value);
    boton.disabled = false;
    boton.textContent = 'Agregar';
    if (!r?.ok) return mensaje(r?.texto ?? 'No se pudo agregar. Inténtalo otra vez.');
    window.orilla.sonar('anotado');
    campo.value = '';
    if (!r.enBarra) mensaje('Quedó guardada en el menú de Inicio. La barra está llena.');
  });
  cont.addEventListener('focusout', () => setTimeout(leer, 50));
  window.orilla?.alPaginas(leer);
  leer();
})();
