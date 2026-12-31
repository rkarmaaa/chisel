import assert from 'node:assert/strict';
import test from 'node:test';
import { CATALOG, KINDS_LIST, matches } from './catalog.js';

const path = (...names) => names.map((n) => ({ ty: n.split('#')[0], id: n.split('#')[1] ?? '' }));

test('a direct child is not any descendant', () => {
  const sel = 'StartMenu CategoryControl > #RootGrid > Border';
  assert.ok(matches(sel, path('StartMenu', 'X.CategoryControl', 'Grid#RootGrid', 'Border')));
  assert.ok(!matches(sel, path('StartMenu', 'X.CategoryControl', 'Grid#RootGrid', 'ScrollViewer', 'Border')));
  assert.ok(!matches(sel, path('StartMenu', 'X.CategoryControl', 'Grid', 'Grid#RootGrid', 'Border')));
  assert.ok(matches('StartMenu CategoryControl Border', path('StartMenu', 'X.CategoryControl', 'Grid', 'Border')));
  assert.ok(!matches('Border', path('StartMenu', 'Border')));
});

test('the catalog has two levels and lists each element once', () => {
  for (const [, list] of CATALOG) for (const k of list) for (const kid of k.kids ?? []) assert.ok(!kid.kids && kid.of === k.name, kid.name);
  assert.equal(new Set(KINDS_LIST.map((k) => k.sel)).size, KINDS_LIST.length);
});
