// The main features of the dashboard. They aren't a matter of style: they stay whatever the theme, and Chisel keeps them
// beside it.
import { drawing } from './drawings.js';
import { say } from './language.js';
import { slider } from './slider.js';

const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
/** The values of `old` that are different in `next`. */
export const changed = (old, next) => Object.fromEntries(Object.entries(old).filter(([name, value]) => !same(value, next[name])));

export function features({ $, el, icon, post, toast, showBy, onChange }) {
  /** Asks Chisel for a change. Says whether it was made. */
  async function ask(path, value) {
    const r = await post(path, value === undefined ? '' : JSON.stringify(value));
    if (!r?.ok) toast((await r?.text()) || say('Can’t change this setting'));
    else if (known) {
      const before = changed(known, now());
      known = now();
      if (Object.keys(before).length) onChange(before);
    }
    return !!r?.ok;
  }
  /** A tick that changes something at once, and goes back if it can't. */
  function tick(name, change, sign) {
    const input = el('input', { type: 'checkbox', async onchange() {
      const on = input.checked;
      look();
      if (await change(on)) return;
      input.checked = !on;
      look();
    } });
    return { input, label: el('label', { className: 'field section' }, input, sign && icon(sign), name) };
  }
  const main = [];
  /** What belongs to a feature is out of reach while it is off. */
  const look = () => main.forEach(({ on, row }) => row.classList.toggle('on', on.checked));

  /** One feature: its drawing, its tick with the controls beside it, a few words and what else there is to choose. */
  function feature(art, on, beside, words, ...more) {
    const row = el('section', { className: 'feature' }, art, el('div', {}, el('div', { className: 'top' }, on.label, ...beside), el('p', { textContent: words }), ...more));
    main.push({ on: on.input, row });
    return row;
  }

  // ---- The genie effect

  const genie = tick(say('Genie effect'), (on) => ask(`/genie/${on ? 'on' : 'off'}`), 'genie');
  const long = slider({ el, name: say('Duration'), min: 100, max: 1500, step: 10, usual: 420, unit: 'ms', onSet: (ms) => ask(`/genie/long/${ms}`) });
  const games = tick(say('Games and full screen apps'), (on) => ask(`/games/${on ? 'on' : 'off'}`));
  games.label.title = say('Told apart by themselves: those Windows and the game stores know, and what fills the screen');
  let skipped = [];
  const chips = el('span', { className: 'skipped' });
  async function skip(next) {
    const old = skipped;
    skipped = next;
    drawSkipped();
    if (await ask('/genie/skip', next)) return;
    skipped = old;
    drawSkipped();
  }
  const drawSkipped = () => chips.replaceChildren(...skipped.map((app) => el('button', { title: say('Don’t leave out {name} anymore', app), onclick: () => skip(skipped.filter((a) => a !== app)) }, app.name, icon('close'))));
  const add = el('button', { ariaHasPopup: 'menu', async onclick() {
    const r = await fetch('/genie/apps', { headers: { 'X-Chisel': '1' } }).catch(() => null);
    const apps = r?.ok ? (await r.json()).filter((a) => !skipped.some((s) => s.exe === a.exe)) : [];
    if (!apps.length) return toast(say('Open the app to leave out first, then try again'));
    const menu = $('skip-menu');
    menu.replaceChildren(...apps.map((a) => el('button', { role: 'menuitem', onclick() {
      menu.hidePopover();
      skip([...skipped, a]);
      add.focus();
    } }, a.name, el('small', { textContent: a.exe }))));
    showBy(menu, add);
  } }, icon('plus'), 'App');
  $('skip-menu').onkeydown = (e) => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (!step) return;
    e.preventDefault();
    const all = [...$('skip-menu').children];
    all[(all.indexOf(document.activeElement) + step + all.length) % all.length].focus();
  };

  // ---- Full screen and back

  const zoom = tick(say('Full screen transition'), (on) => ask(`/zoom/${on ? 'on' : 'off'}`), 'fullscreen');
  const zoomLong = slider({ el, name: say('Duration'), min: 80, max: 800, step: 10, usual: 280, unit: 'ms', onSet: (ms) => ask(`/zoom/long/${ms}`) });

  // ---- Icons that grow, and the bin

  const dock = tick(say('Magnify the icons'), (on) => ask('/extras/dock', on), 'size');
  const size = slider({ el, name: say('Magnification'), min: 110, max: 190, step: 5, usual: 150, unit: '%', onSet: (n) => ask('/extras/dockSize', n) });
  const bin = tick(say('Recycle Bin'), (on) => ask('/extras/bin', on), 'trash');
  const divider = tick(say('Divider on its left'), (on) => ask('/extras/binLine', on));
  const bins = binIcons({ el, icon, post, toast, ask });

  // ---- Monitors

  const screens = el('div', { className: 'screens' });
  const monitors = el('section', { className: 'feature on', hidden: true }, drawing('monitors'),
    el('div', {}, el('div', { className: 'top' }, el('h4', {}, icon('desktop'), say('Monitors'))), el('p', { textContent: say('Choose what the taskbar of each screen shows.') }), screens));
  let barsNow = () => [];
  function drawMonitors(list) {
    monitors.hidden = list.length < 2;
    const rows = list.map((m, i) => {
      const change = () => ask('/extras/bar', { id: m.id, hide: !shown.input.checked, arrow: arrow?.input.checked ?? false });
      const shown = tick(say('Taskbar'), async () => {
        const done = await change();
        keepOne();
        return done;
      });
      shown.input.checked = !m.hide;
      // Windows already has it on the main one.
      const arrow = m.primary ? null : tick(say('Hidden icons arrow'), change);
      if (arrow) arrow.input.checked = m.arrow;
      return { shown, arrow, row: el('div', {}, el('b', { textContent: m.primary ? say('Main') : say('Monitor {n}', { n: i + 1 }) }), el('small', { textContent: `${m.width} × ${m.height}` }), shown.label, arrow?.label) };
    });
    // The last bar there is can't be hidden.
    const keepOne = () => {
      const left = rows.filter((r) => r.shown.input.checked);
      rows.forEach((r) => (r.shown.input.disabled = left.length === 1 && left[0] === r));
    };
    keepOne();
    barsNow = () => list.map((m, i) => ({ ...m, hide: !rows[i].shown.input.checked, arrow: rows[i].arrow?.input.checked ?? m.arrow }));
    screens.replaceChildren(...rows.map((r) => r.row));
  }

  $('features').append(
    feature(drawing('genie', { long: () => long.value }), genie, [long.box], say('Windows slip into their button when you minimize them, and come out of it when you open them.'),
      el('div', { className: 'more' }, el('span', { textContent: say('Leave out') }), games.label, chips, add)),
    feature(drawing('zoom', { long: () => zoomLong.value }), zoom, [zoomLong.box], say('Windows grow to fill the screen and shrink back, instead of jumping from one size to the other.')),
    feature(drawing('dock', { size: () => size.value }), dock, [size.box], say('The icons of the taskbar grow as the mouse gets close, as in the Dock of a Mac.')),
    feature(drawing('bin', { line: () => divider.input.checked }), bin, [divider.label], say('The Recycle Bin after the last app: a click opens it, a right click empties it.'), bins.box),
    monitors,
  );

  // ---- Undo and redo

  const onOff = (path) => (on) => ask(`${path}/${on ? 'on' : 'off'}`);
  const box = ({ input }, send) => ({ get: () => input.checked, set: (on) => (input.checked = on), send });
  /** Each setting: how it is now, how to show another value and how to ask Chisel for it. */
  const settings = {
    genie: box(genie, onOff('/genie')),
    genieLong: { get: () => long.value, set: long.set, send: (ms) => ask(`/genie/long/${ms}`) },
    games: box(games, onOff('/games')),
    skipped: { get: () => skipped, set: (list) => { skipped = list; drawSkipped(); }, send: (list) => ask('/genie/skip', list) },
    zoom: box(zoom, onOff('/zoom')),
    zoomLong: { get: () => zoomLong.value, set: zoomLong.set, send: (ms) => ask(`/zoom/long/${ms}`) },
    dock: box(dock, (on) => ask('/extras/dock', on)),
    dockSize: { get: () => size.value, set: size.set, send: (n) => ask('/extras/dockSize', n) },
    bin: box(bin, (on) => ask('/extras/bin', on)),
    binLine: box(divider, (on) => ask('/extras/binLine', on)),
    binIcons: { get: bins.now, set: (icons) => bins.start({ binIcons: icons }), send: (icons) => ask('/extras/binIcons', icons) },
    monitors: {
      get: () => barsNow(),
      set: (list) => drawMonitors(list),
      send: (list, old) => Promise.all(list.filter((m, i) => !same(m, old[i])).map(({ id, hide, arrow }) => ask('/extras/bar', { id, hide, arrow }))),
    },
  };
  const now = () => structuredClone(Object.fromEntries(Object.entries(settings).map(([name, s]) => [name, s.get()])));
  let known = null; // the settings as Chisel has them

  return {
    /** Puts settings back as they were, and says how they have been until now. */
    restore(to) {
      const before = Object.fromEntries(Object.keys(to).map((name) => [name, known[name]]));
      for (const [name, value] of Object.entries(to)) settings[name].set(structuredClone(value));
      known = now();
      look();
      for (const [name, value] of Object.entries(to)) settings[name].send(value, before[name]);
      return before;
    },
    /** What Chisel has, when the page opens. */
    start(m) {
      genie.input.checked = m.genie;
      long.set(m.genieLong);
      games.input.checked = m.genieGames;
      skipped = m.genieSkipped;
      drawSkipped();
      zoom.input.checked = m.zoom;
      zoomLong.set(m.zoomLong);
      dock.input.checked = m.extras.dock;
      size.set(m.extras.dockSize);
      bin.input.checked = m.extras.bin;
      divider.input.checked = m.extras.binLine;
      bins.start(m.extras);
      drawMonitors(m.extras.monitors);
      known = now();
      look();
    },
  };
}

