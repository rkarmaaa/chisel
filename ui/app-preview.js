// Draws one app of the taskbar in each of its states, with the style as it is now. The bar itself shows only the states
// the apps are in at the moment, so these are worked out here: the same cascade, over elements made up for the purpose.
import { say } from './language.js';
import { icon } from './icons.js';
import { four } from './box.js';
import { resolve, rules, variables, withBorder, words } from './sheet.js';
import { readSymbol, symbolSvg } from './symbols.js';

/** What there is to see. An app that loads has the bar in place of its mark. */
const SCENES = [
  { name: say('Not open'), states: ['closed'] },
  { name: say('Open'), states: ['running'] },
  { name: say('Active'), states: ['active', 'running'] },
  { name: say('Hover'), states: ['hover', 'running'] },
  { name: say('Pressed'), states: ['pressed', 'running'] },
  { name: say('Needs attention'), states: ['attention', 'running'] },
  { name: say('Three windows'), states: ['multiple', 'running'], windows: 3 },
  { name: say('Loading'), states: ['running'], loading: true },
  { name: say('Paused'), states: ['paused', 'running'], loading: true },
  { name: say('Error'), states: ['error', 'running'], loading: true },
];

/** Two bars with so many apps each, so that all of them are in sight. */
const ROW = 5;

// ---- The cascade, as crates/core/src/css.rs has it

