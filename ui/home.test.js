import assert from 'node:assert/strict';
import test from 'node:test';
import { EFFECTS, hides, isOn, showPart, turn } from './home.js';

test('a part goes away and comes back, leaving nothing behind', () => {
  const css = 'A { color: red; }\n';
  const off = showPart(css, ['#B', '#C'], false);
  assert.ok(hides(off, '#B') && hides(off, '#C'));
  assert.equal(showPart(off, ['#B', '#C'], true).trim(), css.trim());
  assert.equal(showPart('#B {\n  visibility: hidden;\n  width: 1px;\n}', ['#B'], true), '#B {\n  width: 1px;\n}');
});

test('an effect gives back what was there before it', () => {
  const [, , changes] = EFFECTS[0];
  const css = '#BackgroundFill { background: #121212; }';
  const kept = {};
  const on = turn(css, changes, true, kept);
  assert.ok(isOn(on, changes) && !isOn(css, changes));
  assert.equal(turn(on, changes, false, kept), css);
  assert.equal(turn('', changes, false, {}), '');
  assert.ok(isOn('#RunningIndicator { count: windows; }', EFFECTS[1][2]));
});
