// The symbols that `icon: symbol(name, color)` draws, on the same 24-unit grid as icons.js. This is their only
// home: crates/core/src/symbols.rs reads this file too, one symbol a line, so keep the lines alike.
export const SYMBOLS = {
  lens: ['Lens', '<circle cx="10.5" cy="10.5" r="6.5"/><path d="m15.5 15.5 5 5"/>'],
  'lens-left': ['Lens on the left', '<circle cx="13.5" cy="10.5" r="6.5"/><path d="m8.5 15.5-5 5"/>'],
  'lens-bold': ['Bold lens', '<g stroke-width="3.2"><circle cx="10.5" cy="10.5" r="6"/><path d="m15.2 15.2 5 5"/></g>'],
  'lens-plus': ['Lens with a plus', '<circle cx="10.5" cy="10.5" r="6.5"/><path d="m15.5 15.5 5 5M10.5 8v5M8 10.500h5"/>'],
  'lens-list': ['Lens with a list', '<circle cx="14" cy="10.5" r="5"/><path d="m17.8 14.3 3.7 3.700M3 5.500h4M3 11h3M3 16.500h8"/>'],
  spark: ['Spark', '<path d="M12 3c.8 5.4 3.6 8.2 9 9-5.4.8-8.2 3.6-9 9-.8-5.4-3.6-8.2-9-9 5.4-.8 8.2-3.6 9-9z"/>'],
  star: ['Star', '<path d="m12 3.5 2.6 5.5 6 .8-4.4 4.2 1.1 6-5.3-2.900L6.7 20l1.1-6-4.4-4.2 6-.8z"/>'],
  bolt: ['Bolt', '<path d="M13.5 3 5 13.500h6L10 21l9-11h-6.200z"/>'],
  compass: ['Compass', '<circle cx="12" cy="12" r="9"/><path d="m15.5 8.5-2 5-5 2 2-5z"/>'],
  target: ['Target', '<circle cx="12" cy="12" r="6.5"/><path d="M12 2.500v5M12 16.500v5M2.5 12h5M16.5 12h5"/>'],
  prompt: ['Terminal', '<path d="m4.5 6 6 6-6 6M13 18.500h7"/>'],
  command: ['Command', '<path d="M9 9h6v6H9zM9 9H6.500A2.8 2.8 0 1 1 9 6.500zM15 9V6.500A2.8 2.8 0 1 1 17.5 9zM15 15h2.500a2.8 2.8 0 1 1-2.5 2.500zM9 15v2.500A2.8 2.8 0 1 1 6.5 15z"/>'],
  slash: ['Slash', '<rect x="3.5" y="3.5" width="17" height="17" rx="4"/><path d="m14 8-4 8"/>'],
  grid: ['Tiles', '<path d="M4 4h6.500v6.500H4zM13.5 4H20v6.500h-6.500zM4 13.500h6.500V20H4zM13.5 13.500H20V20h-6.500z"/>'],
  chevron: ['Arrow', '<path d="m9 5 7 7-7 7"/>'],
  dot: ['Dot', '<circle cx="12" cy="12" r="4" fill="currentColor"/>'],
  windows: ['Windows', '<path fill="currentColor" stroke="none" d="M1.400.5h10.100v11H.5V1.400a.9.9 0 0 1 .9-.9zM12.500.5h10.100a.9.9 0 0 1 .9.9v10.100h-11zM.5 12.500h11v11H1.400a.9.9 0 0 1-.9-.9zM12.500 12.500h11v10.100a.9.9 0 0 1-.9.9H12.500z"/>'],
};

/** `symbol(lens, #ffffff)` → ['lens', '#ffffff'], or null. */
export const readSymbol = (value) => value?.match(/^symbol\(\s*([\w-]+)\s*,\s*(.+?)\s*\)$/)?.slice(1) ?? null;

export const symbolSvg = (name, color) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="${color}" color="${color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${SYMBOLS[name]?.[1] ?? ''}</svg>`;
