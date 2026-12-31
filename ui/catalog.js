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
  multiple: ['Più finestre'],
  attention: ['Chiede attenzione'],
  error: ['Errore'],
  paused: ['In pausa'],
  completed: ['Completata'],
};
const APP = ['active', 'hover', 'pressed', 'running', 'closed', 'multiple', 'attention'];
const DOT = ['active', 'hover', 'multiple', 'attention', 'error', 'paused', 'completed'];
const TRAY = ['active', 'hover', 'pressed'];

/** `TaskListButton #Icon` + `active` → `TaskListButton:active #Icon` */
export const withState = (selector, state) => (state ? selector.replace(/^(StartMenu )?\S+/, (first) => `${first}:${state}`) : selector);

/**
 * Two levels and no more: what is drawn inside something hangs from it, in `kids`. What is `away` most of the time, as it
 * opens only under the pointer, is listed all the same.
 */
export const CATALOG = [
  ['Barra', [
    { name: 'Sfondo della barra', icon: 'bar', sel: '#BackgroundFill', show: ['fill', 'glass', 'look'], kids: [
      { name: 'Linea superiore', icon: 'line', sel: '#BackgroundStroke', show: ['fill', 'size', 'look'] },
      { name: 'Anteprima delle finestre', icon: 'window', sel: '#HoverFlyoutBackground', show: ['border', 'shadow', 'look'], away: true },
    ] },
  ]],
  ['App', [
    { name: 'Pulsanti delle app', icon: 'app', sel: 'TaskListButton', hide: ['padding'], show: ['fill', 'glass', 'border', 'move', 'look'], single: true, states: APP, kids: [
      { name: 'Icone', icon: 'image', sel: 'TaskListButton #Icon', hide: ['space'], show: ['image', 'icon', 'move', 'look'], single: true, states: APP },
      { name: 'Indicatore', icon: 'dot', sel: '#RunningIndicator', show: ['fill', 'marks', 'border', 'size', 'look'], states: DOT },
      { name: 'Secondo sfondo', icon: 'layers', sel: '#MultiWindowElement', hide: ['padding'], show: ['fill', 'border', 'size', 'look'], states: APP.slice(0, 3), away: true, note: 'Quando un’app ha due o più finestre' },
      { name: 'Caricamento', icon: 'loading', sel: '#ProgressIndicator', hide: ['padding', 'glass'], show: ['load', 'corners', 'size', 'look'], states: ['error', 'paused'], away: true, note: 'Mentre un’app copia, scarica o installa' },
    ] },
    { name: 'Pulsante Start', icon: 'start', sel: '#LaunchListButton', hide: ['padding', 'space'], show: ['fill', 'glass', 'border', 'move', 'look'], states: APP.slice(0, 3), kids: [
      { name: 'Icona Start', icon: 'image', sel: '#LaunchListButton #Icon', hide: ['space'], show: ['icon', 'move', 'look'], states: APP.slice(0, 3) },
    ] },
  ]],
  ['Area di notifica', [
    { name: 'Sfondo dell\'area', icon: 'bar', sel: '#SystemTrayFrameGrid', show: ['fill', 'border', 'look'], kids: [
      { name: 'Testi e simboli', icon: 'text', sel: 'SystemTrayFrame', hide: ['glass', 'padding'], show: ['text', 'fill', 'look'] },
    ] },
    { name: 'Orologio e notifiche', icon: 'bell', sel: '#NotificationCenterButton', hide: ['padding'], show: ['text', 'fill', 'border', 'move', 'look'], states: TRAY, tray: true, kids: [
      { name: 'Ora', icon: 'clock', sel: '#TimeInnerTextBlock', hide: ['place'], show: ['text', 'look'], states: TRAY, tray: true },
      { name: 'Data', icon: 'date', sel: '#DateInnerTextBlock', hide: ['place'], show: ['text', 'look'], states: TRAY, tray: true },
    ] },
    { name: 'Rete e volume', icon: 'volume', sel: '#ControlCenterButton', hide: ['padding'], show: ['text', 'fill', 'border', 'move', 'look'], states: TRAY, tray: true, kids: [
      { name: 'Simboli', icon: 'spark', sel: '#ControlCenterButton #InnerTextBlock', hide: ['place', 'move'], show: ['text', 'move', 'look'], states: TRAY, tray: true },
    ] },
    { name: 'Freccia icone nascoste', icon: 'chevron', sel: 'ChevronIconView', hide: ['padding'], show: ['text', 'fill', 'border', 'move', 'look'], states: TRAY, tray: true, kids: [
      { name: 'Riquadro che si apre', icon: 'tray', sel: '#OverflowFlyoutBackgroundBorder', show: ['fill', 'glass', 'border', 'shadow', 'look'] },
      { name: 'Icone', icon: 'image', sel: 'NotifyIconView', hide: ['padding'], show: ['fill', 'border', 'move', 'look'], states: TRAY, tray: true },
    ] },
    { name: 'Lingua della tastiera', icon: 'keyboard', sel: '#NonActivatableStack', show: ['text', 'look'] },
    { name: 'Mostra desktop', icon: 'desktop', sel: '#ShowDesktopStack', hide: ['glass', 'padding', 'place'], show: ['size', 'look'] },
  ]],
  ['Menu Start', [
    { name: 'Opzioni generali', icon: 'gear', sel: 'StartMenu', show: ['menu', 'sections', 'text'], note: 'Valgono per tutto il menu' },
    { name: 'Sfondo del menu', icon: 'bar', sel: 'StartMenu #AcrylicBorder', show: ['fill', 'glass', 'border', 'shadow', 'look'], depth: 36 },
    { name: 'Contenitore della ricerca', icon: 'band', sel: 'StartMenu #SearchArea', hide: ['size', 'space', 'place'], show: ['fill', 'glass', 'border', 'padding', 'look'], kids: [
      { name: 'Barra di ricerca', icon: 'search', sel: 'StartMenu #SearchBoxToggleButton #BorderElement', hide: ['space', 'place'], show: ['fill', 'border', 'size', 'padding', 'look'], usual: { padding: '7px 16px' }, twins: true },
      { name: 'Icona di ricerca', icon: 'spark', sel: 'StartMenu #SearchIconOn, StartMenu #SearchIconOff', hide: ['size'], show: ['image', 'icon', 'move', 'look'], symbols: true, twins: true },
      { name: 'Testo della ricerca', icon: 'text', sel: 'StartMenu #PlaceholderText', show: ['text', 'look'] },
    ] },
    { name: 'Contenuto del menu', icon: 'sides', sel: 'StartMenu #AllAppsGrid', hide: ['size', 'place', 'glass'], show: ['padding', 'space', 'look'], kids: [
      { name: 'Sfondo del contenuto', icon: 'bar', sel: 'StartMenu #AcrylicOverlay', hide: ['size', 'space', 'padding', 'place'], show: ['fill', 'glass', 'border', 'look'] },
      { name: 'Titoli delle sezioni', icon: 'text', sel: 'StartMenu #PinnedListHeaderText, StartMenu #TopLevelSuggestionsListHeaderText, StartMenu #AllListHeadingText', hide: ['size', 'padding'], show: ['text', 'space', 'look'], twins: true },
    ] },
    { name: 'App fissate', icon: 'grid', sel: 'StartMenu #PinnedList', hide: ['size', 'padding', 'place', 'glass'], show: ['all', 'gap', 'space', 'look'], gap: '0px 0px', kids: [
      { name: 'Riquadri', icon: 'app', sel: 'StartMenu #PinnedList GridViewItem #ContentBorder', hide: ['size'], show: ['fill', 'border', 'look'] },
      { name: 'Icone', icon: 'image', sel: 'StartMenu #PinnedList #Logo', show: ['icon', 'move', 'look'] },
      { name: 'Nomi', icon: 'text', sel: 'StartMenu #PinnedList #DisplayName', show: ['text', 'look'] },
      { name: 'Mostra o nascondi dettagli', icon: 'more', sel: 'StartMenu #ShowMorePinnedGrid Button', show: ['fill', 'border', 'text', 'look'] },
    ] },
    { name: 'Consigliati', icon: 'clock', sel: 'StartMenu #TopLevelSuggestionsRoot', hide: ['size', 'padding', 'glass'], show: ['space', 'look'], kids: [
      { name: 'Mostra tutto', icon: 'more', sel: 'StartMenu #ShowMoreSuggestionsButton', show: ['fill', 'border', 'text', 'look'] },
    ] },
    { name: 'Cartelle', icon: 'folder', sel: 'StartMenu CategoryControl', hide: ['size', 'space', 'padding', 'glass'], show: ['gap', 'move', 'look'], gap: '12px 27px', columns: 4, kids: [
      { name: 'Riquadri', icon: 'app', sel: 'StartMenu CategoryControl > #RootGrid > Border', hide: ['size', 'space', 'padding', 'place'], show: ['fill', 'glass', 'border', 'look'] },
      { name: 'Icone', icon: 'image', sel: 'StartMenu #AllAppsTileLogo', show: ['icon', 'move', 'look'] },
      { name: 'Nomi', icon: 'text', sel: 'StartMenu #SeeAllButtonLabelTextblock', show: ['text', 'look'] },
      { name: 'Visualizzazione', icon: 'gear', sel: 'StartMenu #ViewSelectionButton', show: ['fill', 'border', 'look'] },
      { name: 'Cartella aperta', icon: 'window', sel: 'StartMenu #StartFolderModal > #Root > Border', hide: ['size', 'space', 'padding', 'place'], show: ['fill', 'glass', 'border', 'shadow', 'look'], away: true },
    ] },
    { name: 'Contenitore in basso', icon: 'foot', sel: 'StartMenu #FooterArea', hide: ['size', 'space', 'place'], show: ['fill', 'glass', 'border', 'padding', 'look'], kids: [
      { name: 'Barra in basso', icon: 'line', sel: 'StartMenu #RootPanel', show: ['fill', 'border', 'size', 'padding', 'text', 'look'] },
      { name: 'Nome utente', icon: 'user', sel: 'StartMenu #UserTileNameText', show: ['text', 'look'] },
      { name: 'Pulsante di spegnimento', icon: 'power', sel: 'StartMenu NavigationPaneButton#PowerButton', show: ['fill', 'border', 'look'], states: ['hover', 'pressed'] },
    ] },
  ]],
];
/** All of them in one list. Those that hang from another know its name. */
export const KINDS_LIST = CATALOG.flatMap(([, list]) => list.flatMap((k) => [k, ...(k.kids ?? []).map((kid) => Object.assign(kid, { of: k.name }))]));

