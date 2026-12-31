import assert from 'node:assert/strict';
import test from 'node:test';
import { four, joined } from './box.js';
import { matches } from './catalog.js';
import { readSymbol, SYMBOLS, symbolSvg } from './symbols.js';

test('four sides are read and written the short way', () => {
  assert.deepEqual(four('1px 2px'), ['1px', '2px', '1px', '2px']);
  assert.deepEqual(four('1px 2px 3px'), ['1px', '2px', '3px', '2px']);
  assert.deepEqual(four(undefined), ['0px', '0px', '0px', '0px']);
  for (const v of ['1px', '1px 2px', '1px 2px 3px', '1px 2px 3px 4px']) assert.equal(joined(four(v)), v);
});

test('symbols are read whatever their color is', () => {
  assert.deepEqual(readSymbol('symbol(lens, #fff)'), ['lens', '#fff']);
  assert.deepEqual(readSymbol('symbol( lens-bold , rgb(1, 2, 3) )'), ['lens-bold', 'rgb(1, 2, 3)']);
  assert.deepEqual(readSymbol('symbol(dot, var(--a))'), ['dot', 'var(--a)']);
  assert.equal(readSymbol('url("a.png")'), null);
  for (const [name, [label, shape]] of Object.entries(SYMBOLS)) assert.ok(label && shape.startsWith('<') && symbolSvg(name, '#fff').includes(shape), name);
});

test('a selector can be a list', () => {
  const at = (id) => [{ ty: 'StartMenu' }, { ty: 'Windows.Image', id }];
  assert.ok(matches('StartMenu #A, StartMenu #B', at('B')));
  assert.ok(!matches('StartMenu #A, StartMenu #B', at('C')));
});
