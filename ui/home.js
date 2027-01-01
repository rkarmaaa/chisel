// The first page: a theme to start from and the changes most people want, each a tick.
import { say } from './language.js';
import { dropEmpty, set, values } from './sheet.js';

/** What can be left out of the bar and of the Start menu, each with everything that goes with it. */
export const BAR_PARTS = [
  [say('Top line'), 'line', ['#BackgroundStroke']],
  [say('Time'), 'clock', ['#TimeInnerTextBlock']],
  [say('Date'), 'date', ['#DateInnerTextBlock']],
  [say('Network and volume'), 'volume', ['#ControlCenterButton']],
  [say('Hidden icons arrow'), 'chevron', ['ChevronIconView']],
  [say('Keyboard language'), 'keyboard', ['#NonActivatableStack']],
  [say('Show desktop'), 'desktop', ['#ShowDesktopStack']],
];
export const START_PARTS = [
  [say('Search|noun'), 'search', ['StartMenu #SearchArea']],
  [say('Pinned apps'), 'grid', ['StartMenu #PinnedList']],
  [say('Details button'), 'more', ['StartMenu #ShowMorePinnedGrid Button']],
  [say('Recommended'), 'clock', ['StartMenu #TopLevelSuggestionsRoot']],
  [say('Folders'), 'folder', ['StartMenu CategoryControl', 'StartMenu #AllListHeading']],
  [say('Bottom bar'), 'foot', ['StartMenu #FooterArea']],
];

/** Each a name, an icon and what it writes. */
export const EFFECTS = [
  [say('Transparent taskbar'), 'glass', [['#BackgroundFill', 'background', 'transparent']]],
  [say('A mark for each window'), 'copies', [['#RunningIndicator', 'count', 'windows 5']]],
  [say('Larger icons on hover'), 'size', [['TaskListButton:hover #Icon', 'scale', '1.15']]],
  [say('Always show all pinned apps'), 'grid', [['StartMenu #PinnedList', 'height', 'fit-content']]],
  [say('Start as tall as its content'), 'ends', [['StartMenu', 'height', 'fit-content']]],
];

/** Whether the style takes what this selector names off the screen. */
export const hides = (text, sel) => {
  const own = values(text, sel);
  return own.display === 'none' || own.visibility === 'hidden';
};
export const showPart = (text, sels, on) => sels.reduce((t, sel) => {
  if (!on) return set(t, sel, 'display', 'none');
  for (const [name, value] of [['display', 'none'], ['visibility', 'hidden']]) if (values(t, sel)[name] === value) t = set(t, sel, name, null);
  return dropEmpty(t, sel);
}, text);

export const isOn = (text, changes) => changes.every(([sel, name, value]) => values(text, sel)[name]?.split(' ')[0] === value.split(' ')[0]);
/** `kept` holds what was there before, to put it back. */
export function turn(text, changes, on, kept) {
  return changes.reduce((t, [sel, name, value]) => {
    const key = `${sel} ${name}`;
    if (on) kept[key] = values(t, sel)[name];
    const next = set(t, sel, name, on ? value : (kept[key] ?? null));
    return on ? next : dropEmpty(next, sel);
  }, text);
}
