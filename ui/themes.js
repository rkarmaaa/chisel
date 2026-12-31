// Ready-made themes, and what tells a theme from a plain style. A theme is a style sheet with
// a header, so the bar loads it exactly as it loads anything else.
import { resolve, rules, set, values, variables } from './sheet.js';

/** Every theme styles the same parts through the same variables, so they are easy to read and to change. */
const theme = (name, note, vars, extra = '', { r = 8, island = false } = {}) => ({
  name,
  // One rule for each element: the fields of the editor show the last one.
  css: rules(extra).reduce((css, rule) => rule.decls.reduce((c, d) => set(c, rule.selector, d.name, d.value + (d.important ? ' !important' : '')), css), `/* Tema Chisel: ${name} */

:root {
  /* ${note} */
${Object.entries(vars).map(([k, v]) => `  --${k}: ${v};`).join('\n')}
}

/* Barra */

#BackgroundFill { background: var(--sfondo); }
#BackgroundStroke { background: var(--filo); }

/* App e pulsante Start */

TaskListButton { background: ${island ? 'var(--isola)' : 'none'}; border: 1px solid ${island ? 'var(--bordo)' : 'transparent'}; border-radius: ${r}px; color: var(--testo); transition: background 150ms; }
TaskListButton:hover { background: var(--hover); }
TaskListButton:active { background: var(--attivo); border-color: var(--bordo); }
TaskListButton:pressed { background: var(--premuto); }

#LaunchListButton { background: ${island ? 'var(--isola)' : 'none'}; border: 1px solid ${island ? 'var(--bordo)' : 'transparent'}; border-radius: ${r}px; transition: background 150ms; }
#LaunchListButton:hover { background: var(--hover); }
#LaunchListButton:active { background: var(--attivo); border-color: var(--bordo); }

#RunningIndicator { background: var(--indicatore); }
#RunningIndicator:active { background: var(--accento); }

/* Area di notifica */

SystemTrayFrame { color: var(--testo); }
#DateInnerTextBlock { color: var(--testo-tenue); }

OmniButton { ${island ? 'background: var(--isola); ' : ''}border-radius: ${r}px; transition: background 150ms; }
OmniButton:hover { background: var(--hover); }
OmniButton:active { background: var(--attivo); }
#OverflowFlyoutBackgroundBorder { background: var(--menu); border-color: var(--bordo); }

/* Menu Start */

StartMenu { color: var(--testo); }
StartMenu #AcrylicBorder { background: var(--menu); border-color: var(--bordo); }
StartMenu #SearchBoxToggleButton #BorderElement { background: var(--campo); border-color: var(--bordo); }

StartMenu #PinnedList GridViewItem #ContentBorder { border-radius: ${r}px; }
StartMenu #PinnedList GridViewItem:hover #ContentBorder { background: var(--hover); }
StartMenu #TopLevelSuggestionsRoot GridViewItem:hover #ContentBorder { background: var(--hover); border-radius: ${r}px; }
StartMenu #TopLevelSuggestionsRoot #Subtitle { color: var(--testo-tenue); }

StartMenu CategoryControl > #RootGrid > Border { background: var(--campo); border-color: var(--bordo); }
StartMenu #ViewSelectionButton { background: var(--campo); border-color: var(--bordo); }
StartMenu #ShowMoreSuggestionsButton { background: var(--campo); border-color: var(--bordo); }

StartMenu NavigationPaneButton:hover { background: var(--hover); }
StartMenu ListViewItem:hover { background: var(--hover); }
`),
});

