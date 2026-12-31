// Reading and changing single declarations inside the style sheet's text, leaving
// everything else (comments, order, spacing) as the person wrote it.

const blank = (text) =>
  text.replace(/"[^"\n]*"|'[^'\n]*'|\/\*[\s\S]*?(?:\*\/|$)/g, (m) => (m[0] === '/' ? m.replace(/[^\n]/g, ' ') : m[0] + 'x'.repeat(Math.max(0, m.length - 2)) + m[0]));

export const normalize = (selector) =>
  selector.trim().replace(/\s*>\s*/g, ' > ').replace(/\s*,\s*/g, ', ').replace(/\s+/g, ' ');

const IMPORTANT = /\s*!\s*important$/i;

/** Every rule with the positions of its parts. A value comes without its `!important`, which is told apart. */
export function rules(text) {
  // Every field asks for them at every key typed. Nobody changes what comes out.
  if (last.text !== text) last = { text, rules: read(text) };
  return last.rules;
}
let last = {};

function read(text) {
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
        const value = text.slice(from + colon + 1, to).trim();
        decls.push({
          name: text.slice(first, from + colon).trim(),
          value: value.replace(IMPORTANT, ''),
          important: IMPORTANT.test(value),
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

let indent = '  ';
/** What new declarations are indented with. */
export const setIndent = (unit) => (indent = unit);

/** What a text is indented with, or null if nothing in it is. */
export const indentOf = (text) => text.replace(/\/\*[\s\S]*?\*\//g, '').match(/\{[^\S\n]*\n(\t| +)\S/)?.[1] ?? null;

/** The same text with every level of indentation written another way. Comments keep theirs. */
export function reindent(text, from, to) {
  let comment = false;
  return text.split('\n').map((line) => {
    const inside = comment;
    comment = comment ? !line.includes('*/') : /\/\*(?!.*\*\/)/.test(line);
    if (inside) return line;
    let levels = 0;
    while (line.startsWith(from, levels * from.length)) levels++;
    return to.repeat(levels) + line.slice(levels * from.length);
  }).join('\n');
}

/** The last rule wins, as it does in the cascade. */
const find = (text, selector) => rules(text).findLast((r) => r.selector === normalize(selector));

export function values(text, selector) {
  return Object.fromEntries((find(text, selector)?.decls ?? []).map((d) => [d.name, d.value]));
}

/** The names of the properties that are `!important` in a rule. */
export const forced = (text, selector) => (find(text, selector)?.decls ?? []).filter((d) => d.important).map((d) => d.name);

/** Adds `!important` to a declaration, or takes it away. */
export function force(text, selector, name, on) {
  const d = find(text, selector)?.decls.findLast((d) => d.name === name);
  if (!d || d.important === on) return text;
  return `${text.slice(0, d.from)}${name}: ${d.value}${on ? ' !important' : ''};${text.slice(d.to)}`;
}

/** What `border` says of the width and the color, where they aren't given on their own. */
export function withBorder(v) {
  const words = v.border?.match(/[\w-]+\((?:[^()]|\([^()]*\))*\)|\S+/g) ?? [];
  const width = words.find((w) => /^[\d.]+[a-z]*$/i.test(w));
  const color = words.find((w) => w !== width && !/^(none|solid|dashed|dotted|double|hidden)$/i.test(w));
  return { ...(width && { 'border-width': width }), ...(color && { 'border-color': color }), ...v };
}

// Anything up to a separator, taking whole parentheses along: `blur(var(--a)) 2px` is two words.
const INSIDE = String.raw`\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)`;
const WORD = new RegExp(`(?:[^\\s()]|${INSIDE})+`, 'g');
const PIECE = new RegExp(`(?:[^,()]|${INSIDE})+`, 'g');
export const words = (value) => String(value ?? '').match(WORD) ?? [];
export const pieces = (value) => (String(value ?? '').match(PIECE) ?? []).map((p) => p.trim());

/** What is inside `blur(…)` in a list of filters. */
export const filterPart = (value, fn) => words(value).find((w) => w.startsWith(`${fn}(`))?.slice(fn.length + 1, -1).trim();
/** The same list with another `blur(…)`, or without it when `part` is null. Null when nothing is left. */
export function withFilter(value, fn, part) {
  const rest = words(value).filter((w) => w !== 'none' && !w.startsWith(`${fn}(`));
  return [...rest, ...(part === null ? [] : [`${fn}(${part})`])].join(' ') || null;
}

/** Sets a declaration, or removes it when `value` is null. One that is `!important` stays so. */
export function set(text, selector, name, value) {
  const rule = find(text, selector);
  if (!rule) {
    if (value === null) return text;
    const gap = text === '' ? '' : text.endsWith('\n\n') ? '' : text.endsWith('\n') ? '\n' : '\n\n';
    return `${text}${gap}${normalize(selector)} {\n${indent}${name}: ${value};\n}\n`;
  }
  const old = rule.decls.findLast((d) => d.name === name);
  if (old && value !== null) {
    return `${text.slice(0, old.from)}${name}: ${value}${old.important ? ' !important' : ''};${text.slice(old.to)}`;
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
    return `${text.slice(0, last.to)}${semi}${inline ? ' ' : `\n${indent}`}${name}: ${value};${text.slice(last.to)}`;
  }
  return `${text.slice(0, rule.open + 1)}\n${indent}${name}: ${value};\n${text.slice(rule.open + 1).replace(/^[ \t]*\n/, '')}`;
}

/** Takes a rule away once nothing is left in it, not even a comment. */
export function dropEmpty(text, selector) {
  const r = find(text, selector);
  if (!r?.closed || text.slice(r.open + 1, r.close).trim()) return text;
  return text.slice(0, r.start) + text.slice(r.close + 1).replace(/^\s*\n/, '');
}

// ---- Variables -----------------------------------------------------------------------------

const roots = (text) => rules(text).filter((r) => r.selector === ':root');

/** Every global variable with its value: { '--accento': '#7c5cff' } */
export const variables = (text) =>
  Object.fromEntries(roots(text).flatMap((r) => r.decls.filter((d) => d.name.startsWith('--')).map((d) => [d.name, d.value])));

export function setVariable(text, name, value) {
  const d = roots(text).flatMap((r) => r.decls).findLast((d) => d.name === name);
  if (d) return `${text.slice(0, d.from)}${name}: ${value};${text.slice(d.to)}`;
  if (roots(text).length) return set(text, ':root', name, value);
  // Before the rules that use it, but after the comment a file starts with.
  const at = text.match(/^\s*(\/\*[\s\S]*?\*\/\s*)?/)[0].length;
  return `${text.slice(0, at)}:root {\n${indent}${name}: ${value};\n}\n\n${text.slice(at)}`;
}

const use = (name) => new RegExp(`var\\(\\s*${name}\\s*(?:,[^()]*)?\\)`, 'g');
export const countUses = (text, name) => text.match(use(name))?.length ?? 0;

/** Leaves its value wherever the variable was used. */
export function removeVariable(text, name) {
  const value = variables(text)[name];
  const d = roots(text).flatMap((r) => r.decls).findLast((d) => d.name === name);
  if (!d) return text;
  let from = text.lastIndexOf('\n', d.from - 1) + 1;
  let to = text.indexOf('\n', d.to) + 1;
  if (!to || text.slice(from, d.from).trim() || text.slice(d.to, to).trim()) [from, to] = [d.from, d.to];
  const out = (text.slice(0, from) + text.slice(to)).replace(use(name), () => value);
  return out.replace(/:root\s*\{\s*\}\n*/, '');
}

export const renameVariable = (text, name, next) => text.replace(new RegExp(`${name}(?![\\w-])`, 'g'), next);

/** Windows' accent colors by name, as Chisel reports them: { AccentColor: '#0078D4', … } */
export const accents = {};
const withAccents = (value) => value?.replace(/(?<![\w-])accentcolor(?:light[1-3]|dark[1-3])?(?![\w-])/gi, (m) => {
  const name = Object.keys(accents).find((n) => n.toLowerCase() === m.toLowerCase());
  return accents[name] ?? m;
});

/** Puts the variables' values in place of `var(…)`, and Windows' colors in place of their names. */
export function resolve(value, all, depth = 0) {
  if (!value?.includes('var(') || depth > 8) return withAccents(value);
  return resolve(value.replace(/var\(\s*(--[^\s,()]+)\s*(?:,([^()]*))?\)/g, (m, name, other) => all[name] ?? other?.trim() ?? ''), all, depth + 1);
}

/** The four numbers of `cubic-bezier(…)`, or null. In time a curve can only go forward: the first and third stay within 0 and 1. */
export function bezier(value) {
  const n = String(value ?? '').match(/^cubic-bezier\(([^()]*)\)$/)?.[1].split(',').map((p) => (p.trim() ? Number(p) : NaN));
  return n?.length === 4 && n.every((v) => Math.abs(v) <= 5) && [n[0], n[2]].every((x) => x >= 0 && x <= 1) ? n : null;
}
const isCurve = (w) => /^(ease(-in|-out|-in-out)?|linear)$/.test(w) || !!bezier(w);
/** What a value is to `transition`: 'time', 'curve', a whole 'transition', or null. */
export function timing(value) {
  const all = pieces(value).flatMap((p) => words(p));
  const isTime = (w) => /^(\d+\.?\d*|\.\d+)m?s$/i.test(w);
  if (all.length === 1) return isTime(all[0]) ? 'time' : isCurve(all[0]) ? 'curve' : null;
  return all.some(isTime) && all.every((w) => isTime(w) || isCurve(w) || /^[a-z-]+$/i.test(w)) ? 'transition' : null;
}

/** A transition that takes its time, its curve or everything from a variable. */
export function useTiming(raw, name, all) {
  const kind = timing(resolve(all[name], all));
  if (kind === 'transition') return `var(${name})`;
  const one = (part) => {
    const found = words(part);
    const kinds = found.map((w) => timing(resolve(w, all)));
    // Nothing of a whole transition can be changed without writing it out.
    if (kinds.includes('transition')) return one(resolve(part, all));
    const at = kinds.indexOf(kind);
    if (at >= 0) found[at] = `var(${name})`;
    else found.push(`var(${name})`);
    // A curve does nothing without a time.
    if (kind === 'curve' && !kinds.includes('time')) found.splice(-1, 0, '150ms');
    return found.join(' ');
  };
  const list = pieces(raw === 'none' ? '' : raw);
  return (list.length ? list : ['']).map(one).join(', ');
}

/** Where a value is written, or its selector if the property isn't there: [from, to], or null. */
export function locate(text, selector, name) {
  const r = find(text, selector);
  if (!r) return null;
  // `border-color` can also be written as part of `border`.
  const d = name && r.decls.findLast((d) => d.name === name || name.startsWith(`${d.name}-`));
  if (!d) return [r.start, r.start + text.slice(r.start, r.open).trimEnd().length];
  const from = text.indexOf(':', d.from + d.name.length) + 1;
  const start = from + text.slice(from, d.to).search(/\S|$/);
  return [start, start + d.value.length];
}

export const lineOf = (text, selector) => {
  const r = find(text, selector);
  return r ? text.slice(0, r.start).split('\n').length : 0;
};
