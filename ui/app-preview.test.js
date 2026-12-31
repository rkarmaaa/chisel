import assert from 'node:assert/strict';
import test from 'node:test';
import { cascade, marksFor } from './app-preview.js';

const button = { ty: 'TaskListButton', id: 'TaskListButton', title: 'Chrome' };
const of = (text, id, states = []) => cascade(text, id ? [button, { ty: 'Image', id }] : [button], states);

test('the stronger selector wins, then the later one, and !important over all', () => {
  assert.equal(of('TaskListButton:hover { width: 1px } TaskListButton { width: 2px }', null, ['hover']).width, '1px');
  assert.equal(of('TaskListButton:hover { width: 1px } TaskListButton { width: 2px }').width, '2px');
  assert.equal(of('Image { width: 1px !important } #Icon { width: 2px }', 'Icon').width, '1px');
  assert.equal(of('Grid, #Icon { width: 1px } Image { width: 2px }', 'Icon').width, '1px');
});

test('states, a single app and what is right inside something', () => {
  const css = 'TaskListButton[title^="Chrome"]:active #Icon { width: 5px } TaskListButton > Image { height: 6px } Grid > Image { height: 7px }';
  assert.deepEqual(of(css, 'Icon', ['active']), { width: '5px', height: '6px' });
  assert.deepEqual(of(css, 'Icon'), { height: '6px' });
  assert.deepEqual(of('TaskListButton[title*="a b"] { width: 1px } TaskListButton:nth-child(2) { width: 2px } { width: 3px }'), {});
});

test('variables are worked out and a border comes apart', () => {
  assert.deepEqual(of(':root { --a: 2px } TaskListButton { border-color: blue; border: var(--a) solid red }'), { border: '2px solid red', 'border-width': '2px', 'border-color': 'red' });
});

test('one mark for each window, up to the most', () => {
  assert.deepEqual([undefined, '1', 'windows', 'windows 2'].map((c) => marksFor(c, 3)), [1, 1, 3, 2]);
});
