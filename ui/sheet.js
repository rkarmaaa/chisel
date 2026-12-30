// Reading and changing single declarations inside the style sheet's text, leaving
// everything else (comments, order, spacing) as the person wrote it.

const blank = (text) =>
  text.replace(/"[^"\n]*"|'[^'\n]*'|\/\*[\s\S]*?(?:\*\/|$)/g, (m) => (m[0] === '/' ? m.replace(/[^\n]/g, ' ') : m[0] + 'x'.repeat(Math.max(0, m.length - 2)) + m[0]));

export const normalize = (selector) =>
  selector.trim().replace(/\s*>\s*/g, ' > ').replace(/\s*,\s*/g, ', ').replace(/\s+/g, ' ');

/** Every rule with the positions of its parts. */
export function rules(text) {
  const flat = blank(text);
  const out = [];
  let at = 0;
  for (;;) {
    const open = flat.indexOf('{', at);
    if (open < 0) return out;
    const end = flat.indexOf('}', open);
    const close = end < 0 ? text.length : end;
    const start = at + flat.slice(at, open).search(/\S|$/);
    const decls = [];
    let from = open + 1;
    while (from < close) {
      const semi = flat.indexOf(';', from);
      const to = semi < 0 || semi > close ? close : semi;
      const colon = flat.slice(from, to).indexOf(':');
      if (colon > 0) {
        const first = from + flat.slice(from, to).search(/\S/);
        decls.push({
          name: text.slice(first, from + colon).trim(),
          value: text.slice(from + colon + 1, to).trim(),
          from: first,
          to: to < close ? to + 1 : from + flat.slice(from, to).trimEnd().length,
        });
      }
      from = to + 1;
    }
    out.push({ selector: normalize(text.slice(start, open)), start, open, close, closed: end >= 0, decls });
    at = close + 1;
  }
}

/** The last rule wins, as it does in the cascade. */
const find = (text, selector) => rules(text).findLast((r) => r.selector === normalize(selector));

export function values(text, selector) {
  return Object.fromEntries((find(text, selector)?.decls ?? []).map((d) => [d.name, d.value]));
}

/** Sets a declaration, or removes it when `value` is null. */
export function set(text, selector, name, value) {
  const rule = find(text, selector);
  if (!rule) {
    if (value === null) return text;
    const gap = text === '' ? '' : text.endsWith('\n\n') ? '' : text.endsWith('\n') ? '\n' : '\n\n';
    return `${text}${gap}${normalize(selector)} {\n  ${name}: ${value};\n}\n`;
  }
  const old = rule.decls.findLast((d) => d.name === name);
  if (old && value !== null) {
    return `${text.slice(0, old.from)}${name}: ${value};${text.slice(old.to)}`;
  }
  if (old) {
    let { from, to } = old;
    const line = text.lastIndexOf('\n', from - 1) + 1;
    const next = text.indexOf('\n', to);
    // Take the whole line along when nothing else is on it.
    if (next >= 0 && !text.slice(line, from).trim() && !text.slice(to, next).trim()) {
      from = line;
      to = next + 1;
    }
    return text.slice(0, from) + text.slice(to);
  }
  if (value === null) return text;
  const last = rule.decls.at(-1);
  if (last) {
    const semi = text[last.to - 1] === ';' ? '' : ';';
    const inline = !text.slice(rule.open, rule.close).includes('\n');
    return `${text.slice(0, last.to)}${semi}${inline ? ' ' : '\n  '}${name}: ${value};${text.slice(last.to)}`;
  }
  return `${text.slice(0, rule.open + 1)}\n  ${name}: ${value};\n${text.slice(rule.open + 1).replace(/^[ \t]*\n/, '')}`;
}

export const lineOf = (text, selector) => {
  const r = find(text, selector);
  return r ? text.slice(0, r.start).split('\n').length : 0;
};
