import assert from 'node:assert/strict';
import test from 'node:test';
import { stepped, within } from './slider.js';

test('a value stays between the ends and on a step', () => {
  const range = { min: 80, max: 800, step: 10 };
  assert.deepEqual([12, 84, 86, 9999].map((n) => within(n, range)), [80, 80, 90, 800]);
});

test('a step lands on a multiple of it', () => {
  assert.deepEqual([stepped(2.2, 1, 1), stepped(2.2, 1, -1), stepped(3, 1, 1), stepped(3, 1, -10), stepped(1.33, 0.1, 1), stepped(450, 100, -1)], [3, 2, 4, -7, 1.4, 400]);
  assert.equal(stepped(0.3, 0.1, 1), 0.4);
});
