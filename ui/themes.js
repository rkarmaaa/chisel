// Ready-made themes, and what tells a theme from a plain style. A theme is a style sheet with
// a header, so the bar loads it exactly as it loads anything else.
import { italian, say } from './language.js';
import { resolve, rules, set, values, variables } from './sheet.js';

/** What the variables and the comments of the themes are called in Italian. */
const ITALIAN = {
  background: 'sfondo', edge: 'filo', island: 'isola', active: 'attivo', pressed: 'premuto', border: 'bordo', field: 'campo', accent: 'accento', indicator: 'indicatore', text: 'testo', 'soft-text': 'testo-tenue',
  Taskbar: 'Barra', 'Apps and Start button': 'App e pulsante Start', 'Notification area': 'Area di notifica', 'Start menu': 'Menu Start',
};
const HEADS = { en: 'Chisel theme', it: 'Tema Chisel' };
const head = (name, imported) => `/* ${HEADS[italian ? 'it' : 'en']}: ${name}${imported ? ` | ${say('imported')}` : ''} */`;

/** A theme in the language of the editor. `also` has it in the other one, as somebody may have begun from that. */
function theme([name, nome], [note, nota], ...look) {
  const english = write(name, note, ...look);
  const own = write(nome, nota, ...look).replace(/--([\w-]+)/g, (all, n) => (ITALIAN[n] ? `--${ITALIAN[n]}` : all)).replace(/\/\* (.*?) \*\//g, (all, n) => (ITALIAN[n] ? `/* ${ITALIAN[n]} */` : all));
  const both = [{ name, css: english }, { name: nome, css: own }];
  return italian ? { ...both[1], also: both[0] } : { ...both[0], also: both[1] };
}

/** Every theme styles the same parts through the same variables, so they are easy to read and to change. */
const write = (name, note, vars, extra = '', { r = 8, island = false } = {}) => (
  // One rule for each element: the fields of the editor show the last one.
  rules(extra).reduce((css, rule) => rule.decls.reduce((c, d) => set(c, rule.selector, d.name, d.value + (d.important ? ' !important' : '')), css), `${head(name)}

:root {
  /* ${note} */
${Object.entries(vars).map(([k, v]) => `  --${k}: ${v};`).join('\n')}
}

/* Taskbar */

#BackgroundFill { background: var(--background); }
#BackgroundStroke { background: var(--edge); }

/* Apps and Start button */

TaskListButton { background: ${island ? 'var(--island)' : 'none'}; border: 1px solid ${island ? 'var(--border)' : 'transparent'}; border-radius: ${r}px; color: var(--text); transition: background 150ms; }
TaskListButton:hover { background: var(--hover); }
TaskListButton:active { background: var(--active); border-color: var(--border); }
TaskListButton:pressed { background: var(--pressed); }

#LaunchListButton { background: ${island ? 'var(--island)' : 'none'}; border: 1px solid ${island ? 'var(--border)' : 'transparent'}; border-radius: ${r}px; transition: background 150ms; }
#LaunchListButton:hover { background: var(--hover); }
#LaunchListButton:active { background: var(--active); border-color: var(--border); }

#RunningIndicator { background: var(--indicator); }
#RunningIndicator:active { background: var(--accent); }

/* Notification area */

SystemTrayFrame { color: var(--text); }
#DateInnerTextBlock { color: var(--soft-text); }

OmniButton { ${island ? 'background: var(--island); ' : ''}border-radius: ${r}px; transition: background 150ms; }
OmniButton:hover { background: var(--hover); }
OmniButton:active { background: var(--active); }
#OverflowFlyoutBackgroundBorder { background: var(--menu); border-color: var(--border); }

/* Start menu */

StartMenu { color: var(--text); }
StartMenu #AcrylicBorder { background: var(--menu); border-color: var(--border); }
StartMenu #SearchBoxToggleButton #BorderElement { background: var(--field); border-color: var(--border); }

StartMenu #PinnedList GridViewItem #ContentBorder { border-radius: ${r}px; }
StartMenu #PinnedList GridViewItem:hover #ContentBorder { background: var(--hover); }
StartMenu #TopLevelSuggestionsRoot GridViewItem:hover #ContentBorder { background: var(--hover); border-radius: ${r}px; }
StartMenu #TopLevelSuggestionsRoot #Subtitle { color: var(--soft-text); }

StartMenu CategoryControl > #RootGrid > Border { background: var(--field); border-color: var(--border); }
StartMenu #ViewSelectionButton { background: var(--field); border-color: var(--border); }
StartMenu #ShowMoreSuggestionsButton { background: var(--field); border-color: var(--border); }

StartMenu NavigationPaneButton:hover { background: var(--hover); }
StartMenu ListViewItem:hover { background: var(--hover); }
`)
);

export const THEMES = [
  theme(['Glass', 'Vetro'], ['Dark glass: the colors behind it come through', 'Vetro scuro: lascia passare i colori dello sfondo'], {
    background: '#15171C8C', edge: '#FFFFFF1F', hover: '#FFFFFF12', active: '#FFFFFF1F', pressed: '#FFFFFF0D', border: '#FFFFFF1A',
    menu: '#15171CB8', field: '#FFFFFF0F',
    accent: 'AccentColorLight2', indicator: '#FFFFFF73', text: '#ECECEC', 'soft-text': '#C4C6CA',
  }, `#BackgroundFill { backdrop-filter: blur(28px) saturate(160%); grain: 0.03; }
StartMenu #AcrylicBorder { backdrop-filter: blur(40px) saturate(160%); border-radius: 14px; }`, { r: 10 }),

  theme(['Islands', 'Isole'], ['No bar: each button stands on its own', 'Niente barra: ogni pulsante sta per conto suo'], {
    background: 'transparent', edge: 'transparent', island: '#1B1C1FEB', hover: '#27282CF2', active: '#33353AF2', pressed: '#151618F2', border: '#FFFFFF14',
    menu: '#1B1C1F', field: '#27282C',
    accent: 'AccentColorLight2', indicator: '#7D8088', text: '#E6E6E6', 'soft-text': '#B4B6BB',
  }, `TaskListButton { margin: 0px 2px; }
ChevronIconView { background: var(--island); border-radius: 12px; }
#NonActivatableStack IconView { background: var(--island); border-radius: 12px; }
StartMenu #AcrylicBorder { border-radius: 20px; }`, { r: 12, island: true }),

  theme(['Aurora', 'Aurora'], ['Purple, blue and green, dark enough to read on', 'Viola, blu e verde, scuri abbastanza da leggerci sopra'], {
    background: 'linear-gradient(90deg, #1C1335, #10304A 50%, #0E4038)', edge: 'transparent', hover: '#FFFFFF14', active: '#FFFFFF21', pressed: '#FFFFFF0D', border: '#FFFFFF1A',
    menu: 'linear-gradient(150deg, #1C1335, #10304A 60%, #0E4038)', field: '#FFFFFF0F',
    accent: '#7FE8CB', indicator: '#7FE8CB80', text: '#E9EDF2', 'soft-text': '#B5C3CF',
  }, `#BackgroundFill { grain: 0.04; }
#OverflowFlyoutBackgroundBorder { background: #10304A; }
StartMenu #AcrylicBorder { border-radius: 18px; }`, { r: 20 }),

  theme(['Paper', 'Carta'], ['Light and warm, with brown ink', 'Chiaro e caldo, con inchiostro marrone'], {
    background: '#EDE6DA', edge: '#D3C8B6', hover: '#E3DACA', active: '#F8F4EC', pressed: '#DAD0BF', border: '#D3C8B6',
    menu: '#EDE6DA', field: '#F5F0E6',
    accent: '#8A5A2B', indicator: '#A8987F', text: '#3A3127', 'soft-text': '#6B5F50',
  }, `#BackgroundFill { grain: 0.06; }`, { r: 7 }),

  theme(['Minimal', 'Essenziale'], ['Black, small icons and no outlines', 'Nero, icone piccole e nessun contorno'], {
    background: '#0B0B0B', edge: 'transparent', hover: '#151515', active: '#1A1A1A', pressed: '#111111', border: 'transparent',
    menu: '#0E0E0E', field: '#171717',
    accent: '#B0B0B0', indicator: '#4A4A4A', text: '#CFCFCF', 'soft-text': '#8C8C8C',
  }, `TaskListButton #Icon { width: 20px; }
#RunningIndicator { height: 2px; }
SystemTrayFrame { font-size: 11px; }
StartMenu #TopLevelSuggestionsRoot { display: none; }`, { r: 5 }),
];

const HEAD = /^\/\* (?:Chisel theme|Tema Chisel): (.*?)( \| (?:imported|importato))? \*\/\s*/;

export const exportTheme = (name, css, imported = false) =>
  `${head(name.replaceAll('*/', ''), imported)}\n\n${css.replace(HEAD, '').trim()}\n`;

export function readTheme(text, fallback) {
  const css = text.replace(/^\uFEFF/, '').replaceAll('\r\n', '\n');
  const first = css.match(HEAD);
  return { name: first?.[1] || fallback, css, imported: !!first?.[2] };
}

/** What a style says, however it is laid out. */
const squash = (css) => css.replace(/\s+/g, ' ').replace(/ ?([{};:,>]) ?/g, '$1').replaceAll(';}', '}').replace(/#[\da-f]{3,8}\b/gi, (c) => c.toLowerCase()).trim();
/** One of the themes that come with Chisel, by the name it has in either language. */
export const included = (name) => THEMES.find((t) => t.name === name || t.also.name === name);
/** Whether a theme is what the style says, in whichever language it was written. */
export const isTheme = (t, css) => sameStyle(t.css, css) || (!!t.also && sameStyle(t.also.css, css));
export const sameStyle = (a, b) => squash(a.replace(HEAD, '')) === squash(b.replace(HEAD, ''));

/** A name nobody in `taken` has: “Glass”, “Glass 2”, “Glass 3”. */
export function freeName(name, taken) {
  const used = new Set(taken.map((n) => n.toLowerCase()));
  const base = name.trim().replaceAll('*/', '') || say('My theme');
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
