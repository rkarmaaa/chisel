# Chisel design system

For whoever changes Chisel next, person or AI. It says what the product should feel like, which values to use and
which mistakes not to repeat. `ui/app.css` is the source of truth for values: if this file and the code disagree,
fix this file.

## What matters, in order

1. **The bar is never at risk.** Closing Chisel gives back exactly what Windows drew.
2. **It costs nothing when idle.** The light mode (`chisel run`) has no server, window, timer or editor code.
   Anything heavy belongs to the editor, which only runs when the user opens it.
3. **Every change shows at once.** A control that changes nothing on the bar must not be shown.
4. **Shared styles first.** People style all app buttons together. Styling a single app is there, but quieter.

## Look

The editor reads like a code editor crossed with a Notion page: lines of text with values typed in place.

- **Lines, not cards.** One line per group: its name on the left, a thin vertical rule, then fields that wrap.
  Thin rules divide groups and panels. No cards, tiles, shadows or boxes inside boxes.
- **Pure greys.** Every background, line and text grey has R = G = B. No tint, ever.
- **One accent, blue.** It marks what the user has set, what is selected and what has focus. Nothing decorative.
- **Values are typed.** Sliders only for what has to be tried by eye (how long the genie effect takes, how big icons get),
  always `ui/slider.js`: a plain line with a round handle, a short mark at the usual value and the number beside it. A number field has its unit beside it; a color shows its HEX code and a square
  that opens the browser's color picker.
- **No generic AI look:** gradients, glow, colored icon badges, pill rows, emoji, big rounded corners.

### Colors

Defined in `:root` as `light-dark(light, dark)`. Always use the variable, and always give both values.

| Variable | Light | Dark | For |
|---|---|---|---|
| `--ground` | `#ffffff` | `#111111` | page and menus |
| `--side` | `#f7f7f7` | `#0a0a0a` | side panels and code |
| `--raise` | `#ececec` | `#212121` | fields, hover, current row |
| `--line` | `#e2e2e2` | `#262626` | dividing rules |
| `--field` | `#e2e2e2` | `#2c2c2c` | a field under the pointer |
| `--scroll` | `#dedede` | `#262626` | scroll bars: a line of 4px, everywhere, barely there |
| `--thumb` | `#c9c9c9` | `#3a3a3a` | a scroll bar under the pointer, lines of the tree |
| `--text` | `#171717` | `#ededed` | titles, values that are set |
| `--quiet` | `#5e5e5e` | `#a3a3a3` | labels, buttons |
| `--faint` | `#737373` | `#808080` | hints, counts, icons at rest |
| `--accent` | `#2f5fe0` | `#6f97ff` | set, selected, focused |
| `--green` | `#17714f` | `#5fcfa3` | names of CSS variables |
| `--gold` | `#7d5a14` | `#e0bb72` | picking on the bar |
| `--bad` | `#b3261e` | `#ff9b92` | errors |

Code has its own set, `--code-type`, `--code-name`, `--code-state`, `--code-property`, `--code-number` and
`--code-string`, and shares `--accent`, `--green` and `--faint`. The logo is `#3b6cf0` with a white mark.

### Type and spacing

- Interface: Segoe UI Variable, 13px on 22px lines. Code and values: Cascadia Code, same size and line.
- Page title 27px/36px, weight 650. Menu titles 20px. Small text 12px, never less except counts (11px).
- Fields are 24px high in rows of 28px. Side rows are 26px. The header is 44px, the bar under the code 30px.
- 26px between fields, 9px above and below a line. Radius 4 to 5px, 8px for menus.
- Number fields are at least 44px wide, HEX fields 88px.

### Drawings

The main features have a drawing each (`ui/drawings.js`): grey outlines only, whether the feature is on or off, a square, no
background, nothing when pointed at. Each moves for ever in a round whose end looks exactly like its beginning. As SVG, four of
them took more than half a processor core; on a canvas, with one clock and only while on screen, they take an eighth.

### Icons

Small, inline, in the text color, beside elements, fields and actions: they help to find things at a glance.
Draw them in `ui/icons.js` on a 24px grid, stroke 1.7, round ends, no fill. Shown at 14 to 16px, never in a badge.

## Words

