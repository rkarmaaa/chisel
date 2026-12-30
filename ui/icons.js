// Line icons on a 24-unit grid.
const PATHS = {
  bar: '<rect x="2" y="13" width="20" height="7" rx="2.500"/><path d="M6 16.500h.01M10 16.500h.01M14 16.500h.01"/><path d="M4 9V6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v3"/>',
  line: '<path d="M3 8h18"/><path d="M5 13h14v6H5z" opacity=".45"/>',
  app: '<rect x="4" y="4" width="16" height="16" rx="4.500"/><path d="M9 12h6M12 9v6"/>',
  image: '<rect x="3.500" y="4.500" width="17" height="15" rx="3"/><circle cx="9" cy="10" r="1.500"/><path d="m5 18 5-4.500 3 2.500 3-3 4 4"/>',
  dot: '<rect x="6" y="3" width="12" height="12" rx="3"/><path d="M9 20h6" stroke-width="3"/>',
  start: '<path d="M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z"/>',
  text: '<path d="M5 7V5h14v2M12 5v14M9 19h6"/>',
  clock: '<circle cx="12" cy="12" r="8.500"/><path d="M12 7v5l3.500 2"/>',
  date: '<rect x="4" y="5" width="16" height="15" rx="3"/><path d="M4 10h16M8.500 3v4M15.500 3v4"/>',
  volume: '<path d="M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM15.500 9a4.500 4.500 0 0 1 0 6M18 6.500a8 8 0 0 1 0 11"/>',
  chevron: '<path d="m6 15 6-6 6 6"/>',
  bell: '<path d="M6 10a6 6 0 0 1 12 0c0 5 2 6 2 7H4c0-1 2-2 2-7zM10 20.500h4"/>',
  undo: '<path d="M9 14 4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3"/>',
  redo: '<path d="m15 14 5-5-5-5M20 9H10a6 6 0 0 0 0 12h3"/>',
  eye: '<path d="M2.500 12S6 5.500 12 5.500 21.500 12 21.500 12 18 18.500 12 18.500 2.500 12 2.500 12z"/><circle cx="12" cy="12" r="2.800"/>',
  palette: '<path d="M12 3a9 9 0 0 0 0 18c1.500 0 2-1 2-2 0-1.500-1-2 0-3s2-.5 3.500-.5A3.500 3.500 0 0 0 21 12c0-5-4-9-9-9z"/><path d="M8 11h.01M11 7.500h.01M15.500 8.500h.01" stroke-width="2.500"/>',
  code: '<path d="m8 7-5 5 5 5M16 7l5 5-5 5"/>',
  gear: '<path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>',
  target: '<path d="m10 10 10 4-4.500 1.500L14 20z"/><path d="M5 8V5h3M16 5h3v3M8 19H5v-3"/>',
  trash: '<path d="M4 7h16M9 7V4h6v3M6.500 7l1 13h9l1-13"/>',
  import: '<path d="M12 4v11m-4-4 4 4 4-4M4 19h16"/>',
  export: '<path d="M12 15V4M8 8l4-4 4 4M4 19h16"/>',
  power: '<path d="M12 3v8M7 6.500a8 8 0 1 0 10 0"/>',
  drop: '<path d="M12 3.500s6 6 6 10.500a6 6 0 0 1-12 0c0-4.500 6-10.500 6-10.500z"/>',
  glass: '<rect x="4" y="4" width="16" height="16" rx="4"/><path d="m8 12 4-4M8 17l9-9M13 17l4-4"/>',
  border: '<path d="M4 20V10a6 6 0 0 1 6-6h10" stroke-width="2.600"/><path d="M20 9v11H9" opacity=".45"/>',
  size: '<path d="M4 9V4h5M20 15v5h-5M4 4l6 6M20 20l-6-6"/>',
  move: '<path d="M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3"/>',
  close: '<path d="m6 6 12 12M18 6 6 18"/>',
};

export function icon(name) {
  const t = document.createElement('template');
  t.innerHTML = `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${PATHS[name] ?? PATHS.app}</svg>`;
  return t.content.firstChild;
}
