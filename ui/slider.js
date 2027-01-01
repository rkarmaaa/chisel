// A slider with its number beside it. It is the browser's own, so keys, touch and screen readers work as everywhere.
import { say } from './language.js';

/** The closest value the slider can have. */
export const within = (n, { min, max, step }) => Math.min(max, Math.max(min, Math.round(n / step) * step));

/** `by` steps further, always onto a multiple of the step: from 2.2 one step of 1 up is 3, and one down is 2. */
export function stepped(n, step, by) {
  const at = +(n / step).toFixed(6);
  return +((by > 0 ? Math.floor(at) : Math.ceil(at)) * step + by * step).toFixed(6);
}

/**
 * `name` says what it is for, `unit` follows the number, `usual` is where a line marks the value Chisel starts from.
 * `onMove` is told of every value, `onSet` of those that stay. Gives back the element, and `set` to change the value.
 */
export function slider({ el, name, min, max, step, usual, unit, onMove, onSet }) {
  const range = el('input', { type: 'range', min, max, step, ariaLabel: name });
  const field = el('input', { inputMode: 'numeric', size: 4, autocomplete: 'off', ariaLabel: `${name}, ${unit}` });
  const at = (n) => (n - min) / (max - min);
  const track = el('span', { className: 'track', title: say('The line is the usual value, {value}. A double click goes back to it.', { value: `${usual} ${unit}` }) }, el('i'), range);
  track.style.setProperty('--usual', at(usual));
  let value = min;
  const show = (next) => {
    value = within(next, { min, max, step });
    range.value = value;
    range.ariaValueText = `${value} ${unit}`;
    if (document.activeElement !== field) field.value = value;
    track.style.setProperty('--at', at(value));
  };
  const change = (next) => {
    const old = value;
    show(next);
    field.value = value;
    if (value === old) return;
    onMove?.(value);
    onSet(value);
  };
  range.oninput = () => {
    show(range.valueAsNumber);
    onMove?.(value);
  };
  range.onchange = () => onSet(value);
  track.ondblclick = () => change(usual);
  const typed = () => {
    const next = parseFloat(field.value.replace(',', '.'));
    change(Number.isNaN(next) ? value : next);
  };
  field.onchange = typed;
  field.onfocus = () => field.select();
  field.onkeydown = (e) => {
    const by = { ArrowUp: 1, ArrowDown: -1 }[e.key];
    if (!by) return;
    e.preventDefault();
    field.value = (parseFloat(field.value) || value) + by * step * (e.shiftKey ? 10 : 1);
    typed();
  };
  show(usual);
  const box = el('span', { className: 'slider' }, track, el('span', { className: 'num' }, field, el('span', { className: 'unit', textContent: unit })));
  return { box, set: show, get value() { return value; } };
}
