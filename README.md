# Apex Browser

An ultra-lightweight **Opera GX–inspired gaming browser** built with **Tauri v2**, **Rust**, and **zero-framework TypeScript/Vite**.

Instead of bundling an entire second Chromium runtime (~300–500 MB idle overhead), Apex runs a minimal Rust host + vanilla TS shell and mounts **OS-native child WebViews** (WebKitGTK on Linux, WebView2 on Windows, WKWebView on macOS) with **true per-tab hibernation** — unloading background tabs completely from memory until you click them again.

---

## Key Features

- **Native Multi-WebView Engine (No `<iframe>` hacks)** — Real sites (Discord, Twitch, YouTube, GitHub, Steam, Reddit) load natively inside Tauri v2 `WebviewBuilder` child views with strict capability isolation (`capabilities/default.json` grants IPC only to the trusted `shell` WebView).
- **True Tab Hibernation & Lazy Restore** — Background tabs can be slept manually, automatically after idle timeout, or lazily on startup (`webview.close()` unloads the OS renderer process; metadata stays intact for instant restore).
- **Reactor (Real Telemetry via Linux PSS / `sysinfo`)**
  - Measures **Apex's actual process-tree memory** using Linux **PSS** (`/proc/<pid>/smaps_rollup`, fallback `VmRSS`) while skipping thread-group duplicates — avoiding the inflated shared-memory counts caused by naive RSS summing.
  - Live **RX/TX network throughput** & **RAM sparklines** rendered on `<canvas>` only while the drawer is open.
  - **RAM Limiter** (Soft cap hibernates LRU background tabs; Hard cap includes pinned tabs).
  - **CPU Limiter** (cooperative JS timer throttling in background child WebViews; OS-level cgroup/affinity limiting is not applied).
  - **Hot Tabs Killer** with one-click Sleep / Wake / Kill.
  - **Game Mode (`Ctrl+Shift+G`)** — sleeps background tabs, disables UI animations/transitions, mutes UI sound FX, and reduces telemetry polling frequency.
- **Native Extensions & Userscripts (`Ctrl+Shift+E`)**
  - Ships 6 built-in content extensions: **Clean URLs** (strips tracking params), **Cookie & Popup Shield**, **YouTube Focus**, **Twitch Lean**, **Auto-Mute Background**, and **Live FPS Counter**.
  - Imports local unpacked **MV2/MV3 folders (`manifest.json` `content_scripts`)**, `.user.js` **userscripts**, and `.css` stylesheets from disk or pasted inline.
  - *Honest note:* OS WebViews do not expose Chromium's private `chrome.*` background service-worker API, so content-script/CSS/userscript extensions run natively while full Chrome Web Store `.crx` worker APIs are not supported.
- **Sidebar & Workspaces** — Switch between Gaming, Stream, and Dev workspaces, quick-launch Discord/Twitch, and keep a live PSS RAM meter on the left rail.
- **Split Screen View (`Ctrl+\`)** — Render two live native child WebViews side-by-side.
- **Built-in Ad & Tracker Shield** — Local host blocklist + `fetch`/`XHR` filter + cosmetic CSS hiding + per-site whitelist toggle.
- **Force Dark Mode & GX Mods** — Instant dark-page inversion preserving images/videos, 6 curated accent themes (`Crimson`, `Cyan`, `Lime`, `Amber`, `Violet`, `Ice`), live Custom CSS injection, and zero-asset Web Audio API synthesized UI sound FX.
- **GX Cleaner** — One-click hibernation, history, closed-tabs buffer, downloads log, and counter cleanup.
- **Speed Dial & GX Corner** — Clean start page with quick-launch bookmarks, free games/deals links, and live memory comparison against an estimated Chromium baseline.

---

## Architecture

```text
src-tauri/
  Cargo.toml                # Tauri 2.2 (unstable multi-webview) + sysinfo 0.33 + optimized release profile
  capabilities/default.json # Strict IPC access restricted to "shell" webview only
  src/
    lib.rs                  # WindowBuilder + shell WebView + background telemetry/limiter thread
    models.rs               # Shared state, tabs, workspaces, GX limits, settings, cleaner types
    storage.rs              # Atomic JSON persistence in OS app data directory
    adblock.rs              # Host blocker + JS init script (adblock, force dark, custom CSS, mute, throttle)
    telemetry.rs            # Real process-tree RSS, CPU, and network RX/TX sampling
    browser.rs              # Native child WebView lifecycle, split view, hibernation, RAM enforcement
    commands.rs             # Typed IPC command handlers
src/
  main.ts                   # Shell bootstrap, ResizeObserver viewport sync, shortcuts, fine-grained telemetry patch
  api.ts                    # Typed Tauri invoke/event wrappers + standalone browser preview fallback
  state.ts                  # Lightweight reactive state store
  icons.ts                  # Single-weight SVG icon library
  sounds.ts                 # Synthesized Web Audio API GX sound effects
  styles/                   # Obsidian theme tokens, chrome layout, and view styles
  components/               # Sidebar, Titlebar/Tabs, Toolbar/Omnibox, Start Page, GX Control, Panels
```

---

## Prerequisites

- **Bun** 1.1+
- **Rust** 1.77+ (`rustup`)
- **Python 3** (for one-command icon generation)
- **OS WebView dependencies**:
  - **Linux (Debian/Ubuntu)**: `sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`
  - **Linux (Arch)**: `sudo pacman -S webkit2gtk-4.1 base-devel curl wget file openssl libappindicator-gtk3 librsvg`
  - **Windows**: WebView2 runtime + Visual Studio C++ Build Tools
  - **macOS**: Xcode Command Line Tools

---

## Quick Start

```bash
# 1. Install JS dependencies
bun install

# 2. Generate PNG/ICO/ICNS icons required by Tauri bundler
bun run icons

# 3. Run in development mode (real native Tauri browser)
bun run tauri:dev

# 4. Build optimized release binary (opt-level=3, LTO, stripped)
bun run tauri:build
```

To preview just the browser chrome UI in a regular web browser (with mock telemetry fallback):

```bash
bun run dev
```

To enable DevTools inside release builds:

```bash
bun run tauri:build -- --features devtools
```

---

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+T` / `Ctrl+W` | New tab / Close tab |
| `Ctrl+Shift+T` | Reopen last closed tab |
| `Ctrl+L` | Focus address bar / omnibox |
| `Ctrl+R` | Reload active tab |
| `Ctrl+D` | Toggle bookmark |
| `Ctrl+Shift+G` | Toggle **Game Mode** |
| `Ctrl+Shift+E` | Toggle **Extensions & Userscripts** |
| `Ctrl+\` | Toggle **Split Screen View** |
| `Ctrl+Tab` / `Ctrl+1..9` | Switch tabs |
| `Alt+Left` / `Alt+Right` | Back / Forward |
| `Ctrl+B` / `Ctrl+H` / `Ctrl+J` | Bookmarks / History / Downloads |
| `F11` / `F12` | Fullscreen / DevTools |
| `Esc` | Close omnibox dropdown or GX drawer |

---

## Troubleshooting

- **Blank WebView on Linux Wayland + NVIDIA**: launch with `WEBKIT_DISABLE_DMABUF_RENDERER=1 bun run tauri:dev`.
- **Network Limiter note**: Apex tracks live real RX/TX bandwidth via `sysinfo` and persists your target bandwidth cap; kernel-level packet shaping (`tc` / WFP) is not performed without elevated privileges.
- **Estimated Chromium comparison**: Displayed alongside Apex's real measured RSS memory (`sysinfo` process tree) as an illustrative reference formula (`320 MB + 165 MB × tab count`).
