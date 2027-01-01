// The CSS panel: CodeMirror, taught the elements and properties Chisel knows.
import { say } from './language.js';
import { searchPanel } from './search-panel.js';
import { SYMBOLS } from './symbols.js';
import {
  acceptCompletion, autocompletion, bracketMatching, closeBrackets, closeBracketsKeymap, Compartment, completionKeymap, completionStatus, css,
  defaultKeymap, drawSelection, EditorState, EditorView, highlightActiveLine, highlightActiveLineGutter, highlightSelectionMatches, HighlightStyle,
  indentLess, indentMore, indentOnInput, indentUnit, keymap, lineNumbers, Prec, search, searchKeymap, startCompletion, syntaxHighlighting, tags,
} from './codemirror.js';

const NUMBERS = { size: ['auto', '100%', '48px'], sides: ['0px', '4px 8px'], font: ['normal'] };
/** What can be written in a rule, with values worth offering. */
/** Windows' accent color and its shades: most useful as the value of a variable. */
const ACCENTS = ['AccentColor', 'AccentColorLight1', 'AccentColorLight2', 'AccentColorLight3', 'AccentColorDark1', 'AccentColorDark2', 'AccentColorDark3'];
export const PROPERTIES = {
  background: ['none', '#3B6CF0', 'AccentColor', 'linear-gradient(90deg, #3B6CF0, #D6457F)', 'url("")'],
  'backdrop-filter': ['blur(20px)', 'blur(20px) saturate(150%)', 'saturate(150%)'],
  grain: ['0.05', '0.1'],
  border: ['none', '1px solid #3A3A3A'], 'border-color': ['AccentColor'], 'border-width': ['0px', '1px'], 'border-radius': ['8px', '50%'],
  shadow: ['none', '16px', '32px', '64px'],
  color: ['AccentColor'], 'font-family': ['Segoe UI Variable', 'Bahnschrift', 'Cascadia Code', 'Consolas'], 'font-size': ['12px', '14px'], 'line-height': ['normal', '1.4', '20px'],
  'font-weight': ['300', '400', '600', '700'], 'font-style': [...NUMBERS.font, 'italic'], 'letter-spacing': ['0.05em'], 'text-align': ['left', 'center', 'right'],
  width: NUMBERS.size, height: [...NUMBERS.size, 'fit-content'], 'min-width': [], 'min-height': [], 'max-width': ['none'], 'max-height': ['none'],
  margin: NUMBERS.sides, padding: NUMBERS.sides, gap: ['4px'], 'grid-template-columns': ['repeat(4, 1fr)', 'repeat(3, 1fr)'],
  opacity: ['0.5', '1'], display: ['none', 'block'], visibility: ['hidden', 'visible'],
  transition: ['150ms', 'background 150ms', 'scale 200ms ease-out', 'scale 250ms cubic-bezier(0.34, 1.56, 0.64, 1)'], 'transform-origin': ['left top', '50% 100%'], scale: ['0.9', '1.1'], translate: ['0px -2px'], rotate: ['45deg'],
  count: ['windows', 'windows 3', '1'],
  icon: ['url("")', ...Object.keys(SYMBOLS).map((s) => `symbol(${s}, #ffffff)`)], content: ['""'],
};

const color = (name) => `var(--code-${name})`;
const highlight = HighlightStyle.define([
  { tag: tags.tagName, color: color('type') },
  { tag: [tags.labelName, tags.className], color: color('name') },
  { tag: tags.constant(tags.className), color: color('state') },
  { tag: tags.propertyName, color: color('property') },
  { tag: tags.variableName, color: 'var(--green)' },
  { tag: [tags.number, tags.unit], color: color('number') },
  { tag: [tags.color, tags.atom, tags.keyword], color: 'var(--accent)' },
  { tag: tags.string, color: color('string') },
  { tag: tags.modifier, color: 'var(--gold)' },
  { tag: tags.comment, color: 'var(--faint)' },
]);

