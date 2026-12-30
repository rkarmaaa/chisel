import { lineOf, normalize, set, values } from './sheet.js';

const $ = (id) => document.getElementById(id);
const el = (tag, props = {}, ...kids) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...kids);
  return e;
};
const short = (type) => type.split('.').at(-1);

let text = '';
let roots = [];
const nodes = new Map(); // handle → { node, parent, level }
const folded = new Map(); // handle → what the person chose
let selected = null;
let props = [];
let applied = { rules: [], errors: [] };
let connected = false;

// ---- Talking to Chisel ---------------------------------------------------------------------

const post = (path, body) => fetch(path, { method: 'POST', headers: { 'X-Chisel': '1' }, body }).catch(() => {});
const send = (message) => post('/send', JSON.stringify(message));

// Dragging a slider makes many versions of the style: only the latest is worth sending.
let sending = false;
let waiting = false;
async function pushCss() {
  if (sending) return void (waiting = true);
  sending = true;
  do {
    waiting = false;
    await ($('enabled').checked ? post('/css', text) : send({ t: 'css', text: '' }));
  } while (waiting);
  sending = false;
}

const events = new EventSource('/events');
events.onerror = () => status({ ok: false, message: 'Chisel non risponde. È ancora aperto?' });
events.onmessage = (e) => {
  const m = JSON.parse(e.data);
  on[m.t]?.(m);
};

