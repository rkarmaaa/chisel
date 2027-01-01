// The drawings beside the main features: grey outlines in a square of 120 that move forever. How far each has come is a
// part of its round, from 0 to 1, where 1 looks exactly like 0. One clock serves them all, and only those on screen are drawn.
import { outline } from './genie.js';

const TURN = 2 * Math.PI;
const clamp = (n) => Math.min(1, Math.max(0, n));
const ease = (t) => ((t = clamp(t)), t * t * (3 - 2 * t));
/** From 0 to 1 between the moments `a` and `b` of a round, and back between `c` and `d`. */
const there = (t, a, b, c, d) => clamp((t - a) / (b - a)) - clamp((t - c) / (d - c));

/** How much an icon grows `far` from the pointer, from 0 to 1, as in crates/tap/src/extras.rs. */
export const swell = (far) => (1 + Math.cos(Math.PI * Math.min(1, Math.abs(far)))) / 2;

const FROM = { left: 18, top: 14, right: 102, bottom: 70 };
const TO = { left: 52, top: 92, right: 68, bottom: 108 };
const REST = 420; // ms a window stays still, both open and gone

const line = (c, d) => c.stroke(new Path2D(d));
const box = (c, x, y, w, h = w, r = w * 0.26) => {
  c.beginPath();
  c.roundRect(x, y, w, h, r);
  c.stroke();
};
/** What is drawn from here on lies over the rest inside this shape. */
const cover = (c, x, y, w, h, r) => {
  c.save();
  c.globalCompositeOperation = 'destination-out';
  c.beginPath();
  c.roundRect(x, y, w, h, r);
  c.fill();
  c.restore();
};
const mix = (a, b, t) => a + (b - a) * t;

/** A window that goes and comes back in `long` ms each way, resting between: the length of a round and how far it is gone. */
const journey = (long) => {
  const all = 2 * (long + REST);
  return { all, gone: (t) => there(t * all, REST / 2, REST / 2 + long, REST * 1.5 + long, REST * 1.5 + 2 * long) };
};

// Each has how long a round takes, in ms, and what it shows at a part of it.
export const DRAWINGS = {
  genie: ({ long }) => ({
    lasts: () => journey(long()).all,
    show(c, t) {
      const time = journey(long()).gone(t);
      for (const x of [28, 52, 76]) box(c, x, 92, 16);
      // It melts into its button rather than vanish there.
      c.globalAlpha = 1 - ease((time - 0.9) / 0.1);
      line(c, outline(FROM, TO, time, [0, 0, 1, 1]));
      line(c, outline(FROM, TO, time, [0, 0.2, 1, 0.2], 1));
    },
  }),
  zoom: ({ long }) => ({
    lasts: () => 2 * (long() + REST * 1.6),
    show(c, t) {
      const [ms, rest] = [long(), REST * 1.6];
      const all = 2 * (ms + rest);
      // As in crates/host/src/zoom.rs: off at once, then slower and slower.
      const out = (n) => 1 - (1 - clamp(n)) ** 4;
      const big = out((t * all - rest / 2) / ms) - out((t * all - rest * 1.5 - ms) / ms);
      const [x, y, w, h] = [mix(32, 10, big), mix(37, 24, big), mix(56, 100, big), mix(34, 66, big)];
      box(c, 10, 24, 100, 66, 6);
      for (const i of [46, 57, 68]) box(c, i, 80, 6);
      cover(c, x, y, w, h, mix(3, 6, big));
      box(c, x, y, w, h, mix(3, 6, big));
      line(c, `M${x} ${y + 9}h${w}`);
      line(c, 'M48 102h24M60 90v12');
    },
  }),
  dock: ({ size }) => ({
    lasts: () => 4200,
    show(c, t) {
      const x = 60 - 48 * Math.cos(t * TURN);
      const most = size() / 100 - 1;
      for (let i = 0; i < 4; i++) {
        const middle = 24 + i * 24;
        const far = Math.max(-1, Math.min(1, (middle - x) / 54));
        const side = 14 * (1 + most * swell(far));
        // Icons grow from the edge they stand on.
        box(c, middle + 6 * most * Math.sin(Math.PI * far) - side / 2, 62 - side, side);
      }
      line(c, 'M8 69h104');
      c.translate(x, 78);
      line(c, 'm0 0 0 13 3.400-3 2.300 5 2.300-1-2.300-5h4.300z');
    },
  }),
  bin: ({ line: divider }) => ({
    lasts: () => 2600,
    show(c, t) {
      box(c, 8, 60, 18);
      box(c, 34, 60, 18);
      if (divider()) line(c, 'M64 58v22');
      line(c, 'm77 62 2 21a3 3 0 0 0 3 2.700h15a3 3 0 0 0 3-2.700l2-21');
      const open = ease(there(t, 0.08, 0.34, 0.56, 0.86));
      const fall = clamp((t - 0.16) / 0.42);
      c.save();
      c.globalAlpha = ease((t - 0.14) / 0.12) * (1 - ease((t - 0.52) / 0.06));
      c.translate(0, 14 + 54 * fall * fall);
      c.translate(89, 6);
      c.rotate(0.5 * fall);
      box(c, -4.5, -6, 9, 11, 1.5);
      c.restore();
      c.translate(105, 62);
      c.rotate(open * 0.75);
      c.translate(-105, -62);
      line(c, 'M74 62h31M84 62v-4h11v4');
    },
  }),
  monitors: () => ({
    lasts: () => 5200,
    show(c, t) {
      box(c, 8, 34, 66, 42, 4);
      box(c, 84, 28, 28, 48, 4);
      line(c, 'M33 86h16M41 76v10M92 86h12M98 76v10');
      // First one bar goes and comes back, then the other.
      for (const [d, from] of [['M84 68h28', 0], ['M8 68h66', 0.5]]) {
        const away = ease(there(t - from, 0.06, 0.2, 0.3, 0.44));
        c.save();
        c.globalAlpha = 1 - away;
        c.translate(0, away * 8);
        line(c, d);
        c.restore();
      }
    },
  }),
};

