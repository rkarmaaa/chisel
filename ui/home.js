// The first page: a theme to start from and the changes most people want, each a tick.
import { dropEmpty, set, values } from './sheet.js';

/** What can be left out of the bar and of the Start menu, each with everything that goes with it. */
export const BAR_PARTS = [
  ['Linea superiore', 'line', ['#BackgroundStroke']],
  ['Ora', 'clock', ['#TimeInnerTextBlock']],
  ['Data', 'date', ['#DateInnerTextBlock']],
  ['Rete e volume', 'volume', ['#ControlCenterButton']],
  ['Freccia icone nascoste', 'chevron', ['ChevronIconView']],
  ['Lingua della tastiera', 'keyboard', ['#NonActivatableStack']],
  ['Mostra desktop', 'desktop', ['#ShowDesktopStack']],
];
export const START_PARTS = [
  ['Ricerca', 'search', ['StartMenu #SearchArea']],
  ['App fissate', 'grid', ['StartMenu #PinnedList']],
  ['Pulsante dei dettagli', 'more', ['StartMenu #ShowMorePinnedGrid Button']],
  ['Consigliati', 'clock', ['StartMenu #TopLevelSuggestionsRoot']],
  ['Cartelle', 'folder', ['StartMenu CategoryControl', 'StartMenu #AllListHeading']],
  ['Barra in basso', 'foot', ['StartMenu #FooterArea']],
];

/** Each a name, an icon and what it writes. */
export const EFFECTS = [
  ['Barra trasparente', 'glass', [['#BackgroundFill', 'background', 'transparent']]],
  ['Un segno per ogni finestra', 'copies', [['#RunningIndicator', 'count', 'windows 5']]],
  ['Icone più grandi al passaggio', 'size', [['TaskListButton:hover #Icon', 'scale', '1.15']]],
  ['Mostra sempre tutte le app preferite', 'grid', [['StartMenu #PinnedList', 'height', 'fit-content']]],
  ['Start alto quanto il contenuto', 'ends', [['StartMenu', 'height', 'fit-content']]],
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
