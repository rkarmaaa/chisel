import { appName, CATALOG, matches, short } from './catalog.js';
import { icon } from './icons.js';
import { lineOf, normalize, rules, set, values } from './sheet.js';
import { exportTheme, localFiles, readTheme, THEMES } from './themes.js';

const $ = (id) => document.getElementById(id);
const el = (tag, props = {}, ...kids) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...kids.filter((k) => k != null));
  return e;
};
document.querySelectorAll('[data-icon]').forEach((b) => b.prepend(icon(b.dataset.icon)));

const COLORS = { Barra: '#3b6cf0', App: '#d9702a', 'Area di notifica': '#16906a', Altro: '#7a5ae0' };

let text = '';
let connected = false;
let nodes = []; // { h, ty, id, title, r, path }
let kind = null; // what is being styled
let app = null; // set while styling a single app
let props = [];
let applied = { rules: [], errors: [] };

// ---- Talking to Chisel ---------------------------------------------------------------------

const post = (path, body = '') => fetch(path, { method: 'POST', headers: { 'X-Chisel': '1' }, body }).catch(() => null);
const send = (message) => post('/send', JSON.stringify(message));

// Dragging a slider makes many versions of the style: only the latest is worth sending.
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
  changed: refresh,
  applied(m) {
    applied = m;
    drawProblems();
    drawHead();
  },
  error: (m) => toast(m.message),
  tree(m) {
    nodes = [];
    const walk = (n, path) => {
      const here = [...path, n];
      nodes.push({ ...n, path: here });
      n.c?.forEach((c) => walk(c, here));
    };
    m.roots.forEach((r) => walk(r, []));
    drawKinds();
    if (!kind) choose(CATALOG[0][1][0]);
    else drawHead();
  },
  props(m) {
    if (m.h !== example()?.h) return;
    props = m.props;
    syncControls();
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
  if (m.ok) refresh();
}

let refreshTimer;
function refresh() {
  clearTimeout(refreshTimer);
  refreshTimer = setTimeout(() => send({ t: 'tree' }), 300);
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
$('compare').onkeydown = (e) => (e.key === ' ' || e.key === 'Enter') && !e.repeat && compare(true);
$('compare').onkeyup = $('compare').onblur = () => $('compare').ariaPressed === 'true' && compare(false);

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
$('css').oninput = () => replaceText($('css').value);
$('css').onscroll = () => ($('paint').style.translate = `${-$('css').scrollLeft}px ${-$('css').scrollTop}px`);
$('code-toggle').onclick = () => {
  const hidden = document.body.classList.toggle('no-code');
  $('code-toggle').ariaPressed = String(!hidden);
};

function goToLine(line) {
  const lines = text.split('\n');
  const start = lines.slice(0, line - 1).join('\n').length + (line > 1 ? 1 : 0);
  $('css').focus();
  $('css').setSelectionRange(start, start + (lines[line - 1]?.length ?? 0));
  $('css').scrollTop = (line - 4) * 21;
}

function drawProblems() {
  $('problems').replaceChildren(
    ...applied.errors.map((e) => el('li', {}, el('button', { textContent: `Riga ${e.line}: ${e.message}`, onclick: () => goToLine(e.line) }))),
  );
}

// ---- Kinds of elements ---------------------------------------------------------------------

const find = (selector) => nodes.filter((n) => matches(selector, n.path));
const visible = (list) => list.filter((n) => n.r?.[2] > 0);
const highlight = (list) => send({ t: 'highlight', hs: visible(list).map((n) => n.h) });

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
      const box = el('div', {}, ...there.map(([k, n]) => kindButton({ ...k, group }, n)));
      box.style.setProperty('--c', COLORS[group]);
      return [el('h3', { textContent: group }), box];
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
    const sel = n.id ? `#${n.id}` : short(n.ty);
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
  name: sel, icon: 'app', sel, group: 'Altro',
  show: ty === 'TextBlock' ? ['text', 'move', 'look'] : ty === 'Image' ? ['image', 'icon', 'move', 'look'] : ['fill', 'glass', 'border', 'text', 'space', 'size', 'move', 'look'],
});

const known = () => CATALOG.flatMap(([group, list]) => list.map((k) => ({ ...k, group })));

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
  for (const b of $('kinds').querySelectorAll('.kind')) b.style.outline = b.dataset.sel === sel ? '2px solid var(--orange)' : '';
}

