// The parts people style, each listed once however many times it appears on the bar.
// `sel` is what gets written to the CSS; `show` picks the groups of controls that make sense.
// Size, margins and the like are offered wherever Windows has them, except in `hide`: tried
// on the bar, those change nothing there.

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
export const withState = (selector, state) => (state ? selector.replace(/^(StartMenu )?\S+/, (first) => `${first}:${state}`) : selector);

export const CATALOG = [
  ['Barra', [
    { name: 'Sfondo della barra', icon: 'bar', sel: '#BackgroundFill', show: ['fill', 'glass', 'look'] },
    { name: 'Linea superiore', icon: 'line', sel: '#BackgroundStroke', show: ['fill', 'size', 'look'] },
  ]],
  ['App', [
    { name: 'Pulsanti delle app', icon: 'app', sel: 'TaskListButton', hide: ['padding'], show: ['fill', 'glass', 'border', 'move', 'look'], single: true, states: APP },
    { name: 'Icone delle app', icon: 'image', sel: 'TaskListButton #Icon', hide: ['space'], show: ['image', 'icon', 'move', 'look'], single: true, states: APP },
    { name: 'Indicatore di app aperta', icon: 'dot', sel: '#RunningIndicator', show: ['fill', 'border', 'size', 'look'], states: DOT },
    { name: 'Pulsante Start', icon: 'start', sel: '#LaunchListButton', hide: ['padding', 'space'], show: ['fill', 'glass', 'border', 'move', 'look'], states: APP.slice(0, 3) },
    { name: 'Icona Start', icon: 'image', sel: '#LaunchListButton #Icon', hide: ['space'], show: ['icon', 'move', 'look'], states: APP.slice(0, 3) },
  ]],
  ['Area di notifica', [
    { name: 'Tutti i testi e i simboli', icon: 'text', sel: 'SystemTrayFrame', hide: ['glass', 'padding'], show: ['text', 'fill', 'look'] },
    { name: 'Sfondo dell\'area', icon: 'bar', sel: '#SystemTrayFrameGrid', show: ['fill', 'border', 'look'] },
    { name: 'Orologio e notifiche', icon: 'bell', sel: '#NotificationCenterButton', hide: ['padding'], show: ['text', 'fill', 'border', 'move', 'look'], states: TRAY, tray: true },
    { name: 'Ora', icon: 'clock', sel: '#TimeInnerTextBlock', hide: ['place'], show: ['text', 'look'], states: TRAY, tray: true },
    { name: 'Data', icon: 'date', sel: '#DateInnerTextBlock', hide: ['place'], show: ['text', 'look'], states: TRAY, tray: true },
    { name: 'Rete e volume', icon: 'volume', sel: '#ControlCenterButton', hide: ['padding'], show: ['text', 'fill', 'border', 'move', 'look'], states: TRAY, tray: true },
    { name: 'Simboli di rete e volume', icon: 'volume', sel: '#ControlCenterButton #InnerTextBlock', hide: ['place', 'move'], show: ['text', 'move', 'look'], states: TRAY, tray: true },
    { name: 'Freccia icone nascoste', icon: 'chevron', sel: 'ChevronIconView', hide: ['padding'], show: ['text', 'fill', 'border', 'move', 'look'], states: TRAY, tray: true },
    { name: 'Lingua della tastiera', icon: 'keyboard', sel: '#NonActivatableStack', show: ['text', 'look'] },
    { name: 'Icone delle app', icon: 'image', sel: 'NotifyIconView', hide: ['padding'], show: ['fill', 'border', 'move', 'look'], states: TRAY, tray: true },
    { name: 'Riquadro delle icone nascoste', icon: 'tray', sel: '#OverflowFlyoutBackgroundBorder', show: ['fill', 'glass', 'border', 'look'] },
    { name: 'Mostra desktop', icon: 'desktop', sel: '#ShowDesktopStack', hide: ['glass', 'padding', 'place'], show: ['size', 'look'] },
  ]],
  ['Menu Start', [
    { name: 'Sfondo del menu', icon: 'bar', sel: 'StartMenu #AcrylicBorder', show: ['fill', 'glass', 'border', 'look'] },
    { name: 'Tutti i testi', icon: 'text', sel: 'StartMenu', show: ['text'] },
    { name: 'Campo di ricerca', icon: 'search', sel: 'StartMenu #SearchBoxToggleButton #BorderElement', show: ['fill', 'border', 'look'] },
    { name: 'Icona di ricerca', icon: 'search', sel: 'StartMenu #SearchIconOn, StartMenu #SearchIconOff', hide: ['size'], show: ['image', 'icon', 'move', 'look'], symbols: true, twins: true },
    { name: 'Testo della ricerca', icon: 'text', sel: 'StartMenu #PlaceholderText', show: ['text', 'look'] },
    { name: 'Fascia della ricerca', icon: 'band', sel: 'StartMenu #SearchArea', hide: ['size', 'space', 'padding', 'place'], show: ['fill', 'glass', 'look'] },
    { name: 'Sfondo sotto la ricerca', icon: 'bar', sel: 'StartMenu #AcrylicOverlay', hide: ['size', 'space', 'padding', 'place'], show: ['fill', 'glass', 'border', 'look'] },
    { name: 'Riquadri delle app fissate', icon: 'app', sel: 'StartMenu #PinnedList GridViewItem #ContentBorder', show: ['fill', 'border', 'look'] },
    { name: 'Icone delle app fissate', icon: 'image', sel: 'StartMenu #PinnedList #Logo', show: ['icon', 'move', 'look'] },
    { name: 'Nomi delle app fissate', icon: 'text', sel: 'StartMenu #PinnedList #DisplayName', show: ['text', 'look'] },
    { name: 'Consigliati', icon: 'clock', sel: 'StartMenu #TopLevelSuggestionsRoot', show: ['look'] },
    { name: 'Gruppi di tutte le app', icon: 'folder', sel: 'StartMenu CategoryControl', show: ['move', 'look'] },
    { name: 'Icone di tutte le app', icon: 'image', sel: 'StartMenu #AllAppsTileLogo', show: ['icon', 'move', 'look'] },
    { name: 'Scelta della visualizzazione', icon: 'app', sel: 'StartMenu #ViewSelectionButton', show: ['fill', 'border', 'look'] },
    { name: 'Riga in basso', icon: 'line', sel: 'StartMenu #RootPanel', show: ['fill', 'text', 'look'] },
    { name: 'Pulsante di spegnimento', icon: 'power', sel: 'StartMenu NavigationPaneButton#PowerButton', show: ['fill', 'border', 'look'], states: ['hover', 'pressed'] },
    { name: 'Nome utente', icon: 'user', sel: 'StartMenu #UserTileNameText', show: ['text', 'look'] },
  ]],
];

export const short = (type) => type.split('.').at(-1);

/** Does a “Type #name” selector match, or one of several? `path` goes from the root to the element itself. */
export const matches = (selector, path) => selector.split(', ').some((one) => matchesOne(one, path));

function matchesOne(selector, path) {
  const parts = selector.split(' ').map((p) => p.match(/^([\w-]*)(?:#([\w-]+))?$/)).filter(Boolean);
  const fits = (n, [, type, id]) => (!type || short(n.ty) === type) && (!id || n.id === id);
  // The two are drawn apart and share names, so a selector is for one or the other.
  if ((path[0].ty === 'StartMenu') !== (parts[0]?.[1] === 'StartMenu')) return false;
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
