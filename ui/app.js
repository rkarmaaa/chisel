import { appName, CATALOG, matches, short, STATES, withState } from './catalog.js';
import { icon } from './icons.js';
import { countUses, normalize, removeVariable, renameVariable, resolve, rules, set, setVariable, values, variables } from './sheet.js';
import { exportTheme, localFiles, readTheme, THEMES } from './themes.js';

const $ = (id) => document.getElementById(id);
const el = (tag, props = {}, ...kids) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...kids.filter((k) => k != null));
  return e;
};
document.querySelectorAll('[data-icon]').forEach((b) => b.prepend(icon(b.dataset.icon)));

let text = '';
let connected = false;
let nodes = []; // { h, ty, id, title, r, path }
let kind = null; // what is being styled
let app = null; // set while styling a single app
let state = null; // set while styling one state, such as `active`
let props = [];
let errors = []; // from the taskbar and the Start menu
const answers = [{ errors: [], nodes: [] }, { errors: [], nodes: [] }];

// ---- Talking to Chisel ---------------------------------------------------------------------

const post = (path, body = '') => fetch(path, { method: 'POST', headers: { 'X-Chisel': '1' }, body }).catch(() => null);
const send = (message) => post('/send', JSON.stringify(message));

// Holding an arrow key makes many versions of the style: only the latest is worth sending.
let sending = false;
let waiting = false;
async function pushCss() {
  if (sending) return void (waiting = true);
  sending = true;
  do {
    waiting = false;
    await post('/css', text);
  } while (waiting);
  sending = false;
}

const events = new EventSource('/events');
let gone = false;
events.onerror = () => status({ ok: false, message: gone ? 'Chisel è chiuso' : 'Chisel non risponde: riaprilo' });
events.onmessage = (e) => {
  const m = JSON.parse(e.data);
  on[m.t]?.(m);
};

const on = {
  start(m) {
    $('file').textContent = m.file;
    $('autostart').checked = m.autostart;
    replaceText(m.text, false);
  },
  status,
  file: (m) => replaceText(m.text, false),
  changed: (m) => refresh(!!m.start),
  applied(m) {
    answers[+!!m.start].errors = m.errors;
    // Both read the whole sheet, so both report what they can't read.
    const all = answers.flatMap((a) => a.errors).map((e) => [`${e.line} ${e.message}`, e]);
    errors = [...new Map(all).values()].sort((a, b) => a.line - b.line);
    drawProblems();
    drawHead();
  },
  error: (m) => toast(m.message),
  tree(m) {
    const found = [];
    const walk = (n, path) => {
      const here = [...path, n];
      found.push({ ...n, start: !!m.start, path: here });
      n.c?.forEach((c) => walk(c, here));
    };
    if (!m.start) m.roots.forEach((r) => walk(r, []));
    else if (m.roots.length) walk({ ty: 'StartMenu', r: [0, 0, 1, 1], c: m.roots }, []);
    answers[+!!m.start].nodes = found;
    nodes = answers.flatMap((a) => a.nodes);
    drawKinds();
    if (!kind) return m.start ? undefined : choose(CATALOG[0][1][0]);
    drawHead();
    if (!props.length) askProps();
  },
  props(m) {
    if (m.h !== example()?.h || !!m.start !== example().start) return;
    const first = !props.length;
    props = m.props;
    if (first) drawControls();
    else syncControls();
    drawProps();
  },
  hover: (m) => markKind(m.h),
  picked(m) {
    picking(false);
    const k = kindOf(m.h);
    if (k) choose(k);
  },
  pickend: () => picking(false),
};

function status(m) {
  connected = m.ok;
  $('status').textContent = m.message;
  $('status').className = m.ok ? '' : 'off';
  $('pick').disabled = !m.ok;
  if (m.ok) [false, true].forEach(refresh);
}

const refreshTimers = [];
function refresh(start) {
  clearTimeout(refreshTimers[+start]);
  refreshTimers[+start] = setTimeout(() => send({ t: 'tree', start }), 300);
}

let toastTimer;
function toast(message) {
  $('toast').textContent = message;
  $('toast').hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => ($('toast').hidden = true), 5000);
}

// ---- Text and history ----------------------------------------------------------------------

const past = [];
const future = [];
let lastEdit = 0;

function replaceText(next, remember = true, own = false) {
  if (next === text) return;
  if (remember) {
    // One drag or one burst of typing is one step.
    if (own || Date.now() - lastEdit > 600) past.push(text);
    lastEdit = own ? 0 : Date.now();
    future.length = 0;
  }
  text = next;
  if ($('css').value !== text) $('css').value = text;
  paintCode();
  $('undo').disabled = !past.length;
  $('redo').disabled = !future.length;
  if (remember) pushCss();
  drawVariables();
  syncControls();
  drawStyled();
}

function travel(from, to) {
  if (!from.length) return;
  to.push(text);
  lastEdit = 0;
  replaceText(from.pop(), false);
  $('undo').disabled = !past.length;
  $('redo').disabled = !future.length;
  pushCss();
}

$('undo').onclick = () => travel(past, future);
$('redo').onclick = () => travel(future, past);

// Hold to compare with the bar as Windows draws it.
const compare = (original) => {
  $('compare').ariaPressed = String(original);
  send({ t: 'css', text: original ? '' : text });
};
$('compare').onpointerdown = (e) => {
  $('compare').setPointerCapture(e.pointerId);
  compare(true);
};
$('compare').onpointerup = $('compare').onpointercancel = () => compare(false);
$('compare').onkeydown = (e) => {
  if ((e.key === ' ' || e.key === 'Enter') && !e.repeat) compare(true);
};
$('compare').onkeyup = $('compare').onblur = () => {
  if ($('compare').ariaPressed === 'true') compare(false);
};

addEventListener('keydown', (e) => {
  const key = e.key.toLowerCase();
  if (e.ctrlKey && (key === 'z' || key === 'y')) {
    e.preventDefault();
    key === 'y' || e.shiftKey ? travel(future, past) : travel(past, future);
  } else if (e.ctrlKey && e.shiftKey && key === 'c') {
    e.preventDefault();
    $('pick').click();
  } else if (key === 'escape' && $('pick').ariaPressed === 'true') $('pick').click();
});

// ---- CSS editor ----------------------------------------------------------------------------

