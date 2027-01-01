import { appName, CATALOG, KINDS_LIST, matches, short, STATES, withState } from './catalog.js';
import { codeEditor } from './code.js';
import { formatStyle } from './format.js';
import { icon } from './icons.js';
import { locale, say, translatePage } from './language.js';
import { accents, bezier, countUses, filterPart, force, forced, indentOf, locate, normalize, pieces, reindent, removeVariable, renameVariable, resolve, rules, set, setIndent, setVariable, values, variables, timing, useTiming, withBorder, withFilter, words } from './sheet.js';
import { AROUND, drawPreview, fitPreview } from './preview.js';
import { drawAppPreview } from './app-preview.js';
import { BACKDROPS } from './backdrops.js';
import { BAR_PARTS, EFFECTS, hides as hidesIn, isOn, showPart, START_PARTS, turn } from './home.js';
import { four, measures } from './box.js';
import { readSymbol, SYMBOLS, symbolSvg } from './symbols.js';
import { features } from './features.js';
import { stepped } from './slider.js';
import { settings } from './settings.js';
import { themeMenu } from './theme-menu.js';

const $ = (id) => document.getElementById(id);
const el = (tag, props = {}, ...kids) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...kids.filter((k) => k != null));
  return e;
};
translatePage();
document.querySelectorAll('[data-icon]').forEach((b) => b.prepend(icon(b.dataset.icon)));
document.querySelectorAll('summary').forEach((s) => s.prepend(icon('next')));

let text = '';
let themes = null; // the menu of themes, once it is ready
let connected = false;
let nodes = []; // { h, ty, id, title, r, path }
let kind = null; // what is being styled
let page = 'look'; // or `vars`, or `home`
const syncHome = []; // bring the ticks of the first page up to date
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
events.onerror = () => status({ ok: false, message: options?.updating ? say('Installing the new version') : gone ? say('Chisel is closed') : say('Chisel isn’t answering: open it again') });
events.onmessage = (e) => {
  const m = JSON.parse(e.data);
  on[m.t]?.(m);
};

const on = {
  start(m) {
    Object.assign(accents, m.accents);
    // After an update, this page is still the one of the version before.
    if (options.version && options.version !== m.update.version) return location.reload();
    options.start(m);
    drawWindow(m.maximized);
    $('file').textContent = m.file;
    $('file').title = say('Show in File Explorer: {file}', { file: m.file });
    extra.start(m);
    comeBack(m.text);
  },
  status,
  update: (m) => options.drawUpdate(m.update),
  window: (m) => drawWindow(m.maximized),
  accent(m) {
    Object.assign(accents, m.colors);
    drawApp();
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
    // What Windows made of the change: sizes, and what an element has once a value is gone.
    refresh(!!m.start);
    if (example()?.start === !!m.start) askProps();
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
    if (m.start) findTargets();
    drawKinds();
    if (!m.start) drawApp();
    if (!kind) return m.start ? undefined : openView();
    drawHead();
    if (!props.length) askProps();
    else syncBox();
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

// A step is the whole text, or for a feature of the dashboard what it was: { features }.
const past = [];
const future = [];
let lastEdit = 0;
let typedCss = false; // in the code, and not put in order since
const drawHistory = () => {
  $('undo').disabled = !past.length;
  $('redo').disabled = !future.length;
};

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
  drawHistory();
  if (remember) pushCss();
  drawVariables();
  syncHome.forEach((f) => f());
  syncControls();
  drawStyled();
  drawApp();
  themes?.draw();
}

// ---- Surviving a reload ----------------------------------------------------------------------

const PANES = ['look', 'vars', 'home', 'side', 'settings'];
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
      page,
      code: !document.body.classList.contains('no-code'),
      menu: ['themes'].find((id) => $(id).matches(':popover-open')),
      scrolls: PANES.map((id) => $(id).scrollTop),
    },
  };
  // Browsers keep about 5 MB for a page: the latest steps matter most.
  let room = 1e6;
  for (const [from, to] of [[past, page.past], [future, page.future]]) {
    for (const step of from.toReversed()) if ((room -= step.length ?? 1000) > 0) to.unshift(step);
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
  drawHistory();
  if (page) code.comeBack(page.code);
  view = page?.view;
}
let view = null;

/** Opens the element, state and panels that were open. */
function openView() {
  const v = view ?? {};
  view = null;
  const k = v.sel && (known().find((k) => k.sel === v.sel) ?? custom(v.sel, ''));
  choose(k || CATALOG[0][1][0], k ? v.app : null, k ? v.state : null, k ? v.page : 'home');
  if (!k) return;
  showCode(v.code);
  if (v.menu) $(v.menu).showPopover();
  scrollBack();
}
/** What the browser goes back and forward through: each element, and the other pages. A state or a single app is no step of its own. */
function visit() {
  const here = { sel: kind.sel, app, state, page };
  const last = history.state;
  const same = !last || (last.page === page && (page !== 'look' || last.sel === here.sel));
  history[same ? 'replaceState' : 'pushState'](here, '');
}
addEventListener('popstate', ({ state: to }) => {
  if (!to || !kind) return;
  const k = known().find((k) => k.sel === to.sel) ?? custom(to.sel, short(find(to.sel)[0]?.ty ?? ''));
  choose(k, to.app, to.state, to.page);
});

/** Again once the fields that depend on the element are there, which makes the page longer. */
function scrollBack() {
  if (!scrolls) return;
  PANES.forEach((id, i) => ($(id).scrollTop = scrolls[i]));
  if (props.length) scrolls = null;
}

function travel(from, to) {
  // A field shows what is being typed in it, not what the style says: it has to be left to follow.
  const field = document.activeElement?.matches('input') ? document.activeElement : null;
  field?.blur();
  const step = from.pop();
  if (step !== undefined) {
    lastEdit = 0;
    typedCss = false;
    if (step.features) to.push({ features: extra.restore(step.features) });
    else {
      to.push(text);
      replaceText(step, false);
      pushCss();
    }
    drawHistory();
  }
  field?.focus();
}
/** A feature of the dashboard has changed: what it was is a step like the others. */
function featureStep(before) {
  past.push({ features: before });
  future.length = lastEdit = 0;
  drawHistory();
}

$('undo').onclick = () => travel(past, future);
$('redo').onclick = () => travel(future, past);

