// Convierte lo que Claude Code pide (herramienta y datos) en algo que se pueda leer y
// decidir. Regla: solo se ofrece "Permitir" si se muestra completo lo que va a pasar.
const MAX = 6000; // caracteres que se alcanzan a revisar en la isla

// Caracteres que no se ven o que cambian el orden del texto: se escriben con su código,
// para que un comando no parezca otra cosa.
const OCULTOS = /[\u0000-\u0008\u000b-\u001f\u007f-\u009f\u00ad\u061c\u180e\u200b-\u200f\u2028-\u202e\u2060-\u206f\ufeff\ufff9-\ufffb]|[\u{e0000}-\u{e007f}]/gu;
const visible = (t) => String(t ?? '').replace(/\r\n/g, '\n').replace(OCULTOS, (c) => `⟨U+${c.codePointAt(0).toString(16).toUpperCase().padStart(4, '0')}⟩`);

const resto = (datos, ...mostrados) => {
  const otros = Object.fromEntries(Object.entries(datos).filter(([k]) => !mostrados.includes(k)));
  return Object.keys(otros).length ? JSON.stringify(otros, null, 2) : '';
};
const juntar = (...partes) => partes.filter(Boolean).join('\n\n');
const cambio = (c) => `Antes:\n${c.old_string ?? ''}\n\nDespués:\n${c.new_string ?? ''}`;

const HERRAMIENTAS = {
  Bash: (d) => ['Quiere ejecutar este comando', juntar(d.command, resto(d, 'command', 'description', 'timeout')), d.description],
  Write: (d) => ['Quiere escribir este archivo', juntar(d.file_path, d.content, resto(d, 'file_path', 'content'))],
  Edit: (d) => ['Quiere modificar este archivo', juntar(d.file_path, cambio(d), resto(d, 'file_path', 'old_string', 'new_string'))],
  WebFetch: (d) => ['Quiere leer esta página', juntar(d.url, resto(d, 'url'))]
};
HERRAMIENTAS.PowerShell = HERRAMIENTAS.Bash;

const texto = (t) => typeof t === 'string' && t.trim() !== '';
function preguntasValidas(datos) {
  const q = datos?.questions;
  if (!Array.isArray(q) || !q.length || q.length > 8) return null;
  if (!q.every((p) => texto(p?.question) && Array.isArray(p.options) && p.options.every((o) => texto(o?.label)))) return null;
  if (new Set(q.map((p) => p.question)).size !== q.length) return null; // se responden por su texto
  return q.map((p) => ({
    pregunta: visible(p.question),
    varias: p.multiSelect === true,
    opciones: p.options.map((o) => ({ nombre: visible(o.label), detalle: visible(o.description) }))
  }));
}

// { tipo, titulo, contenido, nota, puede, preguntas }
function describir(herramienta, datos = {}) {
  if (herramienta === 'AskUserQuestion') {
    const preguntas = preguntasValidas(datos);
    return { tipo: 'pregunta', titulo: 'Tiene una pregunta para ti', contenido: '', puede: !!preguntas, preguntas: preguntas ?? [] };
  }
  if (herramienta === 'ExitPlanMode') return { tipo: 'plan', titulo: 'Tiene un plan para que lo revises', contenido: '', puede: false };
  const [titulo, crudo, nota] = Object.hasOwn(HERRAMIENTAS, herramienta)
    ? HERRAMIENTAS[herramienta](datos)
    : [`Quiere usar ${visible(herramienta).slice(0, 80)}`, JSON.stringify(datos, null, 2)];
  const contenido = visible(crudo);
  const cabe = contenido.trim() !== '' && contenido.length <= MAX;
  return { tipo: 'permiso', titulo, nota: visible(nota).slice(0, 200), contenido: cabe ? contenido : '', puede: cabe };
}

// Lo que se le devuelve a Claude Code, o null si la decisión no corresponde.
function responder(herramienta, datos, decision) {
  const salida = (d) => JSON.stringify({ hookSpecificOutput: { hookEventName: 'PermissionRequest', decision: d } });
  const { puede } = describir(herramienta, datos);
  if (herramienta === 'AskUserQuestion') {
    const r = decision?.respuestas;
    if (!puede || !Array.isArray(r) || r.length !== datos.questions.length || !r.every(texto)) return null;
    return salida({ behavior: 'allow', updatedInput: { ...datos, answers: Object.fromEntries(datos.questions.map((p, i) => [p.question, r[i].trim().slice(0, 2000)])) } });
  }
  if (decision?.permitir === true && puede && herramienta !== 'ExitPlanMode') return salida({ behavior: 'allow' });
  if (decision?.permitir === false) return salida({ behavior: 'deny', message: 'La persona no lo permitió.' });
  return null;
}

module.exports = { describir, responder };