const on = {
  start(m) {
    $('file').textContent = m.file;
    $('file').title = m.file;
    if (text !== m.text) replaceText(m.text, false);
  },
  status,
  file: (m) => replaceText(m.text, false),
  changed: () => refresh(),
  applied(m) {
    applied = m;
    drawProblems();
    drawCount();
    refresh();
  },
  error: (m) => status({ ok: connected, message: m.message }),
  tree(m) {
    roots = m.roots;
    nodes.clear();
    const index = (node, parent, level) => {
      nodes.set(node.h, { node, parent, level });
      node.c?.forEach((c) => index(c, node.h, level + 1));
    };
    roots.forEach((r) => index(r, null, 0));
    drawTree();
    if (selected && !nodes.has(selected)) select(null);
  },
  props(m) {
    if (m.h !== selected) return;
    props = m.props;
    drawControls();
    drawProps();
  },
  hover: (m) => mark(m.h),
  picked(m) {
    picking(false);
    select(m.h, true);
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
  refreshTimer = setTimeout(() => send({ t: 'tree' }), 250);
}

// ---- Text and history ----------------------------------------------------------------------

const past = [];
const future = [];
let lastEdit = 0;

function replaceText(next, remember = true) {
  if (next === text) return;
  if (remember) {
    // One drag or one burst of typing is one step.
    if (Date.now() - lastEdit > 600) past.push(text);
    lastEdit = Date.now();
    future.length = 0;
  }
  text = next;
  if ($('css').value !== text) $('css').value = text;
  $('undo').disabled = !past.length;
  $('redo').disabled = !future.length;
  if (remember) pushCss();
  syncControls();
}

function travel(from, to) {
  if (!from.length) return;
  to.push(text);
  lastEdit = 0;
  replaceText(from.pop(), false);
  pushCss();
}

$('undo').onclick = () => travel(past, future);
$('redo').onclick = () => travel(future, past);
$('css').oninput = () => replaceText($('css').value);
$('enabled').onchange = pushCss;
$('css').onkeydown = (e) => {
  if (e.key !== 'Tab' || e.shiftKey) return;
  e.preventDefault();
  $('css').setRangeText('  ', $('css').selectionStart, $('css').selectionEnd, 'end');
  replaceText($('css').value);
};

addEventListener('keydown', (e) => {
  const key = e.key.toLowerCase();
  if (e.ctrlKey && (key === 'z' || key === 'y')) {
    e.preventDefault();
    key === 'y' || e.shiftKey ? travel(future, past) : travel(past, future);
  } else if (e.ctrlKey && e.shiftKey && key === 'c') {
    e.preventDefault();
    $('pick').click();
  } else if (key === 'escape' && $('pick').ariaPressed === 'true') {
    $('pick').click();
  }
});

function goToLine(line) {
  const lines = text.split('\n');
  const start = lines.slice(0, line - 1).join('\n').length + (line > 1 ? 1 : 0);
  $('css').focus();
  $('css').setSelectionRange(start, start + (lines[line - 1]?.length ?? 0));
  $('css').scrollTop = (line - 4) * 20;
}

function drawProblems() {
  $('problems').replaceChildren(
    ...applied.errors.map((e) => el('li', {}, el('button', { textContent: `Riga ${e.line}: ${e.message}`, onclick: () => goToLine(e.line) }))),
  );
}

// ---- Picking -------------------------------------------------------------------------------

function picking(on) {
  $('pick').ariaPressed = String(on);
  $('pick').querySelector('span').textContent = on ? 'Clicca sulla barra' : 'Seleziona elemento';
  if (!on) mark(null);
}

$('pick').onclick = () => {
  const on = $('pick').ariaPressed !== 'true';
  picking(on);
  send({ t: 'pick', on });
};

// ---- Tree ----------------------------------------------------------------------------------

// Apps and tray icons start folded: their insides are long and all alike.
const isFolded = (n) => folded.get(n.h) ?? !!n.title;
let rows = [];

function drawTree() {
  const words = $('filter').value.trim().toLowerCase();
  const hits = (n) => `${n.ty} #${n.id ?? ''} ${n.title ?? ''}`.toLowerCase().includes(words);
  const list = [];
  const walk = (n, level) => {
    const at = list.length;
    const open = !!words || !isFolded(n);
    list.push(null);
    if (open) n.c?.forEach((c) => walk(c, level + 1));
    if (words && list.length === at + 1 && !hits(n)) list.pop();
    else list[at] = [n, level, open];
  };
  roots.forEach((r) => walk(r, 0));
  rows = list.map(([n]) => n.h);
  $('tree').replaceChildren(
    ...list.map(([n, level, open]) => {
      const row = el('div', { id: `n${n.h}`, className: n.r ? '' : 'gone' }, el('span', { className: 'fold' }), el('span', { textContent: short(n.ty) }));
      row.role = 'treeitem';
      row.ariaLevel = level + 1;
      row.ariaSelected = String(n.h === selected);
      row.style.setProperty('--level', level);
      row.dataset.h = n.h;
      if (n.c?.length) row.ariaExpanded = String(open);
      if (n.id && n.id !== short(n.ty)) row.append(el('span', { className: 'id', textContent: `#${n.id}` }));
      if (n.title) row.append(el('span', { className: 'title', textContent: n.title, title: n.title }));
      if (n.styled) row.append(el('span', { className: 'dot', title: 'Ha uno stile' }));
      return row;
    }),
  );
  if (selected) $('tree').setAttribute('aria-activedescendant', `n${selected}`);
}

function fold(h, value) {
  folded.set(h, value);
  drawTree();
}

function reveal(h) {
  for (let p = nodes.get(h)?.parent; p; p = nodes.get(p)?.parent) folded.set(p, false);
}

let marked;
function mark(h) {
  if (marked) marked.style.background = '';
  if (h) {
    // While picking, follow the closest row that is on screen.
    let at = h;
    while (at && !$(`n${at}`)) at = nodes.get(at)?.parent;
    marked = at && $(`n${at}`);
    if (marked) {
      marked.style.background = 'var(--mark-soft)';
      marked.scrollIntoView({ block: 'nearest' });
    }
  }
}

$('filter').oninput = drawTree;
$('tree').onclick = (e) => {
  const row = e.target.closest('[role=treeitem]');
  if (!row) return;
  const { node } = nodes.get(row.dataset.h);
  if (e.target.className === 'fold' && node.c) fold(node.h, !isFolded(node));
  else select(node.h);
};
$('tree').ondblclick = (e) => {
  const n = nodes.get(e.target.closest('[role=treeitem]')?.dataset.h)?.node;
  if (n?.c && e.target.className !== 'fold') fold(n.h, !isFolded(n));
};
$('tree').onmouseover = (e) => {
  const row = e.target.closest('[role=treeitem]');
  if (row) send({ t: 'highlight', h: row.dataset.h });
};
$('tree').onmouseleave = () => send({ t: 'highlight' });
$('tree').onkeydown = (e) => {
  const at = rows.indexOf(selected);
  const entry = nodes.get(selected);
  const move = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: rows.length - 1 }[e.key];
  if (move !== undefined) {
    if (rows[move]) select(rows[move]);
  } else if (e.key === 'ArrowRight' && entry?.node.c) {
    isFolded(entry.node) ? fold(selected, false) : select(entry.node.c[0].h);
  } else if (e.key === 'ArrowLeft' && entry) {
    entry.node.c && !isFolded(entry.node) ? fold(selected, true) : entry.parent && select(entry.parent);
  } else return;
  e.preventDefault();
};

