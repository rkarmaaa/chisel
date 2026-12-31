import { appName, CATALOG, matches, short, STATES, withState } from './catalog.js';
import { codeEditor } from './code.js';
import { formatStyle } from './format.js';
import { icon } from './icons.js';
import { accents, countUses, indentOf, locate, normalize, reindent, removeVariable, renameVariable, resolve, rules, set, setIndent, setVariable, values, variables, timing, useTiming, withBorder } from './sheet.js';
import { drawPreview, fitPreview } from './preview.js';
import { themeMenu } from './theme-menu.js';

const $ = (id) => document.getElementById(id);
const el = (tag, props = {}, ...kids) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...kids.filter((k) => k != null));
  return e;
};
document.querySelectorAll('[data-icon]').forEach((b) => b.prepend(icon(b.dataset.icon)));

let text = '';
let themes = null; // the menu of themes, once it is ready
let connected = false;
let nodes = []; // { h, ty, id, title, r, path }
let kind = null; // what is being styled
let app = null; // set while styling a single app
let state = null; // set while styling one state, such as `active`
let props = [];
let errors = []; // from the taskbar and the Start menu
const answers = [{ errors: [], nodes: [] }, { errors: [], nodes: [] }];

// ---- Talking to Chisel ---------------------------------------------------------------------

// A request that is on its way survives a reload of the page, up to the 64 KB browsers allow.
const post = (path, body = '') => fetch(path, { method: 'POST', headers: { 'X-Chisel': '1' }, body, keepalive: typeof body === 'string' && body.length < 20000 }).catch(() => null);
const send = (message) => post('/send', JSON.stringify(message));

