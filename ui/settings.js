// The page of the settings: each a line with its name, what it does and, on the right, how it is now.
import { icon } from './icons.js';
import { locale, say } from './language.js';

const LANGUAGES = { en: 'English', it: 'Italiano' };

/** Gives back what brings the lines up to date with what Chisel says. */
export function settings({ $, el, post, toast, useBox, onQuit }) {
  const ask = async (path) => {
    const r = await post(path);
    if (r?.ok) return true;
    toast((await r?.text()) || say('Chisel isn’t answering: open it again'));
    return false;
  };
  const row = (name, words, ...controls) => el('div', { className: 'setting' }, el('div', {}, el('b', { textContent: name }), el('p', { textContent: words })), el('div', { className: 'control' }, ...controls));
  /** A switch. The whole line turns it, and it goes back if the change can't be made. */
  function onOff(name, words, change) {
    const input = el('input', { type: 'checkbox', role: 'switch', className: 'switch', async onchange() {
      if ((await change(input.checked)) === false) input.checked = !input.checked;
    } });
    return { input, line: el('label', { className: 'setting' }, el('span', {}, el('b', { textContent: name }), el('small', { textContent: words })), input) };
  }
  const button = (sign, name, onclick, className = '') => el('button', { className: `choose ${className}`, onclick }, icon(sign), el('span', { textContent: name }));

  const language = el('span', { className: 'picks', role: 'group', ariaLabel: say('Language') }, ...Object.entries(LANGUAGES).map(([code, name]) => {
    const b = el('button', { textContent: name, ariaPressed: String(code === locale), async onclick() {
      if (code !== locale && (await ask(`/language/${code}`))) location.reload();
    } });
    b.lang = code;
    return b;
  }));
  const start = onOff(say('Start with Windows'), say('Your style is on as soon as the PC starts, with no windows.'), (on) => ask(`/autostart/${on ? 'on' : 'off'}`));
  const own = onOff(say('Open in its own window'), say('Without the tabs and bars of a browser. Once closed it takes no memory.'), (on) => ask(`/window/${on ? 'on' : 'off'}`));
  const inWindow = button('window', say('Open now'), () => ask('/window/open'));
  const tidy = onOff(say('Tidy up the CSS'), say('When you press Ctrl+S or leave the code, Prettier puts it in order.'), (on) => void (localStorage.autoformat = on ? 'on' : 'off'));
  tidy.input.checked = localStorage.autoformat !== 'off';
  const chart = onOff(say('Chart of the measures'), say('Size, margin, border and padding of what you are editing.'), (on) => void useBox(on));
  chart.input.checked = !localStorage.boxOff;

  // ---- Updates

  let about = {}; // { version, newer, auto, installed }
  const version = el('b');
  const state = el('p', { role: 'status' });
  const check = button('refresh', '', async () => {
    if (about.newer) return upgrade();
    check.disabled = true;
    state.textContent = say('Checking…');
    const m = await askUpdate('check');
    check.disabled = false;
    drawUpdate(m ?? about);
    if (m && !m.newer) state.textContent = say('It is the latest');
  });
  const auto = onOff(say('Update by itself'), say('It looks on GitHub once a day, and installs a new version when the editor is closed.'), async (on) => !!(await askUpdate(on ? 'on' : 'off')));
  function drawUpdate(m) {
    about = m;
    auto.input.checked = m.auto;
    version.textContent = say('Version {n}', { n: m.version });
    state.textContent = m.newer ? say('Version {n} is ready', { n: m.newer }) : say('No updates found so far');
    check.lastElementChild.textContent = m.newer ? say('Update') : say('Check for updates');
    $('upgrade').hidden = !m.newer;
    $('upgrade').lastElementChild.textContent = say('Update to {n}', { n: m.newer });
  }
  async function askUpdate(what) {
    const r = await post(`/update/${what}`);
    if (!r?.ok) return toast((await r?.text()) || say('Chisel isn’t answering: open it again')), null;
    const m = await r.json();
    drawUpdate(m);
    return m;
  }
  let updating = false;
  async function upgrade() {
    if (!about.installed) return void open('https://github.com/rkarmaaa/chisel/releases/latest', '_blank', 'noopener');
    toast(say('Downloading the new version. The taskbar goes back to normal for a few seconds.'));
    updating = $('upgrade').disabled = check.disabled = true;
    if (!(await askUpdate('install'))) updating = $('upgrade').disabled = check.disabled = false;
  }
  $('upgrade').onclick = upgrade;

  const file = el('p', { className: 'path' });
  const github = el('a', { className: 'choose', href: 'https://github.com/rkarmaaa/chisel', target: '_blank', rel: 'noopener' }, icon('link'), 'GitHub');
  const quit = button('power', say('Close Chisel'), async () => {
    quit.disabled = true;
    await post('/quit');
    onQuit();
  });
  const part = (name, ...lines) => el('section', {}, el('h3', { textContent: name }), ...lines);
  $('setting-list').append(
    part(say('General'), row(say('Language'), say('Of the editor, the icon beside the clock and the messages.'), language), start.line, own.line, row(say('The editor in a window'), say('This page, in the window of Chisel.'), inWindow)),
    part(say('Editor'), tidy.line, chart.line),
    part(say('Updates'), el('div', { className: 'setting' }, el('div', {}, version, state), el('div', { className: 'control' }, check)), auto.line),
    part('Chisel',
      el('div', { className: 'setting' }, el('div', {}, el('b', { textContent: say('Your style') }), file), el('div', { className: 'control' }, button('folder', say('Show the file'), () => ask('/reveal')))),
      row(say('Source code'), say('Free and open: news, questions and problems are there.'), github),
      row(say('Turn everything off'), say('The taskbar and Start go back to how Windows has them. You can close this page any time: the style stays on.'), quit)),
  );
  if (new URLSearchParams(location.search).has('window')) inWindow.closest('.setting').remove();

  return {
    /** What Chisel has, when the page opens. */
    start(m) {
      start.input.checked = m.autostart;
      own.input.checked = m.window;
      file.textContent = m.file;
      drawUpdate(m.update);
    },
    drawUpdate,
    get tidy() { return tidy.input.checked; },
    showChart: (on) => (chart.input.checked = on),
    get updating() { return updating; },
    get version() { return about.version; },
  };
}
