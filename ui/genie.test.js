import assert from 'node:assert/strict';
import test from 'node:test';
import { bend, outline } from './genie.js';

const from = { left: 100, top: 50, right: 1100, bottom: 850 };
const to = { left: 600, top: 1000, right: 644, bottom: 1048 };

test('the drawing bends like the real effect', () => {
  assert.deepEqual(bend(from, to, 0, 0, 0), [100, 50]);
  assert.deepEqual(bend(from, to, 0, 1, 1), [1100, 850]);
  // The same corners as in the test of genie.rs.
  assert.deepEqual(bend(from, to, 1, 0, 1), [611, 1000]);
  assert.deepEqual(bend(from, to, 1, 1, 1), [633, 1000]);
  const [up, down] = [bend(from, to, 0.4, 0, 0.25), bend(from, to, 0.4, 0, 0.275)];
  assert.ok(up[0] < down[0] && up[1] < down[1]);
  assert.equal(outline(from, to, 0, [0, 0, 1, 1], 1), 'M100.0 50.0L100.0 850.0L1100.0 850.0L1100.0 50.0Z');
});