- Everything a person reads is in English and in Italian, with English as the default. In the editor write it in English inside
  `say('…')` (`ui/language.js`), or plainly in `index.html`, and give its Italian in `ui/it.js`: a test finds what is missing.
  In Rust write both: `say!("English", "italiano")`. README, docs, code, comments and this file are in English only.
- Capital first letter everywhere, **except the names of fields** (`corners`, `thickness`) and fill choices, in lowercase.
- Short and plain; in Italian with "tu". Say what happened and what to do: "I can't find the picture C:/photo.png".
- Name things as people see them ("App buttons"), not as Windows does (`TaskListButton`).
- Themes are written in the language of the editor, names of variables included, and recognized in both (`isTheme`).

## Behavior

- A value that is set turns `--text` and `--accent`; one that comes from Windows or from "Always" stays `--faint`.
- Choose the unit that makes sense first: `%` for what fills its window, `px` for corners and borders, `%` for opacity.
  Changing the unit converts the value, so nothing moves.
- Arrow keys, and the wheel once the field is clicked, change a number: Shift ×10, Alt ×0.1. Clicking a field selects all of it. An empty field removes the value.
- Every color has its opacity beside it.
- Clicking a field's name opens its menu: the variables that fit in a submenu, then making, editing or detaching one,
  finding the value in the code and removing it. A field that is part of a value (one filter, one side, one color of a
  gradient) says how to read and write its part with `f.read` and `f.put`, so variables work there too.
- The list on the left is a tree of two levels, never more (`kids` in the catalog): what is drawn inside something hangs from
  it. Under its parent a name is short (“Icons”); elsewhere `fullName` says whose it is.
  What the style hides stays listed, dimmed and with the crossed eye: it is the only way to bring it back.
- `!important` is one pin for each line, at its right end, and only where the line has a value: never one for each field.
- A curve is always shown by its own drawing (`curveIcon`), in the list as in the field.
- Pointing at the drawing of the Start menu lights up what a click would choose, with its name. It goes by the places of
  the elements (`findTargets`), because many of them draw nothing.
- The first page (`ui/home.js`) is for who opens Chisel for the first time: themes and a few ticks, in words anyone
  understands. A tick turned off gives back what the style had before it. The main features come first (`ui/features.js`):
  they aren't style, so they stay whatever the theme and Ctrl+Z doesn't touch them. Below are the small changes.
- Ctrl+F in the code goes to the first result while one types (`ui/search-panel.js`).
- The editor can have a window of its own (`window.rs`): the WebView2 that comes with Windows 11, in a window without a title bar.
  The header of the page is the only bar: who we are on the left, the commands in the middle, the buttons of the window on the
  right (`.window`, when the page is opened with `?window`). Where WebView2 is missing the browser is used.
- The settings are a page like the others (`ui/settings.js`): a line each, with its name and what it does on the left and how
  it is now on the right. What belongs to a feature stays beside that feature.
- Everything that changes the bar can be undone, the features of the dashboard too (`featureStep`). What the editor does by itself,
  such as tidying the CSS, is never a step of its own.
- The wheel and the arrow keys go from one multiple of the step to the next (`stepped`). A field that only takes whole or
  positive numbers says so with `whole` and `min`.
- Ready-made choices only where people asked for them: the bin has two places for pictures of one's own, and no set of ours.
- What opens and closes in the page is a `<details>`, all with one look: an arrow that turns, a name and a fainter hint.
- Both previews lie over the same drawing (`ui/backdrops.js`), chosen above the Start menu: SVG of a few hundred bytes with
  sharp edges and fine detail, or transparency, blur and grain couldn't be judged.
- An app of the bar is drawn in all its states at once (`ui/app-preview.js`), on two bars of five so that none is out of sight, since the real one is in one at a time. It works
  out the style with a cascade of its own, which must follow the one in `css.rs`. A click on a drawing leads to its state.
- A submenu is opened and closed by our code alone (`popover="manual"`, `openSub` and `closeSub`), and only an item the
  pointer rests on opens it. Left to the browser it closed at the press of its own item.
- In the Start menu each strip that reaches the edges is a container, and what is drawn in it hangs from it.
- Every change can be undone with Ctrl+Z, in the fields and in the code: there is a single history, in `app.js`.
- Global variables are grouped by type: Windows' accent first and always there, then colors, sizes, times, text, custom.
- A reload brings back the same element, state, panels, scroll and undo history, and no change is ever lost.
- A theme is a file of the user's. Nothing replaces a style that isn't saved in one without asking.
- The measures of an element are drawn as in a browser's inspector (`ui/box.js`). They can be folded into one line, or
  hidden and brought back in the settings.
