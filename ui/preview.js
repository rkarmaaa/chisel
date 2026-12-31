// Draws the Start menu from what Chisel reads of its elements, because the real one closes as
// soon as the editor gets a click. Pointing at it and choosing is up to app.js, which draws in `.marks`.
import { icon } from './icons.js';

export const AROUND = 12; // how much of the desktop shows around the menu, as much as Windows leaves

const place = (n, from) => `left:${n.r[0] - from[0]}px;top:${n.r[1] - from[1]}px;width:${n.r[2]}px;height:${n.r[3]}px;`;
const ask = (kind, name = '') => `/picture/${kind}/${encodeURIComponent(name)}`;

/** The specks of `grain`, made the way the taskbar gets them. */
let specks;
function grain(amount) {
  if (!specks) {
    const c = Object.assign(document.createElement('canvas'), { width: 128, height: 128 });
    const p = c.getContext('2d');
    const all = p.createImageData(128, 128);
    for (let i = 0; i < all.data.length; i += 4) all.data.set([...Array(3).fill(Math.random() < 0.5 ? 0 : 255), Math.random() * 255], i);
    p.putImageData(all, 0, 0);
    specks = c.toDataURL();
  }
  const e = document.createElement('i');
  e.style.cssText = `background:url(${specks});opacity:${amount};`;
  return e;
}

function picture(image, [, , width, height]) {
  if (image.person) return icon('user');
  // Icons of apps can come with the space around them.
  const side = image.app && Math.min(width, height) > 48 ? 32 : 0;
  const img = Object.assign(document.createElement('img'), { alt: '', draggable: false });
  if (side) img.style.cssText = `width:${side}px;height:${side}px;`;
  img.onerror = () => img.replaceWith(Object.assign(document.createElement('b'), { style: img.style.cssText }));
  img.src = image.svg ? `data:image/svg+xml,${encodeURIComponent(image.svg)}` : image.file ? ask('file', decodeURI(image.file)) : ask('icon', image.app ?? '');
  return img;
}

function draw(n, from, frame) {
  const e = document.createElement('div');
  e.dataset.h = n.h;
  let css = place(n, from);
  let inner = n.r;
  // Without a style of ours, this is Windows' own translucent material.
  const glass = n.glass ?? (n.acrylic && { blur: 40, saturation: 1.5 });
  if (n.back) {
    const back = n.back.startsWith('file:') ? `url("${ask('file', decodeURI(n.back))}") center / cover` : n.acrylic ? `color-mix(in srgb, ${n.back} 84%, transparent)` : n.back;
    css += `background:${back};`;
  }
  if (glass && (glass.blur || glass.saturation !== 1)) css += `backdrop-filter:blur(${glass.blur}px) saturate(${glass.saturation});`;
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
  e.style.cssText = css;
  if (n.glass?.grain) e.append(grain(n.glass.grain));
  if (n.image) {
    e.className = n.image.person ? 'picture person' : 'picture';
    e.append(picture(n.image, n.r));
  }
  e.append(...(n.c ?? []).map((c) => draw(c, inner, frame)));
  return e;
}

/** Fills `box`, `frame` being the part of the window to show, as [x, y, width, height]. */
export function drawPreview(box, roots, frame, real) {
  const page = document.createElement('div');
  const [w, h] = [frame[2] + AROUND * 2, frame[3] + AROUND * 2];
  page.style.cssText = `width:${w}px;height:${h}px;`;
  // The wallpaper lies where it does on the screen, so what shows through the menu is right.
  const [, , width, height] = roots.find((r) => r.r[2] > frame[2])?.r ?? [0, 0, w, h];
  const wall = document.createElement('div');
  wall.className = 'wall';
  wall.style.cssText = `left:${AROUND - frame[0]}px;top:${h - height}px;width:${Math.max(w, width)}px;height:${Math.max(h, height + 48)}px;background-image:url(${ask('wallpaper')}),linear-gradient(120deg,#3c4048,#23252a);`;
  const from = [frame[0] - AROUND, frame[1] - AROUND];
  page.append(wall, ...roots.map((r) => draw(r, from, frame)));
  const marks = document.createElement('div');
  marks.className = 'marks';
  page.append(marks);
  // The same pictures come from the browser's memory, so the place in the page is all there is to keep.
  const [x, y] = [box.scrollLeft, box.scrollTop];
  box.replaceChildren(page);
  fitPreview(box, frame, real);
  box.scrollTo(x, y);
}

/** The whole menu in the room there is, or as big as it is on the screen. Returns the scale. */
export function fitPreview(box, frame, real) {
  const scale = real ? 1 : Math.min(1, box.clientWidth / (frame[2] + AROUND * 2), box.clientHeight / (frame[3] + AROUND * 2));
  box.firstChild.style.zoom = scale;
  // Outlines and names keep their size whatever the scale.
  box.firstChild.style.setProperty('--px', `${1 / scale}px`);
  return scale;
}