const PART = /^(\*|[\w-]+)?((?:#[\w-]+|\[[^\]]*\]|:[\w-]+(?:\([^)]*\))?)*)$/;
const PIECES = /#[\w-]+|\[[^\]]*\]|:[\w-]+(?:\([^)]*\))?/g;
const ATTRIBUTE = /^\[([\w-]+)(?:([*^$]?=)\s*["']?(.*?)["']?)?\]$/;

function compound(source) {
  const m = source.match(PART);
  if (!m) return null;
  const all = m[2].match(PIECES) ?? [];
  const type = m[1] && m[1] !== '*' ? m[1] : null;
  const ids = all.filter((p) => p[0] === '#').map((p) => p.slice(1));
  const others = all.filter((p) => p[0] !== '#');
  return {
    weight: [ids.length, others.length, +!!type],
    fits: (e, states) => (!type || e.ty === type) && ids.every((id) => e.id === id) && others.every((p) => (p[0] === ':' ? states.includes(p.slice(1)) : attribute(p, e))),
  };
}
function attribute(source, e) {
  const [, name, op, value = ''] = source.match(ATTRIBUTE) ?? [];
  const [has, wants] = [String(e[name] ?? '').toLowerCase(), value.toLowerCase()];
  if (!has) return false;
  return { undefined: true, '=': has === wants, '^=': has.startsWith(wants), '$=': has.endsWith(wants), '*=': has.includes(wants) }[op];
}

const compiled = new Map();
/** One selector as its compounds, each knowing whether it wants to be right above the next. Null when it can't be read. */
function compile(selector) {
  if (compiled.has(selector)) return compiled.get(selector);
  const parts = [];
  let direct = false;
  // An attribute can hold spaces.
  for (const p of selector.match(/(?:\[[^\]]*\]|[^\s[])+/g) ?? []) {
    if (p === '>') direct = true;
    else {
      parts.push({ ...compound(p), direct });
      direct = false;
    }
  }
  const out = parts.length && parts.every((p) => p.fits) ? parts : null;
  if (compiled.size > 2000) compiled.clear();
  compiled.set(selector, out);
  return out;
}

function hits(parts, path, states) {
  const up = (i, at) => {
    if (!parts[i].fits(path[at], states)) return false;
    if (!i) return true;
    for (let above = at - 1; above >= 0; above--) {
      if (up(i - 1, above)) return true;
      if (parts[i].direct) return false;
    }
    return false;
  };
  return up(parts.length - 1, path.length - 1);
}

/** What the style says of an element: `path` goes from the root to it, each `{ ty, id, title }`. */
export function cascade(text, path, states) {
  const found = [];
  for (const rule of rules(text)) {
    const weights = rule.selector.split(/,(?![^[]*\])/).map((s) => compile(s.trim())).filter((parts) => parts && hits(parts, path, states))
      .map((parts) => parts.reduce((sum, p) => sum.map((n, i) => n + p.weight[i]), [0, 0, 0]));
    if (weights.length) found.push([weights.sort(heavier).at(-1), rule.decls]);
  }
  found.sort((a, b) => heavier(a[0], b[0]));
  const all = found.flatMap(([, decls]) => decls);
  const own = {};
  for (const d of [...all.filter((d) => !d.important), ...all.filter((d) => d.important)]) {
    // A whole border also says again what its parts said before.
    if (d.name === 'border') delete own['border-width'], delete own['border-color'];
    own[d.name] = d.value;
  }
  const vars = variables(text);
  for (const name in own) own[name] = resolve(own[name], vars);
  return withBorder(own);
}
const heavier = (a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2];

/** How many marks a number of windows gets. */
export function marksFor(count, windows) {
  const [word, most] = words(count);
  return word === 'windows' ? Math.min(windows, Math.max(1, parseInt(most ?? 5, 10) || 5)) : 1;
}

// ---- Drawing

const div = (className, sel, ...inside) => {
  const e = document.createElement('span');
  e.className = className;
  if (sel) e.dataset.sel = sel;
  e.append(...inside);
  return e;
};
const length = (v) => (/^-?[\d.]+$/.test(v) ? `${v}px` : v);
const gone = (own) => own.display === 'none' || own.visibility === 'hidden';
const picture = (v) => v?.match(/^url\(["']?(.*?)["']?\)$/)?.[1];
const fileOf = (path) => `/picture/file/${encodeURIComponent(path)}`;
const back = (v) => (picture(v) ? `url("${fileOf(picture(v))}") center / cover` : v === 'none' ? 'transparent' : v);

/** Puts on an element what its style says, over what Windows would do. */
function wear(e, own, usual = {}) {
  const v = { ...usual, ...Object.fromEntries(Object.entries(own).filter(([, value]) => value !== undefined)) };
  const put = (name, value) => value !== undefined && e.style.setProperty(name, value);
  put('background', back(v.background));
  put('border-radius', v['border-radius'] && words(v['border-radius']).map(length).join(' '));
  if (parseFloat(v['border-width']) || words(v['border-width']).length > 1) {
    put('border-style', 'solid');
    put('border-width', words(v['border-width']).map(length).join(' '));
    put('border-color', v['border-color'] ?? 'transparent');
  }
  for (const name of ['width', 'height', 'min-width', 'min-height', 'max-width', 'max-height']) if (v[name] && v[name] !== 'auto') put(name, length(v[name]));
  for (const name of ['opacity', 'translate', 'scale', 'rotate', 'transform-origin', 'backdrop-filter']) put(name, v[name]);
  if (v.margin) put('margin', four(v.margin).map(length).join(' '));
  if (gone(v)) e.style.visibility = 'hidden';
  return e;
}

const light = () => matchMedia('(prefers-color-scheme: light)').matches;
/** The colors of Windows, near enough to tell what is ours and what isn't. */
function usualColors() {
  const veil = (dark, bright) => (light() ? `rgb(255 255 255 / ${bright})` : `rgb(255 255 255 / ${dark})`);
  return {
    bar: light() ? 'rgb(238 238 238 / .85)' : 'rgb(32 32 32 / .85)',
    plate: { active: veil(0.09, 0.7), hover: veil(0.07, 0.6), pressed: veil(0.04, 0.4), attention: 'rgb(255 120 90 / .22)' },
    second: veil(0.06, 0.5),
    edge: light() ? 'rgb(0 0 0 / .06)' : 'rgb(255 255 255 / .07)',
    mark: light() ? 'rgb(0 0 0 / .45)' : 'rgb(255 255 255 / .54)',
    accent: resolve(light() ? 'AccentColorDark1' : 'AccentColorLight2', {}).replace(/^AccentColor\w*$/, '#4CC2FF'),
    alarm: light() ? '#C42B1C' : '#FF99A4',
    pause: light() ? '#9D5D00' : '#FCE100',
  };
}

function drawIcon(own, name) {
  const symbol = readSymbol(own.icon);
  const file = picture(own.icon);
  const img = Object.assign(document.createElement('img'), { alt: '', draggable: false });
  img.src = symbol ? `data:image/svg+xml,${encodeURIComponent(symbolSvg(...symbol))}` : file ? fileOf(file) : `/picture/icon/${encodeURIComponent(name ?? '')}`;
  const box = wear(div('app-icon', 'TaskListButton #Icon', img), { ...own, background: undefined }, { width: '24px' });
  img.onerror = () => img.replaceWith(icon('app'));
  return box;
}

function drawApp(t, { text, app, picture: name, many }) {
  // On the page of the second background every app has two windows, whatever else it's doing.
  if (many && !t.windows && !t.loading && !t.states.includes('closed')) t = { ...t, windows: 2, states: ['multiple', ...t.states] };
  const colors = usualColors();
  const button = { ty: 'TaskListButton', id: 'TaskListButton', title: app ?? '' };
  const of = (ty, id) => cascade(text, id ? [button, { ty, id }] : [button], t.states);
  const has = (s) => t.states.includes(s);
  const own = of();
  const near = ['pressed', 'hover', 'attention', 'active'].find(has);

  const { width, margin, translate, scale, rotate, opacity, 'transform-origin': origin, height, ...look } = own;
  const body = wear(div('app-button'), { width, margin, translate, scale, rotate, opacity, 'transform-origin': origin, display: own.display, visibility: own.visibility }, { width: '44px' });
  const plate = wear(div('app-plate', 'TaskListButton'), look, { background: colors.plate[near] ?? 'transparent', 'border-width': '1px', 'border-color': near && !own.background ? colors.edge : 'transparent', 'border-radius': '4px' });
  // As much smaller than the button as Windows makes it.
  if (height) plate.style.setProperty('height', length(height));
  body.append(plate);
  const mark = of('Rectangle', 'RunningIndicator');
  // With a mark for each window there is a single background, as in `is_single` of the engine.
  if (t.windows && marksFor(mark.count, t.windows) < 2) {
    plate.style.right = '7px';
    // Windows gives it a color only while the button has one too.
    const usual = near ? { background: colors.second, 'border-color': colors.edge } : { background: 'transparent', 'border-color': 'transparent' };
    body.append(wear(div('app-second', '#MultiWindowElement'), of('Border', 'MultiWindowElement'), { ...usual, 'border-width': '1px', 'border-radius': '4px', width: '16px' }));
  }
  body.append(drawIcon(of('Image', 'Icon'), name));
  if (t.loading) {
    const { color, background, ...rest } = of('ProgressBar', 'ProgressIndicator');
    const shape = wear(div(has('error') || has('paused') ? 'app-loading' : 'app-loading moves', '#ProgressIndicator', document.createElement('i'), document.createElement('b')), rest, { width: '24px', height: '3.3px', 'border-radius': '2px' });
    shape.style.setProperty('--track', background ?? colors.mark);
    shape.style.setProperty('--bar', color ?? (has('error') ? colors.alarm : has('paused') ? colors.pause : colors.accent));
    body.append(shape);
  } else if (!has('closed')) {
    const { gap, count, ...rest } = mark;
    const usual = { background: has('active') ? colors.accent : has('attention') ? colors.alarm : colors.mark, width: has('active') || has('attention') ? '16px' : '6px', height: '3px', 'border-radius': '1.5px' };
    const row = div('app-marks', '#RunningIndicator', ...Array.from({ length: marksFor(count, t.windows ?? 1) }, () => wear(div('app-mark'), rest, usual)));
    row.style.gap = '3px';
    if (gap) row.style.gap = length(words(gap).at(-1));
    body.append(row);
  }

  return div('app-place', '', body);
}

/** The bar they all stand on, over the same picture as the preview of the Start menu. */
function drawBar(text) {
  const { bar, edge } = usualColors();
  const own = (id) => cascade(text, [{ ty: 'Rectangle', id }], []);
  const { height, margin, ...fill } = own('BackgroundFill');
  return div('app-bar', '', wear(div('app-fill'), fill, { background: bar, 'backdrop-filter': 'blur(30px)' }), wear(div('app-line'), own('BackgroundStroke'), { background: edge, height: '1px' }));
}

/**
 * Fills `box`. `options`: the style, the app if only one is being styled, whose picture to show, `many` for
 * two windows everywhere, `isNow(scene)` and `choose(scene, selector)`.
 */
export function drawAppPreview(box, options) {
  const focused = [...box.querySelectorAll('button')].indexOf(document.activeElement);
  box.style.setProperty('--bar-height', `${Math.min(96, Math.max(24, options.bar || 48))}px`);
  const scene = (t, i) => {
    const b = Object.assign(document.createElement('button'), {
      ariaPressed: String(options.isNow(t)),
      onclick: (e) => options.choose(t, e.target.closest('[data-sel]')?.dataset.sel),
    });
    b.style.gridArea = `1 / ${i % ROW + 1}`;
    b.append(drawApp(t, options), div('app-name', '', t.name));
    return b;
  };
  const all = SCENES.map(scene);
  box.replaceChildren(...[0, ROW].map((from) => div('app-row', '', drawBar(options.text), ...all.slice(from, from + ROW))));
  all[focused]?.focus();
}
