// Apps que corren de fondo (las que Windows esconde junto al reloj).
(() => {
  const $ = (sel) => document.querySelector(sel);
  const lista = $('#fondo-lista');

  function boton(a) {
    const b = document.createElement('button');
    b.className = 'fondo-app';
    b.title = a.nombre;
    const icono = document.createElement('span');
    icono.className = 'fondo-icono';
    icono.textContent = a.nombre[0]?.toUpperCase() ?? '';
    const nombre = document.createElement('span');
    nombre.className = 'fondo-nombre';
    nombre.textContent = a.nombre;
    b.append(icono, nombre);
    window.orilla.dock.icono(a.id).then((src) => {
      if (!src) return;
      const img = new Image();
      img.alt = '';
      img.src = src;
      icono.replaceChildren(img);
    });
    b.addEventListener('click', () => {
      window.orilla.dock.tocar(a.id, { minimizar: false });
      window.__isla.cerrar();
    });
    return b;
  }

  async function leer() {
    const apps = (await window.orilla?.dock.deFondo()) ?? [];
    lista.replaceChildren(...apps.map(boton));
    $('#fondo-nada').hidden = apps.length > 0;
    window.Raton.revisar();
  }

  $('#fondo-volver').addEventListener('click', () => window.__paginas.ir('controles', { sentido: -1 }));
  window.addEventListener('pagina', (e) => e.detail === 'fondo' && leer());
})();
