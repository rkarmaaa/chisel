// The menu of themes: the user's own, saved by Chisel as files, and the included ones.
import { say } from './language.js';
import { rules } from './sheet.js';
import { exportTheme, freeName, included, isTheme, localFiles, look, readTheme, sameStyle, THEMES } from './themes.js';

const DOTS = ['#ff6b5e', '#ffcb3d', '#3ad0a2', '#6f97ff'];

export function themeMenu({ $, el, icon, post, toast, showBy, read, write }) {
  let own = []; // { file, name, css, imported }
  let done = null; // what to do with the name being typed
  let next = null; // the theme waiting for an answer about unsaved changes

  const taken = (but) => [...THEMES, ...own].filter((t) => t !== but).map((t) => t.name);
  const send = async (path, m) => {
    const r = await post(path, JSON.stringify(m));
    if (r?.ok) return r.text();
    toast((await r?.text()) || say('Chisel isn’t answering: open it again'));
    return null;
  };

  async function load() {
    const r = await fetch('/themes', { headers: { 'X-Chisel': '1' } }).catch(() => null);
    if (r?.ok) own = (await r.json()).map((t) => ({ file: t.file, ...readTheme(t.css, t.file.replace(/\.css$/, '')) }));
    draw();
  }

  /** The style in use, seen as a theme: which one it comes from, and whether it is safe there. */
  function current() {
    const css = read();
    const name = readTheme(css, '').name;
    const mine = own.find((t) => t.name === name) ?? own.find((t) => sameStyle(t.css, css));
    const from = mine ?? included(name);
    const saved = from ? isTheme(from, css) : !rules(css).some((r) => r.decls.length);
    return { css, mine, from, saved };
  }

  function draw() {
    const [open, home] = [$('themes').matches(':popover-open'), !$('home').hidden];
    if (!open && !home) return;
    const { mine, from, saved } = current();
    if (home) $('home-themes').replaceChildren(...[...own, ...THEMES].map((t) => row(t, t === (mine ?? from), false)));
    if (!open) return;
    $('current-name').textContent = from?.name ?? say('Current style');
    $('current-state').textContent = !from ? (saved ? say('empty') : say('not one of your themes')) : saved ? say('in use') : say('changed, not saved in the theme');
    $('update').hidden = !mine || saved;
    $('own').replaceChildren(...(own.length ? own.map((t) => row(t, t === mine)) : [el('p', {}, say('None yet. Save the current style or import a theme.'))]));
    $('included').replaceChildren(...THEMES.map((t) => row(t, t === from)));
  }

  function row(t, used, actions = t.file) {
    const { bar, app, on, r } = look(t.css);
    const strip = el('i');
    strip.style.background = bar;
    for (const d of DOTS) {
      const b = el('b');
      b.style.cssText = `--dot:${d};--on:${on};background:${app};border-radius:${Math.min(r, 10)}px`;
      strip.append(b);
    }
    const name = el('b', {}, t.name, t.imported ? el('small', {}, say('imported')) : null);
    const use = el('button', { className: 'theme', title: say('Apply “{name}”', t), onclick: () => ask(t) }, name, el('span', { className: 'mini' }, strip));
    use.setAttribute('aria-current', String(used));
    if (!actions) return el('div', {}, use);
    const more = el('button', { ariaLabel: say('More about “{name}”', t), title: say('Rename, update, export, delete'), onclick: () => openActions(t, more) }, icon('more'));
    return el('div', {}, use, more);
  }

  // ---- Changing theme without losing work

  function ask(t) {
    const { saved, from } = current();
    if (saved) return apply(t);
    next = t;
    $('themes').showPopover();
    $('leaving').firstElementChild.textContent = from ? say('You changed “{name}” and didn’t save it.', from) : say('The current style is not one of your themes.');
    show('leaving');
    $('leave-save').focus();
  }
  function apply(t) {
    write(t.css);
    show('current');
    $('themes').hidePopover();
    toast(say('Theme “{name}” applied. Ctrl+Z to go back.', t));
  }
  $('leave').onclick = () => apply(next);
  $('stay').onclick = () => show('current');
  $('leave-save').onclick = async () => {
    const { mine, from } = current();
    if (await (mine ? update(mine) : create(from?.name ?? say('My theme')))) apply(next);
  };

  // ---- Saving

  async function create(wanted, css = read(), imported = false) {
    const name = freeName(wanted, taken());
    const text = exportTheme(name, css, imported);
    const file = await send('/theme/save', { name, css: text });
    if (file === null) return null;
    const t = { file, name, css: text, imported };
    own.push(t);
    return t;
  }
  async function update(t) {
    const css = exportTheme(t.name, read(), t.imported);
    if ((await send('/theme/save', { file: t.file, css })) === null) return false;
    t.css = css;
    // The style names its theme, so that it is recognized the next time.
    write(css);
    draw();
    return true;
  }

  $('update').onclick = async () => {
    const { mine } = current();
    if (await update(mine)) toast(say('Theme “{name}” updated', mine));
  };
  $('save-new').onclick = () => {
    const { from } = current();
    askName(freeName(from?.name ?? say('My theme'), taken()), async (name) => {
      const t = await create(name);
      if (!t) return;
      write(t.css);
      toast(say('Theme “{name}” saved', t));
    });
  };

  function askName(name, then) {
    done = then;
    $('theme-name').value = name;
    show('naming');
    $('theme-name').select();
  }
  $('naming').onsubmit = async (e) => {
    e.preventDefault();
    if (!$('theme-name').value.trim()) return $('theme-name').focus();
    await done($('theme-name').value);
    show('current');
    draw();
  };
  $('naming-stop').onclick = () => show('current');

  /** One line at the top at a time: the current style, a name to type, or a question. */
  const show = (id) => ['current', 'naming', 'leaving'].forEach((k) => ($(k).hidden = k !== id));

  // ---- One theme's own menu

  function openActions(t, mark) {
    const menu = $('theme-actions');
    const item = (i, label, onclick) => el('button', { onclick }, icon(i), label);
    const pick = (then) => () => {
      menu.hidePopover();
      then();
    };
    let sure = false;
    const remove = item('trash', say('Delete'), async () => {
      if (!sure) {
        sure = true;
        return void (remove.lastChild.textContent = say('Delete forever'));
      }
      menu.hidePopover();
      if ((await send('/theme/delete', { file: t.file })) === null) return load();
      own = own.filter((o) => o !== t);
      draw();
      toast(say('Theme “{name}” deleted. The taskbar stays as it is.', t));
    });
    menu.replaceChildren(
      item('save', say('Replace with the current style'), pick(async () => {
        if (await update(t)) toast(say('Theme “{name}” updated', t));
      })),
      item('edit', say('Rename'), pick(() => askName(t.name, (name) => rename(t, name)))),
      item('export', say('Export'), pick(() => download(t.name, t.css))),
      remove,
    );
    showBy(menu, mark);
  }

  async function rename(t, wanted) {
    const name = freeName(wanted, taken(t));
    const css = exportTheme(name, t.css, t.imported);
    if ((await send('/theme/save', { file: t.file, css })) === null) return;
    const used = current().mine === t;
    Object.assign(t, { name, css });
    if (used) write(exportTheme(name, read(), t.imported));
  }

  // ---- Files

  function download(name, css) {
    const link = el('a', { href: URL.createObjectURL(new Blob([exportTheme(name, css)], { type: 'text/css' })), download: `${name.replace(/[\\/:*?"<>|]/g, '')}.css` });
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
    const files = localFiles(css);
    toast(files.length ? say(files.length === 1 ? 'Theme exported. It uses a picture of this PC: elsewhere it won’t show.' : 'Theme exported. It uses {n} pictures of this PC: elsewhere they won’t show.', { n: files.length }) : say('Theme exported'));
  }
  $('export').onclick = () => download(current().from?.name ?? say('My theme'), read());

  async function openFile(file) {
    if (!file) return;
    if (file.size > 1e6) return toast(say('The file is too big to be a theme'));
    const t = readTheme(await file.text(), file.name.replace(/\.css$/i, ''));
    if (!rules(t.css).some((r) => r.closed)) return toast(say('This file has no style in it'));
    await load();
    const made = await create(t.name, t.css, true);
    if (!made) return;
    draw();
    ask(made);
  }
  $('import').onclick = () => $('theme-file').click();
  $('theme-file').onchange = () => {
    const [file] = $('theme-file').files;
    $('theme-file').value = '';
    openFile(file);
  };
  addEventListener('dragover', (e) => e.preventDefault());
  addEventListener('drop', (e) => {
    e.preventDefault();
    openFile(e.dataTransfer.files[0]);
  });

  $('themes').addEventListener('toggle', (e) => {
    if (e.target !== $('themes')) return;
    if (e.newState !== 'open') return show('current');
    draw();
    load();
  });
  load();
  return { draw };
}