export const THEMES = [
  theme('Vetro', 'Vetro scuro: lascia passare i colori dello sfondo', {
    sfondo: '#15171C8C', filo: '#FFFFFF1F', hover: '#FFFFFF12', attivo: '#FFFFFF1F', premuto: '#FFFFFF0D', bordo: '#FFFFFF1A',
    menu: '#15171CB8', campo: '#FFFFFF0F',
    accento: 'AccentColorLight2', indicatore: '#FFFFFF73', testo: '#ECECEC', 'testo-tenue': '#C4C6CA',
  }, `#BackgroundFill { backdrop-filter: blur(28px) saturate(160%); grain: 0.03; }
StartMenu #AcrylicBorder { backdrop-filter: blur(40px) saturate(160%); border-radius: 14px; }`, { r: 10 }),

  theme('Isole', 'Niente barra: ogni pulsante sta per conto suo', {
    sfondo: 'transparent', filo: 'transparent', isola: '#1B1C1FEB', hover: '#27282CF2', attivo: '#33353AF2', premuto: '#151618F2', bordo: '#FFFFFF14',
    menu: '#1B1C1F', campo: '#27282C',
    accento: 'AccentColorLight2', indicatore: '#7D8088', testo: '#E6E6E6', 'testo-tenue': '#B4B6BB',
  }, `TaskListButton { margin: 0px 2px; }
ChevronIconView { background: var(--isola); border-radius: 12px; }
#NonActivatableStack IconView { background: var(--isola); border-radius: 12px; }
StartMenu #AcrylicBorder { border-radius: 20px; }`, { r: 12, island: true }),

  theme('Aurora', 'Viola, blu e verde, scuri abbastanza da leggerci sopra', {
    sfondo: 'linear-gradient(90deg, #1C1335, #10304A 50%, #0E4038)', filo: 'transparent', hover: '#FFFFFF14', attivo: '#FFFFFF21', premuto: '#FFFFFF0D', bordo: '#FFFFFF1A',
    menu: 'linear-gradient(150deg, #1C1335, #10304A 60%, #0E4038)', campo: '#FFFFFF0F',
    accento: '#7FE8CB', indicatore: '#7FE8CB80', testo: '#E9EDF2', 'testo-tenue': '#B5C3CF',
  }, `#BackgroundFill { grain: 0.04; }
#OverflowFlyoutBackgroundBorder { background: #10304A; }
StartMenu #AcrylicBorder { border-radius: 18px; }`, { r: 20 }),

  theme('Carta', 'Chiaro e caldo, con inchiostro marrone', {
    sfondo: '#EDE6DA', filo: '#D3C8B6', hover: '#E3DACA', attivo: '#F8F4EC', premuto: '#DAD0BF', bordo: '#D3C8B6',
    menu: '#EDE6DA', campo: '#F5F0E6',
    accento: '#8A5A2B', indicatore: '#A8987F', testo: '#3A3127', 'testo-tenue': '#6B5F50',
  }, `#BackgroundFill { grain: 0.06; }`, { r: 7 }),

  theme('Essenziale', 'Nero, icone piccole e nessun contorno', {
    sfondo: '#0B0B0B', filo: 'transparent', hover: '#151515', attivo: '#1A1A1A', premuto: '#111111', bordo: 'transparent',
    menu: '#0E0E0E', campo: '#171717',
    accento: '#B0B0B0', indicatore: '#4A4A4A', testo: '#CFCFCF', 'testo-tenue': '#8C8C8C',
  }, `TaskListButton #Icon { width: 20px; }
#RunningIndicator { height: 2px; }
SystemTrayFrame { font-size: 11px; }
StartMenu #TopLevelSuggestionsRoot { display: none; }`, { r: 5 }),
];

const HEAD = /^\/\* Tema Chisel: (.*?)( \| importato)? \*\/\s*/;

export const exportTheme = (name, css, imported = false) =>
  `/* Tema Chisel: ${name.replaceAll('*/', '')}${imported ? ' | importato' : ''} */\n\n${css.replace(HEAD, '').trim()}\n`;

export function readTheme(text, fallback) {
  const css = text.replace(/^\uFEFF/, '').replaceAll('\r\n', '\n');
  const head = css.match(HEAD);
  return { name: head?.[1] || fallback, css, imported: !!head?.[2] };
}

/** What a style says, however it is laid out. */
const squash = (css) => css.replace(/\s+/g, ' ').replace(/ ?([{};:,>]) ?/g, '$1').replaceAll(';}', '}').replace(/#[\da-f]{3,8}\b/gi, (c) => c.toLowerCase()).trim();
export const sameStyle = (a, b) => squash(a.replace(HEAD, '')) === squash(b.replace(HEAD, ''));

/** A name nobody in `taken` has: “Vetro”, “Vetro 2”, “Vetro 3”. */
export function freeName(name, taken) {
  const used = new Set(taken.map((n) => n.toLowerCase()));
  const base = name.trim().replaceAll('*/', '') || 'Il mio tema';
  for (let i = 1; ; i++) {
    const next = i === 1 ? base : `${base} ${i}`;
    if (!used.has(next.toLowerCase())) return next;
  }
}

/** The few colors that tell themes apart in a small drawing of the bar. */
export function look(css) {
  const all = variables(css);
  const of = (selector, name) => resolve(values(css, selector)[name] ?? '', all);
  const app = of('TaskListButton', 'background') || 'none';
  return { bar: of('#BackgroundFill', 'background') || '#202020', app, on: of('TaskListButton:active', 'background') || app, r: parseFloat(of('TaskListButton', 'border-radius')) || 4 };
}

/** Pictures on this computer, which a theme can name but not carry along. */
export const localFiles = (css) => [...css.matchAll(/url\(\s*["']?((?:file:|[a-z]:[\\/]|\\\\)[^"')]*)/gi)].map((m) => m[1]);