export const short = (type) => type.split('.').at(-1);

/** Does a “Type #name” selector match, or one of several? `path` goes from the root to the element itself. */
export const matches = (selector, path) => selector.split(', ').some((one) => matchesOne(one, path));

function matchesOne(selector, path) {
  const parts = [];
  let direct = false;
  for (const p of selector.split(' ')) {
    const m = p.match(/^([\w-]*)(?:#([\w-]+))?$/);
    if (m) parts.push(Object.assign(m, { direct }));
    direct = p === '>';
  }
  const fits = (n, [, type, id]) => (!type || short(n.ty) === type) && (!id || n.id === id);
  // The two are drawn apart and share names, so a selector is for one or the other.
  if ((path[0].ty === 'StartMenu') !== (parts[0]?.[1] === 'StartMenu')) return false;
  let at = path.length - 1;
  if (!fits(path[at], parts.at(-1))) return false;
  for (let i = parts.length - 2; i >= 0; i--) {
    do at--; while (at >= 0 && !fits(path[at], parts[i]) && !parts[i + 1].direct);
    if (at < 0 || !fits(path[at], parts[i])) return false;
  }
  return true;
}

/** “Chrome - 2 finestre in esecuzione” → “Chrome”: the count changes, the name doesn't. */
export const appName = (title) => title.split(/ - |\n/)[0].replace(/ (bloccato|pinned)$/, '').replaceAll('"', '');
