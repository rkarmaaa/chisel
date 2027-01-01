// The two languages of the editor. What is written in the code is English; `it.js` has the Italian of each sentence.
// Chisel puts the language chosen in the page before the browser gets it.
import { IT } from './it.js';

export const italian = globalThis.document?.documentElement.lang === 'it';
export const locale = italian ? 'it' : 'en';

/**
 * The words in the language of the page, with each `{name}` filled in from `values`. Where one English word is two in
 * Italian, what follows `|` tells them apart and is never shown: `Open|tray`.
 */
export function say(english, values) {
  const words = (italian && IT[english]) || english.split('|')[0];
  return values ? words.replace(/\{(\w+)\}/g, (all, name) => values[name] ?? all) : words;
}

/** A number as it is written here: 1.5 or 1,5. */
export const numeral = (n) => (italian ? String(n).replace('.', ',') : String(n));

const WRITTEN = ['title', 'aria-label', 'placeholder'];
/** Puts what the page itself has in the language chosen. */
export function translatePage(root = document.body) {
  if (!italian) return;
  const all = document.createTreeWalker(root, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT);
  for (let n = all.nextNode(); n; n = all.nextNode()) {
    if (n.nodeType === Node.ELEMENT_NODE) for (const a of WRITTEN) n.hasAttribute(a) && n.setAttribute(a, say(n.getAttribute(a)));
    else if (n.data.trim()) n.data = n.data.replace(n.data.trim(), (words) => say(words));
  }
}
