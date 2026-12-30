import assert from 'node:assert/strict';
import test from 'node:test';
import { lineOf, set, values } from './sheet.js';

test('adds a rule, then a second declaration, then removes both', () => {
  let t = set('', '#A>B', 'width', '3px');
  assert.equal(t, '#A > B {\n  width: 3px;\n}\n');
  t = set(t, '#A > B', 'color', 'red');
  assert.equal(t, '#A > B {\n  width: 3px;\n  color: red;\n}\n');
  t = set(set(t, '#A  >  B', 'width', null), '#A > B', 'color', null);
  assert.equal(t, '#A > B {\n}\n');
  assert.equal(set(t, '#A > B', 'gap', '1px'), '#A > B {\n  gap: 1px;\n}\n');
});

test('keeps comments and ignores what is inside them', () => {
  const t = '/* #A { width: 1px } */\n#A { /* width: 2px; */ width: 3px }\n';
  assert.deepEqual(values(t, '#A'), { width: '3px' });
  assert.equal(set(t, '#A', 'width', '4px'), '/* #A { width: 1px } */\n#A { /* width: 2px; */ width: 4px; }\n');
  assert.equal(lineOf(t, '#A'), 2);
});

test('quotes may hold braces, semicolons and colons', () => {
  const t = 'X[title*="a{b"] { icon: url("C:/a;b}.png"); width: 1px; }';
  assert.deepEqual(values(t, 'X[title*="a{b"]'), { icon: 'url("C:/a;b}.png")', width: '1px' });
  assert.match(set(t, 'X[title*="a{b"]', 'icon', null), /\{\s+width: 1px; \}$/);
});

test('one-line rules stay on one line and a missing semicolon is added', () => {
  assert.equal(set('A { width: 1px }', 'A', 'height', '2px'), 'A { width: 1px; height: 2px; }');
});

test('an unfinished rule does not throw', () => {
  for (const t of ['A {', 'A { b', 'A { b:', '"', '/*', 'A { x: "']) {
    values(t, 'A');
    set(t, 'A', 'b', '1');
    set(t, 'A', 'b', null);
  }
});