- Everything works from the keyboard, with a visible focus, in light and dark, and down to 375px wide.

## Adding things

**An element:** a line in `CATALOG` (`ui/catalog.js`). `show` lists its groups; size, margins, padding, position and blur
appear by themselves where Windows has them. Try each on the real bar and list in `hide` those that change nothing.
Selectors for the Start menu begin with `StartMenu`.

**A property:** map it in `crates/core/src/map.rs` with a test, add a field in `GROUPS` (`ui/app.js`), offer it in
`PROPERTIES` (`ui/code.js`) and list it in `docs/css.md`.

**A state:** `State` in `crates/core/src/css.rs`, `STATES` in `ui/catalog.js`, `docs/css.md`.

**A symbol for `icon: symbol()`:** a line in `ui/symbols.js`. The editor and `crates/core/src/symbols.rs` both read it.

**An included theme:** `ui/themes.js`. All share one set of rules and differ in their variables. One rule per element:
the fields show the last one. Try it on the bar and in the Start menu.

**A file for the page:** also list it in `ASSETS` (`crates/host/src/server.rs`), or the final program won't serve it.

**A text:** see Words.

**A dependency:** only for the editor, bundled into a file in `ui/`. Nothing from the network at run time,
except looking for a new version of Chisel (`update.rs`), which the user can turn off.

## Mistakes already made

- An `onkeydown` handler that returns `false` cancels the key. `(e) => e.key === 'Enter' && x()` made HEX fields
  ignore typing. Use braces. Setting `input.value` from a script does not reveal this: test with real key presses.
- Animated values hide the real ones. Reading a button's background while it is lit and "restoring" it later left
  buttons lit forever. Save the value beneath the animation (`original()` in `engine.rs`).
- Never touch the `Setter` objects of a visual state: it crashed Explorer. Reading the names of states is safe.
- A relative size measured on an element we already changed shrinks at every edit. Count from Windows' own size.
- `RenderTransform` fails on text that Windows animates: offer margins there.
- Windows draws nothing for a picture it can't find and doesn't say so. Check and report it.
- Choosing a tab must not depend on the value it is about to change, or it jumps back.

- Text in the page comes from Windows and from files: use `textContent`, never `innerHTML`.
- The Start menu closes when the editor gets a click, and isn't redrawn while closed. `scene.rs` reads its elements and
  `ui/preview.js` draws them. A picture taken with `RenderTargetBitmap` never arrives while it is closed.
- The strip behind the search box isn't an element of Windows': Chisel adds an empty one, `SearchArea`, and takes it away.
  `FooterArea`, at the bottom, is the same.
- Replacing the brush of a part of the loading bar crashed Explorer: Windows animates that brush in `Error` and `Paused`
  (0x800F1000, a storyboard whose target is gone). Color the control and leave its parts alone.
- XAML tells of new elements from inside its own layout. Adding or removing any there crashes too: wait (`ui::post`).
  Give each element of ours a name nobody else has.
- Windows puts its own size back on the marks, the menu and what holds it, after us. `Held` takes it back, a limited number of
  times a second, or the two would go on for ever.