// ---- Selected element ----------------------------------------------------------------------

function select(h, scroll = true) {
  selected = h;
  props = [];
  $('empty').hidden = !!h;
  $('chosen').hidden = !h;
  if (!h) return drawTree();
  reveal(h);
  drawTree();
  if (scroll) $(`n${h}`)?.scrollIntoView({ block: 'nearest' });
  const { node } = nodes.get(h) ?? {};
  if (!node) return;
  $('name').textContent = node.title ? `${node.title}` : node.id ? `${short(node.ty)} #${node.id}` : short(node.ty);
  const path = [];
  for (let p = nodes.get(h).parent; p; p = nodes.get(p).parent) path.unshift(nodes.get(p).node);
  $('path').replaceChildren(
    ...path.slice(-5).map((n) =>
      el('button', { textContent: n.id ? `#${n.id}` : short(n.ty), onclick: () => select(n.h), onmouseenter: () => send({ t: 'highlight', h: n.h }), onmouseleave: () => send({ t: 'highlight' }) }),
    ),
  );
  const choices = scopes(node, path);
  $('selectors').replaceChildren(...choices.map((c) => el('option', { value: c.selector })));
  $('scopes').replaceChildren(...choices.map((c) => el('button', { textContent: c.label, onclick: () => scope(c.selector) })), el('span', { id: 'count' }));
  // Go on with a rule that already exists for this element, if there is one.
  scope((choices.find((c) => Object.keys(values(text, c.selector)).length) ?? choices[0]).selector);
  send({ t: 'props', h });
}

/** Selectors for an element, from everything alike to just this one. */
function scopes(node, path) {
  const own = (n) => (n.id ? `#${n.id}` : short(n.ty));
  const host = [...path].reverse().find((n) => n.title);
  const parent = path.at(-1);
  const inside = host ?? path.findLast((n) => n.id);
  let base = own(node);
  if (!node.id && parent) base = `${own(parent)} > ${base}`;
  const all = node.title ? short(node.ty) : inside && !base.startsWith(own(inside)) ? `${short(inside.ty)} ${base}` : base;
  const out = [{ label: 'Tutti quelli simili', selector: all }];
  const app = node.title ? node : host;
  if (app) {
    // “Chrome - 2 finestre in esecuzione” → “Chrome”: the count changes, the name doesn't.
    const name = app.title.split(/ - |\n/)[0].replace(/ (bloccato|pinned)$/, '').replaceAll('"', '');
    const only = `${short(app.ty)}[title^="${name}"]`;
    out.push({ label: `Solo ${name}`, selector: node.title ? only : `${only} ${base}` });
  }
  return out;
}

function scope(selector) {
  $('selector').value = selector;
  syncControls();
  drawCount();
}
$('selector').onchange = () => scope(normalize($('selector').value));

function drawCount() {
  if (!$('count')) return;
  for (const b of $('scopes').querySelectorAll('button')) {
    b.ariaPressed = String([...$('selectors').options].some((o, i) => o.value === $('selector').value && $('scopes').children[i] === b));
  }
  const line = lineOf(text, $('selector').value);
  const rule = applied.rules.find((r) => r.line === line);
  $('count').textContent = !line || !rule ? '' : rule.n === 1 ? '1 elemento' : `${rule.n} elementi`;
}

// ---- Controls ------------------------------------------------------------------------------

const has = (...names) => names.some((n) => props.some((p) => p.name === n && !p.ro));
const current = (...names) => props.find((p) => names.includes(p.name))?.value ?? '';

