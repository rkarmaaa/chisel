# Chisel's CSS

Everything you can write in a style. You don't need it to begin: the editor writes it for you.

## Selectors

| Form | Meaning |
|---|---|
| `TaskListButton` | an element's type, without its namespace |
| `#BackgroundFill` | an element's name |
| `[title*="Chrome"]` | its accessible name; `=`, `^=` and `$=` work too |
| `A B`, `A > B`, `A, B`, `:nth-child(2)` | as in CSS |
| `TaskListButton:active` | only in one state, see below |

### States

`:active` (the app in front, or a button whose panel is open), `:hover`, `:pressed`, `:running`, `:closed`,
`:multiple` (the app has two windows or more), `:attention`, `:error`, `:paused`, `:completed`. They also work on the parts
of a button: `#RunningIndicator:active`.

```css
TaskListButton { background: none; }
TaskListButton:active { background: #3b6cf0; }
TaskListButton:closed #Icon { opacity: .5; }
```

### Open apps

| Element | What it is |
|---|---|
| `#RunningIndicator` | the mark under an open app |
| `#MultiWindowElement` | the second background, there when an app has two windows or more |
| `#ProgressIndicator` | the bar an app shows, in place of the mark, while it copies, downloads or installs |

```css
#RunningIndicator { count: windows; gap: 3px; }   /* one mark for each window, 5 at most */
#RunningIndicator { count: windows 8; }           /* 8 at most; up to 12 */
#MultiWindowElement { background: #ffffff14; border-radius: 0px 8px 8px 0px; }
#ProgressIndicator { color: AccentColor; background: #ffffff33; height: 4px; border-radius: 2px; }
#ProgressIndicator:error { color: #ff5a4f; }
```

In the loading bar `color` is the part that moves and `background` the track beneath it. The track takes plain colors only.

### Start menu

Rules that begin with `StartMenu` apply to the Start menu only, all others to the taskbar only.

```css
StartMenu { color: #ffd27a; }
StartMenu #AcrylicBorder { background: #111111dd; border-radius: 24px; }
StartMenu #PinnedList GridViewItem:hover #ContentBorder { background: #ffffff22; }
```

The menu as a whole has a size of its own:

```css
StartMenu {
  height: fit-content;   /* as tall as what it holds, or a length */
  min-height: 400px;
  max-height: 80vh;
  width: 720px;
}
```

It never gets taller than the room above the taskbar, nor less than 200px. In here `vh` and `vw` are the screen.

`#SearchArea` is the strip behind the search box, `#FooterArea` the one behind the bar at the bottom. Both reach the edges of
the menu. `#AcrylicOverlay` is everything below the search box:

```css
StartMenu #SearchArea { background: #0a0a0a; }
StartMenu #SearchBoxToggleButton #BorderElement { padding: 10px 20px; border-radius: 18px; }
StartMenu #FooterArea { background: #0a0a0a; padding: 8px 32px; }
StartMenu #RootPanel { background: #ffffff0a; border-radius: 8px; padding: 0px 12px; }
StartMenu #SearchIconOn, StartMenu #SearchIconOff { icon: symbol(spark, AccentColor); }
```

With no background at all (`background: none`) the strip goes away: `#AcrylicOverlay` then stops lightening what is below it,
unless it has a background of its own.

What you give to the background of the menu, the search box, its icon, its text and the strip also holds while you type and see the results, which
Windows shows in another window. There only the style of the box itself applies, not its states.

`display: none` takes a part away with the room it had: `#SearchArea`, `#PinnedList`, `#TopLevelSuggestionsRoot`,
`CategoryControl` with `#AllListHeading`, `#FooterArea`.

Windows spreads the room in the menu over many elements, so Chisel understands these in its own way:

```css
StartMenu #SearchArea { padding: 16px 32px; }       /* around the search box; the strip follows */
StartMenu #AllAppsGrid { padding: 0px 24px; }       /* around everything below it, with as many apps in a row */
StartMenu #PinnedList { gap: 6px 8px; }             /* between pinned apps: rows, then columns */
StartMenu CategoryControl {                         /* the folders, always as wide as the menu */
  gap: 12px 27px;
  grid-template-columns: repeat(4, 1fr);
}
```

