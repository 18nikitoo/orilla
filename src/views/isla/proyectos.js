// Lista de proyectos recientes de Claude Code: elegir uno abre Claude ahí.
(() => {
  const $ = (sel) => document.querySelector(sel);
  const filtro = $('#proyectos-filtro');
  const lista = $('#proyectos-lista');
  const nota = $('#proyectos-nota');
  let todos = [];
  let elegido = 0;

  const sinTildes = (t) => t.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  function hace(fecha) {
    const min = Math.round((Date.now() - fecha) / 60000);
    if (min < 1) return 'ahora';
    if (min < 60) return `hace ${min} min`;
    if (min < 60 * 24) return `hace ${Math.round(min / 60)} h`;
    const d = Math.round(min / 60 / 24);
    return d === 1 ? 'ayer' : `hace ${d} días`;
  }

  const visibles = () => {
    const q = sinTildes(filtro.value.trim());
    return todos.filter((p) => sinTildes(p.nombre).includes(q));
  };

  function marcar(i) {
    const items = [...lista.children];
    elegido = Math.max(0, Math.min(items.length - 1, i));
    items.forEach((li, n) => li.setAttribute('aria-selected', String(n === elegido)));
    items[elegido]?.scrollIntoView({ block: 'nearest' });
    if (items.length) filtro.setAttribute('aria-activedescendant', items[elegido].id);
    else filtro.removeAttribute('aria-activedescendant');
  }

  function pintar() {
    const ps = visibles();
    lista.replaceChildren(...ps.map((p, i) => {
      const li = document.createElement('li');
      li.id = `proyecto-${i}`;
      li.className = 'proyecto';
      li.setAttribute('role', 'option');
      for (const [clase, valor] of [['proyecto-nombre', p.nombre], ['proyecto-hace', hace(p.fecha)], ['proyecto-ruta', p.corta]]) {
        const s = document.createElement('span');
        s.className = clase;
        s.textContent = valor;
        li.append(s);
      }
      li.title = p.ruta;
      li.addEventListener('mousemove', () => i !== elegido && marcar(i));
      li.addEventListener('click', () => abrirProyecto(p));
      return li;
    }));
    nota.textContent = ps.length ? '' : todos.length ? 'Ningún proyecto con ese nombre.' : 'Aún no hay proyectos. Aparecerán aquí cuando uses Claude Code en una carpeta.';
    marcar(0);
  }

  async function abrirProyecto(p) {
    const r = await window.orilla?.abrirProyecto(p.ruta);
    if (r?.ok) window.__isla.cerrar();
    else nota.textContent = r?.texto ?? 'No se pudo abrir.';
  }

  filtro.addEventListener('input', pintar);
  filtro.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown') marcar(elegido + 1);
    else if (e.key === 'ArrowUp') marcar(elegido - 1);
    else if (e.key === 'Enter') {
      const p = visibles()[elegido];
      if (p) abrirProyecto(p);
    } else return;
    e.preventDefault();
  });

  async function abrir() {
    filtro.value = '';
    pintar();
    filtro.focus();
    todos = (await window.orilla?.proyectos()) ?? [];
    pintar();
  }
  $('#claude-proyectos').addEventListener('click', () => {
    window.__isla.abrirPanel('proyectos');
    abrir();
  });

  window.__proyectos = { abrir };
})();
