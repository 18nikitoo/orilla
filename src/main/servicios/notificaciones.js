// Notificaciones de Windows, de todas las apps, para el panel de la derecha.
const enviar = require('./ayudante').canal('notificaciones');
const dock = require('./dock');

// { permiso, grupos: [{ app, nombre, id, avisos: [{ id, fecha, titulo, texto }] }] }, lo más nuevo primero.
async function leer() {
  const r = await enviar('leer');
  if (!r.ok) return null;
  const grupos = new Map();
  for (const { app, nombre, ...aviso } of (r.lista ?? []).sort((a, b) => b.fecha - a.fecha)) {
    if (!grupos.has(app)) grupos.set(app, { app, nombre: nombre || 'Otra app', id: app ? dock.porAppId(app, nombre).id : null, avisos: [] });
    grupos.get(app).avisos.push(aviso);
  }
  return { permiso: r.permiso, grupos: [...grupos.values()] };
}
async function contar() {
  const r = await enviar('contar');
  return r.total ?? 0;
}
async function quitar(ids) {
  for (const id of [].concat(ids)) if (Number.isInteger(id)) await enviar(`quitar ${id}`);
}
const limpiar = () => enviar('limpiar');

module.exports = { leer, contar, quitar, limpiar };
