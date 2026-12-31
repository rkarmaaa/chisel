// Draws the Start menu from what Chisel reads of its elements, because the real one closes as
// soon as the editor gets a click. Clicking something chooses it.

const place = (n, from) => `left:${n.r[0] - from[0]}px;top:${n.r[1] - from[1]}px;width:${n.r[2]}px;height:${n.r[3]}px;`;

function draw(n, from, frame) {
  const e = document.createElement('div');
  e.dataset.h = n.h;
  let css = place(n, from);
  let inner = n.r;
  if (n.back) css += `background:${n.back};`;
  if (n.round) css += `border-radius:${n.round.map((c) => `${c}px`).join(' ')};`;
  // The closed menu waits outside its window, faded out by what is around it.
  const around = n.r[2] > frame[2] && n.r[3] > frame[3];
  if (n.opacity !== undefined && !around) css += `opacity:${n.opacity};`;
  if (n.clip && !around) css += 'overflow:hidden;';
  if (n.edge) {
    const [color, w] = n.edge;
    css += `border:solid ${color};border-width:${w.map((x) => `${x}px`).join(' ')};`;
    // What is inside is placed from within the border.
    inner = [n.r[0] + w[3], n.r[1] + w[0]];
  }
  if (n.text) {
    const { s, size, weight, align, font, ink } = n.text;
    e.textContent = s;
    // The page's letters are a little wider: a line must not become two for that.
    if (n.r[3] < size * 2) css += 'white-space:pre;';
    css += `font:${weight} ${size}px/1.33 ${font ? `"${font.replace(/["\\]/g, '')}",` : ''}"Segoe UI Variable","Segoe Fluent Icons","Segoe UI",sans-serif;color:${ink ?? 'currentColor'};text-align:${['center', 'left', 'right'][align] ?? 'left'};`;
  }
  // Its picture stays in Windows: a plain tile shows where it goes.
  if (n.image) e.className = 'picture';
  e.style.cssText = css;
  e.append(...(n.c ?? []).map((c) => draw(c, inner, frame)));
  return e;
}

/** Fills `box`, `frame` being the part of the window to show, as [x, y, width, height]. */
export function drawPreview(box, roots, frame) {
  const page = document.createElement('div');
  page.style.cssText = `width:${frame[2]}px;height:${frame[3]}px;`;
  page.append(...roots.map((r) => draw(r, frame, frame)));
  box.replaceChildren(page);
  fitPreview(box, frame);
}

export function fitPreview(box, frame) {
  const scale = Math.min(1, box.clientWidth / frame[2]);
  box.firstChild.style.zoom = scale;
}