- The search results are in another program, `SearchHost.exe`, which runs in an AppContainer: it can read our DLL only if
  `ALL APPLICATION PACKAGES` may, and its pipe lives under `LOCAL\`. Its text box animates its own background and padding,
  so `search.rs` hides those and draws ours. Each time the window opens Windows also shifts the box to where the field of
  the Start menu is, counting from the usual place: with a style that adds up twice, so `keep_still` holds it.
- The search box of the Start menu is a button that is always on, and Windows holds its background and border with an
  animation, over any value of ours. `fit_field` hides that box and puts one of ours before it, under the same name.
- The shadow of the Start menu, and of the search results, belongs to an empty box beside the background. What is said of
  the corners of one has to reach the other.
- Of a list, count the `Items` and not the elements: Windows keeps some of those after their app is gone.
- A menu of Win32 is blurred without DPI awareness and light without two functions of `uxtheme.dll` that have only a number
  (`tray.rs`).
- The genie effect (`genie.rs`) with plain DWM thumbnails, one for each slice, costs Windows more the more there are: 96 of
  them left ten frames a second. As visuals of DirectComposition they all move with one `Commit`, at the pace of the screen.
- A window that opens is hidden with the cloak of Windows' virtual desktops (`away.rs`), as its picture stays alive under it.
  Windows takes the cloak off a window that has just been made: put it on again at every frame until it stays.
- The icons that grow (`extras.rs` in the tap) are expressions of the compositor: no code of ours runs as the pointer moves.
  They move aside by little and not at all where the effect ends, or the first icon would leave the screen. XAML doesn't
  know of those shifts, so a position read from `TransformToVisual` meanwhile is wrong: use `LayoutInformation`.
- `SPI_SETWORKAREA` with a notice makes the bar put its own room back, even while it is hidden. Without one it stays.
- The automation peer of the arrow of the hidden icons can be pressed itself; what its `GetPattern` returns can't.
- The window of the hidden icons, moved to a monitor with another scale, keeps its old size: count it anew.
- A call to COM inside a window hook lets other messages in, and the hook is entered again while it is still at work: a panic
  there ends Chisel. Events wait in a list and are taken one at a time (`genie.rs`).
- A window belongs to the button whose id (`Appid: …`) is its own, on the bar of its own monitor. Titles and order mislead, and
  the button can come after the window: ask again meanwhile, and bend toward the answer.
- The icon of Start is an animation (`AnimatedVisualPlayer`), which can't show a picture: with `icon` one of ours takes its
  place under the same name (`fit_still`).
- The rules of the page let in pictures of its own and `data:`, never `blob:`.
- Windows' own mark is stretched and stays in the middle only because it has a width: a row of ours in its place has to be
  centered. With a mark for each window the button keeps one background (`is_single`); Windows animates the margin that makes
  room for the second, so nobody else can set it meanwhile.
- A picture of a window takes a frame or two to show on the glass, and Windows tells of a new size once the screen shows it:
  what a transition needs is made before. Once the mouse is down on the button, a live picture already stands in for the
  window (`held` in `zoom.rs`). A copy of a 4K screen takes 60 to 110 ms, longer than a click. The second click on a title is held back for that
  (`twice.rs`). Its mouse hook lives only while the pointer is over a title: it slows down every move of the mouse.
- The animations of Windows stay off for the windows of the genie effect, the one in front too: turned off at the last
  moment, the picture of a minimized window is black.
- The drawing of the genie effect in the dashboard (`ui/genie.js`) follows the same curve as `genie.rs`: change them together.
- Windows' animation of a window can't be stopped once it has begun (`DWMWA_TRANSITIONS_FORCEDISABLED` comes too late from
  the event). So it is off beforehand, and on again while the window is minimized and when Chisel leaves.
- `ActualWidth` of a text is the width of its letters, which lie at the other end of its room when aligned right (`indent`).
- XAML draws an SVG only with `RasterizePixelWidth` and `Height` set, and otherwise fails with nothing but “Other”. An SVG
  with its own width and height stays that small, so `symbols::fit` takes them away.
- The programs an icon stands for are known by name only. The editor asks `pictures.rs` for them, never the tap.
- Windows tells only the newest connection of what changes on the bar, so every Chisel that starts makes one, also where its
  module is already loaded (`listen` in the tap). Try starts in turn with another version: that is how custom icons got lost.
- No window of ours can lie over the Start menu, so the picker covers it with an element of its own (`Veil`), named
  `ChiselCover` so that nothing else counts it.
- XAML's own opacity transition is ignored by the taskbar, so Chisel animates opacity itself (`fade_opacity`).
- Prettier turns property names to lowercase, which breaks XAML's own. `ui/format.js` shields them.

## Privacy

The repository is public. Screenshots must not show the user's name, files, pinned apps or Start menu, and nothing in
the code or in a commit may contain their e-mail address or the path of their folder.

## Before you finish

1. `cargo test`, `cargo clippy --all-targets`, and `node --test` in `ui`.
2. On the real bar: the change shows, and after `chisel stop` the bar is identical to before.
3. Measure `chisel run`: about 2.5 MB of private memory (6 with the genie effect and the bin) and no CPU while idle. It must not load `winhttp.dll`.
4. Look at the editor in light, dark and narrow.
5. Never overwrite `~/.chisel/style.css`: test with another file (`chisel dev other.css`).
6. Never simulate keys or open the Start menu while the user is at the computer: their typing ends up there.