// Hold to compare with the bar as Windows draws it.
const compare = (original) => {
  $('compare').ariaPressed = String(original);
  send({ t: 'css', text: original ? '' : text, plain: original });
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

// While picking, Alt shows the distances: it mustn't open the menu of the browser too.
for (const type of ['keydown', 'keyup']) {
  addEventListener(type, (e) => {
    if (e.key === 'Alt' && $('pick').ariaPressed === 'true') e.preventDefault();
  });
}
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
  onType(next) {
    typedCss = true;
    replaceText(next);
  },
  onMove: () => drawFooter(),
  onSave: () => tidy(true),
  // Not when another window comes to the front, only when going somewhere else in this page.
  onLeave: () => setTimeout(() => options.tidy && typedCss && document.hasFocus() && !code.focused() && tidy(false), 250),
  know: {
    selectors() {
      const all = new Map(known().filter((k) => !k.sel.includes(' ')).map((k) => [k.sel, fullName(k)]));
      // A Start menu element is written after the word StartMenu, so its last part stands for it.
      for (const k of known()) if (!all.has(k.sel.split(' ').at(-1))) all.set(k.sel.split(' ').at(-1), fullName(k));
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
const indentName = (i) => (i === 'tab' ? say('Tabs') : say('{n} spaces', { n: i }));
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

async function tidy(asked) {
  const from = text;
  try {
    const next = await formatStyle(from, INDENTS[indent]);
    // Typing goes on while Prettier works: what is being written comes first.
    if (text !== from) return;
    // By itself it belongs to the typing before it: a step of its own would be in the way of Undo.
    if (!asked) lastEdit = Date.now();
    replaceText(next, true, asked);
    lastEdit = 0;
    typedCss = false;
  } catch {
    if (asked) toast(say('Can’t format it: check that every { has its }'));
  }
}
$('format').onclick = () => tidy(true);
$('file').onclick = async () => (await post('/reveal'))?.ok || toast(say('Can’t open the folder'));

$('indent').append('', icon('caret'));
$('indent').onclick = () => {
  const menu = $('unit-menu');
  menu.replaceChildren(...Object.keys(INDENTS).map((i) => el('button', { role: 'option', ariaSelected: String(i === indent), onclick() {
    menu.hidePopover();
    useIndent(i);
    $('indent').focus();
  } }, el('b', { textContent: i === 'tab' ? 'Tab' : i }), el('span', { textContent: i === 'tab' ? say('tabs') : say('spaces') }))));
  showBy(menu, $('indent'));
};

const bytes = new TextEncoder();
function drawFooter() {
  const size = bytes.encode(text).length;
  $('size').textContent = size < 1000 ? say('{n} bytes', { n: size }) : `${(size / 1000).toLocaleString(locale, { maximumFractionDigits: 1 })} KB`;
  const [line, column] = code.position();
  $('caret').textContent = say('Line {line}, col {column}', { line, column });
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
  if (!at) return toast(say('“{name}” is not in the CSS yet: change a value and it will be.', { name: fullName(kind) }));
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
    ...errors.map((e) => el('li', {}, el('button', { textContent: say('Line {line}: {message}', e), onclick: () => code.goTo(e.line) }))),
  );
}

// ---- Kinds of elements ---------------------------------------------------------------------

const find = (selector) => nodes.filter((n) => matches(selector, n.path));
const visible = (list) => list.filter((n) => n.r?.[2] > 0);
const highlight = (list) => send({ t: 'highlight', hs: visible(list).filter((n) => !n.start).map((n) => n.h) });

/** Whether the style takes what this selector names off the screen. */
const hides = (sel) => hidesIn(text, sel);

/** Hidden by the style, on its own or with something it is in. It stays listed, or nobody could bring it back. */
function hiddenKinds() {
  const off = known().filter((k) => hides(k.sel));
  const key = off.map((k) => k.sel).join();
  // Asked at every key typed, while the tree is large and seldom changes.
  if (hiddenOnes.nodes !== nodes || hiddenOnes.key !== key) hiddenOnes = { nodes, key, all: findHidden(off) };
  return hiddenOnes.all;
}
let hiddenOnes = {};
function findHidden(off) {
  const all = new Set(off);
  if (!off.length) return all;
  const gone = new Set(off.flatMap((k) => find(k.sel)).map((n) => n.path.at(-1)));
  const inside = nodes.filter((n) => n.path.some((up) => gone.has(up)));
  for (const k of known()) if (inside.some((n) => matches(k.sel, n.path))) all.add(k);
  // What hangs from it can be gone from the tree altogether.
  for (const k of [...all]) for (const kid of k.kids ?? []) all.add(kid);
  return all;
}

function kindButton(k, count, label) {
  const b = el('button', { className: 'kind', onclick: () => choose(k) }, icon(k.icon), label ?? el('span', { textContent: k.name }), el('small', { textContent: count > 1 ? count : '' }), icon('hidden'));
  b.dataset.sel = k.sel;
  b.onpointerenter = () => {
    highlight(find(k.sel));
    pointAt(k);
  };
  b.onpointerleave = () => {
    highlight([]);
    pointAt(null);
  };
  return b;
}

function drawKinds() {
  const hidden = hiddenKinds();
  $('kinds').replaceChildren(
    ...CATALOG.flatMap(([group, list]) => {
      const count = (k) => (k.twins ? +!!find(k.sel).length : visible(find(k.sel)).length);
      const there = list.flatMap((k) => {
        const n = count(k);
        const kids = (k.kids ?? []).map((kid) => [kid, count(kid)]).filter(([kid, n]) => n || kid.away || hidden.has(kid) || hidden.has(k)).map(([kid, n]) => kindButton(kid, n));
        // What it hangs from can be away, such as a panel that is closed.
        if (!n && !hidden.has(k)) return kids;
        return [kindButton(k, n), ...(kids.length ? [el('div', { className: 'kids', role: 'group', ariaLabel: k.name }, ...kids)] : [])];
      });
      return there.length ? [el('h3', { textContent: group }), ...there] : [];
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
  const off = new Map();
  const isOff = (sel) => off.get(sel) ?? off.set(sel, hides(sel)).get(sel);
  for (const n of nodes) {
    if (n.path.length === 1 && n.start) continue;
    const sel = (n.start ? 'StartMenu ' : '') + (n.id ? `#${n.id}` : short(n.ty));
    if (!(n.r?.[2] > 0) && !isOff(sel)) continue;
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

const known = () => KINDS_LIST;
/** “Icone” alone could be of anything. */
const fullName = (k) => (k.of && !k.name.includes(' ') ? `${k.of} · ${k.name}` : k.name);

/** The shared kind for a picked element: the closest one around it. */
function kindOf(h) {
  const path = nodes.find((n) => n.h === h)?.path;
  for (let end = path?.length ?? 0; end > 0; end--) {
    const here = path.slice(0, end);
    const k = known().filter((k) => matches(k.sel, here)).at(-1);
    if (k) return k;
    // The Start menu has buttons of its own that the list leaves out.
    const n = here.at(-1);
    if (here[0].ty === 'StartMenu' && n.id && /Button$/.test(n.ty) && n.id !== 'LogoContainer') return custom(`StartMenu #${n.id}`, short(n.ty));
  }
  const n = path?.at(-1);
  return n && custom(n.id ? `#${n.id}` : short(n.ty), short(n.ty));
}

function markKind(h) {
  const sel = h && kindOf(h)?.sel;
  for (const b of $('kinds').querySelectorAll('.kind')) b.style.outline = b.dataset.sel === sel ? '2px solid var(--accent)' : '';
  const n = h && answers[1].nodes.find((n) => n.h === h);
  pointAt(n ? kindOf(h) : null, n);
}

const plain = (s) => s.replace(/\[.*?\]|:\w+(?!\()/g, '');
function drawStyled() {
  const styled = rules(text).filter((r) => r.decls.length).map((r) => r.selector);
  const hidden = new Set([...hiddenKinds()].map((k) => k.sel));
  for (const b of document.querySelectorAll('.kind[data-sel]')) {
    const off = hidden.has(b.dataset.sel) || hides(b.dataset.sel);
    b.classList.toggle('off', off);
    b.title = off ? say('Hidden') : '';
    b.classList.toggle('styled', styled.some((s) => s === b.dataset.sel || (b.dataset.sel.startsWith('TaskListButton') && plain(s) === b.dataset.sel) || plain(s) === b.dataset.sel));
    b.ariaCurrent = String(page === 'look' && b.dataset.sel === kind?.sel);
  }
}

function picking(on) {
  $('pick').ariaPressed = String(on);
  $('pick').lastChild.textContent = on ? say('Click an element') : say('Pick on the taskbar');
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

function choose(k, only = null, when = null, page = 'look') {
  kind = k;
  app = only;
  state = when;
  touched = null;
  showPage(page);
  props = [];
  $('look').scrollTop = 0;
  drawHead();
  drawControls();
  drawStyled();
  drawProps();
  askProps();
  $('preview').hidden = !inStart();
  $('app-preview').hidden = !inApp();
  if (inStart()) drawScene();
  drawApp();
  askScene();
  visit();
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
/** Where the menu is now, as the tree has it. */
const sceneFrame = () => find('StartMenu #AcrylicBorder')[0]?.r ?? null;
/** Where it was when it was drawn: opening and closing moves it, so the two can differ. */
function drawnFrame() {
  const h = find('StartMenu #AcrylicBorder')[0]?.h;
  const look = (list) => list.reduce((found, n) => found ?? (n.h === h ? n.r : look(n.c ?? [])), null);
  return look(scene ?? []) ?? sceneFrame();
}
function drawScene() {
  if (!scene || !sceneFrame() || !inStart()) return;
  drawPreview($('scene'), scene, drawnFrame(), realSize());
  markScene();
}

// ---- Pointing at the drawing. Most of what can be styled draws nothing, such as the box around an app at rest,
// so what is under the pointer is worked out from the places of the elements and not from the page.

let targets = []; // { n, k, r }, with r from the corner of the menu
function findTargets() {
  const home = sceneFrame();
  targets = [];
  if (!home) return;
  for (const n of answers[1].nodes) {
    if (!(n.r?.[2] > 0 && n.r[3] > 0) || n.path.length < 2) continue;
    const exact = known().filter((k) => k.sel !== 'StartMenu' && matches(k.sel, n.path)).at(-1);
    const near = short(n.ty) === 'TextBlock' || (/Button$/.test(n.ty) && n.id && n.id !== 'LogoContainer') ? kindOf(n.h) : null;
    const k = exact ?? near;
    if (!k) continue;
    // Only what isn't scrolled out of sight. The window around counts for nothing: the closed menu waits outside it.
    let [x, y, right, bottom] = [n.r[0], n.r[1], n.r[0] + n.r[2], n.r[1] + n.r[3]];
    for (const [cx, cy, cw, ch] of [home, ...n.path.filter((p) => short(p.ty) === 'ScrollContentPresenter' && p.r?.[2] <= home[2]).map((p) => p.r)]) {
      [x, y, right, bottom] = [Math.max(x, cx), Math.max(y, cy), Math.min(right, cx + cw), Math.min(bottom, cy + ch)];
    }
    if (right > x && bottom > y) targets.push({ n, k, r: [x - home[0], y - home[1], right - x, bottom - y] });
  }
}
/** The smallest thing under the pointer. */
function targetAt(e) {
  const page = $('scene').firstChild;
  const frame = drawnFrame();
  if (!page || !frame) return null;
  const box = page.getBoundingClientRect();
  const scale = box.width / (frame[2] + AROUND * 2);
  const [x, y] = [(e.clientX - box.left) / scale - AROUND, (e.clientY - box.top) / scale - AROUND];
  const under = targets.filter(({ r }) => x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]);
  return under.reduce((best, t) => (!best || t.r[2] * t.r[3] <= best.r[2] * best.r[3] ? t : best), null);
}

let pointed = null; // { k, n }: the kind to light up and, if there is one, the very element
function pointAt(k, n) {
  if (k?.sel === pointed?.k.sel && n?.h === pointed?.n?.h) return;
  pointed = k && { k, n };
  markScene();
}
/** Outlines what is being styled and what is pointed at. */
function markScene() {
  const layer = $('scene').querySelector('.marks');
  if (!layer) return;
  const box = (t, className) => {
    const e = el('div', { className });
    e.style.cssText = `left:${t.r[0] + AROUND}px;top:${t.r[1] + AROUND}px;width:${t.r[2]}px;height:${t.r[3]}px;`;
    return e;
  };
  // All texts together would be a page full of boxes: only the menu is marked for them.
  const of = (k) => targets.filter((t) => matches(k.sel, t.n.path));
  const marks = of(kind).map((t) => box(t, 'mine'));
  if (pointed) {
    const all = of(pointed.k);
    const main = (pointed.n && targets.find((t) => t.n.h === pointed.n.h)) ?? all[0];
    marks.push(...all.filter((t) => t !== main).map((t) => box(t, 'like')));
    if (main) {
      const e = box(main, main.r[1] < 24 ? 'hot low' : 'hot');
      if (main.r[0] > sceneFrame()[2] / 2) e.classList.add('end');
      e.append(el('span', { textContent: fullName(pointed.k) }));
      marks.push(e);
    }
  }
  layer.replaceChildren(...marks);
}
$('preview').ontoggle = askScene;
function useBackdrop(name) {
  localStorage.backdrop = name;
  document.body.style.setProperty('--wall', BACKDROPS[name][1]);
  for (const b of $('backdrops').children) b.ariaPressed = String(b.dataset.name === name);
}
$('backdrops').append(...Object.entries(BACKDROPS).map(([name, [label, picture]]) => {
  const b = el('button', { title: label, ariaLabel: label, onclick: () => useBackdrop(name) });
  b.dataset.name = name;
  b.style.backgroundImage = picture;
  return b;
}));
useBackdrop(localStorage.backdrop in BACKDROPS ? localStorage.backdrop : 'hills');
const realSize = () => $('real').ariaPressed === 'true';
const fitScene = () => sceneFrame() && $('scene').firstChild && fitPreview($('scene'), drawnFrame(), realSize());
$('real').ariaPressed = String(localStorage.realSize === 'on');
$('real').onclick = () => {
  $('real').ariaPressed = String(!realSize());
  localStorage.realSize = realSize() ? 'on' : 'off';
  fitScene();
};
// Its lower edge can be dragged.
if (+localStorage.sceneHeight) $('scene').style.height = `${+localStorage.sceneHeight}px`;
new ResizeObserver(() => {
  if (parseFloat($('scene').style.height)) localStorage.sceneHeight = Math.round(parseFloat($('scene').style.height));
  fitScene();
}).observe($('scene'));
$('scene').onpointermove = (e) => {
  const t = targetAt(e);
  pointAt(t?.k ?? null, t?.n);
};
$('scene').onpointerleave = () => pointAt(null);
$('scene').onclick = (e) => {
  const t = targetAt(e);
  if (t) choose(t.k);
};

// ---- One app of the bar, drawn in every state

const APPS = KINDS_LIST.find((k) => k.sel === 'TaskListButton');
const LOADING = KINDS_LIST.find((k) => k.sel === '#ProgressIndicator');
const SECOND = KINDS_LIST.find((k) => k.sel === '#MultiWindowElement');
const inApp = () => kind === APPS || kind?.of === APPS.name;
/** Where a drawing leads: to its state, or to the part that shows it when what is being styled has no such state. */
function toState({ states, loading }) {
  const when = states.find((s) => ['error', 'paused', 'attention', 'multiple', 'pressed', 'hover', 'active', 'closed'].includes(s)) ?? null;
  if (loading) return [LOADING, when];
  if (kind === SECOND && when === 'multiple') return [SECOND, null];
  const k = kind === LOADING || (kind === SECOND && when === null) ? APPS : kind;
  if (when === null || k.states.includes(when)) return [k, when];
  return when === 'multiple' ? [SECOND, null] : [APPS, when];
}
function drawApp() {
  if (!inApp() || !$('app-preview').open) return;
  const names = [...new Set(find('TaskListButton').map((b) => b.title && appName(b.title)).filter(Boolean))];
  drawAppPreview($('app-states'), {
    text, app, picture: app ?? names[0], many: kind === SECOND, bar: find('#BackgroundFill')[0]?.r?.[3],
    isNow: (t) => {
      const [k, when] = toState(t);
      return k === kind && when === state;
    },
    choose(t, sel) {
      const [k, when] = toState(t);
      const part = KINDS_LIST.find((k) => k.sel === sel) ?? k;
      choose(part, part.single ? app : null, part.states.includes(when) ? when : null);
    },
  });
}
$('app-preview').ontoggle = drawApp;

function askProps() {
  const e = example();
  if (e?.h) send({ t: 'props', h: e.h, start: e.start });
}

function drawHead() {
  if (!kind) return;
  $('name').textContent = kind.name;
  // Some are drawn twice, one for each state, and only one shows.
  const n = kind.twins ? 1 : visible(find(kind.sel)).length;
  // With a mark for each window the button keeps a single background, so here there is nothing to see.
  const single = kind === SECOND && ['#RunningIndicator:multiple', '#RunningIndicator'].some((sel) => /^windows\b/.test(values(text, sel).count ?? ''));
  const many = single ? say('Not shown while the indicators are one per window') : kind.note ?? (n === 1 ? say('1 element') : n ? say('{n} elements, same style', { n }) : hides(kind.sel) ? say('Hidden') : say('Not on screen right now'));
  $('count').textContent = kind.of ? `${kind.of} · ${many[0].toLowerCase()}${many.slice(1)}` : many;
  drawStates();
  $('only').hidden = !app;
  $('only').firstChild.textContent = say('You are editing only {app}', { app });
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
      textContent: s ? word(s) : say('Always'),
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

const fourSides = (name, more) => [[say('Top'), 'up'], [say('Right'), 'right'], [say('Bottom'), 'down'], [say('Left'), 'left']].map(([label, sign], at) => (
  { name, label, icon: sign, kind: 'part', units: ['px', '%', 'em', 'vw'], count: 4, at, from: [name[0].toUpperCase() + name.slice(1)], ...more }));
const RADIUS = { name: 'border-radius', label: say('Corners'), icon: 'corner', kind: 'range', units: ['px', '%', 'em'], of: 'own', from: ['corners'] };
const GROUPS = {
  menu: [say('Size'), [
    { kind: 'height' },
    { name: 'height', label: say('Height'), icon: 'tall', kind: 'range', units: ['px', 'vh'], vertical: true, rest: () => sceneFrame()?.[3] ?? 0, when: () => heightNow() === 'fixed' },
    { name: 'min-height', label: say('Minimum'), icon: 'down', kind: 'limit', units: ['px', 'vh'], vertical: true },
    { name: 'max-height', label: say('Maximum'), icon: 'up', kind: 'limit', units: ['px', 'vh'], vertical: true },
    { name: 'width', label: say('Width'), icon: 'wide', kind: 'range', units: ['px', 'vw'], rest: () => sceneFrame()?.[2] ?? 0 },
  ]],
  sections: [say('Show'), [{ kind: 'sections' }]],
  logo: [say('Icon'), [{ kind: 'logo' }]],
  marks: [say('Indicators'), [{ kind: 'marks' }]],
  fill: [say('Background'), [{ kind: 'fill', label: '' }]],
  glass: [say('Effects'), [
    { name: 'backdrop-filter', label: say('Blur'), icon: 'blur', kind: 'filter', fn: 'blur', units: ['px'], rest: 0 },
    { name: 'backdrop-filter', label: say('Saturation'), icon: 'contrast', kind: 'filter', fn: 'saturate', units: ['%', ''], rest: 1 },
    { name: 'grain', label: say('Grain'), icon: 'grain', kind: 'range', units: ['%', ''], rest: 0 },
  ]],
  border: [say('Border'), [
    RADIUS,
    { name: 'border-width', label: say('Thickness'), icon: 'weight', kind: 'range', units: ['px', 'em'], from: ['BorderThickness', 'StrokeThickness'] },
    { name: 'border-color', label: say('Color'), icon: 'drop', kind: 'color' },
  ]],
  shadow: [say('Shadow'), [
    { name: 'shadow', label: say('Depth'), icon: 'layers', kind: 'range', units: ['px'], rest: () => kind.depth ?? 32 },
    { name: 'shadow', label: say('Hide'), icon: 'hidden', kind: 'check', value: '0px' },
  ]],
  all: [say('Show'), [{ name: 'height', label: say('Always all pinned apps'), icon: 'grid', kind: 'check', value: 'fit-content' }]],
  text: [say('Text'), [
    { name: 'color', label: say('Color'), icon: 'drop', kind: 'color', from: ['Foreground'] },
    { name: 'font-family', label: 'Font', icon: 'font', kind: 'text', list: 'fonts', hint: 'Segoe UI Variable' },
    { name: 'font-size', label: say('Text size'), icon: 'text', kind: 'range', units: ['px', 'em', '%'], of: 'text', rest: 12, from: ['FontSize'] },
    { name: 'line-height', label: say('Line height'), icon: 'leading', kind: 'range', units: ['', 'px', '%'], rest: () => textSize() * 1.33 },
    { name: 'font-weight', label: say('Weight'), icon: 'weight', kind: 'range', step: 100, min: 1, max: 1000, whole: true, rest: 400 },
  ]],
  load: [say('Colors'), [
    { name: 'color', label: say('Bar'), icon: 'drop', kind: 'color', from: ['Foreground'] },
    { name: 'background', label: say('Track'), icon: 'line', kind: 'color', from: ['Background'] },
  ]],
  corners: [say('Border'), [RADIUS]],
  image: [say('Picture'), [
    { name: 'icon', label: say('Symbol'), icon: 'spark', kind: 'symbol', only: 'symbols' },
    { name: 'icon', label: say('Color'), icon: 'drop', kind: 'ink', only: 'symbols' },
    { name: 'icon', label: 'File', icon: 'image', kind: 'path', hint: say('C:/icons/app.png'), svg: true },
  ]],
  icon: [say('Measures'), [{ name: 'width', label: say('Side'), icon: 'size', kind: 'range', units: ['px', '%', 'em'], rest: 24, from: ['Width'] }]],
  size: [say('Size'), [
    { name: 'width', label: say('Width'), icon: 'wide', kind: 'range', units: ['px', '%', 'vw', 'em'], from: ['Width'], drawn: 2 },
    { name: 'height', label: say('Height'), icon: 'tall', kind: 'range', units: ['px', '%', 'vh', 'em'], from: ['Height'], drawn: 3, vertical: true },
  ]],
  space: [say('Margins'), fourSides('margin', { min: -100 })],
  padding: ['Padding', fourSides('padding')],
  gap: [say('Spacing'), [
    { name: 'grid-template-columns', label: say('Columns'), icon: 'grid', kind: 'columns', only: 'columns' },
    { name: 'gap', label: say('Between columns'), icon: 'wide', kind: 'part', units: ['px', 'em', 'vw'], count: 2, at: 1, usual: 'gap' },
    { name: 'gap', label: say('Between rows'), icon: 'tall', kind: 'part', units: ['px', 'em', 'vh'], count: 2, at: 0, usual: 'gap', vertical: true },
  ]],
  place: [say('Position'), [
    { name: 'translate', label: say('Horizontal'), icon: 'right', kind: 'part', units: ['px', '%', 'vw'], of: 'own', count: 2, at: 0, min: -200 },
    { name: 'translate', label: say('Vertical'), icon: 'down', kind: 'part', units: ['px', '%', 'vh'], of: 'own', vertical: true, count: 2, at: 1, min: -200 },
  ]],
  move: [say('Transform'), [
    { name: 'scale', label: say('Scale'), icon: 'size', kind: 'range', units: ['%', ''], rest: 1 },
    { name: 'rotate', label: say('Rotation'), icon: 'rotate', kind: 'range', units: ['deg', 'turn', 'rad'], min: -360, rest: 0 },
    { name: 'transform-origin', label: say('Origin'), icon: 'origin', kind: 'origin' },
  ]],
  flow: [say('Transition'), [{ name: 'transition', label: say('Duration'), icon: 'clock', kind: 'transition' }]],
  look: [say('Visibility'), [
    { name: 'opacity', label: say('Opacity'), icon: 'eye', kind: 'range', units: ['%', ''], max: 1, rest: 1 },
    { name: 'display', label: say('Hide'), icon: 'hidden', kind: 'check', value: 'none' },
  ]],
};

/** The properties a line of the editor writes. */
const namesIn = (g) => [...new Set([...(g === 'fill' ? ['background'] : g === 'border' ? ['border'] : []), ...GROUPS[g][1].map((f) => f.name).filter(Boolean)])];
/** Those of them that are set here, and those that are forced too. */
function forceOf(g) {
  const [own, strong] = [values(text, selector()), forced(text, selector())];
  const there = namesIn(g).filter((n) => n in own);
  return [there, there.filter((n) => strong.includes(n))];
}
function change(name, value) {
  let next = set(text, selector(), name, value);
  // What is added to a line that is forced belongs to it.
  const g = Object.keys(GROUPS).filter(offered).find((g) => namesIn(g).includes(name));
  if (g && value !== null) {
    const [there, strong] = forceOf(g);
    if (there.length && strong.length === there.length) next = force(next, selector(), name, true);
  }
  replaceText(next);
}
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
  // How many marks there are doesn't change with what the app is doing.
  if (g === 'marks' && state && state !== 'multiple') return false;
  return !!NEEDS[g]?.some((n) => props.some((p) => p.name === n));
};

function drawControls() {
  live = [];
  $('controls').replaceChildren(
    ...Object.keys(GROUPS).filter(offered).map((g) => {
      const [title, fields] = GROUPS[g];
      const inside = el('div', { className: 'fields' }, ...fields.filter((f) => !f.only || kind[f.only]).flatMap((f) => WHOLE[f.kind]?.() ?? [field(f)]));
      return el('section', { className: 'line' }, el('h3', { textContent: title }), inside, forceBox(g, title));
    }),
  );
  syncControls();
}

/** One pin for a whole line, there once the line has something to force. */
function forceBox(g, title) {
  const input = el('input', { type: 'checkbox', ariaLabel: say('Force {name}', { name: title.toLowerCase() }), onchange() {
    const [there] = forceOf(g);
    once(() => replaceText(there.reduce((t, n) => force(t, selector(), n, input.checked), text)));
  } });
  const box = el('label', { className: 'force', title: say('Force it: it wins over more precise rules too (!important)') }, input, icon('pin'));
  live.push(() => {
    const [there, strong] = forceOf(g);
    box.hidden = !there.length;
    input.checked = there.length > 0 && strong.length === there.length;
    input.indeterminate = strong.length > 0 && !input.checked;
  });
  return box;
}

/** `raggio 12 px`: the name opens a menu, the value is typed in place. */
function shell(name, f) {
  const box = el('span', { className: 'in' });
  const label = el('button', { className: 'label', title: say('Variables and more') }, icon(f.icon), name.toLowerCase());
  const r = el('span', { className: 'field' }, label, box);
  r.dataset.prop = f.name;
  label.ariaHasPopup = 'menu';
  label.onclick = () => openMenu({ ...f, label: f.label ?? name }, r, label);
  return { r, label, box, f };
}

/**
 * A field can be a part of a value, such as the blur in `backdrop-filter`. Then `f.read` gives what is written there,
 * from the element's own values, and `f.put` writes it, so that a variable can take its place.
 */
const rawOf = (f, own) => (f.read ? f.read(own) : own[f.name]);
const putIn = (f, value) => (f.put ? f.put(value) : change(f.name, value));

function field(shared) {
  const f = { ...shared };
  const { r, label, box } = shell(f.label, f);
  const { sync, clear } = KINDS[f.kind](f, box, `f-${f.name}-${f.label}`);
  r.clear = clear ?? (() => change(f.name, null));
  live.push((now, own) => {
    const raw = rawOf(f, own);
    const set = sync(now[f.name], raw);
    r.classList.toggle('set', set && own[f.name] !== undefined);
    if (f.when) r.hidden = !f.when();
    tagVariable(r, label, raw, f.kind);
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
  syncBox(now, own);
  drawHead();
}

// ---- Measures

let latest = null;
const showBox = measures($('box'), {
  el,
  selectAll: (input) => selectAll(input),
  write: (name, value) => change(name, value),
  onHide() {
    useBox(false);
    toast(say('Chart hidden: turn it on again in the settings'));
  },
});
function useBox(on) {
  localStorage.boxOff = on ? '' : 'yes';
  options.showChart(on);
  syncBox();
}

/** Draws the box with the values of the style or, where it has none, with those Windows uses. */
function syncBox(now = latest?.[0], own = latest?.[1]) {
  latest = [now, own];
  const size = sizeOf({ r: example()?.r });
  $('box').hidden = !!localStorage.boxOff || !size?.[0] || !props.length || !now;
  if ($('box').hidden) return;
  const layer = (name, from, edit) => {
    const windows = kind.usual?.[name] ? null : current(from)?.split(',');
    now = { ...(kind.usual?.[name] && { [name]: kind.usual[name] }), ...now };
    if (now[name] === undefined && !windows) return null;
    // XAML starts from the left, CSS from the top. A shape has one value for every side.
    const css = four(now[name] ?? (windows.length > 1 ? [1, 2, 3, 0].map((i) => `${windows[i]}px`).join(' ') : `${windows[0]}px`));
    const px = four(now[name] ?? css.join(' ')).map((v, i) => {
      const m = measure(v);
      return m ? m.n * worth(m.unit, { units: ['px'], vertical: i % 2 === 0 }) : 0;
    });
    // What is written, so that typing in one side leaves the variables of the others.
    const raw = [selector(), selectorFor(null), kind.sel].map((s) => values(text, s)[name]).find((v) => v !== undefined);
    return { css: raw === undefined ? css : four(sides(raw).join(' ')), px, edit, set: own[name] !== undefined, whole: name === 'border-width' && windows?.length === 1 };
  };
  const layers = {
    margin: layer('margin', ['Margin'], offered('space')),
    'border-width': layer('border-width', ['BorderThickness', 'StrokeThickness'], offered('border')),
    padding: layer('padding', ['Padding'], offered('padding')),
  };
  showBox({ size, layers });
}

// ---- Numbers and units ---------------------------------------------------------------------

const UNIT_NAMES = {
  px: say('pixels'), '%': say('percentage'), em: say('text height'), vw: say('window width'), vh: say('window height'),
  ms: say('milliseconds'), s: say('seconds'), deg: say('degrees'), turn: say('turns'), rad: say('radians'), '': say('number'),
};
const measure = (value) => {
  const m = String(value ?? '').trim().replace(',', '.').match(/^([-+]?(?:\d+\.?\d*|\.\d+))\s*([a-z%]*)$/i);
  return m && { n: +m[1], unit: m[2].toLowerCase() };
};
const sizeOf = (n) => n?.n ?? n?.r?.slice(2);

/** The size of the text being styled, which its line height counts from. */
function textSize() {
  const own = measure(resolve(values(text, selector())['font-size'], variables(text)));
  return (own?.unit === 'px' && own.n) || parseFloat(current(['FontSize'])) || 14;
}

/** How much one of a unit is worth, in pixels, degrees or plain numbers. */
function worth(unit, f) {
  const path = example()?.path ?? [];
  const side = f.vertical ? 1 : 0;
  // The Start menu as a whole is not an element: its window is.
  const window = kind?.sel === 'StartMenu' ? answers[1].nodes.find((n) => n.path.length === 2 && n.r?.[2] > 0) : path.find((n) => n.ty !== 'StartMenu' && n.r?.[2] > 0);
  const view = sizeOf(window);
  if (/^[sld]?v[wh]$/.test(unit)) return (view?.[unit.endsWith('h') ? 1 : 0] || 100) / 100;
  if (f.name === 'line-height' && unit !== 'px') return textSize() / (unit === '%' ? 100 : 1);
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
    ? el('button', { className: 'unit', title: say('Change unit'), onclick: () => openUnits(mark, f, units, unit, toUnit) }, el('span'), icon('caret'))
    : el('span', { className: 'unit' }, el('span'));
  if (f.whole) n.inputMode = 'numeric';
  box.append(el('span', { className: 'num' }, n, mark));
  const showUnit = (u) => {
    unit = u;
    mark.firstChild.textContent = { deg: '°', '': units.length > 1 ? '×1' : '' }[u] ?? u;
  };
  showUnit(unit);
  // Windows, columns, weights and milliseconds can't be cut into parts.
  const whole = () => f.whole || unit === 'ms';
  const within = (v) => Math.min((f.max ?? Infinity) / worth(unit, f), f.min < 0 ? v : Math.max(f.min ?? 0, whole() ? Math.round(v) : v));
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
    if (variable) (f.put ?? write)(`var(${variable})`);
    else if (!typed) n.closest('.field')?.clear?.();
    // Its unit is shown beside it.
    else if (measure(typed)) n.value = within(measure(typed).n);
    syncControls();
    drawVariables();
  };
  selectAll(n);
  const nudge = (e, way) => {
    e.preventDefault();
    const step = f.step ?? (f.whole ? 1 : null) ?? { '': 0.1, em: 0.1, turn: 0.05, rad: 0.1, ms: 10, s: 0.05 }[unit] ?? 1;
    const fine = e.altKey && !whole() ? step / 10 : step;
    n.value = within(stepped(measure(n.value)?.n ?? inUnit(f.start?.() ?? 0, unit, f), fine, e.shiftKey ? way * 10 : way));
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
    if (value === null) return void (n.value = '');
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

/** A value to pick from a list, which opens like the one of the units. `draw` gives each value a sign, and shows it at work. */
function choice(box, label, options, write, draw) {
  let now = null;
  const b = el('button', { className: 'choice', ariaLabel: label, title: label, onclick() {
    const menu = $('unit-menu');
    menu.replaceChildren(...Object.entries(options).map(([value, name]) => el('button', { role: 'option', ariaSelected: String(value === now), className: draw ? 'drawn' : 'plain', onclick() {
      menu.hidePopover();
      b.focus();
      write(value);
    } }, ...(draw ? draw(value) : []), el('span', { textContent: name }))));
    showBy(menu, b);
  } }, el('span'), icon('caret'));
  box.append(b);
  return (value) => {
    now = value;
    b.firstChild.replaceChildren(...(draw ? draw(value).slice(0, 1) : []), options[value]);
  };
}

const CURVES = {
  'ease-out': say('slows down'), 'ease-in': say('speeds up'), 'ease-in-out': say('smooth'), linear: say('steady'),
  'cubic-bezier(0.1, 0.9, 0.2, 1)': say('snappy'),
  'cubic-bezier(0.87, 0, 0.13, 1)': say('sharp'),
  'cubic-bezier(0.34, 1.56, 0.64, 1)': say('elastic'),
  'cubic-bezier(0.36, 0, 0.66, -0.56)': say('run-up'),
  'cubic-bezier(0.68, -0.6, 0.32, 1.6)': say('spring'),
};
// The first three as XAML draws them, which bends them a little more than a browser.
const POINTS = { 'ease-out': [0.33, 1, 0.68, 1], 'ease-in': [0.32, 0, 0.67, 0], 'ease-in-out': [0.65, 0, 0.35, 1], linear: [0, 0, 1, 1] };
const toBezier = (points) => `cubic-bezier(${points.join(', ')})`;
/** A curve as it is written in `CURVES`, whatever its spaces. */
const curveOf = (v) => (v in POINTS ? v : bezier(v) ? toBezier(bezier(v)) : 'ease-out');
function curveIcon([x1, y1, x2, y2]) {
  const at = (x, y) => `${+(4 + x * 16).toFixed(2)} ${+(18 - y * 12).toFixed(2)}`;
  const sign = icon('corner');
  sign.classList.add('curve');
  sign.firstChild.setAttribute('d', `M${at(0, 0)}C${at(x1, y1)} ${at(x2, y2)} ${at(1, 1)}`);
  return sign;
}

/** A curve from the list, or one's own as four numbers. */
function curveInput(box, label, write) {
  let now = 'ease-out';
  let own = false; // the numbers are open
  const pointsOf = (v) => POINTS[v] ?? bezier(v);
  const draw = (v) => {
    if (v === 'own') return [icon('edit'), el('i')];
    const run = el('i', { className: 'run' }, el('i'));
    run.firstChild.style.animationTimingFunction = toBezier(pointsOf(v));
    return [curveIcon(pointsOf(v)), run];
  };
  const showName = choice(box, label, { ...CURVES, own: say('custom') }, (v) => {
    own = v === 'own';
    write(own ? (now = toBezier(pointsOf(now))) : (now = v));
    show(now);
    if (own) numbers.focus();
  }, (v) => (v === 'own' && !$('unit-menu').matches(':popover-open') && own ? [curveIcon(pointsOf(now))] : draw(v)));
  const b = box.lastChild;
  const numbers = el('input', { className: 'points', ariaLabel: say('{name}, four numbers', { name: label }), title: say('Two points that bend the curve: x1, y1, x2, y2. Above 1 it goes past the end and comes back'), spellcheck: false, autocomplete: 'off' });
  const typed = () => bezier(`cubic-bezier(${(numbers.value.match(/[-+]?(?:\d+\.?\d*|\.\d+)/g) ?? []).join(',')})`);
  numbers.oninput = () => {
    const points = typed();
    numbers.classList.toggle('wrong', !points);
    if (!points) return;
    write((now = toBezier(points)));
    showName('own');
  };
  numbers.onchange = () => show(now);
  numbers.onkeydown = (e) => {
    if (e.key === 'Enter') numbers.blur();
  };
  selectAll(numbers);
  box.append(numbers);
  const show = (v, hidden = false) => {
    now = curveOf(v);
    own ||= !(now in CURVES);
    showName(own ? 'own' : now);
    b.hidden = hidden;
    numbers.hidden = hidden || !own;
    if (document.activeElement === numbers) return;
    numbers.value = pointsOf(now).join(', ');
    numbers.classList.remove('wrong');
  };
  return show;
}

/** `background 150ms`, `scale 0.2s ease-out`: what, how long and along which curve. Writes null when it takes no time. */
function transitionInput(box, f, write) {
  let [what, time, ease] = ['all', '0ms', 'ease-out'];
  // Backgrounds change at a pace of their own.
  const moves = () => what !== 'background';
  const put = () => write(parseFloat(time) ? [what === 'all' ? '' : what, time, moves() && ease !== 'ease-out' ? ease : ''].filter(Boolean).join(' ') : null);
  const showTime = number(box, { ...f, units: ['ms', 's'] }, (v) => ((time = v), put()));
  const showWhat = choice(box, say('What changes gradually'), { all: say('everything'), background: say('background'), opacity: say('opacity'), transform: say('movement') }, (v) => ((what = v), put()));
  const whatBox = box.lastChild;
  const showEase = curveInput(box, say('Curve of the movement'), (v) => ((ease = v), put()));
  return (v) => {
    // Several at once are only for the code.
    const parts = pieces(v).length === 1 ? words(v) : [];
    const took = parts.find((w) => timing(w) === 'time');
    const curve = parts.find((w) => timing(w) === 'curve');
    const name = parts.find((w) => w !== took && w !== curve);
    const timed = parseFloat(took) > 0;
    if (took) [what, time, ease] = [/^(scale|translate|rotate)$/.test(name) ? 'transform' : name === 'background-color' ? 'background' : (name ?? 'all'), took, curveOf(curve)];
    else time = '0ms';
    showTime(time);
    showWhat(what);
    whatBox.hidden = !timed;
    showEase(ease, !timed || !moves());
  };
}

const symbolNow = () => values(text, selector()).icon;
/** The color of the symbol there is, or the one of the texts around it. */
const inkNow = () => readSymbol(symbolNow())?.[1] ?? (readColor(resolve(values(text, 'StartMenu').color, variables(text))) ? values(text, 'StartMenu').color : '#E4E4E4');
function symbolIcon(name) {
  const t = document.createElement('template');
  t.innerHTML = symbolSvg(name, 'currentColor'); // our own drawings, never the user's text
  const s = t.content.firstChild;
  // The attribute would mean itself.
  s.removeAttribute('color');
  return s;
}

const KINDS = {
  transition(f, box, id) {
    f.put = (v) => change(f.name, useTiming(values(text, selector())[f.name], v.slice(4, -1), variables(text)));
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
        // A border can have a width for each side: the first stands for all.
        show(v?.split(' ')[0] ?? (Number.isFinite(n) ? n : ((typeof f.rest === 'function' ? f.rest() : f.rest) ?? (f.drawn && Math.round(sizeOf(example())?.[f.drawn - 2] ?? 0)) ?? 0)));
        return v !== undefined;
      },
    };
  },
  // A least or a most, which most of the time isn't there.
  limit(f, box, id) {
    const show = number(box, { ...f, id, start: () => sceneFrame()?.[3] }, (v) => change(f.name, v));
    box.querySelector('input').placeholder = say('none');
    return {
      sync(v) {
        show(measure(v) ? v : null);
        return v !== undefined;
      },
    };
  },
  // `repeat(4, 1fr)`: how many beside each other, all as wide.
  columns(f, box, id) {
    const count = (v) => v.match(/^repeat\(\s*(.+?)\s*,\s*1fr\s*\)$/)?.[1] ?? `${v.trim().split(/\s+/).length}`;
    f.read = (own) => (own[f.name] === undefined ? undefined : count(own[f.name]));
    f.put = (v) => change(f.name, `repeat(${v.startsWith('var(') ? v : Math.max(1, Math.round(parseFloat(v)))}, 1fr)`);
    const show = number(box, { ...f, id, min: 1, max: 12, whole: true }, f.put);
    return {
      sync(v) {
        show(v === undefined ? kind[f.only] : count(v));
        return v !== undefined;
      },
    };
  },
  // One value of several: `margin: 0px 4px 0px 4px`, `translate: 0px -2px`.
  part(f, box, id) {
    const windows = () => {
      // XAML starts from the left, CSS from the top.
      if (kind.usual?.[f.name]) return kind.usual[f.name];
      const all = current(f.from)?.split(',') ?? [];
      return all.map((_, i) => `${all[[1, 2, 3, 0][i]]}px`).join(' ');
    };
    // One value of `gap` is for both ways; one of `translate` is for the first.
    const two = (v) => (f.usual && v.length === 1 ? [v[0], v[0]] : [v[0] ?? '0px', v[1] ?? '0px']);
    const parts = (v) => (f.count === 2 ? two(sides(v ?? (f.usual && kind[f.usual]))) : four(sides(v ?? windows()).join(' ')));
    f.read = (own) => (own[f.name] === undefined ? undefined : parts(own[f.name])[f.at]);
    f.put = (v) => {
      // The other sides stay as they are written, variables included.
      const p = parts(values(text, selector())[f.name] ?? values(text, kind.sel)[f.name]);
      p[f.at] = v;
      change(f.name, p.join(' '));
    };
    const show = number(box, { ...f, id }, f.put);
    return {
      sync(v) {
        show(parts(v)[f.at]);
        return v !== undefined;
      },
    };
  },
  // The point that stays still while the rest grows or turns: nine to click, any other to type.
  origin(f, box) {
    const parts = (v) => originOf(v).map((p) => p ?? '50%');
    const write = (at, v) => change(f.name, parts(values(text, selector())[f.name] ?? values(text, kind.sel)[f.name]).with(at, v).join(' '));
    const [ACROSS, DOWN] = [[say('left|at'), say('center'), say('right|at')], [say('Upper'), say('Middle'), say('Lower')]];
    const points = DOWN.flatMap((down, y) => ACROSS.map((across, x) => {
      const name = x === 1 && y === 1 ? say('In the center') : `${down} ${across}`;
      const b = el('button', { role: 'radio', title: name, ariaLabel: name, onclick: () => change(f.name, `${x * 50}% ${y * 50}%`) });
      b.dataset.at = `${x * 50}% ${y * 50}%`;
      return b;
    }));
    const grid = el('span', { className: 'origin', role: 'radiogroup', ariaLabel: say('Fixed point') }, ...points);
    grid.onkeydown = (e) => {
      const [dx, dy] = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key] ?? [];
      const at = points.indexOf(e.target);
      if (dx === undefined || at < 0) return;
      e.preventDefault();
      const [x, y] = [Math.min(2, Math.max(0, (at % 3) + dx)), Math.min(2, Math.max(0, Math.floor(at / 3) + dy))];
      points[y * 3 + x].focus();
      points[y * 3 + x].click();
    };
    box.append(grid);
    const show = [say('horizontal'), say('vertical')].map((side, at) => number(box, { name: f.name, label: say('Origin, {side}', { side }), units: ['%', 'px'], of: 'own', vertical: at === 1, min: -200 }, (v) => write(at, v)));
    return {
      sync(v) {
        const now = parts(v);
        const chosen = points.find((b) => b.dataset.at === now.join(' '));
        for (const b of points) {
          b.ariaChecked = String(b === chosen);
          b.tabIndex = b === (chosen ?? points[4]) ? 0 : -1;
        }
        show.forEach((s, at) => s(now[at]));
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
  // Ready-made drawings, in any color. They need no file, so a theme takes them along.
  symbol(f, box) {
    box.classList.add('symbols');
    // The sign of Windows is for the Start button, which has its own way to choose it.
    const all = Object.entries(SYMBOLS).filter(([name]) => name !== 'windows').map(([name, [label]]) => {
      const b = el('button', { title: say(label), ariaLabel: say(label), onclick: () => change(f.name, `symbol(${name}, ${inkNow()})`) }, symbolIcon(name));
      b.dataset.symbol = name;
      return b;
    });
    box.append(...all);
    return {
      sync(v) {
        const now = readSymbol(v)?.[0];
        for (const b of all) b.ariaPressed = String(b.dataset.symbol === now);
        return !!now;
      },
    };
  },
  ink(f, box, id) {
    const c = colorInput(box, id, say('Symbol color'), (v) => f.put(v));
    f.read = (own) => readSymbol(own[f.name])?.[1];
    f.put = (v) => change(f.name, `symbol(${readSymbol(symbolNow())?.[0] ?? 'lens'}, ${v})`);
    f.veil = c.veil;
    return {
      sync(v, raw) {
        const now = readSymbol(v);
        box.closest('.field').hidden = !now;
        if (now) c(readColor(now[1]) ?? ['#808080', 1], raw);
        return !!now;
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
    f.veil = c.veil;
    return {
      sync(v, raw) {
        c(readColor(v) ?? readColor(xamlColor(current(f.from))) ?? ['#808080', 1], raw);
        return v !== undefined;
      },
    };
  },
  // backdrop-filter holds two values, so each field rewrites only its own part.
  filter(f, box, id) {
    const write = (part) => {
      let old = values(text, selector())[f.name] ?? '';
      // A variable that holds the whole list is written out, or it couldn't change in part.
      if (words(old).some((w) => w.startsWith('var('))) old = resolve(old, variables(text));
      change(f.name, withFilter(old, f.fn, part));
    };
    f.read = (own) => filterPart(own[f.name], f.fn);
    f.put = write;
    const show = number(box, { ...f, id }, write);
    return {
      clear: () => write(null),
      sync(v) {
        const now = filterPart(v, f.fn);
        show(now ?? f.rest);
        return now !== undefined;
      },
    };
  },
};

const said = (name) => resolve(values(text, selector())[name] ?? values(text, kind.sel)[name], variables(text));
/** How the Start menu takes its height: from Windows, from what it holds, or from a number. */
const heightNow = () => (/^(fit|min|max)-content$/.test(said('height') ?? '') ? 'fit' : measure(said('height')) ? 'fixed' : 'windows');

function heightEditor() {
  const ways = { windows: [say('From Windows'), 'undo'], fit: [say('Fit the content'), 'ends'], fixed: [say('Fixed'), 'tall'] };
  const tabs = el('span', { className: 'tabs', role: 'group', ariaLabel: say('Menu height') }, ...Object.entries(ways).map(([way, [name, sign]]) => el('button', {
    onclick: () => once(() => change('height', { windows: null, fit: 'fit-content', fixed: `${Math.round(sceneFrame()?.[3] ?? 800)}px` }[way])),
  }, icon(sign), name.toLowerCase())));
  tabs.dataset.prop = 'height';
  live.push(() => [...tabs.children].forEach((b, i) => (b.ariaPressed = String(Object.keys(ways)[i] === heightNow()))));
  return [tabs];
}

function sectionsEditor() {
  return ticks(START_PARTS, live, ...parts);
}
/** A tick for each of a list of [name, icon, what it is about]. `sync` gets what brings it up to date. */
function ticks(list, sync, isOn, change) {
  return list.map(([name, sign, about]) => {
    const input = el('input', { type: 'checkbox', onchange: () => once(() => replaceText(change(about, input.checked))) });
    sync.push(() => (input.checked = isOn(about)));
    return el('label', { className: 'field section' }, input, icon(sign), name);
  });
}
/** Those that make more than one field. */
const WHOLE = { fill: fillEditor, logo: logoEditor, marks: marksEditor, height: heightEditor, sections: sectionsEditor };

/** `top left`, `bottom`, `10px 50%` → how far across and how far down. */
function originOf(raw) {
  const w = sides(raw);
  if (/^(top|bottom)$/.test(w[0]) || /^(left|right)$/.test(w[1])) w.length > 1 ? w.reverse() : w.unshift('50%');
  return [0, 1].map((i) => ({ left: '0%', top: '0%', center: '50%', right: '100%', bottom: '100%', '0px': '0%' })[w[i]] ?? w[i]);
}

/** The words of `margin` and the like. A variable that stands for several of them is written out. */
function sides(raw) {
  const all = variables(text);
  const found = words(raw);
  const whole = found.some((w) => words(resolve(w, all)).length > 1) ? words(resolve(raw, all)) : found;
  return whole.map((w) => (measure(w) && !measure(w).unit ? `${w}px` : w));
}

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
  const pick = el('input', { type: 'color', ariaLabel: say('Choose {name}', { name: label || say('the color') }) });
  const hex = el('input', { className: 'hex', id, ariaLabel: say('{name}, HEX code', { name: label || say('Color') }), autocomplete: 'off', spellcheck: false, maxLength: 64 });
  const square = el('span', { className: 'square' }, pick);
  box.append(hex, square);
  let alpha = 1;
  let veil = null; // the variable its opacity comes from
  const mix = (c) => `rgb(${[1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16)).join(' ')} / ${veil})`;
  const written = () => (veil ? mix(pick.value) : code());
  const useVeil = (v) => {
    veil = v;
    write(written());
  };
  const showAlpha = number(box, { label: say('{name}, opacity', { name: label || say('Color') }), units: ['%'], max: 1 }, (v) => {
    if (v.startsWith('var(')) return useVeil(v);
    veil = null;
    paint(pick.value, parseFloat(v) / 100);
    hex.value = code();
    write(code());
  });
  box.lastChild.classList.add('alpha');
  box.lastChild.title = say('How opaque the color is: 0% is transparent');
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
      if (c[1] < 1) veil = null;
      paint(...c);
      write(written());
    }
  };
  hex.onchange = () => {
    const c = read();
    if (c) {
      if (c[1] < 1) veil = null;
      paint(...c);
      write(written());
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
    write(written());
  };
  const show = ([c, a], raw) => {
    veil = raw?.match(/^rgba?\(.*\/\s*(var\([^()]*\))\s*\)$/)?.[1] ?? null;
    paint(c, a);
    if (document.activeElement !== hex) hex.value = code();
  };
  /** Another color, as opaque as this one. */
  show.withAlpha = (c) => veil ? mix(c) : c + (alpha > 0 && alpha < 1 ? hex2(alpha * 255).toUpperCase() : '');
  show.veil = { put: useVeil, now: () => veil };
  return show;
}

const SWATCHES = ['#111111', '#2B2B2B', '#F2F2F2', '#3B6CF0', '#17A3B8', '#1FA97A', '#F0A13A', '#E5533D', '#D6457F', '#7A5AE0'];

/** Color, gradient or picture: three ways to fill the same property. */
function fillEditor() {
  const line = (label, i, more) => shell(label, { name: 'background', icon: i, kind: 'color', ...more });
  const color = line(say('Color'), 'drop');
  const swatches = el('span', { className: 'swatches' }, ...SWATCHES.map((c) => {
    const b = el('button', { title: c, ariaLabel: say('Color {code}', { code: c }), onclick: () => change('background', showColor.withAlpha(c)) });
    b.style.background = c;
    return b;
  }));
  const showColor = colorInput(color.box, '', say('Color'), (v) => change('background', v));
  color.f.veil = showColor.veil;

  // As they are written: a color can be a variable, and have its place beside it.
  let angle = '90deg';
  let stops = ['#7a5ae0', '#17a3b8'];
  const writeGradient = () => change('background', `linear-gradient(${[angle, ...stops].join(', ')})`);
  const end = (at) => ({
    read: () => words(stops.at(at))[0],
    put(v) {
      stops = stops.with(at, [v, ...words(stops.at(at)).slice(1)].join(' '));
      writeGradient();
    },
  });
  const ends = line(say('From'), 'drop', end(0));
  const second = line(say('To'), 'drop', end(-1));
  const showFrom = colorInput(ends.box, '', say('First color'), ends.f.put);
  const showTo = colorInput(second.box, '', say('Second color'), second.f.put);
  ends.f.veil = showFrom.veil;
  second.f.veil = showTo.veil;
  const turn = line(say('Angle'), 'rotate', {
    kind: 'range', units: ['deg'], read: () => angle,
    put(v) {
      angle = v;
      writeGradient();
    },
  });
  const showAngle = number(turn.box, { step: 5, min: -360, label: say('Angle'), units: ['deg'] }, turn.f.put);

  const image = line('File', 'image', { kind: 'path' });
  const showImage = imageInput(image.box, { label: say('Picture file'), hint: say('C:/pictures/background.png') }, (v) => change('background', v));
  for (const f of [color, ends, second, turn, image]) {
    f.r.classList.add('set');
    f.r.clear = () => change('background', null);
  }

  const panes = { original: [], none: [], color: [color.r, swatches], gradient: [ends.r, second.r, turn.r], picture: [image.r] };
  let tab = null;
  let choosing = false; // the picture tab is open and has no picture yet
  const looks = { original: ['undo', say('original')], none: ['none', say('none|color')], color: ['drop', say('color')], gradient: ['gradient', say('gradient')], picture: ['image', say('picture')] };
  const tabs = el('span', { className: 'tabs' }, ...Object.keys(panes).map((name) => el('button', {
    onclick() {
      tab = name;
      choosing = name === 'picture';
      if (name === 'original') change('background', null);
      else if (name === 'none') change('background', 'transparent');
      else if (name === 'gradient') writeGradient();
      else if (name === 'color' && !(readColor(resolve(values(text, selector()).background, variables(text)))?.[1] > 0)) change('background', '#2B2B2B');
      syncControls();
    },
  }, icon(looks[name][0]), looks[name][1])));
  tabs.dataset.prop = 'background';
  live.push((now, own) => {
    const v = own.background === undefined ? undefined : now.background;
    tabs.firstChild.lastChild.textContent = state ? say('as always') : say('original');
    tagVariable(color.r, color.label, own.background, 'color');
    const found = v === undefined ? 'original' : v === 'transparent' || v === 'none' ? 'none' : v.startsWith('linear-gradient') ? 'gradient' : v.startsWith('url(') ? 'picture' : 'color';
    if (found === 'picture') choosing = false;
    // Until a picture is chosen, the background is still the one from before.
    if (!choosing) tab = found;
    [...tabs.children].forEach((t, i) => (t.ariaPressed = String(Object.keys(panes)[i] === tab)));
    for (const [name, rows] of Object.entries(panes)) rows.forEach((r) => (r.hidden = name !== tab));
    if (found === 'color') showColor(readColor(v) ?? ['#2B2B2B', 1], own.background);
    const all = variables(text);
    if (found === 'gradient') {
      const written = own.background.startsWith('linear-gradient(') ? own.background : v;
      stops = pieces(written.slice('linear-gradient('.length, -1));
      angle = /^to |(deg|turn|rad)$/.test(resolve(stops[0], all)) ? stops.shift() : '180deg';
    }
    showAngle({ 'to top': '0deg', 'to right': '90deg', 'to bottom': '180deg', 'to left': '270deg' }[angle] ?? resolve(angle, all));
    tagVariable(turn.r, turn.label, angle, 'range');
    for (const [f, show] of [[ends, showFrom], [second, showTo]]) {
      const raw = f.f.read();
      show(readColor(resolve(raw, all)) ?? ['#808080', 1], raw);
      tagVariable(f.r, f.label, raw, 'color');
    }
    showImage(found === 'picture' ? v : '');
  });
  return [tabs, ...Object.values(panes).flat()];
}

/** Whether an app with several windows has one mark, as in Windows, or one for each of them (`count: windows 5`). */
function marksEditor() {
  const several = selectorFor('multiple');
  // Wherever it was written, it holds for the same apps.
  const home = () => [several, selectorFor(null)].find((sel) => 'count' in values(text, sel));
  const read = (name) => values(text, home() ?? several)[name];
  const put = (name, v) => replaceText(set(text, home() ?? several, name, v));
  const on = () => /^windows\b/.test(read('count') ?? '');
  const outline = (inside) => {
    const art = el('span', { className: 'art', ariaHidden: 'true' });
    art.innerHTML = `<svg viewBox="0 0 56 44" fill="none" stroke="currentColor" stroke-width="1.5">${inside}<rect x="19" y="10" width="18" height="18" rx="4"/></svg>`;
    return art;
  };
  const ways = [
    [false, say('One for all'), say('As in Windows, with a second background'), '<path d="M39 2.800h6a5 5 0 0 1 5 5v28a5 5 0 0 1-5 5h-6"/><rect x="9" y="2.800" width="34" height="38" rx="5"/><path d="M24 35h8" stroke-width="2.500" stroke-linecap="round"/>'],
    [true, say('One per window'), say('Centered under the icon, on a single background'), '<rect x="9" y="2.800" width="38" height="38" rx="5"/><path d="M20 35h.01M28 35h.01M36 35h.01" stroke-width="4" stroke-linecap="round"/>'],
  ].map(([each, name, hint, art]) => {
    const b = el('button', { className: 'way', onclick: () => each !== on() && put('count', each ? 'windows 5' : null) }, outline(art), el('span', {}, name, el('small', { textContent: hint })));
    live.push(() => (b.ariaPressed = String(on() === each)));
    return b;
  });
  const most = shell(say('At most'), { name: 'count', icon: 'copies', kind: 'limit' });
  const showMost = number(most.box, { label: say('At most how many'), min: 1, max: 12, whole: true }, (v) => put('count', `windows ${Math.max(1, Math.round(parseFloat(v)))}`));
  const gap = { name: 'gap', label: say('Distance'), icon: 'wide', units: ['px', 'em'], put: (v) => put('gap', v) };
  const apart = shell(gap.label, gap);
  const showApart = number(apart.box, gap, gap.put);
  most.r.clear = () => put('count', 'windows 5');
  apart.r.clear = () => put('gap', null);
  live.push(() => {
    most.r.hidden = apart.r.hidden = !on();
    showMost(read('count')?.split(/\s+/)[1] ?? '5');
    showApart(read('gap') ? resolve(read('gap'), variables(text)) : '3px');
    apart.r.classList.toggle('set', read('gap') !== undefined);
  });
  return [el('div', { className: 'ways' }, ...ways), most.r, apart.r];
}

/** The icon of Start: as Windows has it, in a single color, or a picture. It is the same on the page of the button and on its own. */
function logoEditor() {
  const sel = withState('#LaunchListButton #Icon', state);
  const written = () => values(text, sel).icon;
  const put = (v) => replaceText(set(text, sel, 'icon', v));
  const line = (label, i, more) => shell(label, { name: 'icon', icon: i, ...more });
  const paint = (v) => put(`symbol(windows, ${v})`);
  const color = line(say('Color'), 'drop', { kind: 'ink', read: () => readSymbol(written())?.[1], put: paint });
  const showColor = colorInput(color.box, '', say('Color'), paint);
  color.f.veil = showColor.veil;
  const swatches = el('span', { className: 'swatches' }, ...['#FFFFFF', ...SWATCHES].map((c) => {
    const b = el('button', { title: c, ariaLabel: say('Color {code}', { code: c }), onclick: () => paint(showColor.withAlpha(c)) });
    b.style.background = c;
    return b;
  }));
  const image = line('File', 'image', { kind: 'path' });
  const showImage = imageInput(image.box, { label: say('Picture file'), hint: say('C:/icons/app.png'), svg: true }, put);
  for (const f of [color, image]) {
    f.r.classList.add('set');
    f.r.clear = () => put(null);
  }
  const panes = { original: [], color: [color.r, swatches], picture: [image.r] };
  let choosing = false; // the picture tab is open and has no picture yet
  const tabs = el('span', { className: 'tabs' }, ...[['original', 'undo', say('original')], ['color', 'drop', say('color')], ['picture', 'image', say('picture')]].map(([name, sign, label]) => el('button', {
    onclick() {
      choosing = name === 'picture';
      if (name === 'original') put(null);
      else if (name === 'color' && !readSymbol(written())) paint('#FFFFFF');
      syncControls();
    },
  }, icon(sign), label)));
  live.push(() => {
    const now = written();
    tabs.firstChild.lastChild.textContent = state ? say('as always') : say('original');
    const symbol = readSymbol(now);
    const found = now === undefined ? 'original' : symbol ? 'color' : 'picture';
    if (found === 'picture') choosing = false;
    const tab = choosing ? 'picture' : found;
    [...tabs.children].forEach((t, i) => (t.ariaPressed = String(Object.keys(panes)[i] === tab)));
    for (const [name, rows] of Object.entries(panes)) rows.forEach((r) => (r.hidden = name !== tab));
    if (symbol) showColor(readColor(resolve(symbol[1], variables(text))) ?? ['#FFFFFF', 1], symbol[1]);
    tagVariable(color.r, color.label, symbol?.[1], 'ink');
    showImage(found === 'picture' ? now : '');
  });
  return [tabs, ...Object.values(panes).flat()];
}
/** A path to type or paste, and a button that picks a file. */
function imageInput(box, { id = '', label, hint, svg }, write) {
  const path = el('input', { id, placeholder: hint, ariaLabel: label, spellcheck: false, autocomplete: 'off' });
  path.onchange = () => write(toUrl(path.value));
  const file = el('input', { type: 'file', accept: `.png,.jpg,.jpeg,.webp,.gif,.bmp,.ico${svg ? ',.svg' : ''}`, hidden: true });
  file.onchange = async () => {
    const [f] = file.files;
    file.value = '';
    if (!f) return;
    // A page never learns where a file is, so Chisel keeps a copy beside the style.
    const name = f.name.normalize('NFD').replace(/[^\w.-]+/g, '-').replace(/^[-.]+/, '');
    const saved = await post(`/image/${name}`, f);
    if (!saved?.ok) return toast((await saved?.text()) || say('Can’t copy the picture'));
    write(toUrl(await saved.text()));
  };
  box.append(path, el('button', { className: 'choose', textContent: say('Choose'), onclick: () => file.click() }), file);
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
  const rgb = v.match(/^rgba?\(\s*(\d+)[\s,]+(\d+)[\s,]+(\d+)\s*(?:[,/]\s*([\d.]+)(%?)\s*)?\)$/i);
  if (rgb) return [`#${rgb.slice(1, 4).map((n) => hex2(Math.min(255, n))).join('')}`, rgb[4] ? Math.min(1, rgb[4] / (rgb[5] ? 100 : 1)) : 1];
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
  { id: 'color', name: say('Colors'), types: ['color'], add: { color: [say('Color'), 'drop'] } },
  { id: 'size', name: say('Measures'), types: ['size'], add: { size: [say('Measure'), 'size'] } },
  { id: 'time', name: say('Times and transitions'), types: ['time', 'curve', 'transition'], add: { time: [say('Duration'), 'clock'], curve: [say('Curve'), 'corner'], transition: [say('Transition'), 'gradient'] } },
  { id: 'text', name: say('Texts and fonts'), types: ['text'], add: { text: [say('Text'), 'text'] } },
  { id: 'custom', name: say('Custom ones'), types: ['other'], add: { other: [say('Variable'), 'braces'] }, note: say('Any CSS value: gradients, pictures, whole borders, parts of other values.') },
];
const FRESH = {
  color: [say('color'), '#3B6CF0'], size: [say('size'), '10px'], time: [say('time'), '150ms'], curve: [say('curve'), 'ease-in-out'],
  transition: [say('transition'), 'background 150ms'], text: [say('text'), 'Segoe UI'], other: [say('variable'), 'linear-gradient(#2A2A2A, #161616)'],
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

function showPage(next) {
  page = next;
  for (const id of ['look', 'vars', 'home', 'settings']) $(id).hidden = id !== page;
  for (const id of ['vars', 'home', 'settings']) $(`${id}-open`).ariaCurrent = String(id === page);
  drawStyled();
  drawVariables();
  themes?.draw();
}
function openPage(next) {
  showPage(next);
  visit();
}
const openVariables = () => openPage('vars');
$('vars-open').onclick = openVariables;
$('home-open').onclick = () => openPage('home');
$('settings-open').onclick = () => openPage('settings');

// ---- The first page

const before = JSON.parse(localStorage.before ?? '{}'); // what the effects took the place of
const parts = [(sels) => !hides(sels[0]), (sels, on) => showPart(text, sels, on)];
const effects = [(changes) => isOn(text, changes), (changes, on) => {
  const next = turn(text, changes, on, before);
  localStorage.before = JSON.stringify(before);
  return next;
}];
$('home-lines').append(...[[say('Effects'), EFFECTS, effects], [say('On the taskbar'), BAR_PARTS, parts], ['In Start', START_PARTS, parts]].map(([title, list, how]) =>
  el('div', { className: 'line' }, el('h3', { textContent: title }), el('div', { className: 'fields' }, ...ticks(list, syncHome, ...how)))));
const extra = features({ $, el, icon, post, toast, showBy, onChange: featureStep });

$('home-links').append(...['#BackgroundFill', 'TaskListButton', '#NotificationCenterButton', 'StartMenu'].map((sel) => {
  const k = KINDS_LIST.find((k) => k.sel === sel);
  return el('button', { onclick: () => choose(k) }, icon(k.icon), sel === 'StartMenu' ? say('Start menu') : k.name);
}));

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
const usesText = (n) => (n === 1 ? say('used once') : n ? say('used {n} times', { n }) : say('not used'));
function drawAccent() {
  const row = $('var-list').querySelector('[data-name=AccentColor]');
  if (!row) return;
  row.querySelector('.in').replaceChildren(swatch('AccentColor') ?? '', el('code', { textContent: accents.AccentColor ?? say('read from Windows') }),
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
    const windows = el('section', {}, el('div', { className: 'group' }, el('h3', { textContent: say('From Windows') })),
      el('ul', {}, el('li', {}, el('code', { className: 'name', textContent: 'AccentColor' }), el('div', { className: 'in' }), el('small'))),
      el('p', { textContent: say('The color chosen in the Windows settings, always ready to use. Its shades are beside it.') }));
    windows.querySelector('li').dataset.name = 'AccentColor';
    $('var-list').replaceChildren(windows, ...VAR_GROUPS.map((g) => {
      const rows = names.filter((n) => g.types.includes(grouped[n].type));
      const add = Object.entries(g.add).map(([type, [label, sign]]) => el('button', { ariaLabel: say('Add: {name}', { name: label }), onclick: () => addVariable(type) }, icon(sign), label));
      return el('section', {}, el('div', { className: 'group' }, el('h3', { textContent: g.name }), ...add),
        el('ul', {}, ...rows.map((n) => variableRow(n, resolve(all[n], all), grouped[n].type))), g.note ? el('p', { textContent: g.note }) : '');
    }));
  }
  drawAccent();
  syncVariables.forEach((f) => f(all));
}
$('var-list').addEventListener('focusout', () => setTimeout(drawVariables));

/** What a variable with a number can be, going by the properties that use it. */
function limitsOf(name, { n, unit }) {
  const users = [...text.matchAll(/([\w-]+)\s*:([^;{}]*)/g)].filter(([, , value]) => countUses(value, name)).map(([, property]) => property);
  if (users.length && users.every((p) => p === 'font-weight')) return { step: 100, min: 1, max: 1000, whole: true };
  const signed = (p) => p.startsWith('--') || /^(margin|translate|rotate|transform|letter-spacing|scale|shadow)/.test(p);
  return { min: n < 0 || !users.length || users.some(signed) ? -Infinity : 0, ...(!unit && Number.isInteger(n) && Math.abs(n) > 1 && { step: 1 }) };
}

function variableRow(name, first, type) {
  const box = el('div', { className: 'in' });
  // A variable that is itself would have no value.
  const write = (value) => !countUses(value, name) && replaceText(setVariable(text, name, value));
  let show;
  if (type === 'color') {
    const c = colorInput(box, '', name, write);
    show = (v, raw) => c(readColor(v) ?? ['#808080', 1], raw);
  } else if (type === 'size') {
    const { unit } = measure(first);
    const units = ['deg', 'turn', 'rad'].includes(unit) ? ['deg', 'turn', 'rad'] : unit ? ['px', '%', 'em', 'vw', 'vh'] : [''];
    show = number(box, { label: name, units, ...limitsOf(name, measure(first)) }, write);
  } else if (type === 'time') {
    show = number(box, { label: name, min: 0, units: ['ms', 's'] }, write);
  } else if (type === 'curve') {
    const c = curveInput(box, say('Curve of {name}', { name }), write);
    show = (v) => c(v);
  } else if (type === 'transition' && !first.includes(',')) {
    show = transitionInput(box, { label: name, min: 0 }, (v) => write(v ?? 'all 0ms'));
  } else {
    // What is written, `var()` included: here nothing is worked out for the user.
    const input = el('input', { ariaLabel: say('Value of {name}', { name }), spellcheck: false, autocomplete: 'off', oninput() {
      const v = input.value.trim();
      const whole = v && !/[{}]/.test(v) && !/;(?![^("']*[)"'])/.test(v);
      input.classList.toggle('bad', !!v && !whole);
      if (whole) write(v);
    } });
    box.classList.add('free');
    box.append(input);
    show = (v, raw) => document.activeElement !== input && ((input.value = raw), input.classList.remove('bad'));
  }
  const label = el('input', { className: 'name', value: name, ariaLabel: say('Name'), spellcheck: false, autocomplete: 'off' });
  label.onchange = () => {
    const next = `--${label.value.trim().replace(/^-+/, '').replace(/[^\p{L}\d_-]+/gu, '-')}`;
    if (next === '--' || next === name) return void (label.value = name);
    if (next in variables(text)) {
      label.value = name;
      return toast(say('{name} is already there', { name: next }));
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
  const remove = el('button', { className: 'link', textContent: say('Delete'), ariaLabel: say('Delete {name}', { name }), onclick() {
    const n = countUses(text, name);
    keepCustom(name, false);
    replaceText(removeVariable(text, name), true, true);
    toast(say(n ? '{name} deleted: its value stays where it was used' : '{name} deleted', { name }));
  } });
  syncVariables.push((all) => {
    show(resolve(all[name], all), all[name]);
    uses.textContent = (/^accentcolor/i.test(all[name]) ? `${say('from Windows')}\n` : '') + usesText(countUses(text, name));
  });
  const li = el('li', {}, label, box, uses, remove);
  li.dataset.name = name;
  return li;
}

// ---- The menu of a field

const LENGTHS = ['px', '%', 'em', 'rem', 'vw', 'vh'];
const TAKES = { color: 'color', ink: 'color', range: 'size', part: 'size', filter: 'size', text: 'text', transition: 'time', path: 'path' };
/** Can a field take this value? */
function suits(f, value) {
  const [type, wants] = [typeOf(value), TAKES[f.kind]];
  if (wants === 'path') return /^url\(/.test(value ?? '');
  if (wants === 'time') return ['time', 'curve', 'transition'].includes(type);
  if (wants === 'text') return type === 'text' || type === 'other';
  if (wants === 'color') return type === 'color' || (f.name === 'background' && !f.read && /^(linear-gradient|url)\(/.test(value ?? ''));
  if (type !== 'size') return false;
  const [{ unit }, units] = [measure(value), f.units ?? ['']];
  return units.includes(unit) || (units.includes('px') && units.includes('%') && LENGTHS.includes(unit));
}
const usedIn = (raw) => raw?.match(/var\(\s*(--[^\s,)]+)/)?.[1];

/** One step for Ctrl+Z, whatever it takes. */
function once(act) {
  lastEdit = 0;
  act();
  lastEdit = 0;
}

/** A name that says what the variable is for: `--sfocatura`, `--margine-sopra`. */
function nameFor(f) {
  const group = { margin: say('margin'), padding: 'padding', gap: say('spacing'), translate: say('position'), background: say('background') }[f.name];
  const base = `--${group ? `${group}-` : ''}${f.label}`.toLowerCase().normalize('NFD').replace(/[^\w-]+/g, '');
  const all = variables(text);
  for (let n = 1; ; n++) {
    const name = n === 1 ? base : `${base}-${n}`;
    if (!(name in all)) return name;
  }
}

const menuItem = (sign, name, act, detail) => el('button', { role: 'menuitem', onclick: act }, typeof sign === 'string' ? icon(sign) : sign, el('span', { textContent: name }), detail ? el('small', { textContent: detail }) : null);

/** What a field's name opens: variables to use in its place, making one, finding and removing the value. */
function openMenu(f, field, label) {
  const [menu, sub] = [$('var-menu'), $('var-sub')];
  const all = variables(text);
  const raw = rawOf(f, values(text, selector()));
  const used = usedIn(raw);
  const pick = (act) => () => {
    menu.hidePopover();
    act();
    label.focus();
  };
  const takes = TAKES[f.kind];

  const choices = [];
  const more = (sign, name, detail, fill) => {
    const b = menuItem(sign, name, () => b.open(true), detail);
    b.append(icon('next'));
    b.ariaHasPopup = 'menu';
    b.ariaExpanded = 'false';
    b.open = (focus) => {
      openSub(b, fill);
      if (focus) (sub.querySelector('[aria-checked=true]') ?? sub.querySelector('button, input'))?.focus();
    };
    choices.push(b);
  };
  if (takes) {
    const now = f.kind === 'color' || f.kind === 'ink' ? raw?.match(/^var\(\s*(--[^\s,)]+)/)?.[1] : used;
    more('braces', say('Variables'), now, () => variableList({
      f, now, all,
      raw,
      use: (value) => pick(() => once(() => (f.kind === 'transition' && value.startsWith('var(') ? f.put(value) : putIn(f, value)))),
    }));
  }
  if (f.veil) {
    const now = usedIn(f.veil.now());
    more('contrast', say('Opacity from a variable'), now, () => variableList({ f: { kind: 'range', units: ['%', ''] }, now, all, use: (value) => pick(() => once(() => f.veil.put(value))) }));
  }

  const own = [];
  const time = f.kind === 'transition' ? raw?.match(/(?<![\w.(-])[\d.]+m?s\b/)?.[0] : null;
  if (used) {
    own.push(menuItem('edit', say('Edit the variable'), pick(() => editVariable(used)), used));
    own.push(menuItem('unlink', say('Detach from the variable'), pick(() => once(() => (f.kind === 'transition' ? change(f.name, resolve(raw, all)) : putIn(f, resolve(raw, all)))))));
  } else if (takes && raw && (f.kind !== 'transition' || time)) {
    own.push(menuItem('plus', say('Make a variable'), pick(() => once(() => {
      const name = nameFor(f);
      replaceText(setVariable(text, name, time ?? raw));
      if (time) change(f.name, raw.replace(time, `var(${name})`));
      else putIn(f, `var(${name})`);
      toast(say('{name} made', { name }));
    })), time ?? raw));
  }
  const rest = [];
  if (locate(text, selector())) rest.push(menuItem('code', say('Find in the CSS'), pick(() => findInCode(f.name))));
  if (field.classList.contains('set')) rest.push(menuItem('trash', say('Remove the value'), pick(() => field.clear())));
  const groups = [choices, own, rest].filter((g) => g.length);
  $('var-items').replaceChildren(el('p', { className: 'title', textContent: f.label.toLowerCase() }), ...groups.map((g) => el('div', { role: 'group' }, ...g)));
  if (!groups.length) $('var-items').append(el('p', { textContent: say('Type a value beside it') }));
  closeSub();
  menu.showPopover();
  const at = label.getBoundingClientRect();
  menu.style.left = `${Math.max(8, Math.min(at.left - 6, innerWidth - menu.offsetWidth - 8))}px`;
  menu.style.top = `${Math.max(8, Math.min(at.bottom + 4, innerHeight - menu.offsetHeight - 8))}px`;
  $('var-items').querySelector('button')?.focus();
}

/** The variables a field can take, with their values. */
function variableList({ f, now, all, raw, use }) {
  const row = (sign, name, value, chosen, act) => {
    const b = menuItem(sign, name, act, value);
    b.role = 'menuitemradio';
    b.ariaChecked = String(chosen);
    b.append(chosen ? icon('check') : el('i'));
    return b;
  };
  const out = [];
  if (TAKES[f.kind] === 'color') {
    const names = ['AccentColor', ...Object.keys(accents).filter((n) => n !== 'AccentColor')];
    const chosen = names.find((n) => n.toLowerCase() === raw?.toLowerCase());
    const shades = names.slice(1).map((n) => {
      const b = el('button', { role: 'menuitemradio', title: n, ariaLabel: n, ariaChecked: String(n === chosen), onclick: use(n) }, swatch(n) ?? icon('drop'));
      return b;
    });
    out.push(el('div', { role: 'group' }, el('p', { className: 'title', textContent: say('From Windows') }),
      row(swatch('AccentColor') ?? icon('drop'), 'AccentColor', accents.AccentColor, chosen === 'AccentColor', use('AccentColor')),
      shades.length ? el('div', { className: 'shades' }, ...shades) : null));
  }
  const fits = Object.keys(all).filter((n) => suits(f, resolve(all[n], all)));
  const signs = { size: 'size', time: 'clock', curve: 'corner', transition: 'gradient', text: 'text' };
  const rows = fits.map((n) => {
    const value = resolve(all[n], all);
    return row(swatch(all[n]) ?? icon(signs[typeOf(value)] ?? 'braces'), n, value, n === now, use(`var(${n})`));
  });
  const list = el('div', { role: 'group' }, el('p', { className: 'title', textContent: say('Your variables') }));
  if (rows.length > 8) {
    const none = el('p', { textContent: say('None with this name'), hidden: true });
    list.append(el('input', { type: 'search', placeholder: say('Search'), ariaLabel: say('Search for a variable'), oninput(e) {
      const typed = e.target.value.trim().toLowerCase();
      rows.forEach((b, i) => (b.hidden = !fits[i].toLowerCase().includes(typed)));
      none.hidden = rows.some((b) => !b.hidden);
    } }), none);
  }
  list.append(...rows);
  if (!rows.length) list.append(el('p', { textContent: say('None fits this field') }));
  out.push(list, el('div', { role: 'group' }, menuItem('braces', say('Global variables'), () => {
    $('var-menu').hidePopover();
    openVariables();
  })));
  return out;
}

function editVariable(name) {
  openVariables();
  const row = $('var-list').querySelector(`[data-name="${CSS.escape(name)}"]`);
  row?.scrollIntoView({ block: 'center' });
  // After the menu has given the focus back.
  setTimeout(() => row?.querySelector('.in input:not([type=color])')?.focus());
}

/** To the right of an item, to its left when there is no room, or under it on a small screen. */
function beside(menu, item) {
  const [at, box] = [item.getBoundingClientRect(), $('var-menu').getBoundingClientRect()];
  const [w, h] = [menu.offsetWidth, menu.offsetHeight];
  const right = box.right + 4 + w <= innerWidth - 8;
  const left = box.left - 4 - w >= 8;
  const x = right ? box.right + 4 : left ? box.left - 4 - w : innerWidth - w - 8;
  const y = right || left ? at.top - 6 : at.bottom + 2;
  menu.style.left = `${Math.max(8, x)}px`;
  menu.style.top = `${Math.max(8, Math.min(y, innerHeight - h - 8))}px`;
}
// The second menu is ours to open and close (`popover=manual`): left to the browser it closed at the press of its own item,
// and whether it was open was known only later. Which item it belongs to is told by `opener` alone.
let aim; // the item the pointer rests on, until it is sure
function openSub(item, fill) {
  clearTimeout(aim);
  const sub = $('var-sub');
  if (sub.opener === item) return;
  closeSub();
  sub.replaceChildren(...fill());
  sub.opener = item;
  item.ariaExpanded = 'true';
  sub.showPopover();
  sub.scrollTop = 0;
  beside(sub, item);
}
function closeSub() {
  clearTimeout(aim);
  const sub = $('var-sub');
  if (sub.opener) sub.opener.ariaExpanded = 'false';
  sub.opener = null;
  if (sub.matches(':popover-open')) sub.hidePopover();
}
// On its way to the second menu the pointer crosses other items: only one it stops at counts.
$('var-items').onpointermove = (e) => {
  if (e.pointerType !== 'mouse') return;
  const item = e.target.closest('button');
  clearTimeout(aim);
  if (!item || item === $('var-sub').opener) return;
  aim = setTimeout(() => (item.open ? item.open(false) : closeSub()), $('var-sub').opener ? 160 : 60);
};
$('var-items').onpointerleave = $('var-sub').onpointerenter = () => clearTimeout(aim);
$('var-menu').addEventListener('beforetoggle', (e) => e.target === $('var-menu') && e.newState === 'closed' && closeSub());
$('var-menu').onkeydown = (e) => {
  const inSub = $('var-sub').contains(e.target);
  const [step, typing] = [{ ArrowDown: 1, ArrowUp: -1 }[e.key], e.target.matches('input')];
  if (step) {
    e.preventDefault();
    const items = [...$(inSub ? 'var-sub' : 'var-items').querySelectorAll('button, input')].filter((b) => !b.hidden);
    items[(items.indexOf(document.activeElement) + step + items.length) % items.length]?.focus();
  } else if (e.key === 'ArrowRight' && !inSub && e.target.open) {
    e.preventDefault();
    e.target.open(true);
  } else if (inSub && (e.key === 'Escape' || (e.key === 'ArrowLeft' && !typing))) {
    // One step back, and not out of both.
    e.preventDefault();
    const { opener } = $('var-sub');
    closeSub();
    opener.focus();
  }
};

/** Shows beside a field's name the variable it takes its value from. */
function tagVariable(row, label, raw, kind) {
  const name = usedIn(raw);
  label.querySelector('small')?.remove();
  const windows = TAKES[kind] === 'color' && /^accentcolor/i.test(raw ?? '');
  if (name || windows) label.append(el('small', { textContent: name ?? say('from Windows') }));
  row.classList.toggle('uses', !!name || windows);
}

// Above the code: a strip to click.

function drawChips(all) {
  const names = Object.keys(all);
  const make = el('button', { title: say('Select a value in the CSS and press here to make it a variable'), onclick: extract, textContent: `+ ${say('Variable')}` });
  $('chips').replaceChildren(el('button', { title: say('Insert AccentColor, the color of Windows'), onclick: () => code.insert('AccentColor') }, swatch('AccentColor') ?? '', 'AccentColor'), ...names.map((n) => el('button', { title: say('Insert var({name}), now {value}', { name: n, value: all[n] }), onclick: () => code.insert(`var(${n})`) }, swatch(all[n]) ?? '', n)), make);
}
// Clicking must not take the caret away from the code.
$('chips').onpointerdown = (e) => e.preventDefault();

function extract() {
  const { from, to } = code.selection();
  const value = text.slice(from, to).replace(/;$/, '').trim();
  if (!value) return openVariables();
  if (/[{}:;]/.test(value)) return toast(say('Select one value only, such as #3B6CF0'));
  const at = text.indexOf(value, from);
  const name = freeName(typeOf(value));
  replaceText(setVariable(`${text.slice(0, at)}var(${name})${text.slice(at + value.length)}`, name, value), true, true);
  toast(say('{name} made', { name }));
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

const options = settings({ $, el, post, toast, useBox, onQuit() {
  gone = true;
  events.close();
  status({ ok: false, message: say('Chisel is closed') });
} });

// ---- The window of Chisel. It has no title bar: the header of the page is one, with the buttons of the window.

if (new URLSearchParams(location.search).has('window')) document.body.classList.add('window');
for (const b of $('window').children) b.onclick = () => post(`/window/do/${b.dataset.do}`);
function drawWindow(maximized) {
  const b = $('window').children[1];
  b.replaceChildren(icon(maximized ? 'restore' : 'maximize'));
  b.title = b.ariaLabel = maximized ? say('Restore') : say('Maximize');
}
