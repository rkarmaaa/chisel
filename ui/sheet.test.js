import assert from 'node:assert/strict';
import test from 'node:test';
import { indentOf, lineOf, reindent, set, setIndent, values } from './sheet.js';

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

test('variables', async () => {
  const { countUses, removeVariable, renameVariable, resolve, setVariable, variables } = await import('./sheet.js');
  const start = '/* mio */\n\nA {\n  color: var(--a);\n  width: calc(var( --a , 2px));\n}\n';
  const one = setVariable(start, '--a', 'red');
  assert.equal(one, `/* mio */\n\n:root {\n  --a: red;\n}\n\n${start.slice(11)}`);
  const two = setVariable(setVariable(one, '--a', 'blue'), '--ab', 'var(--a)');
  assert.deepEqual(variables(two), { '--a': 'blue', '--ab': 'var(--a)' });
  assert.equal(countUses(two, '--a'), 3);
  assert.equal(resolve('1px var(--ab) var(--no, 3px)', variables(two)), '1px blue 3px');
  assert.deepEqual(variables(renameVariable(two, '--a', '--z')), { '--z': 'blue', '--ab': 'var(--z)' });
  assert.equal(resolve('var(--x)', { '--x': 'var(--x)' }), 'var(--x)');
  assert.equal(removeVariable(one, '--a'), '/* mio */\n\nA {\n  color: red;\n  width: calc(red);\n}\n');
});

test('indentation can be changed, except inside comments', () => {
  const t = '/* a\n   b */\n#A {\n  width: 3px;\n\n    color: red;\n}\n';
  const wide = reindent(t, '  ', '    ');
  assert.equal(wide, '/* a\n   b */\n#A {\n    width: 3px;\n\n        color: red;\n}\n');
  assert.equal(reindent(wide, '    ', '  '), t);
  assert.deepEqual([t, wide, '/* x {\n   y */', '#A {\n\ta: 1 }'].map(indentOf), ['  ', '    ', null, '\t']);
  setIndent('\t');
  assert.equal(set('', '#A', 'width', '3px'), '#A {\n\twidth: 3px;\n}\n');
  setIndent('  ');
});
