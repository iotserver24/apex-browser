# Apex Native (Pure Rust · Zero Shell WebView)

Ultra-lightweight sibling edition of **Apex Browser** built with **100% pure Rust** — **no Bun, no Node, no Vite, no Tauri, and no `"shell"` WebView process**.

## Why It Uses Dramatically Less RAM
- **On Linux**, the entire browser UI (tab bar, omnibox, Speed Dial Start Page, Extensions popover, Reactor status bar) renders as **native GTK3 widgets** inside `apex-native`'s single process.
  - Zero `WebKitWebProcess` for the browser chrome (eliminates the ~150 MB shell WebView completely!).
  - Uses native `gtk::Stack` switching — zero coordinate math, works natively on **both Wayland and X11**.
  - Pure `/proc` memory reader (zero `sysinfo` crate memory overhead).
  - True tab hibernation: sleeping a tab drops its `wry::WebView` and removes it from `gtk::Stack` so the OS renderer process exits immediately.
- **On Windows**, uses `tao` + `wry` (WebView2) with full multi-tab chrome, omnibox, Speed Dial, Extensions panel, `ZZZ` background hibernation, Game Mode, Force Dark, and adblock (zero `unsafe` code, zero Bun/Node/Vite).

## Build & Run (Zero Bun Needed!)

```bash
cd apex-native
cargo run --release
```

Binary output:
- Linux: `apex-native/target/release/apex-native`
- Windows: `apex-native\target\release\apex-native.exe`

## Shortcuts (Linux GTK Shell)
- `Ctrl+T` — New tab (0 MB native Speed Dial)
- `Ctrl+W` — Close active tab
- `Ctrl+L` — Focus address bar
- `Ctrl+R` — Reload active tab
- `Ctrl+Shift+G` — Toggle Game Mode (hibernates all background tabs)
