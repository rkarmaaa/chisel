// Ready-made themes, and turning a style into a file to share. A theme is a plain style
// sheet with a header, so the bar loads it exactly as it loads anything else.

export const THEMES = [
  { name: 'Vetro', look: { bar: 'linear-gradient(#ffffff2e,#ffffff14)', app: '#ffffff26', r: 7 }, css: `#BackgroundFill {
  background: rgb(22 26 36 / 58%);
  backdrop-filter: blur(28px) saturate(170%);
  grain: 0.04;
}
#BackgroundStroke {
  background: #ffffff30;
}
TaskListButton {
  border-radius: 10px;
}
` },
  { name: 'Isole', look: { bar: 'transparent', app: '#20242ef2', r: 7 }, css: `#BackgroundFill {
  background: transparent;
}
#BackgroundStroke {
  display: none;
}
TaskListButton {
  background: rgb(24 27 36 / 92%);
  border: 1px solid #ffffff1f;
  border-radius: 12px;
  margin: 0px 2px;
}
#LaunchListButton {
  background: rgb(24 27 36 / 92%);
  border-radius: 12px;
}
#NotificationCenterButton {
  background: rgb(24 27 36 / 92%);
  border-radius: 12px;
}
#ControlCenterButton {
  background: rgb(24 27 36 / 92%);
  border-radius: 12px;
}
ChevronIconView {
  background: rgb(24 27 36 / 92%);
  border-radius: 12px;
}
#NonActivatableStack IconView {
  background: rgb(24 27 36 / 92%);
  border-radius: 12px;
}
` },
  { name: 'Aurora', look: { bar: 'linear-gradient(90deg,#231447,#0c3f5c 50%,#0d5a4c)', app: '#ffffff1f', r: 9 }, css: `#BackgroundFill {
  background: linear-gradient(90deg, #231447, #0c3f5c 50%, #0d5a4c);
  grain: 0.05;
}
#BackgroundStroke {
  display: none;
}
TaskListButton {
  background: #ffffff14;
  border-radius: 20px;
  margin: 0px 2px;
}
#RunningIndicator {
  background: #6ef3d0;
}
` },
  { name: 'Carta', look: { bar: '#efe6d6', app: '#ffffffb0', r: 5 }, css: `#BackgroundFill {
  background: #efe6d6;
  grain: 0.1;
}
#BackgroundStroke {
  background: #cdbfa6;
}
TaskListButton {
  background: #ffffff80;
  border-radius: 8px;
  margin: 0px 1px;
}
#RunningIndicator {
  background: #6b5a42;
}
SystemTrayFrame {
  color: #3b3226;
}
` },
  { name: 'Essenziale', look: { bar: '#0b0c0e', app: 'transparent', r: 4 }, css: `#BackgroundFill {
  background: #0b0c0e;
}
#BackgroundStroke {
  display: none;
}
TaskListButton #Icon {
  width: 20px;
}
SystemTrayFrame {
  color: #b9bec7;
  font-size: 11px;
}
` },
];

const HEAD = /^\/\* Tema Chisel: (.*?) \*\/\n+/;

export const exportTheme = (name, css) => `/* Tema Chisel: ${name.replaceAll('*/', '')} */\n\n${css.replace(HEAD, '').trim()}\n`;

export function readTheme(text, fallback) {
  const css = text.replace(/^\uFEFF/, '').replaceAll('\r\n', '\n');
  return { name: css.match(HEAD)?.[1] ?? fallback, css };
}

/** Pictures on this computer, which a theme can name but not carry along. */
export const localFiles = (css) => [...css.matchAll(/url\(\s*["']?((?:file:|[a-z]:[\\/]|\\\\)[^"')]*)/gi)].map((m) => m[1]);
