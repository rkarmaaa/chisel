// What Ctrl+F opens over the code. It goes to the first result while one types.
import { say } from './language.js';
import { closeSearchPanel, EditorView, findNext, findPrevious, getSearchQuery, replaceAll, replaceNext, runScopeHandlers, SearchQuery, setSearchQuery } from './codemirror.js';
import { icon } from './icons.js';

const MOST = 999; // results to count before giving up

const el = (tag, props = {}, ...kids) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...kids);
  return e;
};

/** How many results there are, and which of them is selected (from 1, or 0). */
export function count(results, { from, to }) {
  let [all, now] = [0, 0];
  for (const r of results) {
    all++;
    if (r.from === from && r.to === to) now = all;
    if (all > MOST) break;
  }
  return { all, now };
}
export const sum = ({ all, now }, wrong) => (wrong ? say('Invalid expression') : !all ? say('No results') : all > MOST ? say('More than {n}', { n: MOST }) : now ? say('{now} of {all}', { now, all }) : all === 1 ? say('1 result') : say('{n} results', { n: all }));

export function searchPanel(view) {
  // Browsers would offer what was typed in other fields with the same name.
  const field = (label) => el('input', { type: 'text', placeholder: label, ariaLabel: label, autocomplete: 'off', autocapitalize: 'off', spellcheck: false });
  const find = field(say('Search'));
  const replace = field(say('Replace with'));
  // CodeMirror puts the caret here when Ctrl+F is pressed again.
  find.setAttribute('main-field', 'true');
  const total = el('output');
  total.ariaLive = 'polite';
  const button = (sign, title, onclick) => el('button', { type: 'button', title, ariaLabel: title, onclick }, typeof sign === 'string' && sign.length > 2 ? icon(sign) : sign);
  const option = (sign, title) => {
    const b = button(sign, title, () => {
      b.ariaPressed = String(b.ariaPressed !== 'true');
      look();
      find.focus();
    });
    b.ariaPressed = 'false';
    b.className = 'option';
    return b;
  };
  const [cased, whole, regexp] = [option('Aa', say('Match case')), option('ab', say('Whole word')), option('.*', say('Regular expression'))];
  whole.classList.add('whole');
  const go = (command) => () => command(view);
  const [previous, next] = [button('chevron', say('Previous (Shift+Enter)'), go(findPrevious)), button('caret', say('Next (Enter)'), go(findNext))];
  const [one, every] = [el('button', { type: 'button', textContent: say('Replace'), onclick: go(replaceNext) }), el('button', { type: 'button', textContent: say('All'), title: say('Replace all'), onclick: go(replaceAll) })];
  const second = el('div', { className: 'row', hidden: true }, el('span', { className: 'box' }, replace), one, every);
  const more = button('next', say('Replace'), () => open(second.hidden));
  more.className = 'more';
  const open = (on) => {
    second.hidden = !on;
    more.ariaExpanded = String(on);
    (on ? replace : find).focus();
  };
  more.ariaExpanded = 'false';
  const dom = el('div', { className: 'finder', role: 'search', onkeydown(e) {
    if (runScopeHandlers(view, e, 'search-panel')) e.preventDefault();
    else if (e.key === 'Enter' && e.target === find) {
      e.preventDefault();
      (e.shiftKey ? findPrevious : findNext)(view);
    } else if (e.key === 'Enter' && e.target === replace) {
      e.preventDefault();
      replaceNext(view);
    }
  } }, more, el('div', {}, el('div', { className: 'row' }, el('span', { className: 'box' }, icon('search'), find, total, cased, whole, regexp), previous, next, button('close', say('Close (Esc)'), go(closeSearchPanel))), second));

  const query = () => new SearchQuery({ search: find.value, replace: replace.value, caseSensitive: cased.ariaPressed === 'true', wholeWord: whole.ariaPressed === 'true', regexp: regexp.ariaPressed === 'true' });
  const results = (q) => ({ [Symbol.iterator]: () => q.getCursor(view.state) });

  /** Tells CodeMirror what to look for, and shows the first result. */
  function look() {
    const q = query();
    if (!q.eq(getSearchQuery(view.state))) view.dispatch({ effects: setSearchQuery.of(q) });
    const first = q.valid && q.getCursor(view.state).next();
    if (first && !first.done) {
      const { from, to } = first.value;
      view.dispatch({ selection: { anchor: from, head: to }, effects: EditorView.scrollIntoView(from, { y: 'center' }), userEvent: 'select.search' });
    }
    tell();
  }
  function tell() {
    const q = query();
    const found = q.valid ? count(results(q), view.state.selection.main) : { all: 0, now: 0 };
    total.value = q.search ? sum(found, !q.valid) : '';
    total.classList.toggle('none', !!q.search && !found.all);
    for (const b of [previous, next, one, every]) b.disabled = !found.all;
  }
  find.oninput = look;
  replace.oninput = () => view.dispatch({ effects: setSearchQuery.of(query()) });
  /** What was selected in the code, or looked for before. */
  const take = (q) => {
    if (find.value !== q.search) find.value = q.search;
    if (replace.value !== q.replace) replace.value = q.replace;
    cased.ariaPressed = String(q.caseSensitive);
    whole.ariaPressed = String(q.wholeWord);
    regexp.ariaPressed = String(q.regexp);
  };
  take(getSearchQuery(view.state));
  tell();

  return {
    dom,
    top: true,
    mount() {
      find.select();
      find.focus();
    },
    update(u) {
      let changed = u.docChanged || u.selectionSet;
      for (const t of u.transactions) for (const e of t.effects) if (e.is(setSearchQuery) && !e.value.eq(query())) {
        take(e.value);
        changed = true;
      }
      if (changed) tell();
    },
  };
}
