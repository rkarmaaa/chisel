// The parts people style, each listed once however many times it appears on the bar.
// `sel` is what gets written to the CSS; `show` picks the groups of controls that make sense.
// Size, margins and the like are offered wherever Windows has them, except in `hide`: tried
// on the bar, those change nothing there.

import { say } from './language.js';

/** States an element can be styled in, with the words for app buttons and for the tray. */
export const STATES = {
  active: [say('Active'), say('Open|tray')],
  hover: [say('Hover')],
  pressed: [say('Pressed'), say('Pressed|tray')],
  running: [say('Open')],
  closed: [say('Not open')],
  multiple: [say('Several windows')],
  attention: [say('Needs attention')],
  error: [say('Error')],
  paused: [say('Paused')],
  completed: [say('Done')],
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
  [say('Taskbar'), [
    { name: say('Taskbar background'), icon: 'bar', sel: '#BackgroundFill', show: ['fill', 'glass', 'look'], kids: [
      { name: say('Top line'), icon: 'line', sel: '#BackgroundStroke', show: ['fill', 'size', 'look'] },
      { name: say('Window previews'), icon: 'window', sel: '#HoverFlyoutBackground', show: ['border', 'shadow', 'look'], away: true },
    ] },
  ]],
  ['App', [
    { name: say('App buttons'), icon: 'app', sel: 'TaskListButton', hide: ['padding'], show: ['fill', 'glass', 'border', 'move', 'look'], single: true, states: APP, kids: [
      { name: say('Icons'), icon: 'image', sel: 'TaskListButton #Icon', hide: ['space'], show: ['image', 'icon', 'move', 'look'], single: true, states: APP },
      { name: say('Indicator'), icon: 'dot', sel: '#RunningIndicator', show: ['fill', 'marks', 'border', 'size', 'look'], states: DOT },
      { name: say('Second background'), icon: 'layers', sel: '#MultiWindowElement', hide: ['padding'], show: ['fill', 'border', 'size', 'look'], states: APP.slice(0, 3), away: true, note: say('When an app has two or more windows') },
      { name: say('Loading'), icon: 'loading', sel: '#ProgressIndicator', hide: ['padding', 'glass'], show: ['load', 'corners', 'size', 'look'], states: ['error', 'paused'], away: true, note: say('While an app copies, downloads or installs') },
    ] },
    { name: say('Start button'), icon: 'start', sel: '#LaunchListButton', hide: ['padding', 'space'], show: ['logo', 'fill', 'glass', 'border', 'move', 'look'], states: APP.slice(0, 3), kids: [
      { name: say('Start icon'), icon: 'image', sel: '#LaunchListButton #Icon', hide: ['space'], show: ['logo', 'icon', 'move', 'look'], states: APP.slice(0, 3), twins: true },
    ] },
  ]],
  [say('Notification area'), [
    { name: say('Area background'), icon: 'bar', sel: '#SystemTrayFrameGrid', show: ['fill', 'border', 'look'], kids: [
      { name: say('Texts and symbols'), icon: 'text', sel: 'SystemTrayFrame', hide: ['glass', 'padding'], show: ['text', 'fill', 'look'] },
    ] },
    { name: say('Clock and notifications'), icon: 'bell', sel: '#NotificationCenterButton', hide: ['padding'], show: ['text', 'fill', 'border', 'move', 'look'], states: TRAY, tray: true, kids: [
      { name: say('Time'), icon: 'clock', sel: '#TimeInnerTextBlock', hide: ['place'], show: ['text', 'look'], states: TRAY, tray: true },
      { name: say('Date'), icon: 'date', sel: '#DateInnerTextBlock', hide: ['place'], show: ['text', 'look'], states: TRAY, tray: true },
    ] },
    { name: say('Network and volume'), icon: 'volume', sel: '#ControlCenterButton', hide: ['padding'], show: ['text', 'fill', 'border', 'move', 'look'], states: TRAY, tray: true, kids: [
      { name: say('Symbols'), icon: 'spark', sel: '#ControlCenterButton #InnerTextBlock', hide: ['place', 'move'], show: ['text', 'move', 'look'], states: TRAY, tray: true },
    ] },
    { name: say('Hidden icons arrow'), icon: 'chevron', sel: 'ChevronIconView', hide: ['padding'], show: ['text', 'fill', 'border', 'move', 'look'], states: TRAY, tray: true, kids: [
      { name: say('Panel that opens'), icon: 'tray', sel: '#OverflowFlyoutBackgroundBorder', show: ['fill', 'glass', 'border', 'shadow', 'look'] },
      { name: say('Icons'), icon: 'image', sel: 'NotifyIconView', hide: ['padding'], show: ['fill', 'border', 'move', 'look'], states: TRAY, tray: true },
    ] },
    { name: say('Keyboard language'), icon: 'keyboard', sel: '#NonActivatableStack', show: ['text', 'look'] },
    { name: say('Show desktop'), icon: 'desktop', sel: '#ShowDesktopStack', hide: ['glass', 'padding', 'place'], show: ['size', 'look'] },
  ]],
  [say('Start menu'), [
    { name: say('General options'), icon: 'options', sel: 'StartMenu', show: ['menu', 'sections', 'text'], note: say('They apply to the whole menu') },
    { name: say('Menu background'), icon: 'bar', sel: 'StartMenu #AcrylicBorder', show: ['fill', 'glass', 'border', 'shadow', 'look'], depth: 36 },
    { name: say('Search container'), icon: 'band', sel: 'StartMenu #SearchArea', hide: ['size', 'space', 'place'], show: ['fill', 'glass', 'border', 'padding', 'look'], kids: [
      { name: say('Search box'), icon: 'search', sel: 'StartMenu #SearchBoxToggleButton #BorderElement', hide: ['space', 'place'], show: ['fill', 'border', 'size', 'padding', 'look'], usual: { padding: '7px 16px' }, twins: true },
      { name: say('Search icon'), icon: 'spark', sel: 'StartMenu #SearchIconOn, StartMenu #SearchIconOff', hide: ['size'], show: ['image', 'icon', 'move', 'look'], symbols: true, twins: true },
      { name: say('Search text'), icon: 'text', sel: 'StartMenu #PlaceholderText', show: ['text', 'look'] },
    ] },
    { name: say('Menu content'), icon: 'sides', sel: 'StartMenu #AllAppsGrid', hide: ['size', 'place', 'glass'], show: ['padding', 'space', 'look'], kids: [
      { name: say('Content background'), icon: 'bar', sel: 'StartMenu #AcrylicOverlay', hide: ['size', 'space', 'padding', 'place'], show: ['fill', 'glass', 'border', 'look'] },
      { name: say('Section titles'), icon: 'text', sel: 'StartMenu #PinnedListHeaderText, StartMenu #TopLevelSuggestionsListHeaderText, StartMenu #AllListHeadingText', hide: ['size', 'padding'], show: ['text', 'space', 'look'], twins: true },
    ] },
    { name: say('Pinned apps'), icon: 'grid', sel: 'StartMenu #PinnedList', hide: ['size', 'padding', 'place', 'glass'], show: ['all', 'gap', 'space', 'look'], gap: '0px 0px', kids: [
      { name: say('Tiles'), icon: 'app', sel: 'StartMenu #PinnedList GridViewItem #ContentBorder', hide: ['size'], show: ['fill', 'border', 'look'] },
      { name: say('Icons'), icon: 'image', sel: 'StartMenu #PinnedList #Logo', show: ['icon', 'move', 'look'] },
      { name: say('Names'), icon: 'text', sel: 'StartMenu #PinnedList #DisplayName', show: ['text', 'look'] },
      { name: say('Show or hide details'), icon: 'more', sel: 'StartMenu #ShowMorePinnedGrid Button', show: ['fill', 'border', 'text', 'look'] },
    ] },
    { name: say('Recommended'), icon: 'clock', sel: 'StartMenu #TopLevelSuggestionsRoot', hide: ['size', 'padding', 'glass'], show: ['space', 'look'], kids: [
      { name: say('Show all'), icon: 'more', sel: 'StartMenu #ShowMoreSuggestionsButton', show: ['fill', 'border', 'text', 'look'] },
    ] },
    { name: say('Folders'), icon: 'folder', sel: 'StartMenu CategoryControl', hide: ['size', 'space', 'padding', 'glass'], show: ['gap', 'move', 'look'], gap: '12px 27px', columns: 4, kids: [
      { name: say('Tiles'), icon: 'app', sel: 'StartMenu CategoryControl > #RootGrid > Border', hide: ['size', 'space', 'padding', 'place'], show: ['fill', 'glass', 'border', 'look'] },
      { name: say('Icons'), icon: 'image', sel: 'StartMenu #AllAppsTileLogo', show: ['icon', 'move', 'look'] },
      { name: say('Names'), icon: 'text', sel: 'StartMenu #SeeAllButtonLabelTextblock', show: ['text', 'look'] },
      { name: say('View'), icon: 'options', sel: 'StartMenu #ViewSelectionButton', show: ['fill', 'border', 'look'] },
      { name: say('Open folder'), icon: 'window', sel: 'StartMenu #StartFolderModal > #Root > Border', hide: ['size', 'space', 'padding', 'place'], show: ['fill', 'glass', 'border', 'shadow', 'look'], away: true },
    ] },
    { name: say('Bottom container'), icon: 'foot', sel: 'StartMenu #FooterArea', hide: ['size', 'space', 'place'], show: ['fill', 'glass', 'border', 'padding', 'look'], kids: [
      { name: say('Bottom bar'), icon: 'line', sel: 'StartMenu #RootPanel', show: ['fill', 'border', 'size', 'padding', 'text', 'look'] },
      { name: say('User name'), icon: 'user', sel: 'StartMenu #UserTileNameText', show: ['text', 'look'] },
      { name: say('Power button'), icon: 'power', sel: 'StartMenu NavigationPaneButton#PowerButton', show: ['fill', 'border', 'look'], states: ['hover', 'pressed'] },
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