const GROUPS = [
  ['Sfondo', () => has('Background', 'Fill'), [
    { name: 'background', label: 'Colore', kind: 'color', from: ['Background', 'Fill'] },
    { name: 'background', label: 'Sfumatura', kind: 'gradient' },
    { name: 'backdrop-filter', label: 'Sfocatura', kind: 'filter', fn: 'blur', unit: 'px', max: 80, rest: 0 },
    { name: 'backdrop-filter', label: 'Saturazione', kind: 'filter', fn: 'saturate', unit: '%', max: 200, rest: 100 },
    { name: 'grain', label: 'Grana', kind: 'range', max: 0.5, step: 0.01, rest: 0 },
  ]],
  ['Icona', () => has('Source'), [{ name: 'icon', label: 'Immagine', kind: 'text', hint: 'url("C:/icone/app.png")' }]],
  ['Bordo', () => has('CornerRadius', 'RadiusX', 'BorderThickness', 'StrokeThickness'), [
    { name: 'border-radius', label: 'Angoli', kind: 'range', max: 30, unit: 'px', from: ['CornerRadius', 'RadiusX'] },
    { name: 'border-width', label: 'Spessore', kind: 'range', max: 6, step: 0.5, unit: 'px', from: ['BorderThickness', 'StrokeThickness'] },
    { name: 'border-color', label: 'Colore', kind: 'color', from: ['BorderBrush', 'Stroke'] },
  ]],
  ['Testo', () => has('Foreground'), [
    { name: 'color', label: 'Colore', kind: 'color', from: ['Foreground'] },
    { name: 'font-family', label: 'Font', kind: 'text', list: 'fonts', from: ['FontFamily'] },
    { name: 'font-size', label: 'Dimensione', kind: 'range', min: 6, max: 40, unit: 'px', from: ['FontSize'] },
    { name: 'font-weight', label: 'Peso', kind: 'range', min: 100, max: 900, step: 100, rest: 400 },
  ]],
  ['Misure', () => has('Width'), [
    { name: 'width', label: 'Larghezza', kind: 'text', hint: 'auto, 40px', from: ['Width'] },
    { name: 'height', label: 'Altezza', kind: 'text', hint: 'auto, 40px', from: ['Height'] },
    { name: 'margin', label: 'Margine', kind: 'text', hint: 'sopra destra sotto sinistra' },
    { name: 'padding', label: 'Spazio interno', kind: 'text', hint: '4px 8px', when: () => has('Padding') },
  ]],
  ['Trasformazione', () => true, [
    { name: 'opacity', label: 'Opacità', kind: 'range', max: 1, step: 0.01, rest: 1, from: ['Opacity'] },
    { name: 'scale', label: 'Scala', kind: 'range', min: 0.3, max: 2, step: 0.01, rest: 1 },
    { name: 'rotate', label: 'Rotazione', kind: 'range', min: -180, max: 180, unit: 'deg', rest: 0 },
    { name: 'translate', label: 'Spostamento', kind: 'text', hint: '0px -2px' },
    { name: 'display', label: 'Nascondi', kind: 'check', value: 'none' },
  ]],
];

const change = (name, value) => replaceText(set(text, $('selector').value, name, value));
let live = [];

function drawControls() {
  live = [];
  $('controls').replaceChildren(
    ...GROUPS.filter(([, when]) => when()).map(([title, , fields]) =>
      el('fieldset', {}, el('legend', { textContent: title }), ...fields.filter((f) => !f.when || f.when()).map(row)),
    ),
  );
  syncControls();
}

function row(f, i) {
  const id = `f-${f.name}-${f.label}`;
  const box = el('div', { className: 'in' });
  const r = el('div', { className: 'row' }, el('label', { textContent: f.label, htmlFor: id }), box);
  const { sync, clear } = KINDS[f.kind](f, box, id);
  r.append(el('button', { className: 'clear', textContent: '×', title: 'Togli', ariaLabel: `Togli ${f.label}`, onclick: () => (clear ? clear() : change(f.name, null)) }));
  live.push((now) => r.classList.toggle('set', sync(now[f.name])));
  return r;
}

function syncControls() {
  if (!selected) return;
  const now = values(text, $('selector').value);
  live.forEach((f) => f(now));
  drawCount();
}

