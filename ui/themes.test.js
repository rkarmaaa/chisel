import assert from 'node:assert/strict';
import test from 'node:test';
import { appName, matches } from './catalog.js';
import { exportTheme, localFiles, readTheme, THEMES } from './themes.js';
import { rules } from './sheet.js';

test('a theme survives a round trip and does not collect headers', () => {
  const once = exportTheme('Mio tema', 'A {\n  width: 1px;\n}\n');
  assert.deepEqual(readTheme(once, 'x'), { name: 'Mio tema', css: once });
  assert.equal(exportTheme('Altro', once), once.replace('Mio tema', 'Altro'));
  assert.equal(readTheme('A{}', 'file').name, 'file');
});

test('local pictures are noticed, web ones are not', () => {
  assert.deepEqual(localFiles('A{icon:url("C:/a b.png");b:url(https://x.y/z.png);c:url(file:///D:/q.png)}'), ['C:/a b.png', 'file:///D:/q.png']);
});

test('built-in themes are well formed', () => {
  for (const t of THEMES) for (const r of rules(t.css)) assert.ok(r.closed && r.decls.length, t.name);
});

test('selectors and app names', () => {
  const n = (ty, id) => ({ ty, id });
  const path = [n('X.Frame'), n('Taskbar.TaskListButton', 'TaskListButton'), n('W.Grid', 'IconPanel'), n('W.Image', 'Icon')];
  assert.ok(matches('TaskListButton #Icon', path) && matches('#Icon', path) && matches('Image', path));
  assert.ok(!matches('TaskListButton', path) && !matches('#LaunchListButton #Icon', path));
  assert.equal(appName('Google Chrome - 2 finestre in esecuzione'), 'Google Chrome');
  assert.equal(appName('Figma bloccato'), 'Figma');
});
