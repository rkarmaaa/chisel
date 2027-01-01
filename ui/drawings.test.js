import assert from 'node:assert/strict';
import test from 'node:test';
import { swell } from './drawings.js';

test('icons grow most under the pointer and not at all far from it', () => {
  assert.equal(swell(0), 1);
  assert.ok(swell(0.5) < swell(0.2) && Math.abs(swell(0.5) - swell(-0.5)) < 1e-9);
  assert.ok(swell(1) < 1e-9 && swell(3) < 1e-9);
});