const TOKENS = /(\/\*[\s\S]*?(?:\*\/|$))|([^{};/]+)(?=\{)|([\w-]+)(?=\s*:)|(:[^;{}]+)/g;
function paintCode() {
  const out = [];
  let at = 0;
  for (const m of text.matchAll(TOKENS)) {
    out.push(text.slice(at, m.index), el('span', { className: m[1] ? 'c' : m[2] ? 's' : m[3] ? 'p' : 'v', textContent: m[0] }));
    at = m.index + m[0].length;
  }
  $('paint').replaceChildren(...out, text.slice(at) + '\n');
}
$('css').oninput = () => {
  replaceText($('css').value);
  suggest();
};
$('css').onscroll = () => ($('paint').style.translate = `${-$('css').scrollLeft}px ${-$('css').scrollTop}px`);
// The line between the page and the code can be dragged; a double click puts it back.
const codeWidth = (px) => {
  if (px) document.body.style.setProperty('--code', `${Math.round(px)}px`);
  else document.body.style.removeProperty('--code');
  localStorage.codeWidth = px ? Math.round(px) : '';
};
codeWidth(+localStorage.codeWidth || 0);
$('grip').onpointerdown = (e) => {
  e.preventDefault();
  $('grip').setPointerCapture(e.pointerId);
};
$('grip').onpointermove = (e) => {
  if ($('grip').hasPointerCapture(e.pointerId)) codeWidth(Math.max(240, Math.min(innerWidth - 600, innerWidth - e.clientX)));
};
$('grip').ondblclick = () => codeWidth(0);
$('grip').onkeydown = (e) => {
  const by = { ArrowLeft: 24, ArrowRight: -24 }[e.key];
  if (by) codeWidth(Math.max(240, Math.min(innerWidth - 600, $('code').offsetWidth + by)));
};

$('code-toggle').onclick = () => {
  const hidden = document.body.classList.toggle('no-code');
  $('code-toggle').ariaPressed = String(!hidden);
};

function goToLine(line) {
  const lines = text.split('\n');
  const start = lines.slice(0, line - 1).join('\n').length + (line > 1 ? 1 : 0);
  $('css').focus();
  $('css').setSelectionRange(start, start + (lines[line - 1]?.length ?? 0));
  $('css').scrollTop = (line - 4) * 22;
}

function drawProblems() {
  $('problems').replaceChildren(
    ...errors.map((e) => el('li', {}, el('button', { textContent: `Riga ${e.line}: ${e.message}`, onclick: () => goToLine(e.line) }))),
  );
}

// ---- Kinds of elements ---------------------------------------------------------------------

const find = (selector) => nodes.filter((n) => matches(selector, n.path));
const visible = (list) => list.filter((n) => n.r?.[2] > 0);
const highlight = (list) => send({ t: 'highlight', hs: visible(list).filter((n) => !n.start).map((n) => n.h) });

function kindButton(k, count, label) {
  const b = el('button', { className: 'kind', onclick: () => choose(k) }, icon(k.icon), label ?? el('span', { textContent: k.name }), el('small', { textContent: count > 1 ? count : '' }));
  b.dataset.sel = k.sel;
  b.onpointerenter = () => highlight(find(k.sel));
  b.onpointerleave = () => highlight([]);
  return b;
}

function drawKinds() {
  $('kinds').replaceChildren(
    ...CATALOG.flatMap(([group, list]) => {
      const there = list.map((k) => [k, visible(find(k.sel)).length]).filter(([, n]) => n);
      if (!there.length) return [];
      return [el('h3', { textContent: group }), ...there.map(([k, n]) => kindButton(k, n))];
    }),
  );
  drawUnique();
  drawStyled();
}

/** Everything else, once per type and name. */
function drawUnique() {
  if (!$('structure').open) return;
  const words = $('filter').value.trim().toLowerCase();
  const all = new Map();
  for (const n of visible(nodes)) {
    if (n.path.length === 1 && n.start) continue;
    const sel = (n.start ? 'StartMenu ' : '') + (n.id ? `#${n.id}` : short(n.ty));
    if (!`${n.ty} ${sel}`.toLowerCase().includes(words)) continue;
    const old = all.get(sel);
    old ? old.n++ : all.set(sel, { n: 1, ty: short(n.ty), id: n.id });
  }
  $('unique').replaceChildren(
    ...[...all].map(([sel, u]) => {
      const label = el('span', {}, u.ty, u.id ? el('b', { textContent: ` #${u.id}` }) : null);
      return el('li', {}, kindButton(custom(sel, u.ty), u.n, label));
    }),
  );
}
$('structure').ontoggle = drawUnique;
$('filter').oninput = drawUnique;

const custom = (sel, ty) => ({
  name: sel, icon: 'app', sel,
  // Parts of a button follow the state the button is in.
  states: find(sel)[0]?.path.some((n) => /(Button|IconView)$/.test(n.ty) && !n.ty.startsWith('Windows.')) ? ['active', 'hover', 'pressed'] : undefined,
  show: ty === 'TextBlock' ? ['text', 'move', 'look'] : ty === 'Image' ? ['image', 'icon', 'move', 'look'] : ['fill', 'glass', 'border', 'text', 'move', 'look'],
});

const known = () => CATALOG.flatMap(([, list]) => list);

/** The shared kind for a picked element: the closest one around it. */
function kindOf(h) {
  const path = nodes.find((n) => n.h === h)?.path;
  for (let end = path?.length ?? 0; end > 0; end--) {
    const here = path.slice(0, end);
    const k = known().filter((k) => matches(k.sel, here)).at(-1);
    if (k) return k;
  }
  const n = path?.at(-1);
  return n && custom(n.id ? `#${n.id}` : short(n.ty), short(n.ty));
}

function markKind(h) {
  const sel = h && kindOf(h)?.sel;
  for (const b of $('kinds').querySelectorAll('.kind')) b.style.outline = b.dataset.sel === sel ? '2px solid var(--accent)' : '';
}

const plain = (s) => s.replace(/\[.*?\]|:\w+(?!\()/g, '');
function drawStyled() {
  const styled = rules(text).filter((r) => r.decls.length).map((r) => r.selector);
  for (const b of document.querySelectorAll('.kind[data-sel]')) {
    b.classList.toggle('styled', styled.some((s) => s === b.dataset.sel || (b.dataset.sel.startsWith('TaskListButton') && plain(s) === b.dataset.sel) || plain(s) === b.dataset.sel));
    b.ariaCurrent = String(b.dataset.sel === kind?.sel);
  }
}

function picking(on) {
  $('pick').ariaPressed = String(on);
  $('pick').lastChild.textContent = on ? 'Clicca sulla barra' : 'Seleziona sulla barra';
  if (!on) markKind(null);
}
$('pick').onclick = () => {
  const on = $('pick').ariaPressed !== 'true';
  picking(on);
  send({ t: 'pick', on });
};

// ---- What is being styled ------------------------------------------------------------------

const selectorFor = (state) => withState(app ? kind.sel.replace('TaskListButton', `TaskListButton[title^="${app}"]`) : kind.sel, state);
const selector = () => selectorFor(state);
const example = () => visible(find(kind?.sel ?? ''))[0] ?? find(kind?.sel ?? '')[0];

function choose(k, only = null, when = null) {
  kind = k;
  app = only;
  state = when;
  showVariables(false);
  props = [];
  $('look').scrollTop = 0;
  drawHead();
  drawControls();
  drawStyled();
  drawProps();
  askProps();
}

function askProps() {
  const e = example();
  if (e?.h) send({ t: 'props', h: e.h, start: e.start });
}

function drawHead() {
  if (!kind) return;
  $('name').textContent = kind.name;
  const n = visible(find(kind.sel)).length;
  $('count').textContent = n === 1 ? '1 elemento' : `${n} elementi, stesso stile`;
  drawStates();
  $('only').hidden = !app;
  $('only').firstChild.textContent = `Stai modificando solo ${app}`;
  if (document.activeElement !== $('selector')) $('selector').value = selector();
  $('single').hidden = !kind.single;
  if (kind.single) {
    const names = [...new Set(find('TaskListButton').map((b) => b.title && appName(b.title)).filter(Boolean))];
    $('apps').replaceChildren(...names.map((name) => el('button', { textContent: name, ariaPressed: String(name === app), onclick: () => choose(kind, name, state) })));
  }
  $('reset').disabled = !Object.keys(values(text, selector())).length;
}
function drawStates() {
  const word = (s) => STATES[s][kind.tray ? 1 : 0] ?? STATES[s][0];
  const all = kind.states ? [null, ...kind.states] : [];
  $('states').replaceChildren(
    ...all.map((s) => el('button', {
      textContent: s ? word(s) : 'Sempre',
      className: s && Object.keys(values(text, selectorFor(s))).length ? 'own' : '',
      ariaPressed: String(s === state),
      onclick: () => choose(kind, app, s),
    })),
  );
}
$('all').onclick = () => choose(kind, null, state);
$('selector').onchange = () => {
  const s = normalize($('selector').value);
  if (s) choose(known().find((k) => k.sel === s) ?? custom(s, short(find(s)[0]?.ty ?? '')));
};
$('reset').onclick = () => {
  let next = text;
  for (const name of Object.keys(values(text, selector()))) next = set(next, selector(), name, null);
  replaceText(next, true, true);
};

// ---- Controls ------------------------------------------------------------------------------

const GROUPS = {
  fill: ['Sfondo', [{ kind: 'fill', label: '' }]],
  glass: ['Effetti', [
    { name: 'backdrop-filter', label: 'Sfocatura', icon: 'blur', kind: 'filter', fn: 'blur', units: ['px'], rest: 0 },
    { name: 'backdrop-filter', label: 'Saturazione', icon: 'contrast', kind: 'filter', fn: 'saturate', units: ['%', ''], rest: 1 },
    { name: 'grain', label: 'Grana', icon: 'grain', kind: 'range', units: ['%', ''], rest: 0 },
  ]],
  border: ['Bordo', [
    { name: 'border-radius', label: 'Angoli', icon: 'corner', kind: 'range', units: ['px', '%', 'em'], of: 'own' },
    { name: 'border-width', label: 'Spessore', icon: 'weight', kind: 'range', units: ['px', 'em'] },
    { name: 'border-color', label: 'Colore', icon: 'drop', kind: 'color' },
  ]],
  text: ['Testo', [
    { name: 'color', label: 'Colore', icon: 'drop', kind: 'color', from: ['Foreground'] },
    { name: 'font-family', label: 'Font', icon: 'font', kind: 'text', list: 'fonts', hint: 'Segoe UI Variable' },
    { name: 'font-size', label: 'Dimensione', icon: 'text', kind: 'range', units: ['px', 'em', '%'], of: 'text', rest: 12, from: ['FontSize'] },
    { name: 'font-weight', label: 'Peso', icon: 'weight', kind: 'range', step: 100, rest: 400 },
  ]],
  image: ['Immagine', [{ name: 'icon', label: 'File', icon: 'image', kind: 'path', hint: 'C:/icone/app.png' }]],
  icon: ['Misure', [{ name: 'width', label: 'Lato', icon: 'size', kind: 'range', units: ['px', '%', 'em'], rest: 24, from: ['Width'] }]],
  size: ['Dimensioni', [
    { name: 'width', label: 'Larghezza', icon: 'wide', kind: 'range', units: ['px', '%', 'vw', 'em'], from: ['Width'], drawn: 2 },
    { name: 'height', label: 'Altezza', icon: 'tall', kind: 'range', units: ['px', '%', 'vh', 'em'], from: ['Height'], drawn: 3, vertical: true },
  ]],
  space: ['Margini', [
    { name: 'margin', label: 'Sopra', icon: 'up', kind: 'part', units: ['px', '%', 'em', 'vw'], count: 4, at: 0, min: -100, from: ['Margin'] },
    { name: 'margin', label: 'Destra', icon: 'right', kind: 'part', units: ['px', '%', 'em', 'vw'], count: 4, at: 1, min: -100, from: ['Margin'] },
    { name: 'margin', label: 'Sotto', icon: 'down', kind: 'part', units: ['px', '%', 'em', 'vw'], count: 4, at: 2, min: -100, from: ['Margin'] },
    { name: 'margin', label: 'Sinistra', icon: 'left', kind: 'part', units: ['px', '%', 'em', 'vw'], count: 4, at: 3, min: -100, from: ['Margin'] },
  ]],
  padding: ['Padding', [
    { name: 'padding', label: 'Sopra', icon: 'up', kind: 'part', units: ['px', '%', 'em', 'vw'], count: 4, at: 0, from: ['Padding'] },
    { name: 'padding', label: 'Destra', icon: 'right', kind: 'part', units: ['px', '%', 'em', 'vw'], count: 4, at: 1, from: ['Padding'] },
    { name: 'padding', label: 'Sotto', icon: 'down', kind: 'part', units: ['px', '%', 'em', 'vw'], count: 4, at: 2, from: ['Padding'] },
    { name: 'padding', label: 'Sinistra', icon: 'left', kind: 'part', units: ['px', '%', 'em', 'vw'], count: 4, at: 3, from: ['Padding'] },
  ]],
  place: ['Posizione', [
    { name: 'translate', label: 'Orizzontale', icon: 'right', kind: 'part', units: ['px', '%', 'vw'], of: 'own', count: 2, at: 0, min: -200 },
    { name: 'translate', label: 'Verticale', icon: 'down', kind: 'part', units: ['px', '%', 'vh'], of: 'own', vertical: true, count: 2, at: 1, min: -200 },
  ]],
  move: ['Trasforma', [
    { name: 'scale', label: 'Scala', icon: 'size', kind: 'range', units: ['%', ''], rest: 1 },
    { name: 'rotate', label: 'Rotazione', icon: 'rotate', kind: 'range', units: ['deg', 'turn', 'rad'], min: -360, rest: 0 },
  ]],
  look: ['Visibilità', [
    { name: 'opacity', label: 'Opacità', icon: 'eye', kind: 'range', units: ['%', ''], max: 1, rest: 1 },
    { name: 'display', label: 'Nascondi', icon: 'hidden', kind: 'check', value: 'none' },
  ]],
};

const change = (name, value) => replaceText(set(text, selector(), name, value));
const current = (names = []) => props.find((p) => names.includes(p.name))?.value;
let live = [];

// Offered wherever the element has what they change.
const NEEDS = { glass: ['Background', 'Fill'], size: ['Width'], space: ['Margin'], padding: ['Padding'], place: ['Margin'] };
const offered = (g) => {
  if (kind.hide?.includes(g)) return false;
  if (kind.show.includes(g)) return true;
  if (g === 'size' && kind.show.includes('icon')) return false;
  return !!NEEDS[g]?.some((n) => props.some((p) => p.name === n));
};

function drawControls() {
  live = [];
  $('controls').replaceChildren(
    ...Object.keys(GROUPS).filter(offered).map((g) => {
      const [title, fields] = GROUPS[g];
      const inside = el('div', { className: 'fields' }, ...fields.flatMap((f) => (f.kind === 'fill' ? fillEditor() : [field(f)])));
      return el('section', { className: 'line' }, el('h3', { textContent: title }), inside);
    }),
  );
  syncControls();
}

/** `raggio 12 px`: the name opens a menu, the value is typed in place. */
function shell(name, f) {
  const box = el('span', { className: 'in' });
  const label = el('button', { className: 'label', title: 'Variabili e altro' }, icon(f.icon), name.toLowerCase());
  const r = el('span', { className: 'field' }, label, box);
  label.onclick = () => openMenu(f, r, label);
  return { r, label, box };
}

function field(f) {
  const { r, label, box } = shell(f.label, f);
  const { sync, clear } = KINDS[f.kind](f, box, `f-${f.name}-${f.label}`);
  r.clear = clear ?? (() => change(f.name, null));
  live.push((now, own) => {
    const set = sync(now[f.name]);
    r.classList.toggle('set', set && own[f.name] !== undefined);
    tagVariable(r, label, own[f.name], f.kind);
  });
  return r;
}

function syncControls() {
  if (!kind) return;
  const all = variables(text);
  const own = values(text, selector());
  // What isn't set for this state, or this app, looks the way it does in general.
  const now = Object.assign({}, ...[values(text, kind.sel), values(text, selectorFor(null)), own]);
  for (const name in now) now[name] = resolve(now[name], all);
  live.forEach((f) => f(now, own));
  drawHead();
}

// ---- Numbers and units ---------------------------------------------------------------------

const UNIT_NAMES = {
  px: 'pixel', '%': 'percentuale', em: 'altezza del testo', vw: 'larghezza della finestra', vh: 'altezza della finestra',
  deg: 'gradi', turn: 'giri', rad: 'radianti', '': 'numero',
};
const measure = (value) => {
  const m = String(value ?? '').trim().replace(',', '.').match(/^([-+]?(?:\d+\.?\d*|\.\d+))\s*([a-z%]*)$/i);
  return m && { n: +m[1], unit: m[2].toLowerCase() };
};
const sizeOf = (n) => n?.n ?? n?.r?.slice(2);

/** How much one of a unit is worth, in pixels, degrees or plain numbers. */
function worth(unit, f) {
  const path = example()?.path ?? [];
  const side = f.vertical ? 1 : 0;
  const view = sizeOf(path.find((n) => n.ty !== 'StartMenu' && n.r?.[2] > 0));
  if (/^[sld]?v[wh]$/.test(unit)) return (view?.[unit.endsWith('h') ? 1 : 0] || 100) / 100;
  if (unit === 'em' || unit === 'rem') return 14;
  if (unit === 'turn') return 360;
  if (unit === 'rad') return 180 / Math.PI;
  if (unit !== '%') return 1;
  if (!f.units?.includes('px')) return 0.01;
  if (f.of === 'text') return 0.14;
  const own = sizeOf(path.at(-1));
  if (f.of === 'own') return ((f.name === 'border-radius' ? own && Math.min(...own) : own?.[side]) || 100) / 100;
  return (sizeOf(path.at(-2))?.[side] || 100) / 100;
}
const inUnit = (n, unit, f) => +(n / worth(unit, f)).toFixed(unit === 'px' || unit === '%' ? 1 : 3);

/** What fills its window, like the bar itself, is best sized as a part of it. */
function usualUnit(f) {
  if (f.drawn !== 2) return f.units?.[0] ?? '';
  const path = example()?.path ?? [];
  const view = sizeOf(path.find((n) => n.ty !== 'StartMenu' && n.r?.[2] > 0));
  return view && sizeOf(path.at(-1))?.[0] > view[0] * 0.9 ? '%' : 'px';
}

/** A number to type, with its unit. Arrow keys change it: Shift for bigger steps, Alt for smaller. */
function number(box, f, write) {
  const n = el('input', { id: f.id ?? '', inputMode: 'decimal', ariaLabel: f.label ?? '', autocomplete: 'off', spellcheck: false });
  const units = f.units ?? [];
  let unit = units[0] ?? '';
  const mark = units.length > 1
    ? el('button', { className: 'unit', title: 'Cambia unità', onclick: () => openUnits(mark, f, units, unit, toUnit) }, el('span'), icon('caret'))
    : el('span', { className: 'unit' }, el('span'));
  box.append(el('span', { className: 'num' }, n, mark));
  const showUnit = (u) => {
    unit = u;
    mark.firstChild.textContent = { deg: '°', '': units.length > 1 ? '×1' : '' }[u] ?? u;
  };
  showUnit(unit);
  const put = (v) => write(`${f.min < 0 ? v : Math.max(0, v)}${unit}`);
  const toUnit = (next) => {
    const v = inUnit((measure(n.value)?.n ?? 0) * worth(unit, f), next, f);
    showUnit(next);
    n.value = v;
    put(v);
  };
  n.oninput = () => {
    const typed = measure(n.value);
    if (!typed) return;
    // “80%” is a number and a unit.
    if (typed.unit && units.includes(typed.unit)) showUnit(typed.unit);
    put(typed.n);
  };
  n.onchange = () => {
    const typed = n.value.trim();
    const variable = typed.match(/^(?:var\()?(--[\w\p{L}-]+)\)?$/u)?.[1];
    if (variable && f.name) change(f.name, `var(${variable})`);
    else if (!typed) n.closest('.field')?.clear?.();
    syncControls();
    drawVariables();
  };
  selectAll(n);
  n.onkeydown = (e) => {
    if (e.key === 'Enter') return void n.blur();
    if (e.key !== 'ArrowUp' && e.key !== 'ArrowDown') return;
    e.preventDefault();
    const step = f.step ?? { '': 0.1, em: 0.1, turn: 0.05, rad: 0.1 }[unit] ?? 1;
    const by = step * (e.shiftKey ? 10 : e.altKey ? 0.1 : 1) * (e.key === 'ArrowUp' ? 1 : -1);
    const v = +((measure(n.value)?.n ?? 0) + by).toFixed(3);
    n.value = f.min < 0 ? v : Math.max(0, v);
    put(+n.value);
  };
  /** Shows a CSS value, or a plain number in the unit that suits the field. */
  return (value) => {
    if (document.activeElement === n) return;
    let m = measure(value) ?? { n: 0, unit: '' };
    if (typeof value === 'number') {
      const u = usualUnit(f);
      m = { n: inUnit(value, u, f), unit: u };
    } else if (!m.unit && !units.includes('')) m.unit = units[0] ?? '';
    showUnit(m.unit);
    n.value = +m.n.toFixed(3);
  };
}

function openUnits(mark, f, units, now, pick) {
  const menu = $('unit-menu');
  const base = (measure(mark.previousSibling.value)?.n ?? 0) * worth(now, f);
  menu.replaceChildren(...units.map((u) => {
    const b = el('button', { role: 'option', ariaSelected: String(u === now), onclick() {
      menu.hidePopover();
      mark.focus();
      if (u !== now) pick(u);
    } }, el('b', { textContent: u === 'deg' ? '°' : u || '×1' }), el('span', { textContent: UNIT_NAMES[u] }), el('small', { textContent: inUnit(base, u, f) }));
    return b;
  }));
  menu.showPopover();
  const at = mark.getBoundingClientRect();
  menu.style.left = `${Math.min(at.left - 6, innerWidth - menu.offsetWidth - 8)}px`;
  menu.style.top = `${at.bottom + 4 + menu.offsetHeight > innerHeight ? at.top - menu.offsetHeight - 4 : at.bottom + 4}px`;
  (menu.querySelector('[aria-selected=true]') ?? menu.firstChild).focus();
}
$('unit-menu').onkeydown = (e) => {
  const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
  if (!step) return;
  e.preventDefault();
  const all = [...$('unit-menu').children];
  all[(all.indexOf(document.activeElement) + step + all.length) % all.length].focus();
};

const KINDS = {
  range(f, box, id) {
    const show = number(box, { ...f, id }, (v) => change(f.name, v));
    return {
      sync(v) {
        const n = parseFloat(current(f.from));
        // Most elements have no size of their own: show the one they are drawn at.
        show(v ?? (Number.isFinite(n) ? n : (f.rest ?? (f.drawn && Math.round(sizeOf(example())?.[f.drawn - 2] ?? 0)) ?? 0)));
        return v !== undefined;
      },
    };
  },
  // One value of several: `margin: 0px 4px 0px 4px`, `translate: 0px -2px`.
  part(f, box, id) {
    const parts = (v) => {
      // XAML starts from the left, CSS from the top.
      const found = v ?? current(f.from)?.split(',').map((_, i, all) => all[[1, 2, 3, 0][i]]).join(' ');
      const n = (found ?? '').split(/\s+/).filter(Boolean).map((p) => (measure(p)?.unit || !measure(p) ? p : `${p}px`));
      const none = '0px';
      if (f.count === 2) return [n[0] ?? none, n[1] ?? none];
      return [n[0] ?? none, n[1] ?? n[0] ?? none, n[2] ?? n[0] ?? none, n[3] ?? n[1] ?? n[0] ?? none];
    };
    const now = () => resolve(values(text, selector())[f.name] ?? values(text, kind.sel)[f.name], variables(text));
    const show = number(box, { ...f, id }, (v) => {
      const p = parts(now());
      p[f.at] = v;
      change(f.name, p.join(' '));
    });
    return {
      sync(v) {
        show(parts(v)[f.at]);
        return v !== undefined;
      },
    };
  },
  text(f, box, id) {
    const input = el('input', { id, placeholder: f.hint ?? '', ariaLabel: f.label, spellcheck: false, autocomplete: 'off' });
    if (f.list) input.setAttribute('list', f.list);
    input.oninput = () => change(f.name, input.value.trim() || null);
    box.append(input);
    return {
      sync(v) {
        if (document.activeElement !== input) input.value = v ?? '';
        return v !== undefined;
      },
    };
  },
  // People paste paths; the CSS needs url("…").
  path(f, box, id) {
    const input = el('input', { id, placeholder: f.hint, ariaLabel: f.label, spellcheck: false, autocomplete: 'off' });
    input.onchange = () => change(f.name, toUrl(input.value));
    box.append(input);
    return {
      sync(v) {
        if (document.activeElement !== input) input.value = fromUrl(v);
        return v !== undefined;
      },
    };
  },
  check(f, box, id) {
    const input = el('input', { type: 'checkbox', id, ariaLabel: f.label });
    input.onchange = () => change(f.name, input.checked ? f.value : null);
    box.append(input);
    return { sync: (v) => ((input.checked = v === f.value), v !== undefined) };
  },
  color(f, box, id) {
    const c = colorInput(box, id, f.label, (v) => change(f.name, v));
    return {
      sync(v) {
        c(readColor(v) ?? readColor(xamlColor(current(f.from))) ?? ['#808080', 1]);
        return v !== undefined;
      },
    };
  },
  // backdrop-filter holds two values, so each field rewrites only its own part.
  filter(f, box, id) {
    const part = new RegExp(`${f.fn}\\([^)]*\\)`);
    const write = (value) => {
      const old = values(text, selector())[f.name] ?? '';
      const rest = old.replace(part, '').replace(/^none$/, '').trim();
      change(f.name, [rest, value].filter(Boolean).join(' ') || null);
    };
    const show = number(box, { ...f, id }, (v) => write(`${f.fn}(${v})`));
    return {
      clear: () => write(null),
      sync(v) {
        const m = v?.match(part)?.[0];
        show(m ? m.slice(f.fn.length + 1, -1) : f.rest);
        return !!m;
      },
    };
  },
};

/** A click puts the cursor in the middle of a value; people expect to replace it. */
function selectAll(input) {
  let fresh = false;
  input.addEventListener('pointerdown', () => (fresh = document.activeElement !== input));
  input.addEventListener('click', () => {
    if (fresh && input.selectionStart === input.selectionEnd) input.select();
    fresh = false;
  });
  input.addEventListener('focus', () => input.select());
}

/** The HEX code, and its square: a click opens the browser's color picker. */
function colorInput(box, id, label, write) {
  const pick = el('input', { type: 'color', ariaLabel: `Scegli ${label || 'il colore'}` });
  const hex = el('input', { className: 'hex', id, ariaLabel: `${label || 'Colore'}, codice HEX`, autocomplete: 'off', spellcheck: false, maxLength: 64 });
  const square = el('span', { className: 'square' }, pick);
  box.append(hex, square);
  let alpha = 1;
  const read = () => {
    const typed = hex.value.trim();
    const code = typed.match(/^#?([\da-f]{1,8})$/i)?.[1];
    if (!code) return readColor(typed);
    // “2” and “24” are short for a gray: #222222, #242424.
    return readColor(`#${code.length < 3 ? code.repeat(6 / code.length) : code}`);
  };
  const paint = (c, a) => {
    pick.value = c;
    alpha = a;
    square.style.setProperty('--now', c + hex2(a * 255));
  };
  const code = () => (pick.value + (alpha < 1 ? hex2(alpha * 255) : '')).toUpperCase();
  hex.oninput = () => {
    const c = read();
    hex.classList.toggle('wrong', !c && !/^#?[\da-f]{0,7}$/i.test(hex.value.trim()));
    if (c) square.style.setProperty('--now', c[0]);
    // Four digits are a color with transparency, but far more often six on their way.
    if (c && !/^#?[\da-f]{4}$/i.test(hex.value.trim())) {
      paint(...c);
      write(code());
    }
  };
  hex.onchange = () => {
    const c = read();
    if (c) {
      paint(...c);
      write(code());
    }
    hex.classList.remove('wrong');
    hex.value = code();
  };
  // Braces matter: a handler that returns false cancels the key that was typed.
  hex.onkeydown = (e) => {
    if (e.key === 'Enter') hex.blur();
  };
  selectAll(hex);
  pick.oninput = () => {
    if (!alpha) alpha = 1; // A new color nobody can see would look broken.
    paint(pick.value, alpha);
    hex.value = code();
    write(code());
  };
  return ([c, a]) => {
    paint(c, a);
    if (document.activeElement !== hex) hex.value = code();
  };
}

const SWATCHES = ['#111111', '#2B2B2B', '#F2F2F2', '#3B6CF0', '#17A3B8', '#1FA97A', '#F0A13A', '#E5533D', '#D6457F', '#7A5AE0'];

/** Color, gradient or picture: three ways to fill the same property. */
function fillEditor() {
  const line = (label, i) => shell(label, { name: 'background', icon: i, kind: label === 'Colore' ? 'color' : '' });
  const color = line('Colore', 'drop');
  const swatches = el('span', { className: 'swatches' }, ...SWATCHES.map((c) => {
    const b = el('button', { title: c, ariaLabel: `Colore ${c}`, onclick: () => change('background', c) });
    b.style.background = c;
    return b;
  }));
  const showColor = colorInput(color.box, '', 'Colore', (v) => change('background', v));

  const ends = line('Da', 'drop');
  const second = line('A', 'drop');
  let [from, to] = ['#7a5ae0', '#17a3b8'];
  const showFrom = colorInput(ends.box, '', 'Primo colore', (v) => ((from = v), writeGradient()));
  const showTo = colorInput(second.box, '', 'Secondo colore', (v) => ((to = v), writeGradient()));
  const turn = line('Angolo', 'rotate');
  let angle = 90;
  const writeGradient = () => change('background', `linear-gradient(${angle}deg, ${from}, ${to})`);
  const showAngle = number(turn.box, { step: 5, min: -360, label: 'Angolo', units: ['deg'] }, (v) => {
    angle = parseFloat(v);
    writeGradient();
  });

  const image = line('File', 'image');
  const path = el('input', { placeholder: 'C:/immagini/sfondo.png', spellcheck: false, ariaLabel: 'File immagine' });
  path.onchange = () => change('background', toUrl(path.value));
  image.box.append(path);
  for (const f of [color, ends, second, turn, image]) {
    f.r.classList.add('set');
    f.r.clear = () => change('background', null);
  }

  const panes = { Originale: [], Nessuno: [], Colore: [color.r, swatches], Sfumatura: [ends.r, second.r, turn.r], Immagine: [image.r] };
  let tab = null;
  const looks = { Originale: 'undo', Nessuno: 'none', Colore: 'drop', Sfumatura: 'gradient', Immagine: 'image' };
  const tabs = el('span', { className: 'tabs' }, ...Object.keys(panes).map((name) => el('button', {
    onclick() {
      tab = name;
      if (name === 'Originale') change('background', null);
      else if (name === 'Nessuno') change('background', 'transparent');
      else if (name === 'Sfumatura') writeGradient();
      else if (name === 'Colore' && !(readColor(resolve(values(text, selector()).background, variables(text)))?.[1] > 0)) change('background', '#2B2B2B');
      syncControls();
    },
  }, icon(looks[name]), name.toLowerCase())));
  live.push((now, own) => {
    const v = own.background === undefined ? undefined : now.background;
    tabs.firstChild.lastChild.textContent = state ? 'come sempre' : 'originale';
    tagVariable(color.r, color.label, own.background, 'color');
    const found = v === undefined ? 'Originale' : v === 'transparent' || v === 'none' ? 'Nessuno' : v.startsWith('linear-gradient') ? 'Sfumatura' : v.startsWith('url(') ? 'Immagine' : 'Colore';
    // The picture tab stays open while its path is still empty.
    if (tab !== 'Immagine' || found !== 'Originale') tab = found;
    [...tabs.children].forEach((t, i) => (t.ariaPressed = String(Object.keys(panes)[i] === tab)));
    for (const [name, rows] of Object.entries(panes)) rows.forEach((r) => (r.hidden = name !== tab));
    if (found === 'Colore') showColor(readColor(v) ?? ['#2B2B2B', 1]);
    const m = v?.match(/^linear-gradient\(([\d.]+)deg, (#[\da-f]+)[^,]*, (?:.*, )?(#[\da-f]+)[^,]*\)$/i);
    if (m) [angle, from, to] = [+m[1], m[2], m[3]];
    showAngle(angle);
    showFrom(readColor(from));
    showTo(readColor(to));
    if (document.activeElement !== path) path.value = found === 'Immagine' ? fromUrl(v) : '';
  });
  return [tabs, ...Object.values(panes).flat()];
}

const toUrl = (path) => {
  const p = path.trim().replace(/^"|"$/g, '').replaceAll('\\', '/');
  return p ? `url("${p}")` : null;
};
const fromUrl = (v) => v?.match(/^url\(["']?(.*?)["']?\)$/)?.[1] ?? '';
const hex2 = (n) => Math.round(n).toString(16).padStart(2, '0');
/** #AARRGGBB → #RRGGBBAA */
const xamlColor = (v) => (/^#[\da-f]{8}$/i.test(v) ? `#${v.slice(3)}${v.slice(1, 3)}` : v);

/** Any CSS color as [#rrggbb, alpha]. */
function readColor(v) {
  if (!v || !CSS.supports('color', v)) return null;
  // The canvas below rounds translucent colors, so hex goes straight through.
  const hex = v.match(/^(#[\da-f]{6})([\da-f]{2})?$/i);
  if (hex) return [hex[1], hex[2] ? parseInt(hex[2], 16) / 255 : 1];
  const c = (readColor.canvas ??= new OffscreenCanvas(1, 1).getContext('2d', { willReadFrequently: true }));
  c.clearRect(0, 0, 1, 1);
  c.fillStyle = v;
  c.fillRect(0, 0, 1, 1);
  const [r, g, b, a] = c.getImageData(0, 0, 1, 1).data;
  return [`#${hex2(r)}${hex2(g)}${hex2(b)}`, a / 255];
}

// ---- Variables -----------------------------------------------------------------------------

const typeOf = (value) => (readColor(value) ? 'color' : measure(value) ? 'size' : 'text');
const swatch = (value) => {
  const c = resolve(value, variables(text));
  if (!readColor(c)) return null;
  const s = el('span', { className: 'swatch' });
  s.style.background = c;
  return s;
};

function showVariables(on) {
  $('vars').hidden = !on;
  $('look').hidden = on;
  $('vars-open').ariaCurrent = String(on);
  if (on) document.querySelectorAll('.kind[data-sel]').forEach((b) => (b.ariaCurrent = 'false'));
  drawVariables();
}
$('vars-open').onclick = () => showVariables(true);

function freeName(type) {
  const base = { color: 'colore', size: 'misura', text: 'testo' }[type];
  const all = variables(text);
  let n = 1;
  while (`--${base}-${n}` in all) n++;
  return `--${base}-${n}`;
}
for (const b of document.querySelectorAll('[data-new]')) {
  b.onclick = () => {
    const name = freeName(b.dataset.new);
    replaceText(setVariable(text, name, { color: '#3B6CF0', size: '10px', text: 'Segoe UI' }[b.dataset.new]), true, true);
    const input = $('var-list').querySelector(`[data-name="${name}"] .name`);
    input?.focus();
    input?.select();
  };
}

let drawnVariables = null;
let syncVariables = [];
function drawVariables() {
  const all = variables(text);
  const names = Object.keys(all);
  $('vars-open').lastElementChild.textContent = names.length || '';
  drawChips(all);
  if ($('vars').hidden) return void (drawnVariables = null);
  // Rows stay while only values change, so typing isn't interrupted.
  const shape = names.map((n) => n + typeOf(resolve(all[n], all))).join();
  if (shape !== drawnVariables) {
    drawnVariables = shape;
    syncVariables = [];
    $('var-list').replaceChildren(...names.map((name) => variableRow(name, resolve(all[name], all))));
  }
  syncVariables.forEach((f) => f(all));
}

function variableRow(name, first) {
  const type = typeOf(first);
  const box = el('div', { className: 'in' });
  const write = (value) => replaceText(setVariable(text, name, value));
  let show;
  if (type === 'color') {
    const c = colorInput(box, '', name, write);
    show = (v) => c(readColor(v) ?? ['#808080', 1]);
  } else if (type === 'size') {
    const { unit } = measure(first);
    const units = ['deg', 'turn', 'rad'].includes(unit) ? ['deg', 'turn', 'rad'] : unit ? ['px', '%', 'em', 'vw', 'vh'] : [''];
    show = number(box, { label: name, min: -Infinity, units }, write);
  } else {
    const input = el('input', { ariaLabel: `Valore di ${name}`, spellcheck: false, oninput() {
      if (input.value.trim()) write(input.value.trim());
    } });
    box.append(input);
    show = (v) => document.activeElement !== input && (input.value = v);
  }
  const label = el('input', { className: 'name', value: name, ariaLabel: 'Nome', spellcheck: false, autocomplete: 'off' });
  label.onchange = () => {
    const next = `--${label.value.trim().replace(/^-+/, '').toLowerCase().replace(/[^\p{L}\d_-]+/gu, '-')}`;
    if (next === '--' || next === name) return void (label.value = name);
    if (next in variables(text)) {
      label.value = name;
      return toast(`${next} esiste già`);
    }
    replaceText(renameVariable(text, name, next), true, true);
  };
  label.onkeydown = (e) => {
    if (e.key === 'Enter') label.blur();
  };
  const uses = el('small');
  const remove = el('button', { className: 'link', textContent: 'Elimina', ariaLabel: `Elimina ${name}`, onclick() {
    const n = countUses(text, name);
    replaceText(removeVariable(text, name), true, true);
    toast(n ? `${name} eliminata: dove era usata resta il suo valore` : `${name} eliminata`);
  } });
  syncVariables.push((all) => {
    show(resolve(all[name], all));
    const n = countUses(text, name);
    uses.textContent = n === 1 ? 'usata 1 volta' : n ? `usata ${n} volte` : 'non usata';
  });
  const li = el('li', {}, label, box, uses, remove);
  li.dataset.name = name;
  return li;
}

/** What a field's name opens: variables to use, making one, removing the value. */
function openMenu(f, field, label) {
  const all = variables(text);
  const type = { color: 'color', range: 'size', text: 'text' }[f.kind];
  const raw = values(text, selector())[f.name];
  const now = resolve(raw, all);
  const pick = (act) => () => {
    $('var-menu').hidePopover();
    act();
  };
  const item = (name, act, ...before) => el('button', { onclick: pick(act) }, ...before, name);
  const edit = (next) => () => replaceText(next(), true, true);
  const fits = type ? Object.keys(all).filter((n) => typeOf(resolve(all[n], all)) === type) : [];
  const items = fits.map((n) => {
    const b = item(n, edit(() => set(text, selector(), f.name, `var(${n})`)), swatch(all[n]));
    b.append(el('small', { textContent: all[n] }));
    return b;
  });
  if (type && now && !raw.startsWith('var(')) {
    items.push(item('Crea una variabile da questo valore', edit(() => {
      const name = freeName(type);
      return set(setVariable(text, name, now), selector(), f.name, `var(${name})`);
    })));
  }
  if (type && !fits.length && !now) items.push(item('Crea la prima variabile', () => showVariables(true)));
  if (field.classList.contains('set')) items.push(item('Togli', () => field.clear()));
  if (!items.length) items.push(el('p', { textContent: 'Scrivi un valore qui accanto' }));
  const menu = $('var-menu');
  menu.replaceChildren(...items);
  menu.showPopover();
  const at = label.getBoundingClientRect();
  menu.style.left = `${Math.min(at.left - 6, innerWidth - menu.offsetWidth - 8)}px`;
  menu.style.top = `${Math.min(at.bottom + 4, innerHeight - menu.offsetHeight - 8)}px`;
}

function tagVariable(row, label, raw, type) {
  const name = ['color', 'range', 'text'].includes(type) ? raw?.match(/^var\(\s*(--[^\s,)]+)/)?.[1] : null;
  label.querySelector('small')?.remove();
  if (name) label.append(el('small', { textContent: name }));
  row.classList.toggle('uses', !!name);
}

// In the code: a strip to click, and suggestions while typing.

function drawChips(all) {
  const names = Object.keys(all);
  const make = el('button', { title: 'Seleziona un valore nel CSS e premi qui per farne una variabile', onclick: extract, textContent: '+ Variabile' });
  $('chips').replaceChildren(...names.map((n) => el('button', { title: `Inserisci var(${n}), ora ${all[n]}`, onclick: () => insert($('css').selectionStart, $('css').selectionEnd, n) }, swatch(all[n]), n)), make);
}
// Clicking must not take the caret away from the code.
$('chips').onpointerdown = $('suggest').onpointerdown = (e) => e.preventDefault();

function insert(from, to, name) {
  const css = $('css');
  css.focus();
  css.setRangeText(`var(${name})`, from, to, 'end');
  $('suggest').hidden = true;
  replaceText(css.value, true, true);
}

function extract() {
  const { selectionStart: from, selectionEnd: to } = $('css');
  const value = text.slice(from, to).replace(/;$/, '').trim();
  if (!value) return showVariables(true);
  if (/[{}:;]/.test(value)) return toast('Seleziona solo un valore, per esempio #3B6CF0');
  const at = text.indexOf(value, from);
  const name = freeName(typeOf(value));
  replaceText(setVariable(`${text.slice(0, at)}var(${name})${text.slice(at + value.length)}`, name, value), true, true);
  toast(`Creata ${name}`);
}

let found = null; // { from, to, names, at }
function suggest(force = false) {
  const css = $('css');
  const caret = css.selectionStart;
  const line = text.slice(text.lastIndexOf('\n', caret - 1) + 1, caret);
  // Only where a value goes, not where a variable is being declared.
  const m = line.match(/:.*?((?:var\(\s*)?(?:--)?[\p{L}\d_-]*)$/u);
  const typed = m?.[1].replace(/^var\(\s*/, '') ?? '';
  const asked = force || m?.[1].startsWith('var(') || typed.startsWith('--') || /^\p{L}{2,}/u.test(typed);
  const all = variables(text);
  const word = typed.replace(/^-+/, '').toLowerCase();
  const names = m && asked ? Object.keys(all).filter((n) => n.toLowerCase().includes(word)) : [];
  $('suggest').hidden = !names.length;
  if (!names.length) return void (found = null);
  found = { from: caret - m[1].length, to: caret + (text[caret] === ')' && m[1].startsWith('var(') ? 1 : 0), names, at: 0 };
  $('suggest').replaceChildren(...names.map((n) => el('li', { role: 'option', onclick: () => insert(found.from, found.to, n) }, swatch(all[n]), n, el('small', { textContent: all[n] }))));
  mark();
  const ctx = (suggest.canvas ??= new OffscreenCanvas(1, 1).getContext('2d'));
  ctx.font = getComputedStyle(css).font;
  const row = text.slice(0, caret).split('\n').length;
  const box = $('suggest');
  const left = 16 + ctx.measureText(line.slice(0, line.length - m[1].length)).width - css.scrollLeft;
  const below = 16 + row * 22 - css.scrollTop + 2;
  box.style.left = `${Math.max(8, Math.min(left, css.clientWidth - box.offsetWidth - 8))}px`;
  box.style.top = `${below + box.offsetHeight > css.clientHeight ? below - 26 - box.offsetHeight : below}px`;
}
function mark() {
  [...$('suggest').children].forEach((li, i) => (li.ariaSelected = String(i === found.at)));
  $('suggest').children[found.at].scrollIntoView({ block: 'nearest' });
}
$('css').addEventListener('keydown', (e) => {
  if (e.ctrlKey && e.key === ' ') {
    e.preventDefault();
    return suggest(true);
  }
  if ($('suggest').hidden || !found) return;
  if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
    found.at = (found.at + (e.key === 'ArrowDown' ? 1 : found.names.length - 1)) % found.names.length;
    mark();
  } else if (e.key === 'Enter' || e.key === 'Tab') insert(found.from, found.to, found.names[found.at]);
  else if (e.key === 'Escape') $('suggest').hidden = true;
  else return;
  e.preventDefault();
  e.stopPropagation();
});
$('css').onblur = () => ($('suggest').hidden = true);

// ---- XAML properties -----------------------------------------------------------------------

function drawProps() {
  if (!$('raw').open) return;
  const words = $('rawfilter').value.toLowerCase();
  $('props').replaceChildren(
    ...props
      .filter((p) => !p.name.includes('.') && p.name.toLowerCase().includes(words))
      .sort((a, b) => a.name.localeCompare(b.name))
      .map((p) => el('div', { title: p.type }, el('dt', { textContent: p.name }), el('dd', { textContent: p.value || short(p.vt) }))),
  );
}
$('raw').ontoggle = $('rawfilter').oninput = drawProps;

// ---- Themes --------------------------------------------------------------------------------

const DOTS = ['#ff6b5e', '#ffcb3d', '#3ad0a2', '#6f97ff'];
$('cards').append(
  ...THEMES.map((t) => {
    const bar = el('i');
    bar.style.background = t.look.bar;
    for (const d of DOTS) {
      const b = el('b');
      b.style.cssText = `--dot:${d};background:${t.look.app};border-radius:${t.look.r}px`;
      bar.append(b);
    }
    return el('button', { onclick: () => useTheme(t.name, t.css) }, t.name, el('span', { className: 'mini' }, bar));
  }),
);

function useTheme(name, css) {
  replaceText(css, true, true);
  $('themes').hidePopover();
  toast(`Tema “${name}” applicato. Ctrl+Z per tornare indietro.`);
}

$('import').onclick = () => $('theme-file').click();
$('theme-file').onchange = async () => {
  const [file] = $('theme-file').files;
  $('theme-file').value = '';
  if (file) openTheme(file);
};
async function openTheme(file) {
  if (file.size > 1e6) return toast('Il file è troppo grande per essere un tema');
  const t = readTheme(await file.text(), file.name.replace(/\.css$/i, ''));
  if (!rules(t.css).some((r) => r.closed)) return toast('Questo file non contiene uno stile');
  useTheme(t.name, t.css);
}
addEventListener('dragover', (e) => e.preventDefault());
addEventListener('drop', (e) => {
  e.preventDefault();
  const [file] = e.dataTransfer.files;
  if (file) openTheme(file);
});

$('export').onclick = () => {
  const name = $('theme-name').value.trim() || 'Il mio tema';
  const link = el('a', { href: URL.createObjectURL(new Blob([exportTheme(name, text)], { type: 'text/css' })), download: `${name.replace(/[\\/:*?"<>|]/g, '')}.css` });
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  const files = localFiles(text);
  toast(files.length ? `Tema esportato. Usa ${files.length === 1 ? "un'immagine" : `${files.length} immagini`} del tuo PC: altrove non si vedrà.` : 'Tema esportato');
};

// ---- Settings ------------------------------------------------------------------------------

$('autostart').onchange = async () => {
  const on = $('autostart').checked;
  const r = await post(`/autostart/${on ? 'on' : 'off'}`);
  if (r?.ok) return toast(on ? 'Chisel partirà insieme a Windows' : 'Chisel non partirà più da solo');
  $('autostart').checked = !on;
  toast((await r?.text()) || 'Non riesco a cambiare questa impostazione');
};
$('quit').onclick = async () => {
  gone = true;
  await post('/quit');
  events.close();
  $('settings').hidePopover();
  status({ ok: false, message: 'Chisel è chiuso' });
};