function drawStyled() {
  const styled = rules(text).filter((r) => r.decls.length).map((r) => r.selector);
  for (const b of document.querySelectorAll('.kind')) {
    b.classList.toggle('styled', styled.some((s) => s === b.dataset.sel || (b.dataset.sel.startsWith('TaskListButton') && s.replace(/\[.*?\]/, '') === b.dataset.sel)));
    b.ariaCurrent = String(b.dataset.sel === kind?.sel);
  }
}

function picking(on) {
  $('pick').ariaPressed = String(on);
  $('pick').lastChild.textContent = on ? 'Clicca un punto della barra' : 'Seleziona sulla barra';
  if (!on) markKind(null);
}
$('pick').onclick = () => {
  const on = $('pick').ariaPressed !== 'true';
  picking(on);
  send({ t: 'pick', on });
};

// ---- What is being styled ------------------------------------------------------------------

const selector = () => (app ? kind.sel.replace('TaskListButton', `TaskListButton[title^="${app}"]`) : kind.sel);
const example = () => visible(find(kind?.sel ?? ''))[0] ?? find(kind?.sel ?? '')[0];

function choose(k, only = null) {
  kind = k;
  app = only;
  props = [];
  $('look').scrollTop = 0;
  $('look').style.setProperty('--c', COLORS[k.group]);
  $('badge').replaceChildren(icon(k.icon));
  drawHead();
  drawControls();
  drawStyled();
  drawProps();
  const e = example();
  if (e) send({ t: 'props', h: e.h });
}

function drawHead() {
  if (!kind) return;
  $('name').textContent = kind.name;
  const n = visible(find(kind.sel)).length;
  $('count').textContent = n === 1 ? '1 elemento' : `${n} elementi, stesso stile per tutti`;
  $('only').hidden = !app;
  $('only').firstChild.textContent = `Stai modificando solo ${app}`;
  if (document.activeElement !== $('selector')) $('selector').value = selector();
  $('single').hidden = !kind.single;
  if (kind.single) {
    const names = [...new Set(find('TaskListButton').map((b) => b.title && appName(b.title)).filter(Boolean))];
    $('apps').replaceChildren(...names.map((name) => el('button', { textContent: name, ariaPressed: String(name === app), onclick: () => choose(kind, name) })));
  }
  $('reset').disabled = !Object.keys(values(text, selector())).length;
}
$('all').onclick = () => choose(kind);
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
  fill: ['Sfondo', 'drop', [{ kind: 'fill', label: '' }]],
  glass: ['Effetti', 'glass', [
    { name: 'backdrop-filter', label: 'Sfocatura', kind: 'filter', fn: 'blur', unit: 'px', max: 80, rest: 0 },
    { name: 'backdrop-filter', label: 'Saturazione', kind: 'filter', fn: 'saturate', unit: '%', max: 200, rest: 100 },
    { name: 'grain', label: 'Grana', kind: 'range', max: 0.5, step: 0.01, rest: 0 },
  ]],
  border: ['Bordo', 'border', [
    { name: 'border-radius', label: 'Angoli', kind: 'range', max: 30, unit: 'px' },
    { name: 'border-width', label: 'Spessore', kind: 'range', max: 6, step: 0.5, unit: 'px' },
    { name: 'border-color', label: 'Colore', kind: 'color' },
  ]],
  text: ['Testo', 'text', [
    { name: 'color', label: 'Colore', kind: 'color', from: ['Foreground'] },
    { name: 'font-family', label: 'Font', kind: 'text', list: 'fonts', hint: 'Segoe UI Variable' },
    { name: 'font-size', label: 'Dimensione', kind: 'range', min: 6, max: 30, unit: 'px', rest: 12, from: ['FontSize'] },
    { name: 'font-weight', label: 'Peso', kind: 'range', min: 100, max: 900, step: 100, rest: 400 },
  ]],
  image: ['Immagine', 'image', [{ name: 'icon', label: 'File', kind: 'path', hint: 'C:/icone/app.png' }]],
  icon: ['Dimensione', 'size', [{ name: 'width', label: 'Lato', kind: 'range', min: 8, max: 44, unit: 'px', rest: 24, from: ['Width'] }]],
  size: ['Misure', 'size', [
    { name: 'width', label: 'Larghezza', kind: 'range', max: 60, unit: 'px', from: ['Width'] },
    { name: 'height', label: 'Altezza', kind: 'range', max: 48, unit: 'px', from: ['Height'] },
  ]],
  space: ['Spaziatura', 'move', [
    { name: 'margin', label: 'Tra gli elementi', kind: 'side', at: 1, max: 20 },
    { name: 'margin', label: 'Sopra e sotto', kind: 'side', at: 0, max: 16 },
  ]],
  move: ['Trasformazione', 'size', [
    { name: 'scale', label: 'Scala', kind: 'range', min: 0.3, max: 1.8, step: 0.01, rest: 1 },
    { name: 'rotate', label: 'Rotazione', kind: 'range', min: -180, max: 180, unit: 'deg', rest: 0 },
    { name: 'translate', label: 'Verticale', kind: 'side', at: 1, min: -14, max: 14 },
  ]],
  look: ['Visibilità', 'eye', [
    { name: 'opacity', label: 'Opacità', kind: 'range', max: 1, step: 0.01, rest: 1 },
    { name: 'display', label: 'Nascondi', kind: 'check', value: 'none' },
  ]],
};

