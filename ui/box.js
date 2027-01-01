// The measures of what is being styled, drawn as in a browser's inspector: margin, border, padding and what is
// left inside. Those that can change are typed in place.
import { numeral, say } from './language.js';
import { icon } from './icons.js';
import { words } from './sheet.js';
import { stepped } from './slider.js';

const SIDES = [say('top'), say('right'), say('bottom'), say('left')];
const LAYERS = [['margin', say('margin')], ['border-width', say('border')], ['padding', 'padding']];
const short = (n) => numeral(+(+n).toFixed(1));

/** `4px 2px` → four values, clockwise from the top. */
export function four(value) {
  const n = words(value);
  return [n[0] ?? '0px', n[1] ?? n[0] ?? '0px', n[2] ?? n[0] ?? '0px', n[3] ?? n[1] ?? n[0] ?? '0px'];
}
/** The shortest way to write four sides. */
export function joined([t, r, b, l]) {
  if (r !== l) return [t, r, b, l].join(' ');
  return t !== b ? [t, r, b].join(' ') : t !== r ? [t, r].join(' ') : t;
}

/**
 * `write(name, value)` changes the style, `selectAll(input)` makes a click select what is typed.
 * Returns what to call with the values at hand: `{ size: [w, h], layers: { margin: { px, css, set, edit, whole } } }`.
 */
export function measures(box, { el, write, selectAll, onHide }) {
  let now = null;
  let small = localStorage.box === 'small';
  const size = el('b');
  const line = el('span', { className: 'brief' });
  const toggle = el('button', { onclick: () => fold(!small) });
  const hide = el('button', { title: say('Hide the chart'), ariaLabel: say('Hide the chart'), onclick: onHide }, icon('close'));
  const inputs = {};
  const layers = {};

  let inside = el('div', { className: 'content' }, size);
  for (const [name, label] of LAYERS.toReversed()) {
    inputs[name] = SIDES.map((side, i) => {
      const input = el('input', { className: `s${i}`, inputMode: 'decimal', ariaLabel: `${label} ${side}, ${say('pixels')}`, autocomplete: 'off', spellcheck: false });
      const put = (n) => {
        const { css, whole } = now.layers[name];
        const least = name === 'margin' ? -Infinity : 0;
        const next = css.with(i, `${+Math.max(least, n).toFixed(2)}px`);
        write(name, whole ? next[i] : joined(next));
      };
      const read = () => parseFloat(input.value.replace(',', '.'));
      input.oninput = () => Number.isFinite(read()) && put(read());
      input.onchange = () => input.value.trim() || put(0);
      input.onblur = () => draw(now);
      input.onkeydown = (e) => {
        if (e.key === 'Enter') return void input.blur();
        const way = { ArrowUp: 1, ArrowDown: -1 }[e.key];
        if (!way) return;
        e.preventDefault();
        const next = stepped(read() || 0, e.altKey ? 0.1 : 1, e.shiftKey ? way * 10 : way);
        input.value = short(name === 'margin' ? next : Math.max(0, next));
        put(read());
      };
      selectAll(input);
      return input;
    });
    inside = layers[name] = el('div', { className: `layer ${name}` }, el('span', { textContent: label }), ...inputs[name], inside);
  }
  box.replaceChildren(el('h3', { textContent: say('Measures') }), el('div', { className: 'drawing' }, inside, line), el('div', { className: 'tools' }, toggle, hide));

  function fold(on) {
    small = on;
    localStorage.box = on ? 'small' : 'open';
    box.classList.toggle('small', on);
    toggle.replaceChildren(icon(on ? 'caret' : 'chevron'));
    toggle.title = toggle.ariaLabel = on ? say('Expand the chart') : say('Shrink the chart');
    toggle.ariaExpanded = String(!on);
  }
  fold(small);

  function draw(m) {
    now = m;
    if (!m) return;
    const around = (i) => ['border-width', 'padding'].reduce((sum, l) => sum + (m.layers[l]?.px[i] ?? 0), 0);
    const content = [m.size[0] - around(1) - around(3), m.size[1] - around(0) - around(2)].map((n) => Math.max(0, n));
    size.textContent = content.map(short).join(' × ');
    size.title = say('Room for the content, in pixels');
    for (const [name] of LAYERS) {
      const l = m.layers[name];
      layers[name].classList.toggle('none', !l);
      layers[name].classList.toggle('set', !!l?.set);
      inputs[name].forEach((input, i) => {
        input.disabled = !l?.edit;
        if (document.activeElement !== input) input.value = l ? short(l.px[i]) : '–';
      });
    }
    const words = LAYERS.filter(([n]) => m.layers[n]).map(([n, label]) => el('span', { className: m.layers[n].set ? 'set' : '' }, `${label} `, el('b', { textContent: joined(m.layers[n].px.map(short)) })));
    line.replaceChildren(el('span', {}, el('b', { textContent: `${m.size.map(short).join(' × ')} px` })), ...words);
  }
  return draw;
}
