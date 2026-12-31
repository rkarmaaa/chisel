// The genie effect as a small drawing, with the same curve as crates/host/src/genie.rs.

const ease = (t) => ((t = Math.min(1, Math.max(0, t))), t * t * (3 - 2 * t));
const between = (a, b, t) => a + (b - a) * t;

/** Where a point of a window is at a moment from 0 to 1. `u` and `v` go from 0 to 1 across the window and down it. */
export function bend(from, to, time, u, v) {
  const [neck, run] = [ease(time / 0.45), ease((time - 0.25) / 0.75)];
  const [top, bottom] = [between(from.top, to.top, run), between(from.bottom, to.top, neck)];
  const y = between(top, bottom, v);
  const near = neck * ease((y - from.top) / (to.top - from.top));
  const inside = (to.right - to.left) / 4;
  return [between(between(from.left, to.left + inside, near), between(from.right, to.right - inside, near), u), y];
}

/** The outline of a piece of the window, from one corner to the opposite one. */
export function outline(from, to, time, [left, top, right, bottom], steps = 14) {
  const side = (u) => Array.from({ length: steps + 1 }, (_, i) => bend(from, to, time, u, between(top, bottom, i / steps)));
  return `M${[...side(left), ...side(right).reverse()].map((p) => p.map((n) => n.toFixed(1)).join(' ')).join('L')}Z`;
}

const FROM = { left: 58, top: 16, right: 214, bottom: 104 };
const TO = { left: 151, top: 139, right: 169, bottom: 157 };
const REST = 900; // ms it stays still, both open and gone
const BACK = 220; // ms it takes to return, as Windows does it
// Each a class and the piece of the window it takes.
const PIECES = [['pane', [0, 0, 1, 1]], ['top', [0, 0, 1, 0.14]], ['mark', [0.06, 0.26, 0.36, 0.84]], ['text', [0.44, 0.28, 0.92, 0.35]], ['text', [0.44, 0.45, 0.84, 0.52]], ['text', [0.44, 0.62, 0.9, 0.69]]];

/** Draws in an `<svg>` and moves only while it is on screen. `long` gives the milliseconds of the effect. */
export function drawing(svg, long) {
  svg.setAttribute('viewBox', '0 0 280 160');
  // Nothing in here comes from the person or from a style.
  svg.innerHTML = `<path class="bar" d="M0 136h280v24H0z"/>${[111, 131, 151, 171].map((x) => `<rect class="${x === TO.left ? 'app own' : 'app'}" x="${x}" y="139" width="18" height="18" rx="4"/>`).join('')}<g>${PIECES.map(([name]) => `<path class="${name}"/>`).join('')}</g>`;
  const [group, paths] = [svg.querySelector('g'), [...svg.querySelectorAll('g path')]];
  let [began, frame, seen, paused] = [0, 0, false, matchMedia('(prefers-reduced-motion: reduce)').matches];

  const show = (time, there = 1) => {
    group.style.opacity = there;
    paths.forEach((p, i) => p.setAttribute('d', outline(FROM, TO, time, PIECES[i][1])));
  };
  const step = (now) => {
    began ||= now;
    const at = now - began - REST;
    if (at < long()) show(at / long());
    else if (at < long() + REST) show(1, 0);
    else if (at < long() + REST + BACK) show(0, (at - long() - REST) / BACK);
    else began = now;
    frame = requestAnimationFrame(step);
  };
  const follow = () => {
    cancelAnimationFrame(frame);
    if (seen && !paused) frame = requestAnimationFrame(step);
  };
  new IntersectionObserver(([e]) => {
    seen = e.isIntersecting;
    follow();
  }).observe(svg);
  show(paused ? 0.45 : 0);

  return {
    get paused() { return paused; },
    pause(on) {
      paused = on;
      began = 0;
      follow();
      // Stopped, it shows the effect halfway.
      if (on) show(0.45);
    },
    /** From the start, to see a change at once. */
    again() { began = performance.now() - REST; },
  };
}