const change = (name, value) => replaceText(set(text, selector(), name, value));
const current = (names = []) => props.find((p) => names.includes(p.name))?.value;
let live = [];

function drawControls() {
  live = [];
  $('controls').replaceChildren(
    ...kind.show.map((g) => {
      const [title, i, fields] = GROUPS[g];
      return el('fieldset', {}, el('legend', {}, icon(i), title), ...fields.flatMap((f) => (f.kind === 'fill' ? fillEditor() : [row(f)])));
    }),
  );
  syncControls();
}

function row(f) {
  const id = `f-${f.label}-${f.name}`;
  const box = el('div', { className: 'in' });
  const r = el('div', { className: 'row' }, el('label', { textContent: f.label, htmlFor: id }), box);
  const { sync, clear } = KINDS[f.kind](f, box, id);
  r.append(el('button', { className: 'clear', title: 'Togli', ariaLabel: `Togli ${f.label}`, onclick: () => (clear ? clear() : change(f.name, null)) }, icon('close')));
  live.push((now) => r.classList.toggle('set', sync(now[f.name])));
  return r;
}

function syncControls() {
  if (!kind) return;
  const now = values(text, selector());
  live.forEach((f) => f(now));
  drawHead();
}

/** A slider with a number beside it, for reaching exact values. */
function slider(box, { id = '', label = '', min = 0, max, step = 1, unit = '' }, write) {
  const range = el('input', { type: 'range', id, min, max, step, ariaLabel: label });
  const n = el('input', { className: 'n', inputMode: 'decimal', ariaLabel: `${label}, valore` });
  const fill = () => range.style.setProperty('--p', `${((range.value - min) / (max - min)) * 100}%`);
  range.oninput = () => {
    n.value = range.value;
    fill();
    write(+range.value);
  };
  n.onchange = () => {
    const v = parseFloat(n.value.replace(',', '.'));
    if (Number.isFinite(v)) write(v);
  };
  box.append(range, n, el('span', { className: 'unit', textContent: unit === 'deg' ? '°' : unit }));
  return (v) => {
    range.value = v;
    if (document.activeElement !== n) n.value = v;
    fill();
  };
}