const EVERY = 1000 / 60 - 2; // ms between two pictures at most, also on the screens that could show more
const shown = new Set();
let last = 0;
function tick(now) {
  if (!shown.size) return void (last = 0);
  requestAnimationFrame(tick);
  if (now - last < EVERY) return;
  // After a while out of sight they go on from where they were.
  const by = last ? Math.min(100, now - last) : 0;
  last = now;
  shown.forEach((draw) => draw(by));
}

/** One of the drawings. `about` holds what it has to follow, each as a function. */
export function drawing(name, about = {}) {
  const canvas = document.createElement('canvas');
  canvas.className = 'drawing';
  canvas.ariaHidden = 'true';
  const c = canvas.getContext('2d');
  const d = DRAWINGS[name](about);
  let [at, color, scale] = [0, '', 1];
  const draw = (by) => {
    at = (at + by / d.lasts()) % 1;
    c.setTransform(1, 0, 0, 1, 0, 0);
    c.clearRect(0, 0, canvas.width, canvas.height);
    c.setTransform(scale, 0, 0, scale, 0, 0);
    c.globalAlpha = 1;
    c.strokeStyle = color;
    c.lineWidth = (1.7 * devicePixelRatio) / scale;
    c.lineCap = c.lineJoin = 'round';
    d.show(c, at);
  };
  const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
  /** As many dots as the screen has there, in the grey of now. */
  const fit = () => {
    const side = Math.round(canvas.clientWidth * devicePixelRatio);
    if (!side) return;
    if (canvas.width !== side) canvas.width = canvas.height = side;
    scale = side / 120;
    color = getComputedStyle(canvas).color;
    if (still) at = 0.3;
    draw(0);
  };
  new ResizeObserver(fit).observe(canvas);
  matchMedia('(prefers-color-scheme: light)').addEventListener('change', fit);
  new IntersectionObserver(([e]) => {
    if (still) return;
    const first = !shown.size && !last;
    shown[e.isIntersecting ? 'add' : 'delete'](draw);
    if (e.isIntersecting && first) requestAnimationFrame(tick);
  }).observe(canvas);
  return canvas;
}