/** Where the caret is: in a selector, a property name or a value. */
function place(state, pos) {
  // Comments and strings can hold anything, so blank them without moving the rest.
  const before = state.sliceDoc(0, pos).replace(/\/\*[\s\S]*?(\*\/|$)|"[^"\n]*("|$)/g, (m) => ' '.repeat(m.length));
  if (state.sliceDoc(0, pos).match(/\/\*(?:(?!\*\/)[\s\S])*$/)) return null;
  const open = before.lastIndexOf('{');
  if (open <= before.lastIndexOf('}')) return { in: 'selector' };
  const part = before.slice(Math.max(open, before.lastIndexOf(';')) + 1);
  const colon = part.indexOf(':');
  return colon < 0 ? { in: 'property' } : { in: 'value', property: part.slice(0, colon).trim() };
}

/**
 * `know` tells what exists right now: `selectors()` → [{ label, detail }], `states()` → [{ label, detail }],
 * `variables()` → { name: value }, `swatch(value)` → element or null.
 */
function suggestions(know) {
  return (context) => {
    const at = place(context.state, context.pos);
    if (!at) return null;
    if (at.in === 'selector') {
      const state = context.matchBefore(/:[\w-]*/);
      if (state) return { from: state.from, options: know.states(), validFor: /^:[\w-]*$/ };
      const word = context.matchBefore(/#?[\w-]*/);
      if (!word.text && !context.explicit) return null;
      return { from: word.from, options: know.selectors(), validFor: /^#?[\w-]*$/ };
    }
    if (at.in === 'property') {
      const word = context.matchBefore(/[\w-]*/);
      // A name that begins with -- is being made up here.
      if (word.text.startsWith('--') || (!word.text && !context.explicit)) return null;
      return {
        from: word.from, validFor: /^[\w-]*$/,
        options: Object.keys(PROPERTIES).map((label, i) => ({ label, boost: 60 - i, apply: applyProperty })),
      };
    }
    const mark = context.matchBefore(/!\s*\w*/);
    if (mark) return { from: mark.from, options: [{ label: '!important', apply: applyValue }], validFor: /^!\w*$/ };
    const word = context.matchBefore(/(?:var\(\s*)?[\p{L}\d_-]*/u);
    const inVar = word.text.startsWith('var(');
    const all = know.variables();
    // Colors first where a color goes, last elsewhere.
    const colored = /color|^background$|^border$/.test(at.property);
    const fits = (value) => !!know.swatch(value) === colored;
    const names = Object.keys(all).map((label) => ({ label, detail: all[label], swatch: all[label], boost: fits(all[label]) ? 60 : -60, apply: applyVariable }));
    const values = inVar ? [] : (at.property.startsWith('--') ? ACCENTS : PROPERTIES[at.property] ?? []).map((label, i) => ({ label, swatch: label, boost: 50 - i, apply: applyValue }));
    const typed = word.text.replace(/^var\(\s*/, '');
    const fresh = /:\s*$/.test(context.state.sliceDoc(Math.max(0, word.from - 9), word.from));
    // Not while a number is being typed: Enter would replace it.
    if (!context.explicit && !inVar && (/^\d/.test(typed) || (!typed && !fresh))) return null;
    return { from: context.pos - typed.length, options: [...values, ...names], validFor: /^[\p{L}_-][\p{L}\d_-]*$/u };
  };
}

function applyProperty(view, { label }, from, to) {
  const rest = view.state.doc.lineAt(to).text.slice(to - view.state.doc.lineAt(to).from);
  const ready = /^\s*:/.test(rest);
  const insert = ready ? label : `${label}: ${rest.trim() ? '' : ';'}`;
  view.dispatch({ changes: { from, to, insert }, selection: { anchor: from + label.length + (ready ? 0 : 2) }, userEvent: 'input.complete' });
  if (!ready) startCompletion(view);
}

function applyValue(view, { label }, from, to) {
  // Between the quotes, if there is something to write there.
  const caret = label.includes('""') ? label.indexOf('""') + 1 : label.length;
  view.dispatch({ changes: { from, to, insert: label }, selection: { anchor: from + caret }, userEvent: 'input.complete' });
}

function applyVariable(view, { label }, from, to) {
  const { doc } = view.state;
  const inside = /var\(\s*$/.test(doc.sliceString(Math.max(0, from - 8), from));
  const closed = doc.sliceString(to, to + 1) === ')';
  const insert = inside ? label + (closed ? '' : ')') : `var(${label})`;
  view.dispatch({ changes: { from, to, insert }, selection: { anchor: from + insert.length + (inside && closed ? 1 : 0) }, userEvent: 'input.complete' });
}

/** Enter at the end of a declaration adds the semicolon it lacks. */
function endDeclaration(view) {
  const { state } = view;
  const { from, empty } = state.selection.main;
  if (!empty || state.selection.ranges.length > 1 || place(state, from)?.in !== 'value') return false;
  const line = state.doc.lineAt(from);
  const [before, after] = [line.text.slice(0, from - line.from), line.text.slice(from - line.from)];
  if (/^;\s*$/.test(after)) view.dispatch({ selection: { anchor: from + 1 } });
  else if (/^\s*}?\s*$/.test(after) && /^(?:.*[{;])?\s*[\w-]+\s*:\s*\S/.test(before) && !/[,;(]\s*$/.test(before)) {
    view.dispatch({ changes: { from, insert: ';' }, selection: { anchor: from + 1 }, userEvent: 'input' });
  }
  return false; // The usual Enter makes the new line.
}

const skipSemicolon = EditorView.inputHandler.of((view, from, to, typed) => {
  if (typed !== ';' || from !== to || view.state.sliceDoc(to, to + 1) !== ';') return false;
  view.dispatch({ selection: { anchor: to + 1 }, userEvent: 'input.type' });
  return true;
});

function tab(view) {
  const { state } = view;
  if (state.selection.ranges.some((r) => !r.empty)) return indentMore(view);
  const unit = state.facet(indentUnit);
  const { head } = state.selection.main;
  const column = head - state.doc.lineAt(head).from;
  view.dispatch(state.replaceSelection(unit === '\t' ? unit : ' '.repeat(unit.length - (column % unit.length))), { userEvent: 'input' });
  return true;
}

// What CodeMirror tells screen readers by itself.
const PHRASES = {
  'current match': say('current match'), 'on line': say('on line'), 'replaced match on line $': say('replaced match on line $'), 'replaced $ matches': say('replaced $ matches'), Completions: say('Completions'),
};

export function codeEditor(parent, { know, onType, onMove, onSave, onLeave }) {
  const indentation = new Compartment();
  const indent = (unit) => [indentUnit.of(unit), EditorState.tabSize.of(unit === '\t' ? 4 : unit.length)];
  let quiet = false;
  const view = new EditorView({
    parent,
    extensions: [
      lineNumbers(), highlightActiveLineGutter(), highlightActiveLine(), drawSelection(), bracketMatching(), closeBrackets(), indentOnInput(),
      highlightSelectionMatches(), search({ top: true, createPanel: searchPanel }), css(), syntaxHighlighting(highlight), skipSemicolon,
      autocompletion({
        override: [suggestions(know)], icons: false, activateOnCompletion: () => false,
        addToOptions: [{ render: (o) => (o.swatch && know.swatch(o.swatch)) || document.createElement('i'), position: 20 }],
      }),
      Prec.high(keymap.of([
        { key: 'Enter', run: endDeclaration },
        ...['Mod-s', 'Shift-Alt-f'].map((key) => ({ key, preventDefault: true, run: () => (onSave(), true) })),
      ])),
      Prec.highest(keymap.of([{ key: 'Tab', run: (v) => completionStatus(v.state) === 'active' && acceptCompletion(v) }])),
      keymap.of([{ key: 'Tab', run: tab, shift: indentLess }, ...closeBracketsKeymap, ...completionKeymap, ...searchKeymap, ...defaultKeymap]),
      indentation.of(indent('  ')),
      EditorState.phrases.of(PHRASES),
      EditorView.contentAttributes.of({ 'aria-label': 'CSS', spellcheck: 'false' }),
      EditorView.domEventHandlers({ blur: () => void onLeave() }),
      EditorView.updateListener.of((u) => {
        if (u.docChanged && !quiet) onType(u.state.doc.toString());
        if (u.docChanged || u.selectionSet) onMove();
      }),
    ],
  });

  return {
    /** Replaces only what differs, so the caret and the scroll stay where they are. */
    show(next) {
      const now = view.state.doc.toString();
      if (now === next) return;
      let from = 0;
      while (from < now.length && now[from] === next[from]) from++;
      let end = 0;
      while (end < Math.min(now.length, next.length) - from && now.at(-1 - end) === next.at(-1 - end)) end++;
      quiet = true;
      view.dispatch({ changes: { from, to: now.length - end, insert: next.slice(from, next.length - end) } });
      quiet = false;
    },
    /** Where the person is in the code, to come back to after a reload. */
    where: () => ({ at: view.state.selection.main.head, top: view.scrollDOM.scrollTop, focused: view.hasFocus }),
    comeBack({ at, top, focused }) {
      view.dispatch({ selection: { anchor: Math.min(at, view.state.doc.length) } });
      if (focused) view.focus();
      view.requestMeasure({ read() {}, write: () => (view.scrollDOM.scrollTop = top) });
    },
    /** Looking for something in the code is being in it. */
    focused: () => view.dom.contains(document.activeElement),
    selection: () => view.state.selection.main,
    insert(value) {
      view.dispatch(view.state.replaceSelection(value), { userEvent: 'input' });
      view.focus();
    },
    goTo(number) {
      const line = view.state.doc.line(Math.min(number, view.state.doc.lines));
      view.dispatch({ selection: { anchor: line.from, head: line.to }, effects: EditorView.scrollIntoView(line.from, { y: 'center' }) });
      view.focus();
    },
    select(from, to) {
      view.dispatch({ selection: { anchor: from, head: to } });
      view.dispatch({ effects: EditorView.scrollIntoView(view.state.selection.main, { y: 'center', xMargin: 60 }) });
      view.focus();
    },
    setIndent: (unit) => view.dispatch({ effects: indentation.reconfigure(indent(unit)) }),
    position() {
      const { head } = view.state.selection.main;
      const line = view.state.doc.lineAt(head);
      return [line.number, head - line.from + 1];
    },
  };
}