`StartMenu #PinnedList { height: fit-content; }` always shows every pinned app, and takes away the button that shows more or
less of them. That button is `StartMenu #ShowMorePinnedGrid Button`.

The preview of an app's windows, `#HoverFlyoutBackground`, takes the background of the bar (`#BackgroundFill`) and, as its
border, the line above it (`#BackgroundStroke`). A `border-color` of its own wins.

Chisel connects to the Start menu only if the style mentions it.

## Values

**Lengths** take `px`, `%`, `em`, `vw` and `vh` (also `rem`, `svw`, `lvw`, `dvw` and the like), angles `deg`, `turn` and
`rad`. `%` is relative to the containing element, except in `border-radius` and `translate`, where it is relative to the
element itself. `vw` and `vh` are the taskbar's window: 100vh is the height of the taskbar, not of the screen.

**Colors** can be written in any usual form: `#3b6cf0`, `#3b6cf080` with transparency, `rgb()`, `hsl()` or a name.
`AccentColor` is the color chosen in Windows' settings, and follows it when it changes. Its shades are
`AccentColorLight1` to `3` and `AccentColorDark1` to `3`. On dark surfaces Windows itself uses `AccentColorLight2`.

**Variables** are declared in `:root { --name: value }` and used with `var(--name)`.

`!important` after a value makes it win over more precise selectors, as in CSS: `background: red !important`. It also wins over
the states of the same element, unless those are `!important` too.

## Properties

- **Background:** `background` (color, `linear-gradient()`, `url()`), `backdrop-filter` (`blur()`, `saturate()`), `grain` from 0 to 1
- **Border:** `border`, `border-color`, `border-width`, `border-radius`
- **Shadow:** `shadow: 48px`, `shadow: none`, only where Windows has one: the background of the Start menu, an open folder, the
  hidden icons and the preview of the windows. The number is how high the element lies: 32px or 36px is the usual. The shape
  follows `border-radius`; Windows decides the color.
- **Text:** `color`, `font-family`, `font-size`, `line-height` (`1.4`, `20px`, `normal`), `font-weight`, `font-style`, `letter-spacing`, `text-align`
- **Size and space:** `width`, `height`, `min-*`, `max-*`, `margin`, `padding`, `gap`
- **Marks of an open app:** `count` (`1`, `windows`, `windows 8`), only for `#RunningIndicator`
- **Look:** `opacity`, `display`, `visibility`, `scale`, `translate`, `rotate`, `transform-origin`
- **Transition:** `transition`, see below
- **Pictures and content:** `icon: url("C:/icons/app.png")` (SVG too; also for `#LaunchListButton #Icon`, the Start button), `icon: symbol(lens, #ffffff)`, `content: "text"`
- **XAML:** any property written with a capital, for example `HorizontalAlignment: Center`

Background, border and corners given to a button also hold while it is active or under the pointer.
Text properties are inherited: `SystemTrayFrame { color: white; }` colors the whole notification area.

`transform-origin` is the point that stays still while the element grows or turns: `left top`, `50% 100%`, `4px 4px`.

The `width` and `height` an icon has only in some state, such as `:hover`, make it larger around that point without moving
what is beside it, and follow its `transition`.

`symbol()` takes a color and one of these names: `lens`, `lens-left`, `lens-bold`, `lens-plus`, `lens-list`, `spark`, `star`,
`bolt`, `compass`, `target`, `prompt`, `command`, `slash`, `grid`, `chevron`, `dot`, `windows`. It needs no file, so themes carry it along.

### Transitions

`transition: 150ms` makes changes gradual when an element goes from one state to another.

```css
TaskListButton { transition: background 150ms, scale 200ms ease-out; }
TaskListButton:hover { background: #ffffff14; scale: 1.05; }
```

- **What:** `background`, `opacity`, `scale`, `translate`, `rotate`, or all of them if you name none. The last three move
  together, with one duration.
- **How long:** in `ms` or `s`. There are no delays.
- **Curve:** `ease-out` (the usual one), `ease-in`, `ease-in-out`, `linear` or your own `cubic-bezier(0.34, 1.56, 0.64, 1)`. Backgrounds always change at an even pace,
  and only from one plain color to another.
