// The parts people style, each listed once however many times it appears on the bar.
// `sel` is what gets written to the CSS; `show` picks the groups of controls that make sense.

/** States an element can be styled in, with the words for app buttons and for the tray. */
export const STATES = {
  active: ['Attiva', 'Aperto'],
  hover: ['Mouse sopra'],
  pressed: ['Premuta', 'Premuto'],
  running: ['Aperta'],
  closed: ['Non aperta'],
  attention: ['Chiede attenzione'],
  error: ['Errore'],
  paused: ['In pausa'],
  completed: ['Completata'],
};
const APP = ['active', 'hover', 'pressed', 'running', 'closed', 'attention'];
const DOT = ['active', 'hover', 'attention', 'error', 'paused', 'completed'];
const TRAY = ['active', 'hover', 'pressed'];

/** `TaskListButton #Icon` + `active` → `TaskListButton:active #Icon` */
export const withState = (selector, state) => (state ? selector.replace(/^\S+/, (first) => `${first}:${state}`) : selector);

export const CATALOG = [
  ['Barra', [
    { name: 'Sfondo della barra', icon: 'bar', sel: '#BackgroundFill', show: ['fill', 'glass', 'look'] },
    { name: 'Linea superiore', icon: 'line', sel: '#BackgroundStroke', show: ['fill', 'size', 'look'] },
  ]],
  ['App', [
    { name: 'Pulsanti delle app', icon: 'app', sel: 'TaskListButton', show: ['fill', 'glass', 'border', 'space', 'move', 'look'], single: true, states: APP },
    { name: 'Icone delle app', icon: 'image', sel: 'TaskListButton #Icon', show: ['image', 'icon', 'move', 'look'], single: true, states: APP },
    { name: 'Indicatore di app aperta', icon: 'dot', sel: '#RunningIndicator', show: ['fill', 'border', 'size', 'look'], states: DOT },
    { name: 'Pulsante Start', icon: 'start', sel: '#LaunchListButton', show: ['fill', 'glass', 'border', 'space', 'move', 'look'], states: APP.slice(0, 3) },
    { name: 'Icona Start', icon: 'image', sel: '#LaunchListButton #Icon', show: ['icon', 'move', 'look'], states: APP.slice(0, 3) },
  ]],
  ['Area di notifica', [
    { name: 'Tutti i testi e i simboli', icon: 'text', sel: 'SystemTrayFrame', show: ['text', 'fill', 'look'] },
    { name: 'Sfondo dell\'area', icon: 'bar', sel: '#SystemTrayFrameGrid', show: ['fill', 'border', 'space', 'look'] },
    { name: 'Orologio e notifiche', icon: 'bell', sel: '#NotificationCenterButton', show: ['text', 'fill', 'border', 'space', 'move', 'look'], states: TRAY, tray: true },
    { name: 'Ora', icon: 'clock', sel: '#TimeInnerTextBlock', show: ['text', 'look'], states: TRAY, tray: true },
    { name: 'Data', icon: 'date', sel: '#DateInnerTextBlock', show: ['text', 'look'], states: TRAY, tray: true },
    { name: 'Rete e volume', icon: 'volume', sel: '#ControlCenterButton', show: ['text', 'fill', 'border', 'space', 'move', 'look'], states: TRAY, tray: true },
    { name: 'Simboli di rete e volume', icon: 'volume', sel: '#ControlCenterButton #InnerTextBlock', show: ['text', 'move', 'look'], states: TRAY, tray: true },
    { name: 'Freccia icone nascoste', icon: 'chevron', sel: 'ChevronIconView', show: ['text', 'fill', 'border', 'move', 'look'], states: TRAY, tray: true },
    { name: 'Lingua della tastiera', icon: 'keyboard', sel: '#NonActivatableStack', show: ['text', 'look'] },
    { name: 'Icone delle app', icon: 'image', sel: 'NotifyIconView', show: ['fill', 'border', 'space', 'move', 'look'], states: TRAY, tray: true },
    { name: 'Riquadro delle icone nascoste', icon: 'tray', sel: '#OverflowFlyoutBackgroundBorder', show: ['fill', 'glass', 'border', 'look'] },
    { name: 'Mostra desktop', icon: 'desktop', sel: '#ShowDesktopStack', show: ['size', 'look'] },
  ]],
];

export const short = (type) => type.split('.').at(-1);

/** Does a “Type #name” selector match? `path` goes from the root to the element itself. */
export function matches(selector, path) {
  const parts = selector.split(' ').map((p) => p.match(/^([\w-]*)(?:#([\w-]+))?$/)).filter(Boolean);
  const fits = (n, [, type, id]) => (!type || short(n.ty) === type) && (!id || n.id === id);
  let at = path.length - 1;
  if (!fits(path[at], parts.at(-1))) return false;
  for (const part of parts.slice(0, -1).reverse()) {
    do at--; while (at >= 0 && !fits(path[at], part));
    if (at < 0) return false;
  }
  return true;
}

/** “Chrome - 2 finestre in esecuzione” → “Chrome”: the count changes, the name doesn't. */
export const appName = (title) => title.split(/ - |\n/)[0].replace(/ (bloccato|pinned)$/, '').replaceAll('"', '');