/** The two icons of the bin, one for each state it can be in: those of Windows, until the person gives a picture. */
function binIcons({ el, icon, post, toast, ask }) {
  const WINDOWS = 'windows';
  let now = { empty: WINDOWS, full: WINDOWS };
  async function use(next) {
    const old = now;
    now = { ...now, ...next };
    draw();
    if (await ask('/extras/binIcons', now)) return;
    now = old;
    draw();
  }
  const slots = [['empty', say('Empty')], ['full', say('Full')]].map(([state, name]) => {
    const file = el('input', { type: 'file', accept: '.png,.jpg,.jpeg,.webp,.gif,.bmp,.ico,.svg', hidden: true, onchange() {
      const [f] = file.files;
      file.value = '';
      take(f);
    } });
    const take = async (f) => {
      const path = f && (await keep(f, state));
      if (path) use({ [state]: path });
    };
    const picture = el('img', { alt: '', draggable: false });
    const words = el('small');
    const choose = el('button', { className: 'slot', title: say('Choose a picture, or drop it here'), onclick: () => file.click() }, picture, el('span', {}, name, words));
    choose.ondragover = (e) => e.preventDefault();
    choose.ondrop = (e) => {
      e.preventDefault();
      e.stopPropagation(); // elsewhere on the page a file is a theme
      take(e.dataTransfer.files[0]);
    };
    const back = el('button', { className: 'back', title: say('Back to the icon of Windows'), ariaLabel: say('Back to the icon of Windows'), onclick: () => use({ [state]: WINDOWS }) }, icon('close'));
    return { box: el('span', {}, choose, back, file), draw() {
      const own = now[state] !== WINDOWS;
      picture.src = own ? `/picture/file/${encodeURIComponent(now[state])}` : `/picture/bin/${state}`;
      words.textContent = own ? say('Your picture') : say('Windows icon');
      back.hidden = !own;
    } };
  });
  const draw = () => slots.forEach((s) => s.draw());
  /** Small enough for the bar, and always a PNG, which the bar can show. Chisel keeps it beside the style. */
  async function keep(f, state) {
    try {
      // The page lets in pictures of its own and those written in full.
      const src = await new Promise((done, failed) => Object.assign(new FileReader(), { onload: (e) => done(e.target.result), onerror: failed }).readAsDataURL(f));
      const img = Object.assign(new Image(), { src });
      await img.decode();
      const [w, h] = [img.naturalWidth || 128, img.naturalHeight || 128];
      const by = Math.min(1, 128 / Math.max(w, h));
      const page = new OffscreenCanvas(128, 128);
      const c = page.getContext('2d');
      c.imageSmoothingQuality = 'high';
      c.drawImage(img, (128 - w * by) / 2, (128 - h * by) / 2, w * by, h * by);
      const saved = await post(`/image/bin-${state}-${Date.now().toString(36)}.png`, await page.convertToBlob());
      if (saved?.ok) return (await saved.text()).replaceAll('\\', '/');
      toast((await saved?.text()) || say('Can’t copy the picture'));
    } catch {
      toast(say('This picture can’t be read'));
    }
    return null;
  }
  return { box: el('div', { className: 'slots' }, ...slots.map((s) => s.box)), start(extras) {
    now = { ...extras.binIcons };
    draw();
  }, now: () => now };
}
