import assert from 'node:assert/strict';
import test from 'node:test';
import { dropEmpty, accents, bezier, filterPart, force, forced, indentOf, lineOf, locate, pieces, reindent, resolve, set, setIndent, timing, useTiming, values, withBorder, withFilter, words } from './sheet.js';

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

test('the accent color of Windows is a value like any other', () => {
  Object.assign(accents, { AccentColor: '#D0000C', AccentColorDark1: '#A00000' });
  assert.equal(resolve('var(--a)', { '--a': 'AccentColor' }), '#D0000C');
  assert.equal(resolve('1px solid accentcolordark1', {}), '1px solid #A00000');
  assert.equal(resolve('var(--AccentColor)', { '--AccentColor': 'red' }), 'red');
  assert.equal(resolve(undefined, {}), undefined);
});

test('values are found where they are written', () => {
  const t = '/* A { b: c } */\n#A:hover , B {\n  border: 1px solid red;\n  width:  3px ;\n}\nB { }';
  const at = (...a) => locate(t, ...a) && t.slice(...locate(t, ...a));
  assert.equal(at('#A:hover, B', 'width'), '3px');
  assert.equal(at('#A:hover, B', 'border-color'), '1px solid red');
  assert.equal(at('#A:hover, B', 'opacity'), '#A:hover , B');
  assert.equal(at('B'), 'B');
  assert.equal(at('C', 'width'), null);
});

test('times and curves are told apart, and take their place in a transition', () => {
  assert.deepEqual(['150ms', '.2s', 'ease-in', 'background 150ms ease', 'opacity 1s, scale 2s', '10px', 'Segoe UI', 'none', undefined].map(timing),
    ['time', 'time', 'curve', 'transition', 'transition', null, null, null, null]);
  const all = { '--t': '150ms', '--c': 'ease-in', '--w': 'opacity 1s', '--perché': '3s' };
  assert.equal(useTiming('background 90ms', '--t', all), 'background var(--t)');
  assert.equal(useTiming('scale 90ms linear', '--c', all), 'scale 90ms var(--c)');
  assert.equal(useTiming(undefined, '--t', all), 'var(--t)');
  assert.equal(useTiming('none', '--c', all), '150ms var(--c)');
  assert.equal(useTiming('scale var(--t)', '--perché', all), 'scale var(--perché)');
  assert.equal(useTiming('var(--w)', '--t', all), 'opacity var(--t)');
  assert.equal(useTiming('scale 1s', '--w', all), 'var(--w)');
  assert.equal(useTiming('opacity 1s, scale 2s', '--t', all), 'opacity var(--t), scale var(--t)');
  assert.equal(resolve('var(--perché)', all), '3s');
});

test('the fields read the width and color out of `border`', () => {
  assert.deepEqual(withBorder({ border: '1px solid rgb(1, 2, 3)' }), { border: '1px solid rgb(1, 2, 3)', 'border-width': '1px', 'border-color': 'rgb(1, 2, 3)' });
  assert.equal(withBorder({ border: '1px solid var(--a)', 'border-color': 'red' })['border-color'], 'red');
  assert.deepEqual(withBorder({ width: '1px' }), { width: '1px' });
});

test('parts of a value can be variables', () => {
  assert.deepEqual(words('blur(var(--a, 2px)) 1px  var(--b)'), ['blur(var(--a, 2px))', '1px', 'var(--b)']);
  assert.deepEqual(pieces('90deg, rgb(1, 2, 3) 20%, var(--b)'), ['90deg', 'rgb(1, 2, 3) 20%', 'var(--b)']);
  const list = 'blur(var(--sfocatura)) saturate(130%)';
  assert.equal(filterPart(list, 'blur'), 'var(--sfocatura)');
  assert.equal(filterPart(undefined, 'blur'), undefined);
  assert.equal(withFilter(list, 'blur', '4px'), 'saturate(130%) blur(4px)');
  assert.equal(withFilter(list, 'saturate', 'var(--s)'), 'blur(var(--sfocatura)) saturate(var(--s))');
  assert.equal(withFilter('blur(var(--a))', 'blur', null), null);
  assert.equal(withFilter('none', 'blur', '1px'), 'blur(1px)');
});

test('important values', () => {
  const t = 'A {\n  color: red !important;\n  width: 1px\n}\n';
  assert.deepEqual(values(t, 'A'), { color: 'red', width: '1px' });
  assert.deepEqual(forced(t, 'A'), ['color']);
  assert.equal(set(t, 'A', 'color', 'blue'), t.replace('red', 'blue'));
  assert.equal(force(t, 'A', 'color', false), t.replace(' !important', ''));
  assert.equal(force(t, 'A', 'width', true), t.replace('1px', '1px !important;'));
  assert.equal(force(t, 'A', 'gap', true), t);
  const [from, to] = locate(t, 'A', 'color');
  assert.equal(t.slice(from, to), 'red');
});

test('curves of one\'s own', () => {
  const own = 'cubic-bezier(0.3, 1.5, 0.6, 1)';
  assert.deepEqual(bezier(own), [0.3, 1.5, 0.6, 1]);
  for (const bad of ['cubic-bezier(1, 2)', 'cubic-bezier(2, 0, 0, 1)', 'cubic-bezier(0, , 0, 1)', 'ease', undefined]) assert.equal(bezier(bad), null);
  assert.equal(timing(own), 'curve');
  assert.equal(timing(`scale 200ms ${own}, opacity 1s`), 'transition');
  assert.equal(useTiming(`scale 200ms ${own}`, '--t', { '--t': '1s' }), `scale var(--t) ${own}`);
  assert.equal(useTiming(`scale 200ms ${own}`, '--c', { '--c': 'linear' }), 'scale 200ms var(--c)');
});

test('an empty rule goes away, one with a comment stays', () => {
  assert.equal(dropEmpty('A { b: c; }\n\nB {\n}\n\nC { d: e; }\n', 'B'), 'A { b: c; }\n\nC { d: e; }\n');
  for (const css of ['B { /* mine */ }', 'B { c: d }', 'A { }', 'B {']) assert.equal(dropEmpty(css, 'B'), css);
});
