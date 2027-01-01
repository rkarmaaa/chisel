<img src="ui/icon.svg" alt="" width="72">

# Chisel

**Restyle the Windows 11 taskbar and Start menu, and watch every change as you make it.**

![A few lines of CSS change the taskbar's background, buttons, active app and indicators](docs/css-to-taskbar.gif)

Chisel doesn't replace the taskbar. It changes the look of the one Windows draws, and puts it back when you quit.

- **No code needed.** Choose something, change a value, see it happen.
- **CSS if you want it.** The code sits beside the fields, with suggestions as you type, and the two stay in step.
- **Light.** With the editor closed it uses about 2.5 MB of private memory and almost no CPU.

## Install

Download the installer from the [latest release](https://github.com/rkarmaaa/chisel/releases/latest) and open it. You need
Windows 11 on an x64 PC, but no administrator.

Windows may say it doesn't recognize the app, because the installer isn't signed. Choose *More info*, then *Run anyway*.

The editor opens in your browser, or in a window of its own if you choose so in the settings. It speaks English and Italian.

## How it works

![The editor: elements on the left, fields in the middle, CSS on the right](docs/editor.jpg)

1. **Start from the dashboard:** apply a theme and tick what you want to see. For anything finer, choose it from the list
   on the left, or press *Pick on the taskbar* and click the taskbar.
   To pick something inside the Start menu or the hidden icons, hold Ctrl while you click to open them, then let go.
   Hold Alt to see the paddings and the gaps of the element under the pointer.
2. **Change the values** in the middle. The tabs above them are for states, such as the active app or the pointer over it.
3. **Close the editor** when you are done. Your style is already saved and stays on.

The Start menu closes when you click elsewhere, so the editor draws a live preview of it. You can click that too.
For the apps on the taskbar it draws one in every state: open, in front, with several windows, loading.

The **Start button** can have its icon in a single color, or a picture of yours in its place.

### More than a style

![The features of the dashboard, each with its drawing](docs/dashboard.jpg)

These are in the dashboard too, all off until you tick them:

- **Genie effect.** Windows pour into their button when you minimize them, and come back out of it.
- **Full screen transition.** Windows grow to fill the screen and shrink back instead of jumping from one size to the other.
- **Magnify the icons.** They grow as the pointer comes near, as in the Dock of a Mac.
- **Recycle Bin** after the last app, in the style of your other buttons. It can have two pictures of yours, for when it is
  empty and when it is full, and a thin line before it.
- **Monitors.** With more than one, choose which show the taskbar and the arrow of the hidden icons.

### Genie effect

Minimize a window and it pours into its button on the taskbar, as on a Mac; open it and it comes back out. Games and
programs that fill the screen are left alone, and so is any program you choose. Turn on *Genie effect* in the dashboard, where
a drawing shows it in motion, and choose how long it takes: from 100 to 1500 ms, in steps of 10.

It is off to begin with, and light: the graphics card moves the picture and nothing runs until you minimize a window. While
it is on, Windows doesn't animate windows when you maximize or close them. Programs that run as administrator keep Windows'
own animation, and so does everything if you have turned off animations in Windows.

The full screen transition takes from 80 to 800 ms. It starts with the button of a window, a double click
on its title or the keyboard, and the graphics card does the work here too. While it is on, Chisel looks ten times a second whether
the pointer is over the title of the window in front, which a processor hardly notices, and not at all in a full screen game.

### Everyday use

Chisel's icon beside the clock reopens the editor or pauses your style. To have the style at every start of the PC, turn
on *Start with Windows* in the settings, where the language is too.

### Updates

Once a day, when it starts, Chisel asks GitHub whether there is a new version, checks that the installer is the published
one and installs it while the editor is closed. In the editor you choose when. It sends nothing about you or your PC, and
you can turn it off in the settings. *Check for updates*, there and in the menu of the icon beside the clock, looks
right away.

## Themes

![The five included themes: Glass, Islands, Aurora, Paper and Minimal](docs/themes.png)

Start from an included theme, change it and save it among your own. You can keep as many as you like, export them as
`.css` files and import other people's. Pictures stay on your PC and are not part of the exported file.

## Writing CSS

```css
:root { --accent: AccentColor; } /* the color chosen in Windows */

#BackgroundFill { background: #121212; }
TaskListButton { border-radius: 14px; transition: background 150ms; }
TaskListButton:active { background: var(--accent); }
```

The [CSS guide](docs/css.md) lists selectors, states, units, properties and the Start menu.

## If something goes wrong

- **You want the original taskbar:** right-click Chisel's icon, then *Quit and restore the taskbar*. Or run `chisel stop`.
- **The taskbar keeps restarting:** Chisel notices and pauses your style by itself.
- **Another app changes the taskbar:** TranslucentTB and some Windhawk mods can conflict with Chisel.

Chisel works inside Explorer. A Windows update can change the taskbar's elements and leave some rules without effect.

## Known limits

- The overall height of the taskbar stays the one Windows gives it.
- Network and volume symbols are characters of a special font, so `font-family` doesn't change them.
- Blur acts on what is behind the taskbar, so over a plain background you won't notice it.
- The preview of the Start menu shows a plain figure in place of your account's picture.

## Commands

| Command | Effect |
|---|---|
| `chisel` | opens the editor |
| `chisel run` | applies the style, without the editor |
| `chisel stop` | quits Chisel and restores the taskbar |
| `chisel autostart on` / `off` | starts with Windows, or not |

Your style is in `%USERPROFILE%\.chisel\style.css` and your themes in the `themes` folder beside it. You can edit the
style with any program: while the editor is open, the taskbar updates when you save. `chisel dev` and `chisel run` take
another file as an argument.

## Working on the code

| Folder | Contents |
|---|---|
| `crates/core` | reads the CSS and turns it into Windows' own properties |
| `crates/tap` | the DLL that applies styles inside the taskbar and the Start menu |
| `crates/host` | `chisel.exe`: connection, editor server, icon beside the clock |
| `crates/bindgen` | regenerates the Windows bindings: `cargo run -p chisel-bindgen` |
| `ui` | the editor: HTML, CSS and JavaScript without a framework |
| `installer` | the Windows installer, built by GitHub for every tag `v*` |
| `design` | logo, trial icons and a sample theme (`grafite.css`) |

You need [Rust](https://rustup.rs) 1.88 or later. `cargo build --release` makes `target\release\chisel.exe`, and
`cargo build --profile fast` builds quickly and reads `ui/` from disk: reload the page to see a change.
The code panel uses [CodeMirror](https://codemirror.net) and [Prettier](https://prettier.io), already bundled in `ui`.
To update them, run `npm ci` and `npm run build` in `ui/codemirror`.
Tests are `cargo test` and, inside `ui`, `node --test`. Read [DESIGN.md](DESIGN.md) before changing the interface.

## License

[MIT](LICENSE), © 2026 [rkarmaaa](https://github.com/rkarmaaa), who created Chisel and publishes it here. You can use, change
and share it, as long as you keep this notice. CodeMirror and Prettier are under their own MIT licenses, in `ui/codemirror`.