// Holding an arrow key makes many versions of the style: only the latest is worth sending.
let sending = false;
let waiting = false;
let unsaved = false; // Chisel has not confirmed the latest version yet
async function pushCss() {
  unsaved = true;
  if (sending) return void (waiting = true);
  sending = true;
  do {
    waiting = false;
    const sent = text;
    const r = await post('/css', sent);
    if (r?.ok && sent === text) unsaved = false;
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
    Object.assign(accents, m.accents);
    $('file').textContent = m.file;
    $('autostart').checked = m.autostart;
    comeBack(m.text);
  },
  status,
  accent(m) {
    Object.assign(accents, m.colors);
    drawVariables();
    syncControls();
    themes?.draw();
  },
  file: (m) => replaceText(m.text, false),
  changed: (m) => refresh(!!m.start),
  applied(m) {
    answers[+!!m.start].errors = m.errors;
    // Both read the whole sheet, so both report what they can't read.
    const all = answers.flatMap((a) => a.errors).map((e) => [`${e.line} ${e.message}`, e]);
    errors = [...new Map(all).values()].sort((a, b) => a.line - b.line);
    drawProblems();
    drawHead();
    if (m.start) askScene();
  },
  scene(m) {
    scene = m.roots;
    drawScene();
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
    if (!kind) return m.start ? undefined : openView();
    drawHead();
    if (!props.length) askProps();
    if (m.start) askScene();
  },
  props(m) {
    if (m.h !== example()?.h || !!m.start !== example().start) return;
    const first = !props.length;
    props = m.props;
    // Its corners come as CSS, in one value when they are all alike.
    const corners = m.radius?.split(' ') ?? [];
    if (corners.length) props = [...props, { name: 'corners', value: new Set(corners).size === 1 ? corners[0] : m.radius, hidden: true }];
    if (first) {
      drawControls();
      scrollBack();
    } else syncControls();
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
  code.show(text);
  drawFooter();
  $('undo').disabled = !past.length;
  $('redo').disabled = !future.length;
  if (remember) pushCss();
  drawVariables();
  syncControls();
  drawStyled();
  themes?.draw();
}

// ---- Surviving a reload ----------------------------------------------------------------------

const PANES = ['look', 'vars', 'side'];
let kept = JSON.parse(sessionStorage.page ?? 'null');
let scrolls = kept?.view.scrolls;

addEventListener('pagehide', () => {
  // The version typed while another was being sent has not left yet.
  if (waiting) post('/css', text);
  const page = {
    text, unsaved,
    past: [], future: [],
    code: code.where(),
    view: {
      sel: kind?.sel, app, state,
      vars: !$('vars').hidden,
      code: !document.body.classList.contains('no-code'),
      menu: ['themes', 'settings'].find((id) => $(id).matches(':popover-open')),
      scrolls: PANES.map((id) => $(id).scrollTop),
    },
  };
  // Browsers keep about 5 MB for a page: the latest steps matter most.
  let room = 1e6;
  for (const [from, to] of [[past, page.past], [future, page.future]]) {
    for (const step of from.toReversed()) if ((room -= step.length) > 0) to.unshift(step);
  }
  sessionStorage.page = JSON.stringify(page);
});

/** The style as Chisel has it, unless this page has changes that never reached it. */
function comeBack(theirs) {
  const page = kept;
  kept = null;
  const mine = unsaved ? text : page?.unsaved ? page.text : null;
  if (page && (page.text === theirs || mine !== null)) {
    past.push(...page.past);
    future.push(...page.future);
  }
  replaceText(theirs, false);
  if (mine !== null) replaceText(mine, true, true);
  $('undo').disabled = !past.length;
  $('redo').disabled = !future.length;
  if (page) code.comeBack(page.code);
  view = page?.view;
}
let view = null;

/** Opens the element, state and panels that were open. */
function openView() {
  const v = view ?? {};
  view = null;
  const k = v.sel && (known().find((k) => k.sel === v.sel) ?? custom(v.sel, ''));
  choose(k || CATALOG[0][1][0], k ? v.app : null, k ? v.state : null);
  if (!k) return;
  if (v.vars) showVariables(true);
  showCode(v.code);
  if (v.menu) $(v.menu).showPopover();
  scrollBack();
}
/** Again once the fields that depend on the element are there, which makes the page longer. */
function scrollBack() {
  if (!scrolls) return;
  PANES.forEach((id, i) => ($(id).scrollTop = scrolls[i]));
  if (props.length) scrolls = null;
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

const code = codeEditor($('css'), {
  onType: (next) => replaceText(next),
  onMove: () => drawFooter(),
  onSave: () => tidy(true),
  // Not when another window comes to the front, only when going somewhere else in this page.
  onLeave: () => setTimeout(() => $('autoformat').checked && document.hasFocus() && !code.focused() && tidy(false), 250),
  know: {
    selectors() {
      const all = new Map(known().filter((k) => !k.sel.includes(' ')).map((k) => [k.sel, k.name]));
      // A Start menu element is written after the word StartMenu, so its last part stands for it.
      for (const k of known()) if (!all.has(k.sel.split(' ').at(-1))) all.set(k.sel.split(' ').at(-1), k.name);
      for (const n of nodes) for (const name of [n.id && !/[^\w-]/.test(n.id) && `#${n.id}`, short(n.ty)]) if (name && !all.has(name)) all.set(name, '');
      // The ones people style first, then the rest of the tree.
      return [...all].map(([label, detail]) => ({ label, detail, boost: detail ? 60 : 0 }));
    },
    states: () => Object.entries(STATES).map(([s, [detail]]) => ({ label: `:${s}`, detail: detail.toLowerCase() })),
    variables: () => variables(text),
    swatch: (value) => swatch(value),
  },
});

// ---- The bar under the code ----------------------------------------------------------------

const INDENTS = { 2: '  ', 3: '   ', 4: '    ', 8: '        ', tab: '\t' };
let indent = INDENTS[localStorage.indent] ? localStorage.indent : '2';
const indentName = (i) => (i === 'tab' ? 'Tabulazioni' : `${i} spazi`);
function useIndent(next, change = true) {
  // An undo can leave the text with another one than the setting.
  const old = indentOf(text) ?? INDENTS[indent];
  indent = localStorage.indent = next;
  setIndent(INDENTS[next]);
  code.setIndent(INDENTS[next]);
  $('indent').firstChild.textContent = indentName(next);
  if (change && old !== INDENTS[next]) replaceText(reindent(text, old, INDENTS[next]), true, true);
}
// ---- Prettier

$('autoformat').checked = localStorage.autoformat !== 'off';
$('autoformat').onchange = () => (localStorage.autoformat = $('autoformat').checked ? 'on' : 'off');

async function tidy(asked) {
  const from = text;
  try {
    const next = await formatStyle(from, INDENTS[indent]);
    // Typing goes on while Prettier works: what is being written comes first.
    if (text === from) replaceText(next, true, true);
  } catch {
    if (asked) toast('Non riesco a formattare: controlla che ogni parentesi { abbia la sua }');
  }
}
$('format').onclick = () => tidy(true);

$('indent').append('', icon('caret'));
$('indent').onclick = () => {
  const menu = $('unit-menu');
  menu.replaceChildren(...Object.keys(INDENTS).map((i) => el('button', { role: 'option', ariaSelected: String(i === indent), onclick() {
    menu.hidePopover();
    useIndent(i);
    $('indent').focus();
  } }, el('b', { textContent: i === 'tab' ? 'Tab' : i }), el('span', { textContent: i === 'tab' ? 'tabulazioni' : 'spazi' }))));
  showBy(menu, $('indent'));
};

const bytes = new TextEncoder();
function drawFooter() {
  const size = bytes.encode(text).length;
  $('size').textContent = size < 1000 ? `${size} byte` : `${(size / 1000).toLocaleString('it', { maximumFractionDigits: 1 })} KB`;
  const [line, column] = code.position();
  $('caret').textContent = `Riga ${line}, col ${column}`;
}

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

const showCode = (on) => {
  document.body.classList.toggle('no-code', !on);
  $('code-toggle').ariaPressed = String(on);
};
$('code-toggle').onclick = () => showCode(document.body.classList.contains('no-code'));

/** Goes to where a value is written; failing that, to its element. */
function findInCode(name) {
  // A state with nothing of its own looks like the element does always.
  const places = [[selector(), name], [selectorFor(null), name], [selector()], [selectorFor(null)]];
  const written = places.filter(([s, n]) => !n || values(text, s)[n] !== undefined || locate(text, s, n)?.[0] !== locate(text, s)?.[0]);
  const at = written.map(([s, n]) => locate(text, s, n)).find(Boolean);
  if (!at) return toast(`“${kind.name}” non è ancora nel CSS: cambia un valore e comparirà.`);
  showCode(true);
  code.select(...at);
}
let touched = null; // the property of the field used last
const touch = (e) => (touched = e.target.closest?.('[data-prop]')?.dataset.prop ?? touched);
$('controls').addEventListener('focusin', touch);
$('controls').addEventListener('pointerdown', touch);
$('find').onclick = () => findInCode(touched);

function drawProblems() {
  $('problems').replaceChildren(
    ...errors.map((e) => el('li', {}, el('button', { textContent: `Riga ${e.line}: ${e.message}`, onclick: () => code.goTo(e.line) }))),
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
    b.ariaCurrent = String($('vars').hidden && b.dataset.sel === kind?.sel);
  }
}

function picking(on) {
  $('pick').ariaPressed = String(on);
  $('pick').lastChild.textContent = on ? 'Clicca un elemento' : 'Seleziona sulla barra';
  $('pick-help').hidden = !on;
  if (!on) markKind(null);
  // The Start menu is another program, and both must know.
  send({ t: 'pick', on });
  send({ t: 'pick', on, start: true });
}
$('pick').onclick = () => {
  picking($('pick').ariaPressed !== 'true');
};

// ---- What is being styled ------------------------------------------------------------------

const selectorFor = (state) => withState(app ? kind.sel.replace('TaskListButton', `TaskListButton[title^="${app}"]`) : kind.sel, state);
const selector = () => selectorFor(state);
const example = () => visible(find(kind?.sel ?? ''))[0] ?? find(kind?.sel ?? '')[0];

function choose(k, only = null, when = null) {
  kind = k;
  app = only;
  state = when;
  touched = null;
  showVariables(false);
  props = [];
  $('look').scrollTop = 0;
  drawHead();
  drawControls();
  drawStyled();
  drawProps();
  askProps();
  $('preview').hidden = !inStart();
  if (inStart()) drawScene();
  askScene();
}

// ---- The Start menu, drawn here

let scene = null;
let sceneTimer;
const inStart = () => !!kind?.sel.startsWith('StartMenu');
function askScene() {
  clearTimeout(sceneTimer);
  // A little later than the style, so that several changes in a row make one drawing.
  if (inStart() && $('preview').open) sceneTimer = setTimeout(() => send({ t: 'scene', start: true }), 60);
}
const sceneFrame = () => find('StartMenu #AcrylicBorder')[0]?.r ?? null;
function drawScene() {
  const frame = sceneFrame();
  if (!scene || !frame || !inStart()) return;
  drawPreview($('scene'), scene, frame);
  markScene();
}
/** Outlines what is being styled. */
function markScene() {
  const mine = new Set(find(kind.sel).map((n) => n.h));
  for (const e of $('scene').querySelectorAll('[data-h]')) e.classList.toggle('mine', mine.has(e.dataset.h));
}
$('preview').ontoggle = askScene;
new ResizeObserver(() => sceneFrame() && $('scene').firstChild && fitPreview($('scene'), sceneFrame())).observe($('scene'));
$('scene').onclick = (e) => {
  for (let at = e.target; at && at !== $('scene'); at = at.parentElement) {
    const k = at.dataset.h && kindOf(at.dataset.h);
    if (k && k.sel !== 'StartMenu') return choose(k);
  }
};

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
    { name: 'border-radius', label: 'Angoli', icon: 'corner', kind: 'range', units: ['px', '%', 'em'], of: 'own', from: ['corners'] },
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
  flow: ['Transizione', [{ name: 'transition', label: 'Durata', icon: 'clock', kind: 'transition' }]],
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
  // Going from one state to another is what takes time.
  if (g === 'flow') return !!kind.states;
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
  r.dataset.prop = f.name;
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
  const now = Object.assign({}, ...[values(text, kind.sel), values(text, selectorFor(null)), own].map(withBorder));
  for (const name in now) now[name] = resolve(now[name], all);
  live.forEach((f) => f(now, own));
  drawHead();
}

// ---- Numbers and units ---------------------------------------------------------------------

const UNIT_NAMES = {
  px: 'pixel', '%': 'percentuale', em: 'altezza del testo', vw: 'larghezza della finestra', vh: 'altezza della finestra',
  ms: 'millisecondi', s: 'secondi', deg: 'gradi', turn: 'giri', rad: 'radianti', '': 'numero',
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
  if (unit === 's') return 1000;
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

/** A number to type, with its unit. Arrow keys and the wheel change it: Shift for bigger steps, Alt for smaller. */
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
  const within = (v) => Math.min((f.max ?? Infinity) / worth(unit, f), f.min < 0 ? v : Math.max(0, v));
  const put = (v) => write(`${within(v)}${unit}`);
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
  const nudge = (e, way) => {
    e.preventDefault();
    const step = f.step ?? { '': 0.1, em: 0.1, turn: 0.05, rad: 0.1, ms: 10, s: 0.05 }[unit] ?? 1;
    const by = step * (e.shiftKey ? 10 : e.altKey ? 0.1 : 1) * way;
    n.value = within(+((measure(n.value)?.n ?? 0) + by).toFixed(3));
    put(+n.value);
  };
  n.onkeydown = (e) => {
    if (e.key === 'Enter') return void n.blur();
    if (e.key === 'ArrowUp' || e.key === 'ArrowDown') nudge(e, e.key === 'ArrowUp' ? 1 : -1);
  };
  // Only once clicked, so that scrolling the page never changes a value by accident.
  let turned = 0;
  n.addEventListener('wheel', (e) => {
    if (document.activeElement !== n || e.ctrlKey) return;
    e.preventDefault();
    // Shift turns the wheel sideways. A touchpad sends many small moves: 50 of them make a step.
    turned += (e.deltaY || e.deltaX) * (e.deltaMode ? 40 : 1);
    if (Math.abs(turned) < 50) return;
    // A quick turn arrives as one big move.
    nudge(e, -Math.sign(turned) * Math.max(1, Math.round(Math.abs(turned) / 100)));
    turned = 0;
  }, { passive: false });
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
  showBy(menu, mark);
}
function showBy(menu, mark) {
  menu.showPopover();
  const at = mark.getBoundingClientRect();
  menu.style.left = `${Math.max(8, Math.min(at.left - 6, innerWidth - menu.offsetWidth - 8))}px`;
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

/** A value to pick from a list, which opens like the one of the units. */
function choice(box, label, options, write) {
  let now = null;
  const b = el('button', { className: 'choice', ariaLabel: label, title: label, onclick() {
    const menu = $('unit-menu');
    menu.replaceChildren(...Object.entries(options).map(([value, name]) => el('button', { role: 'option', ariaSelected: String(value === now), className: 'plain', onclick() {
      menu.hidePopover();
      b.focus();
      write(value);
    } }, el('span', { textContent: name }))));
    showBy(menu, b);
  } }, el('span'), icon('caret'));
  box.append(b);
  return (value) => {
    now = value;
    b.firstChild.textContent = options[value];
  };
}

const CURVES = { 'ease-out': 'rallenta', 'ease-in': 'accelera', 'ease-in-out': 'morbida', linear: 'costante' };
const curveOf = (v) => (v in CURVES ? v : 'ease-out');

/** `background 150ms`, `scale 0.2s ease-out`: what, how long and along which curve. Writes null when it takes no time. */
function transitionInput(box, f, write) {
  let [what, time, ease] = ['all', '0ms', 'ease-out'];
  const moves = () => what === 'all' || what === 'transform';
  const put = () => write(parseFloat(time) ? [what === 'all' ? '' : what, time, moves() && ease !== 'ease-out' ? ease : ''].filter(Boolean).join(' ') : null);
  const showTime = number(box, { ...f, units: ['ms', 's'] }, (v) => ((time = v), put()));
  const showWhat = choice(box, 'Che cosa cambia gradualmente', { all: 'tutto', background: 'sfondo', opacity: 'opacità', transform: 'movimento' }, (v) => ((what = v), put()));
  const showEase = choice(box, 'Curva del movimento', CURVES, (v) => ((ease = v), put()));
  const [whatBox, easeBox] = box.querySelectorAll('.choice');
  return (v) => {
    const m = v?.match(/^(?:([a-z-]+)\s+)?([\d.]+m?s)(?:\s+(ease(?:-in-out|-in|-out)?|linear))?$/);
    const timed = !!m && parseFloat(m[2]) > 0;
    if (m) [what, time, ease] = [/^(scale|translate|rotate)$/.test(m[1]) ? 'transform' : m[1] === 'background-color' ? 'background' : (m[1] ?? 'all'), m[2], curveOf(m[3])];
    else time = '0ms';
    showTime(time);
    showWhat(what);
    showEase(ease);
    whatBox.hidden = !timed;
    easeBox.hidden = !timed || !moves();
  };
}

const KINDS = {
  transition(f, box, id) {
    const show = transitionInput(box, { ...f, id }, (v) => change(f.name, v ?? (state ? 'none' : null)));
    return {
      sync(v) {
        show(v);
        return v !== undefined;
      },
    };
  },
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
    const show = imageInput(box, { ...f, id }, (v) => change(f.name, v));
    return {
      sync(v) {
        show(v);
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

/** The HEX code, its square, which opens the browser's color picker, and how opaque it is. */
function colorInput(box, id, label, write) {
  const pick = el('input', { type: 'color', ariaLabel: `Scegli ${label || 'il colore'}` });
  const hex = el('input', { className: 'hex', id, ariaLabel: `${label || 'Colore'}, codice HEX`, autocomplete: 'off', spellcheck: false, maxLength: 64 });
  const square = el('span', { className: 'square' }, pick);
  box.append(hex, square);
  let alpha = 1;
  const showAlpha = number(box, { label: `${label || 'Colore'}, opacità`, units: ['%'], max: 1 }, (v) => {
    paint(pick.value, parseFloat(v) / 100);
    hex.value = code();
    write(code());
  });
  box.lastChild.classList.add('alpha');
  box.lastChild.title = 'Opacità del colore: 0% è trasparente';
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
    showAlpha(Math.round(a * 100) / 100);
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
  const show = ([c, a]) => {
    paint(c, a);
    if (document.activeElement !== hex) hex.value = code();
  };
  /** Another color, as opaque as this one. */
  show.withAlpha = (c) => c + (alpha > 0 && alpha < 1 ? hex2(alpha * 255).toUpperCase() : '');
  return show;
}

const SWATCHES = ['#111111', '#2B2B2B', '#F2F2F2', '#3B6CF0', '#17A3B8', '#1FA97A', '#F0A13A', '#E5533D', '#D6457F', '#7A5AE0'];

/** Color, gradient or picture: three ways to fill the same property. */
function fillEditor() {
  const line = (label, i) => shell(label, { name: 'background', icon: i, kind: label === 'Colore' ? 'color' : '' });
  const color = line('Colore', 'drop');
  const swatches = el('span', { className: 'swatches' }, ...SWATCHES.map((c) => {
    const b = el('button', { title: c, ariaLabel: `Colore ${c}`, onclick: () => change('background', showColor.withAlpha(c)) });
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
  const showImage = imageInput(image.box, { label: 'File immagine', hint: 'C:/immagini/sfondo.png' }, (v) => change('background', v));
  for (const f of [color, ends, second, turn, image]) {
    f.r.classList.add('set');
    f.r.clear = () => change('background', null);
  }

  const panes = { Originale: [], Nessuno: [], Colore: [color.r, swatches], Sfumatura: [ends.r, second.r, turn.r], Immagine: [image.r] };
  let tab = null;
  let choosing = false; // the picture tab is open and has no picture yet
  const looks = { Originale: 'undo', Nessuno: 'none', Colore: 'drop', Sfumatura: 'gradient', Immagine: 'image' };
  const tabs = el('span', { className: 'tabs' }, ...Object.keys(panes).map((name) => el('button', {
    onclick() {
      tab = name;
      choosing = name === 'Immagine';
      if (name === 'Originale') change('background', null);
      else if (name === 'Nessuno') change('background', 'transparent');
      else if (name === 'Sfumatura') writeGradient();
      else if (name === 'Colore' && !(readColor(resolve(values(text, selector()).background, variables(text)))?.[1] > 0)) change('background', '#2B2B2B');
      syncControls();
    },
  }, icon(looks[name]), name.toLowerCase())));
  tabs.dataset.prop = 'background';
  live.push((now, own) => {
    const v = own.background === undefined ? undefined : now.background;
    tabs.firstChild.lastChild.textContent = state ? 'come sempre' : 'originale';
    tagVariable(color.r, color.label, own.background, 'color');
    const found = v === undefined ? 'Originale' : v === 'transparent' || v === 'none' ? 'Nessuno' : v.startsWith('linear-gradient') ? 'Sfumatura' : v.startsWith('url(') ? 'Immagine' : 'Colore';
    if (found === 'Immagine') choosing = false;
    // Until a picture is chosen, the background is still the one from before.
    if (!choosing) tab = found;
    [...tabs.children].forEach((t, i) => (t.ariaPressed = String(Object.keys(panes)[i] === tab)));
    for (const [name, rows] of Object.entries(panes)) rows.forEach((r) => (r.hidden = name !== tab));
    if (found === 'Colore') showColor(readColor(v) ?? ['#2B2B2B', 1]);
    const m = v?.match(/^linear-gradient\(([\d.]+)deg, (#[\da-f]+)[^,]*, (?:.*, )?(#[\da-f]+)[^,]*\)$/i);
    if (m) [angle, from, to] = [+m[1], m[2], m[3]];
    showAngle(angle);
    showFrom(readColor(from));
    showTo(readColor(to));
    showImage(found === 'Immagine' ? v : '');
  });
  return [tabs, ...Object.values(panes).flat()];
}

/** A path to type or paste, and a button that picks a file. */
function imageInput(box, { id = '', label, hint }, write) {
  const path = el('input', { id, placeholder: hint, ariaLabel: label, spellcheck: false, autocomplete: 'off' });
  path.onchange = () => write(toUrl(path.value));
  const file = el('input', { type: 'file', accept: '.png,.jpg,.jpeg,.webp,.gif,.bmp,.ico', hidden: true });
  file.onchange = async () => {
    const [f] = file.files;
    file.value = '';
    if (!f) return;
    // A page never learns where a file is, so Chisel keeps a copy beside the style.
    const name = f.name.normalize('NFD').replace(/[^\w.-]+/g, '-').replace(/^[-.]+/, '');
    const saved = await post(`/image/${name}`, f);
    if (!saved?.ok) return toast((await saved?.text()) || 'Non riesco a copiare l’immagine');
    write(toUrl(await saved.text()));
  };
  box.append(path, el('button', { className: 'choose', textContent: 'Scegli', onclick: () => file.click() }), file);
  return (v) => {
    if (document.activeElement !== path) path.value = fromUrl(v);
  };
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

const FONT = /^["'\p{L}][\p{L}\d\s"',-]*$/u;
/** color, time, curve, transition, size, text (a font or a word) or other. */
const typeOf = (value) => (readColor(value) ? 'color' : timing(value) ?? (measure(value) ? 'size' : FONT.test(value ?? '') && value !== 'none' ? 'text' : 'other'));

// The page shows them by type, one group under the other.
const VAR_GROUPS = [
  { id: 'color', name: 'Colori', types: ['color'], add: { color: ['Colore', 'drop'] } },
  { id: 'size', name: 'Misure', types: ['size'], add: { size: ['Misura', 'size'] } },
  { id: 'time', name: 'Tempi e transizioni', types: ['time', 'curve', 'transition'], add: { time: ['Durata', 'clock'], curve: ['Curva', 'corner'], transition: ['Transizione', 'gradient'] } },
  { id: 'text', name: 'Testi e font', types: ['text'], add: { text: ['Testo', 'text'] } },
  { id: 'custom', name: 'Personalizzate', types: ['other'], add: { other: ['Variabile', 'braces'] }, note: 'Qualsiasi valore CSS: sfumature, immagini, bordi interi, parti di altri valori.' },
];
const FRESH = {
  color: ['colore', '#3B6CF0'], size: ['misura', '10px'], time: ['tempo', '150ms'], curve: ['curva', 'ease-in-out'],
  transition: ['transizione', 'background 150ms'], text: ['testo', 'Segoe UI'], other: ['variabile', 'linear-gradient(#2A2A2A, #161616)'],
};
// Those made as custom stay so whatever they contain. It is only about where the page shows them.
const customNames = new Set(JSON.parse(localStorage.customVariables ?? '[]'));
function keepCustom(name, on) {
  customNames[on ? 'add' : 'delete'](name);
  localStorage.customVariables = JSON.stringify([...customNames]);
}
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
  const all = variables(text);
  let n = 1;
  while (`--${FRESH[type][0]}-${n}` in all) n++;
  return `--${FRESH[type][0]}-${n}`;
}
function addVariable(type) {
  const name = freeName(type);
  keepCustom(name, type === 'other');
  replaceText(setVariable(text, name, FRESH[type][1]), true, true);
  const input = $('var-list').querySelector(`[data-name="${name}"] .name`);
  input?.focus();
  input?.select();
}

// Always there, before any other: it isn't in the file, so it can't be renamed or removed.
const accentUses = () => text.match(/(?<![\w-])accentcolor(?![\w-])/gi)?.length ?? 0;
const usesText = (n) => (n === 1 ? 'usata 1 volta' : n ? `usata ${n} volte` : 'non usata');
function drawAccent() {
  const row = $('var-list').querySelector('[data-name=AccentColor]');
  if (!row) return;
  row.querySelector('.in').replaceChildren(swatch('AccentColor') ?? '', el('code', { textContent: accents.AccentColor ?? 'letto da Windows' }),
    el('span', { className: 'shades' }, ...Object.keys(accents).filter((n) => n !== 'AccentColor').map((n) => {
      const s = swatch(n);
      if (s) s.title = `${n} ${accents[n]}`;
      return s ?? '';
    })));
  row.querySelector('small').textContent = usesText(accentUses());
}

let drawnVariables = null;
let syncVariables = [];
let grouped = {};
function drawVariables() {
  const all = variables(text);
  const names = Object.keys(all);
  $('vars-open').lastElementChild.textContent = names.length || '';
  drawChips(all);
  if ($('vars').hidden) return void (drawnVariables = null);
  // While a value is being typed it can look like another type: its row stays as it is.
  const typing = $('var-list').contains(document.activeElement) && document.activeElement.closest('[data-name]')?.dataset.name;
  grouped = Object.fromEntries(names.map((n) => {
    const type = typeOf(resolve(all[n], all));
    return [n, n === typing && grouped[n] ? grouped[n] : { type: customNames.has(n) ? 'other' : type }];
  }));
  // Rows stay while only values change, so typing isn't interrupted.
  const shape = names.map((n) => n + grouped[n].type).join();
  if (shape !== drawnVariables) {
    drawnVariables = shape;
    syncVariables = [];
    const windows = el('section', {}, el('div', { className: 'group' }, el('h3', { textContent: 'Di Windows' })),
      el('ul', {}, el('li', {}, el('code', { className: 'name', textContent: 'AccentColor' }), el('div', { className: 'in' }), el('small'))),
      el('p', { textContent: 'Il colore scelto nelle impostazioni di Windows, sempre pronto all’uso. Accanto ci sono le sue tonalità.' }));
    windows.querySelector('li').dataset.name = 'AccentColor';
    $('var-list').replaceChildren(windows, ...VAR_GROUPS.map((g) => {
      const rows = names.filter((n) => g.types.includes(grouped[n].type));
      const add = Object.entries(g.add).map(([type, [label, sign]]) => el('button', { ariaLabel: `Aggiungi: ${label}`, onclick: () => addVariable(type) }, icon(sign), label));
      return el('section', {}, el('div', { className: 'group' }, el('h3', { textContent: g.name }), ...add),
        el('ul', {}, ...rows.map((n) => variableRow(n, resolve(all[n], all), grouped[n].type))), g.note ? el('p', { textContent: g.note }) : '');
    }));
  }
  drawAccent();
  syncVariables.forEach((f) => f(all));
}
$('var-list').addEventListener('focusout', () => setTimeout(drawVariables));

function variableRow(name, first, type) {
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
  } else if (type === 'time') {
    show = number(box, { label: name, min: 0, units: ['ms', 's'] }, write);
  } else if (type === 'curve') {
    const c = choice(box, `Curva di ${name}`, CURVES, write);
    show = (v) => c(curveOf(v));
  } else if (type === 'transition' && !first.includes(',')) {
    show = transitionInput(box, { label: name, min: 0 }, (v) => write(v ?? 'all 0ms'));
  } else {
    // What is written, `var()` included: here nothing is worked out for the user.
    const input = el('input', { ariaLabel: `Valore di ${name}`, spellcheck: false, autocomplete: 'off', oninput() {
      const v = input.value.trim();
      const whole = v && !/[{}]/.test(v) && !/;(?![^("']*[)"'])/.test(v);
      input.classList.toggle('bad', !!v && !whole);
      if (whole) write(v);
    } });
    box.classList.add('free');
    box.append(input);
    show = (v, raw) => document.activeElement !== input && ((input.value = raw), input.classList.remove('bad'));
  }
  const label = el('input', { className: 'name', value: name, ariaLabel: 'Nome', spellcheck: false, autocomplete: 'off' });
  label.onchange = () => {
    const next = `--${label.value.trim().replace(/^-+/, '').replace(/[^\p{L}\d_-]+/gu, '-')}`;
    if (next === '--' || next === name) return void (label.value = name);
    if (next in variables(text)) {
      label.value = name;
      return toast(`${next} esiste già`);
    }
    if (customNames.has(name)) {
      keepCustom(name, false);
      keepCustom(next, true);
    }
    replaceText(renameVariable(text, name, next), true, true);
  };
  label.onkeydown = (e) => {
    if (e.key === 'Enter') label.blur();
  };
  const uses = el('small');
  const remove = el('button', { className: 'link', textContent: 'Elimina', ariaLabel: `Elimina ${name}`, onclick() {
    const n = countUses(text, name);
    keepCustom(name, false);
    replaceText(removeVariable(text, name), true, true);
    toast(n ? `${name} eliminata: dove era usata resta il suo valore` : `${name} eliminata`);
  } });
  syncVariables.push((all) => {
    show(resolve(all[name], all), all[name]);
    uses.textContent = (/^accentcolor/i.test(all[name]) ? 'di Windows\n' : '') + usesText(countUses(text, name));
  });
  const li = el('li', {}, label, box, uses, remove);
  li.dataset.name = name;
  return li;
}

/** What a field's name opens: variables to use, making one, removing the value. */
function openMenu(f, field, label) {
  const all = variables(text);
  const type = { color: 'color', range: 'size', text: 'text', transition: 'time' }[f.kind];
  const timed = f.kind === 'transition';
  const raw = values(text, selector())[f.name];
  const now = resolve(raw, all);
  const pick = (act) => () => {
    $('var-menu').hidePopover();
    act();
  };
  const item = (name, act, ...before) => el('button', { onclick: pick(act) }, ...before, name);
  const edit = (next) => () => replaceText(next(), true, true);
  const suits = (t) => t === type || (timed && (t === 'curve' || t === 'transition')) || (t === 'other' && (f.kind === 'text' || f.name === 'background'));
  const fits = type ? Object.keys(all).filter((n) => suits(typeOf(resolve(all[n], all)))) : [];
  const items = fits.map((n) => {
    const b = item(n, edit(() => set(text, selector(), f.name, timed ? useTiming(raw, n, all) : `var(${n})`)), swatch(all[n]) ?? '');
    b.append(el('small', { textContent: all[n] }));
    return b;
  });
  if (type === 'color') items.unshift(item('Accento di Windows', edit(() => set(text, selector(), f.name, 'AccentColor')), swatch('AccentColor')));
  const time = timed && raw?.match(/(?<![\w.(-])[\d.]+m?s\b/)?.[0];
  if (time) {
    items.push(item('Crea una variabile da questa durata', edit(() => {
      const name = freeName('time');
      return set(setVariable(text, name, time), selector(), f.name, raw.replace(time, `var(${name})`));
    })));
  } else if (type && !timed && now && !raw.startsWith('var(')) {
    items.push(item('Crea una variabile da questo valore', edit(() => {
      const name = freeName(type);
      return set(setVariable(text, name, raw), selector(), f.name, `var(${name})`);
    })));
  }
  if (type && !fits.length && !now) items.push(item('Crea la prima variabile', () => showVariables(true)));
  if (locate(text, selector())) items.push(item('Trova nel CSS', () => findInCode(f.name), icon('code')));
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
  const name = ['color', 'range', 'text'].includes(type) ? raw?.match(/^var\(\s*(--[^\s,)]+)/)?.[1] : type === 'transition' ? raw?.match(/var\(\s*(--[^\s,)]+)/)?.[1] : null;
  label.querySelector('small')?.remove();
  const windows = type === 'color' && /^accentcolor/i.test(raw ?? '');
  if (name || windows) label.append(el('small', { textContent: name ?? 'di Windows' }));
  row.classList.toggle('uses', !!name || windows);
}

// Above the code: a strip to click.

function drawChips(all) {
  const names = Object.keys(all);
  const make = el('button', { title: 'Seleziona un valore nel CSS e premi qui per farne una variabile', onclick: extract, textContent: '+ Variabile' });
  $('chips').replaceChildren(el('button', { title: 'Inserisci AccentColor, il colore di Windows', onclick: () => code.insert('AccentColor') }, swatch('AccentColor') ?? '', 'AccentColor'), ...names.map((n) => el('button', { title: `Inserisci var(${n}), ora ${all[n]}`, onclick: () => code.insert(`var(${n})`) }, swatch(all[n]) ?? '', n)), make);
}
// Clicking must not take the caret away from the code.
$('chips').onpointerdown = (e) => e.preventDefault();

function extract() {
  const { from, to } = code.selection();
  const value = text.slice(from, to).replace(/;$/, '').trim();
  if (!value) return showVariables(true);
  if (/[{}:;]/.test(value)) return toast('Seleziona solo un valore, per esempio #3B6CF0');
  const at = text.indexOf(value, from);
  const name = freeName(typeOf(value));
  replaceText(setVariable(`${text.slice(0, at)}var(${name})${text.slice(at + value.length)}`, name, value), true, true);
  toast(`Creata ${name}`);
}

// ---- XAML properties -----------------------------------------------------------------------

function drawProps() {
  if (!$('raw').open) return;
  const words = $('rawfilter').value.toLowerCase();
  $('props').replaceChildren(
    ...props
      .filter((p) => !p.hidden && !p.name.includes('.') && p.name.toLowerCase().includes(words))
      .sort((a, b) => a.name.localeCompare(b.name))
      .map((p) => el('div', { title: p.type }, el('dt', { textContent: p.name }), el('dd', { textContent: p.value || short(p.vt) }))),
  );
}
$('raw').ontoggle = $('rawfilter').oninput = drawProps;

// ---- Themes --------------------------------------------------------------------------------

themes = themeMenu({ $, el, icon, post, toast, showBy, read: () => text, write: (css) => replaceText(css, true, true) });

useIndent(indent, false);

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
