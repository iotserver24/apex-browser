// Single-weight crisp vector icon set (no emoji icons anywhere in chrome).

function svg(body: string, viewBox = "0 0 24 24"): string {
  return `<svg viewBox="${viewBox}" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${body}</svg>`;
}

export const icons = {
  logo: () =>
    `<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12.6 2.5 4.2 20.5h3.7l4.3-9.7 1.8 4.4H11l-1.4 3h5.7l1.1 2.3h3.9L12.6 2.5Z"/></svg>`,
  back: () => svg(`<path d="M15 18 9 12l6-6"/>`),
  forward: () => svg(`<path d="m9 18 6-6-6-6"/>`),
  reload: () =>
    svg(`<path d="M21 12a9 9 0 1 1-2.64-6.36"/><path d="M21 3v6h-6"/>`),
  home: () =>
    svg(`<path d="M3 10.5 12 3l9 7.5"/><path d="M5 9.5V20h14V9.5"/>`),
  plus: () => svg(`<path d="M12 5v14M5 12h14"/>`),
  close: () => svg(`<path d="M18 6 6 18M6 6l12 12"/>`),
  minimize: () => svg(`<path d="M5 12h14"/>`),
  maximize: () => svg(`<rect x="5" y="5" width="14" height="14" rx="1"/>`),
  restore: () =>
    svg(`<rect x="7" y="4" width="13" height="13" rx="1"/><path d="M4 8v11a1 1 0 0 0 1 1h11"/>`),
  search: () =>
    svg(`<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>`),
  lock: () =>
    svg(`<rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>`),
  globe: () =>
    svg(`<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/>`),
  shield: () =>
    svg(`<path d="M12 3 4 6v6c0 5 3.4 8.2 8 9 4.6-.8 8-4 8-9V6l-8-3Z"/><path d="m9 12 2 2 4-4"/>`),
  shieldOff: () =>
    svg(`<path d="M12 3 4 6v6c0 5 3.4 8.2 8 9 4.6-.8 8-4 8-9V6l-8-3Z"/><path d="m9 9 6 6"/>`),
  star: (filled = false) =>
    filled
      ? `<svg viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9L12 3Z"/></svg>`
      : svg(`<path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9L12 3Z"/>`),
  gauge: () =>
    svg(`<path d="M4.9 18.4a9 9 0 1 1 14.2 0"/><path d="M12 13l4-4"/><circle cx="12" cy="13" r="1.2"/>`),
  cpu: () =>
    svg(`<rect x="6" y="6" width="12" height="12" rx="1.5"/><rect x="9.5" y="9.5" width="5" height="5"/><path d="M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4"/>`),
  ram: () =>
    svg(`<rect x="2" y="7" width="20" height="9" rx="1.5"/><path d="M6 16v3M10 16v3M14 16v3M18 16v3M6 10v3M10 10v3M14 10v3M18 10v3"/>`),
  network: () =>
    svg(`<path d="M5 12.5a9.5 9.5 0 0 1 14 0"/><path d="M8.5 16a5 5 0 0 1 7 0"/><circle cx="12" cy="19" r="1"/>`),
  broom: () =>
    svg(`<path d="M19 4 9.5 13.5"/><path d="m5 12 7 7-3.5 2L3 15.5 5 12Z"/><path d="m9.5 13.5 1 1"/>`),
  palette: () =>
    svg(`<path d="M12 3a9 9 0 1 0 0 18h1.5a2 2 0 0 0 1.4-3.4c-.6-.6-.2-1.6.7-1.6H18a3 3 0 0 0 3-3A9 9 0 0 0 12 3Z"/><circle cx="8" cy="11" r="1"/><circle cx="11" cy="7.5" r="1"/><circle cx="15.5" cy="9" r="1"/>`),
  history: () =>
    svg(`<path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l3 2"/>`),
  bookmark: () =>
    svg(`<path d="M6 4h12v16l-6-4-6 4V4Z"/>`),
  download: () =>
    svg(`<path d="M12 3v12"/><path d="m7 10 5 5 5-5"/><path d="M5 20h14"/>`),
  settings: () =>
    svg(`<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.6 1.6 0 0 0 .3 1.8l.1.1-2 2-.1-.1a1.6 1.6 0 0 0-1.8-.3 1.6 1.6 0 0 0-1 1.5V21h-2.8v-.1a1.6 1.6 0 0 0-1-1.5 1.6 1.6 0 0 0-1.8.3l-.1.1-2-2 .1-.1a1.6 1.6 0 0 0 .3-1.8 1.6 1.6 0 0 0-1.5-1H3v-2.8h.1a1.6 1.6 0 0 0 1.5-1 1.6 1.6 0 0 0-.3-1.8L4.2 7l2-2 .1.1a1.6 1.6 0 0 0 1.8.3 1.6 1.6 0 0 0 1-1.5V3H12v.1a1.6 1.6 0 0 0 1 1.5 1.6 1.6 0 0 0 1.8-.3l.1-.1 2 2-.1.1a1.6 1.6 0 0 0-.3 1.8 1.6 1.6 0 0 0 1.5 1H21V12h-.1a1.6 1.6 0 0 0-1.5 1Z"/>`),
  gamepad: () =>
    svg(`<rect x="2" y="7" width="20" height="10" rx="4"/><path d="M6 12h4M8 10v4"/><circle cx="15.5" cy="11" r=".8"/><circle cx="18" cy="13" r=".8"/>`),
  play: () => svg(`<polygon points="7 5 19 12 7 19 7 5"/>`),
  terminal: () =>
    svg(`<path d="m5 8 4 4-4 4"/><path d="M12 16h7"/>`),
  moon: () =>
    svg(`<path d="M20 14.5A8.5 8.5 0 0 1 9.5 4 7 7 0 1 0 20 14.5Z"/>`),
  sleep: () =>
    svg(`<path d="M4 7h6l-6 6h6"/><path d="M14 5h6l-6 6h6"/><path d="M13 15h4l-4 4h4"/>`),
  split: () =>
    svg(`<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M12 4v16"/>`),
  pin: () =>
    svg(`<path d="M12 17v5"/><path d="M8 3h8l-1 6 3 3v2H6v-2l3-3-1-6Z"/>`),
  volume: () =>
    svg(`<path d="M11 5 6 9H3v6h3l5 4V5Z"/><path d="M15.5 8.5a5 5 0 0 1 0 7"/><path d="M18.5 5.5a9 9 0 0 1 0 13"/>`),
  volumeMute: () =>
    svg(`<path d="M11 5 6 9H3v6h3l5 4V5Z"/><path d="m22 9-6 6M16 9l6 6"/>`),
  zap: () =>
    svg(`<polygon points="13 2 4 14 11 14 10 22 20 10 13 10 13 2"/>`),
  trash: () =>
    svg(`<path d="M4 7h16"/><path d="M10 11v6M14 11v6"/><path d="M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12"/><path d="M9 7V4h6v3"/>`),
  message: () =>
    svg(`<path d="M21 15a2 2 0 0 1-2 2H8l-5 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/>`),
  code: () =>
    svg(`<path d="m8 9-4 3 4 3"/><path d="m16 9 4 3-4 3"/><path d="m14 5-4 14"/>`),
  external: () =>
    svg(`<path d="M14 4h6v6"/><path d="M10 14 20 4"/><path d="M20 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h5"/>`),
  chevronDown: () => svg(`<path d="m6 9 6 6 6-6"/>`),
  copy: () =>
    svg(`<rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>`),
  puzzle: () =>
    svg(`<path d="M19.4 13a1.6 1.6 0 0 1 0 3.2H18v2.3a1.5 1.5 0 0 1-1.5 1.5h-2.3v-1.4a1.6 1.6 0 0 0-3.2 0V20H8.7a1.5 1.5 0 0 1-1.5-1.5v-2.3H5.8a1.6 1.6 0 0 1 0-3.2h1.4V10H5.8a1.6 1.6 0 0 1 0-3.2h1.4V5.5A1.5 1.5 0 0 1 8.7 4H11v1.4a1.6 1.6 0 0 0 3.2 0V4h2.3A1.5 1.5 0 0 1 18 5.5v2.3h1.4a1.6 1.6 0 0 1 0 3.2H18v2h1.4Z"/>`),
  folder: () =>
    svg(`<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z"/>`),
};

export function workspaceIcon(name: string): string {
  switch (name) {
    case "play":
      return icons.play();
    case "terminal":
      return icons.terminal();
    case "code":
      return icons.code();
    default:
      return icons.gamepad();
  }
}
