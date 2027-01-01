import assert from 'node:assert/strict';
import fs from 'node:fs';
import test from 'node:test';
import { IT } from './it.js';
import { say } from './language.js';
import { SYMBOLS } from './symbols.js';

/** Words that are the same in both languages. */
const SAME = /^(Chisel|Windows|CSS|Alt|Ctrl|Ctrl\+Shift\+C|--|Prettier|Dashboard|[\W\d]*)$/;

function everything() {
  const all = new Set(Object.values(SYMBOLS).map(([name]) => name));
  for (const f of fs.readdirSync(import.meta.dirname).filter((f) => /^(?!codemirror|prettier|it\b).*(?<!\.test)\.js$/.test(f))) {
    for (const [call] of fs.readFileSync(`${import.meta.dirname}/${f}`, 'utf8').matchAll(/\bsay\((?:[^()'`]* \? )?'[^']*'(?: : '[^']*')?/g)) for (const [, words] of call.matchAll(/'([^']*)'/g)) all.add(words);
  }
  const page = fs.readFileSync(`${import.meta.dirname}/index.html`, 'utf8').replace(/<datalist[\s\S]*?<\/datalist>/g, '');
  const body = page.slice(page.indexOf('<body>'));
  for (const [, words] of body.matchAll(/>([^<]+)</g)) all.add(words.trim());
  for (const [, words] of body.matchAll(/ (?:title|aria-label|placeholder)="([^"]*)"/g)) all.add(words);
  return [...all].filter((words) => !SAME.test(words));
}

test('everything the editor says is in Italian too', () => {
  assert.deepEqual(everything().filter((words) => !IT[words]), []);
});

test('nothing in Italian is left without use, or without its blanks', () => {
  const used = new Set(everything());
  assert.deepEqual(Object.keys(IT).filter((words) => !used.has(words)), []);
  const blanks = (words) => [...words.matchAll(/\{\w+\}/g)].map(String).sort().join();
  assert.deepEqual(Object.entries(IT).filter(([en, it]) => blanks(en) !== blanks(it)), []);
});

test('blanks are filled, and what tells two words apart is not shown', () => {
  assert.equal(say('{now} of {all}', { now: 1, all: 3 }), '1 of 3');
  assert.equal(say('Open|tray'), 'Open');
});