const KINDS = {
  range(f, box, id) {
    const show = slider(box, { ...f, id }, (v) => change(f.name, v + (f.unit ?? '')));
    return {
      sync(v) {
        const n = parseFloat(v ?? current(f.from));
        show(Number.isFinite(n) ? n : (f.rest ?? f.min ?? 0));
        return v !== undefined;
      },
    };
  },
  // One side of a two-value property: `margin: 0px 4px`, `translate: 0px -2px`.
  side(f, box, id) {
    const parts = (v) => {
      const n = (v ?? '').split(/\s+/).filter(Boolean).map((p) => parseFloat(p) || 0);
      return [n[0] ?? 0, n[1] ?? (f.name === 'margin' ? (n[0] ?? 0) : 0)];
    };
    const write = (v) => {
      const p = parts(values(text, selector())[f.name]);
      p[f.at] = v;
      change(f.name, p.some(Boolean) ? `${p[0]}px ${p[1]}px` : null);
    };
    const show = slider(box, { ...f, id, unit: 'px' }, write);
    return {
      clear: () => write(0),
      sync(v) {
        const n = parts(v)[f.at];
        show(n);
        return n !== 0;
      },
    };
  },
  text(f, box, id) {
    const input = el('input', { id, placeholder: f.hint ?? '', spellcheck: false, autocomplete: 'off' });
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
    const input = el('input', { id, placeholder: f.hint, spellcheck: false, autocomplete: 'off' });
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
    const input = el('input', { type: 'checkbox', id });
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
  // backdrop-filter holds two values, so each slider rewrites only its own part.
  filter(f, box, id) {
    const part = new RegExp(`${f.fn}\\([^)]*\\)`);
    const write = (value) => {
      const old = values(text, selector())[f.name] ?? '';
      const rest = old.replace(part, '').replace(/^none$/, '').trim();
      change(f.name, [rest, value].filter(Boolean).join(' ') || null);
    };
    const show = slider(box, { ...f, id }, (v) => write(`${f.fn}(${v}${f.unit})`));
    return {
      clear: () => write(null),
      sync(v) {
        const m = v?.match(part)?.[0];
        let n = m ? parseFloat(m.slice(f.fn.length + 1)) : f.rest;
        if (m && f.unit === '%' && !m.includes('%')) n *= 100;
        show(n);
        return !!m;
      },
    };
  },
};

function colorInput(box, id, label, write) {
  const pick = el('input', { type: 'color', id, ariaLabel: label });
  box.append(pick);
  let alpha = 100;
  const out = () => write(pick.value + (alpha >= 100 ? '' : hex2(alpha * 2.55)));
  const show = slider(box, { max: 100, label: `Opacità ${label}`, unit: '%' }, (v) => {
    alpha = v;
    out();
  });
  pick.oninput = () => {
    if (!alpha) alpha = 100; // A new color nobody can see would look broken.
    out();
  };
  return ([c, a]) => {
    pick.value = c;
    alpha = Math.round(a * 100);
    show(alpha);
  };
}

const SWATCHES = ['#0f1218', '#262b38', '#f4f1ea', '#3b6cf0', '#7a5ae0', '#d6457f', '#e5533d', '#f0a13a', '#1fa97a', '#17a3b8'];

/** Color, gradient or picture: three ways to fill the same property. */
function fillEditor() {
  const line = (label) => el('div', { className: 'row' }, el('label', { textContent: label }), el('div', { className: 'in' }));
  const color = line('Colore');
  const swatches = el('div', { className: 'swatches' }, ...SWATCHES.map((c) => {
    const b = el('button', { title: c, ariaLabel: `Colore ${c}`, onclick: () => change('background', c) });
    b.style.background = c;
    return b;
  }));
  const showColor = colorInput(color.lastChild, '', 'Colore', (v) => change('background', v));

  const ends = line('Colori');
  const a = el('input', { type: 'color', value: '#7a5ae0', ariaLabel: 'Primo colore' });
  const b = el('input', { type: 'color', value: '#17a3b8', ariaLabel: 'Secondo colore' });
  ends.lastChild.append(a, b);
  const turn = line('Direzione');
  let angle = 90;
  const writeGradient = () => change('background', `linear-gradient(${angle}deg, ${a.value}, ${b.value})`);
  const showAngle = slider(turn.lastChild, { max: 360, step: 5, label: 'Direzione', unit: 'deg' }, (v) => {
    angle = v;
    writeGradient();
  });
  a.oninput = b.oninput = writeGradient;

  const image = line('File');
  const path = el('input', { placeholder: 'C:/immagini/sfondo.png', spellcheck: false, ariaLabel: 'File immagine' });
  path.onchange = () => change('background', toUrl(path.value));
  image.lastChild.append(path);

  const panes = { Originale: [], Colore: [color, swatches], Sfumatura: [ends, turn], Immagine: [image] };
  let tab = null;
  const tabs = el('div', { className: 'tabs' }, ...Object.keys(panes).map((name) => el('button', {
    textContent: name,
    onclick() {
      tab = name;
      if (name === 'Originale') change('background', null);
      else if (name === 'Sfumatura') writeGradient();
      else if (name === 'Colore' && !readColor(values(text, selector()).background)) change('background', '#262b38');
      syncControls();
    },
  })));
  live.push((now) => {
    const v = now.background;
    const found = v === undefined ? 'Originale' : v.startsWith('linear-gradient') ? 'Sfumatura' : v.startsWith('url(') ? 'Immagine' : 'Colore';
    // The picture tab stays open while its path is still empty.
    if (tab !== 'Immagine' || found !== 'Originale') tab = found;
    for (const t of tabs.children) t.ariaPressed = String(t.textContent === tab);
    for (const [name, rows] of Object.entries(panes)) rows.forEach((r) => (r.hidden = name !== tab));
    if (found === 'Colore') showColor(readColor(v) ?? ['#262b38', 1]);
    const m = v?.match(/^linear-gradient\((\d+)deg, (#[\da-f]{6})[^,]*, (?:.*, )?(#[\da-f]{6})[^,]*\)$/i);
    if (m) [angle, a.value, b.value] = [+m[1], m[2], m[3]];
    showAngle(angle);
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
    return el('button', { onclick: () => useTheme(t.name, t.css) }, el('span', { className: 'mini' }, bar), t.name);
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
