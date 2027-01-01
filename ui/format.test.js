import assert from 'node:assert/strict';
import test from 'node:test';
import { formatStyle } from './format.js';
import { exportTheme, sameStyle, THEMES } from './themes.js';
import { rules } from './sheet.js';

test('Prettier tidies a style without breaking what is not CSS', async () => {
  const text = `/* Uno: due */ TaskListButton[title*="A; B: c"]>#Icon,Image:hover{HorizontalAlignment:Center;/* x */VerticalAlignment : Top;color:AccentColor
}
#A{icon:url("C:/A b/C.png")}`;
  const out = `/* Uno: due */
TaskListButton[title*="A; B: c"] > #Icon,
Image:hover {
\tHorizontalAlignment: Center; /* x */
\tVerticalAlignment: Top;
\tcolor: AccentColor;
}
#A {
\ticon: url("C:/A b/C.png");
}
`;
  assert.equal(await formatStyle(text, '\t'), out);
  assert.equal(await formatStyle(out, '\t'), out);
  await assert.rejects(formatStyle('A { b: c', '  '));
});

test('formatting a theme leaves it the same theme', async () => {
  for (const { name, css } of THEMES) {
    const out = await formatStyle(css, '  ');
    assert.ok(sameStyle(css, out), name);
    const plain = (t) => rules(t).map((r) => [r.selector, r.decls.map((d) => `${d.name}: ${d.value}`.toLowerCase())]);
    assert.deepEqual(plain(out), plain(css), name);
    assert.ok(out.startsWith(`/* Chisel theme: ${name} */`) && exportTheme(name, out) === out);
  }
});
