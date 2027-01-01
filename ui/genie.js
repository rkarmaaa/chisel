// The curve of the genie effect, the same as in crates/host/src/genie.rs, for its drawing.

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