const KINDS = {
  range(f, box, id) {
    const unit = f.unit ?? '';
    const input = el('input', { type: 'range', id, min: f.min ?? 0, max: f.max, step: f.step ?? 1 });
    const out = el('output', { htmlFor: id });
    input.oninput = () => change(f.name, input.value + unit);
    box.append(input, out);
    return {
      sync(v) {
        const n = parseFloat(v ?? (f.from ? current(...f.from) : '')) ;
        input.value = Number.isFinite(n) ? n : (f.rest ?? f.min ?? 0);
        out.textContent = v ?? (input.value + unit);
        return v !== undefined;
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
        if (f.from) input.placeholder = current(...f.from) || f.hint || '';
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
    const pick = el('input', { type: 'color', id });
    const alpha = el('input', { type: 'range', min: 0, max: 100, ariaLabel: `Opacità ${f.label}` });
    const out = el('output');
    const write = () => change(f.name, pick.value + (alpha.value === '100' ? '' : hex2((alpha.value * 255) / 100)));
    pick.oninput = write;
    alpha.oninput = write;
    box.append(pick, alpha, out);
    return {
      sync(v) {
        const c = readColor(v) ?? readColor(xamlColor(current(...f.from))) ?? ['#808080', 1];
        pick.value = c[0];
        alpha.value = Math.round(c[1] * 100);
        out.textContent = `${alpha.value}%`;
        return v !== undefined && !v.startsWith('linear-gradient');
      },
    };
  },
  gradient(f, box, id) {
    const a = el('input', { type: 'color', id, value: '#3a4a5a' });
    const b = el('input', { type: 'color', value: '#101418', ariaLabel: 'Secondo colore' });
    const angle = el('input', { type: 'range', min: 0, max: 360, step: 5, value: 90, ariaLabel: 'Angolo' });
    const out = el('output');
    const write = () => change(f.name, `linear-gradient(${angle.value}deg, ${a.value}, ${b.value})`);
    a.oninput = b.oninput = angle.oninput = write;
    box.append(a, b, angle, out);
    return {
      sync(v) {
        const m = v?.match(/^linear-gradient\((\d+)deg, (#[\da-f]{6}), (#[\da-f]{6})\)$/i);
        if (m) [angle.value, a.value, b.value] = m.slice(1);
        out.textContent = `${angle.value}°`;
        return !!v?.startsWith('linear-gradient');
      },
    };
  },
  // backdrop-filter holds two values, so each slider rewrites only its own part.
  filter(f, box, id) {
    const input = el('input', { type: 'range', id, min: 0, max: f.max });
    const out = el('output', { htmlFor: id });
    const part = new RegExp(`${f.fn}\\([^)]*\\)`);
    const write = (value) => {
      const old = values(text, $('selector').value)[f.name] ?? '';
      const rest = old.replace(part, '').replace(/^none$/, '').trim();
      change(f.name, [rest, value].filter(Boolean).join(' ') || null);
    };
    input.oninput = () => write(`${f.fn}(${input.value}${f.unit})`);
    box.append(input, out);
    return {
      clear: () => write(null),
      sync(v) {
        const m = v?.match(part)?.[0];
        let n = m ? parseFloat(m.slice(f.fn.length + 1)) : f.rest;
        if (m && f.unit === '%' && !m.includes('%')) n *= 100;
        input.value = n;
        out.textContent = input.value + f.unit;
        return !!m;
      },
    };
  },
};

const hex2 = (n) => Math.round(n).toString(16).padStart(2, '0');
/** #AARRGGBB → #RRGGBBAA */
const xamlColor = (v) => (/^#[\da-f]{8}$/i.test(v) ? `#${v.slice(3)}${v.slice(1, 3)}` : v);

/** Any CSS color as [#rrggbb, alpha]. */
function readColor(v) {
  if (!v || !CSS.supports('color', v)) return null;
  // The canvas below rounds translucent colors, so hex goes straight through.
  const hex = v.match(/^(#[\da-f]{6})([\da-f]{2})?$/i);
  if (hex) return [hex[1], hex[2] ? parseInt(hex[2], 16) / 255 : 1];
  const c = readColor.canvas ??= new OffscreenCanvas(1, 1).getContext('2d', { willReadFrequently: true });
  c.clearRect(0, 0, 1, 1);
  c.fillStyle = v;
  c.fillRect(0, 0, 1, 1);
  const [r, g, b, a] = c.getImageData(0, 0, 1, 1).data;
  return [`#${hex2(r)}${hex2(g)}${hex2(b)}`, a / 255];
}

// ---- XAML properties -----------------------------------------------------------------------

const LOCAL = 4;
function drawProps() {
  const words = $('rawfilter').value.toLowerCase();
  $('props').replaceChildren(
    ...props
      .filter((p) => !p.name.includes('.') && p.name.toLowerCase().includes(words))
      .sort((a, b) => (b.src === LOCAL) - (a.src === LOCAL) || a.name.localeCompare(b.name))
      .map((p) => el('div', { className: p.src === LOCAL ? 'local' : '', title: p.type }, el('dt', { textContent: p.name }), el('dd', { textContent: p.value || short(p.vt) }))),
  );
}
$('rawfilter').oninput = drawProps;
