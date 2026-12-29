import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  BrowserSettings,
  CleanerOptions,
  CleanReport,
  GxLimits,
  InstallExtensionPayload,
  StateSnapshot,
  TelemetrySnapshot,
  ToastEvent,
  ViewportBounds,
} from "./types";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export const isTauriRuntime =
  typeof window !== "undefined" && Boolean(window.__TAURI_INTERNALS__);

function normalizeUrlPreview(input: string, tpl: string): string {
  const raw = input.trim();
  if (!raw) return "apex://start";
  if (raw.startsWith("apex://") || raw.startsWith("http://") || raw.startsWith("https://")) {
    return raw;
  }
  if (!raw.includes(" ") && raw.includes(".")) {
    return `https://${raw}`;
  }
  return tpl.replace("{q}", encodeURIComponent(raw));
}

function createPreviewState(): StateSnapshot {
  const now = Math.floor(Date.now() / 1000);
  return {
    workspaces: [
      { id: "ws-gaming", name: "Gaming", icon: "gamepad", accent: "crimson" },
      { id: "ws-media", name: "Stream", icon: "play", accent: "cyan" },
      { id: "ws-dev", name: "Dev", icon: "terminal", accent: "lime" },
    ],
    activeWorkspaceId: "ws-gaming",
    tabs: [
      {
        id: "tab-home",
        workspaceId: "ws-gaming",
        title: "Speed Dial",
        url: "apex://start",
        pinned: false,
        muted: false,
        sleeping: false,
        loading: false,
        incognito: false,
        forceDark: false,
        zoom: 1,
        lastActiveAt: now,
        createdAt: now,
        blockedCount: 0,
        estimatedRamMb: 0,
      },
      {
        id: "tab-discord",
        workspaceId: "ws-gaming",
        title: "Discord",
        url: "https://discord.com/app",
        pinned: true,
        muted: false,
        sleeping: true,
        loading: false,
        incognito: false,
        forceDark: false,
        zoom: 1,
        lastActiveAt: now - 320,
        createdAt: now - 600,
        blockedCount: 4,
        estimatedRamMb: 0,
      },
    ],
    activeTabId: "tab-home",
    secondaryTabId: null,
    splitRatio: 0.5,
    closedTabsCount: 0,
    bookmarks: [
      { id: "bm-1", title: "Discord", url: "https://discord.com/app", category: "Social", shortcut: true, createdAt: now },
      { id: "bm-2", title: "Twitch", url: "https://www.twitch.tv", category: "Stream", shortcut: true, createdAt: now },
      { id: "bm-3", title: "YouTube", url: "https://www.youtube.com", category: "Media", shortcut: true, createdAt: now },
      { id: "bm-4", title: "Steam Store", url: "https://store.steampowered.com", category: "Gaming", shortcut: true, createdAt: now },
      { id: "bm-5", title: "Epic Games", url: "https://store.epicgames.com", category: "Gaming", shortcut: true, createdAt: now },
      { id: "bm-6", title: "GitHub", url: "https://github.com", category: "Dev", shortcut: true, createdAt: now },
      { id: "bm-7", title: "Reddit Gaming", url: "https://www.reddit.com/r/gaming", category: "Community", shortcut: true, createdAt: now },
      { id: "bm-8", title: "ProtonDB", url: "https://www.protondb.com", category: "Gaming", shortcut: true, createdAt: now },
    ],
    history: [],
    downloads: [],
    settings: {
      searchEngine: "DuckDuckGo",
      searchTemplate: "https://duckduckgo.com/?q={q}",
      homeUrl: "apex://start",
      adblockEnabled: true,
      forceDarkDefault: false,
      soundFxEnabled: true,
      soundVolume: 0.35,
      accent: "crimson",
      customAccentHex: "",
      surfaceTheme: "obsidian",
      wallpaperMode: "grid",
      wallpaperUrl: "",
      wallpaperDim: 0.45,
      wallpaperBlur: 0,
      wallpaperSpeed: 1,
      soundPack: "mechanical",
      motionLevel: "dynamic",
      clickFx: "sparks",
      glassUi: false,
      activeModId: "mod-gx-crimson",
      customCss: "",
      showGxCorner: true,
      showMemoryBadges: true,
      restoreTabsAsSleeping: true,
      compactTabs: false,
      adblockWhitelist: [],
    },
    gxLimits: {
      ramLimiterEnabled: false,
      ramSoftMb: 1536,
      ramHardMb: 2560,
      cpuLimiterEnabled: false,
      cpuLimitPct: 50,
      networkLimiterEnabled: false,
      networkLimitKbps: 2048,
      autoSleepMinutes: 10,
      gameMode: false,
      suspendAnimationsInGameMode: true,
    },
    mods: [
      { id: "mod-gx-crimson", name: "Apex Crimson", author: "Apex Core", accent: "crimson", soundPack: "mechanical", description: "Matte obsidian chassis with sharp signal-red active edges and tactile switch audio." },
      { id: "mod-cyber-cyan", name: "Cryo Circuit", author: "Apex Core", accent: "cyan", soundPack: "synth", description: "Cold tactical cyan telemetry aesthetic with restrained crystalline UI clicks." },
      { id: "mod-acid-lime", name: "Phosphor Lab", author: "Apex Core", accent: "lime", soundPack: "console", description: "High-visibility phosphor green highlights built for late-night low-glare sessions." },
      { id: "mod-solar-amber", name: "Foundry Amber", author: "Apex Core", accent: "amber", soundPack: "mechanical", description: "Warm cockpit instrument amber with crisp dark slate surfaces." },
      { id: "mod-ultraviolet", name: "Zero Point", author: "Apex Core", accent: "violet", soundPack: "synth", description: "Deep ultraviolet trim paired with soft atmospheric synth interactions." },
      { id: "mod-stealth", name: "Monochrome Stealth", author: "Apex Core", accent: "ice", soundPack: "minimal", description: "Pure neutral aluminum contrast with near-silent feedback for maximum focus." },
    ],
    extensions: [
      { id: "ext-clean-urls", name: "Clean URLs", version: "1.0.0", author: "Apex Core", description: "Strips tracking parameters (utm_*, fbclid, gclid) automatically.", kind: "builtin", matches: ["*://*/*"], js: "", css: "", enabled: true, builtin: true },
      { id: "ext-cookie-killer", name: "Cookie & Popup Shield", version: "1.0.0", author: "Apex Core", description: "Hides common cookie banners and sticky promo overlays.", kind: "builtin", matches: ["*://*/*"], js: "", css: "", enabled: true, builtin: true },
      { id: "ext-yt-focus", name: "YouTube Focus", version: "1.0.0", author: "Apex Core", description: "Hides Shorts shelves, merch cards, and end-screen clutter.", kind: "builtin", matches: ["*://*.youtube.com/*"], js: "", css: "", enabled: true, builtin: true },
      { id: "ext-twitch-lean", name: "Twitch Lean", version: "1.0.0", author: "Apex Core", description: "Removes promo overlays on Twitch to lower CPU/GPU load.", kind: "builtin", matches: ["*://*.twitch.tv/*"], js: "", css: "", enabled: true, builtin: true },
      { id: "ext-yt-ambient", name: "Ambient Light for YouTube", version: "1.0.0", author: "Apex Core", description: "Cinema glow behind YouTube videos sampled at 6fps (ultra-low CPU).", kind: "builtin", matches: ["*://*.youtube.com/*"], js: "", css: "", enabled: false, builtin: true },
      { id: "ext-auto-mute-bg", name: "Auto-Mute Background", version: "1.0.0", author: "Apex Core", description: "Silences media players when a tab loses focus.", kind: "builtin", matches: ["*://*/*"], js: "", css: "", enabled: false, builtin: true },
      { id: "ext-fps-hud", name: "Live FPS Counter", version: "1.0.0", author: "Apex Core", description: "Minimal corner FPS badge inside webpages.", kind: "builtin", matches: ["*://*/*"], js: "", css: "", enabled: false, builtin: true },
    ],
    totalAdsBlocked: 14,
    telemetry: {
      timestamp: now,
      systemCpuPct: 12.4,
      systemRamUsedMb: 7120,
      systemRamTotalMb: 16384,
      apexRamMb: 118,
      apexCpuPct: 1.2,
      apexProcessCount: 2,
      processes: [
        { pid: 1001, name: "apex-browser", ramMb: 44, cpuPct: 0.4 },
        { pid: 1002, name: "WebKitWebProcess", ramMb: 74, cpuPct: 0.8 },
      ],
      netRxKbps: 42.5,
      netTxKbps: 8.1,
      estimatedChromiumMb: 650,
      liveTabCount: 0,
      sleepingTabCount: 1,
      adsBlockedTotal: 14,
      ramLimitTriggered: false,
    },
    isMaximized: false,
  };
}

let mockState: StateSnapshot = createPreviewState();
let mockCounter = 100;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauriRuntime) {
    return invoke<T>(cmd, args);
  }
  // Browser-only preview fallback so `bun run dev` stays interactive outside Tauri.
  const now = Math.floor(Date.now() / 1000);
  switch (cmd) {
    case "bootstrap":
      return structuredClone(mockState) as T;
    case "new_tab": {
      const id = `tab-${mockCounter++}`;
      const ws = (args?.workspaceId as string) || mockState.activeWorkspaceId;
      const url = normalizeUrlPreview(
        (args?.url as string) || "apex://start",
        mockState.settings.searchTemplate,
      );
      mockState.tabs.push({
        id,
        workspaceId: ws,
        title: url.startsWith("apex://") ? "Speed Dial" : new URL(url).hostname,
        url,
        pinned: false,
        muted: false,
        sleeping: false,
        loading: false,
        incognito: Boolean(args?.incognito),
        forceDark: mockState.settings.forceDarkDefault,
        zoom: 1,
        lastActiveAt: now,
        createdAt: now,
        blockedCount: 0,
        estimatedRamMb: url.startsWith("apex://") ? 0 : 110,
      });
      mockState.activeTabId = id;
      mockState.activeWorkspaceId = ws;
      return structuredClone(mockState) as T;
    }
    case "activate_tab": {
      const id = args?.tabId as string;
      const t = mockState.tabs.find((x) => x.id === id);
      if (t) {
        t.sleeping = false;
        t.lastActiveAt = now;
        mockState.activeTabId = id;
        mockState.activeWorkspaceId = t.workspaceId;
      }
      return structuredClone(mockState) as T;
    }
    case "close_tab": {
      const id = args?.tabId as string;
      mockState.tabs = mockState.tabs.filter((x) => x.id !== id);
      if (mockState.tabs.length === 0) {
        mockState.tabs.push(createPreviewState().tabs[0]);
      }
      mockState.activeTabId = mockState.tabs[0].id;
      return structuredClone(mockState) as T;
    }
    case "navigate_tab": {
      const id = args?.tabId as string;
      const raw = String(args?.input ?? "");
      const url = normalizeUrlPreview(raw, mockState.settings.searchTemplate);
      const t = mockState.tabs.find((x) => x.id === id);
      if (t) {
        t.url = url;
        t.sleeping = false;
        t.title = url.startsWith("apex://") ? "Speed Dial" : new URL(url).hostname;
      }
      return structuredClone(mockState) as T;
    }
    case "set_active_workspace":
      mockState.activeWorkspaceId = String(args?.workspaceId ?? mockState.activeWorkspaceId);
      return structuredClone(mockState) as T;
    case "toggle_game_mode":
      mockState.gxLimits.gameMode = !mockState.gxLimits.gameMode;
      return structuredClone(mockState) as T;
    case "update_gx_limits":
      mockState.gxLimits = args?.limits as GxLimits;
      return structuredClone(mockState) as T;
    case "update_settings":
      mockState.settings = args?.settings as BrowserSettings;
      return structuredClone(mockState) as T;
    case "set_active_mod": {
      const mod = mockState.mods.find((m) => m.id === args?.modId);
      if (mod) {
        mockState.settings.activeModId = mod.id;
        mockState.settings.accent = mod.accent;
        mockState.settings.customAccentHex = "";
        mockState.settings.soundPack = mod.soundPack;
      }
      return structuredClone(mockState) as T;
    }
    case "sleep_tab": {
      const t = mockState.tabs.find((x) => x.id === args?.tabId);
      if (t && !t.url.startsWith("apex://")) {
        t.sleeping = true;
        t.estimatedRamMb = 0;
      }
      return structuredClone(mockState) as T;
    }
    case "wake_tab": {
      const t = mockState.tabs.find((x) => x.id === args?.tabId);
      if (t) {
        t.sleeping = false;
        t.estimatedRamMb = 110;
      }
      return structuredClone(mockState) as T;
    }
    case "sleep_background_tabs":
      for (const t of mockState.tabs) {
        if (t.id !== mockState.activeTabId && !t.url.startsWith("apex://")) {
          t.sleeping = true;
          t.estimatedRamMb = 0;
        }
      }
      return structuredClone(mockState) as T;
    case "toggle_extension": {
      const ext = mockState.extensions.find((x) => x.id === args?.extensionId);
      if (ext) ext.enabled = !ext.enabled;
      return structuredClone(mockState) as T;
    }
    case "install_custom_extension": {
      const p = args?.payload as InstallExtensionPayload;
      mockState.extensions.push({
        id: `ext-${mockCounter++}`,
        name: p.name || "Custom Script",
        version: p.version || "1.0.0",
        author: "Local User",
        description: p.description || "Custom userscript / CSS extension.",
        kind: "userscript",
        matches: p.matches?.length ? p.matches : ["*://*/*"],
        js: p.js,
        css: p.css || "",
        enabled: true,
        builtin: false,
      });
      return structuredClone(mockState) as T;
    }
    case "remove_extension": {
      mockState.extensions = mockState.extensions.filter(
        (x) => x.id !== args?.extensionId || x.builtin,
      );
      return structuredClone(mockState) as T;
    }
    case "run_cleaner":
      return {
        historyRemoved: mockState.history.length,
        downloadsRemoved: mockState.downloads.length,
        closedTabsRemoved: mockState.closedTabsCount,
        tabsPutToSleep: 0,
        estimatedRamFreedMb: 0,
        completedAt: now,
      } as T;
    default:
      return structuredClone(mockState) as T;
  }
}

export const api = {
  bootstrap: () => call<StateSnapshot>("bootstrap"),
  newTab: (opts?: { url?: string; workspaceId?: string; incognito?: boolean; activate?: boolean }) =>
    call<StateSnapshot>("new_tab", opts ? { ...opts } : undefined),
  activateTab: (tabId: string) => call<StateSnapshot>("activate_tab", { tabId }),
  closeTab: (tabId: string) => call<StateSnapshot>("close_tab", { tabId }),
  duplicateTab: (tabId: string) => call<StateSnapshot>("duplicate_tab", { tabId }),
  closeOtherTabs: (keepTabId: string) => call<StateSnapshot>("close_other_tabs", { keepTabId }),
  closeSleepingTabs: () => call<StateSnapshot>("close_sleeping_tabs"),
  restoreClosedTab: () => call<StateSnapshot>("restore_closed_tab"),
  navigateTab: (tabId: string, input: string) => call<StateSnapshot>("navigate_tab", { tabId, input }),
  reloadTab: (tabId: string) => call<void>("reload_tab", { tabId }),
  historyBack: (tabId: string) => call<void>("history_back", { tabId }),
  historyForward: (tabId: string) => call<void>("history_forward", { tabId }),
  togglePinTab: (tabId: string) => call<StateSnapshot>("toggle_pin_tab", { tabId }),
  toggleMuteTab: (tabId: string) => call<StateSnapshot>("toggle_mute_tab", { tabId }),
  toggleTabForceDark: (tabId: string) => call<StateSnapshot>("toggle_tab_force_dark", { tabId }),
  sleepTab: (tabId: string) => call<StateSnapshot>("sleep_tab", { tabId }),
  wakeTab: (tabId: string) => call<StateSnapshot>("wake_tab", { tabId }),
  sleepBackgroundTabs: (includePinned = false) =>
    call<StateSnapshot>("sleep_background_tabs", { includePinned }),
  setSplitView: (secondaryTabId: string | null, ratio?: number) =>
    call<StateSnapshot>("set_split_view", { secondaryTabId, ratio }),
  setViewportBounds: (bounds: ViewportBounds) => call<void>("set_viewport_bounds", { bounds }),
  setViewportSuspended: (suspended: boolean) => call<void>("set_viewport_suspended", { suspended }),
  setActiveWorkspace: (workspaceId: string) =>
    call<StateSnapshot>("set_active_workspace", { workspaceId }),
  createWorkspace: (name: string, icon: string, accent: string) =>
    call<StateSnapshot>("create_workspace", { name, icon, accent }),
  toggleBookmark: (title: string, url: string, category = "Saved", shortcut = true) =>
    call<StateSnapshot>("toggle_bookmark", { title, url, category, shortcut }),
  removeBookmark: (bookmarkId: string) =>
    call<StateSnapshot>("remove_bookmark", { bookmarkId }),
  deleteHistoryItem: (historyId: string) =>
    call<StateSnapshot>("delete_history_item", { historyId }),
  clearHistory: () => call<StateSnapshot>("clear_history"),
  updateSettings: (settings: BrowserSettings) =>
    call<StateSnapshot>("update_settings", { settings }),
  updateGxLimits: (limits: GxLimits) =>
    call<StateSnapshot>("update_gx_limits", { limits }),
  toggleGameMode: () => call<StateSnapshot>("toggle_game_mode"),
  setActiveMod: (modId: string) => call<StateSnapshot>("set_active_mod", { modId }),
  toggleAdblockWhitelist: (domain: string) =>
    call<StateSnapshot>("toggle_adblock_whitelist", { domain }),
  runCleaner: (options: CleanerOptions) =>
    call<CleanReport>("run_cleaner", { options }),
  setTabZoom: (tabId: string, zoom: number) =>
    call<StateSnapshot>("set_tab_zoom", { tabId, zoom }),
  findInPage: (tabId: string, query: string, backwards = false) =>
    call<void>("find_in_page", { tabId, query, backwards }),
  toggleDevtools: (tabId?: string) => call<void>("toggle_devtools", { tabId }),
  toggleExtension: (extensionId: string) =>
    call<StateSnapshot>("toggle_extension", { extensionId }),
  installCustomExtension: (payload: InstallExtensionPayload) =>
    call<StateSnapshot>("install_custom_extension", { payload }),
  installExtensionFromPath: (path: string) =>
    call<StateSnapshot>("install_extension_from_path", { path }),
  removeExtension: (extensionId: string) =>
    call<StateSnapshot>("remove_extension", { extensionId }),
  windowMinimize: () => call<void>("window_minimize"),
  windowToggleMaximize: () => call<boolean>("window_toggle_maximize"),
  windowClose: () => call<void>("window_close"),
  windowStartDrag: () => call<void>("window_start_drag"),
  windowToggleFullscreen: () => call<boolean>("window_toggle_fullscreen"),
  windowSetFullscreen: (fullscreen: boolean) =>
    call<boolean>("window_set_fullscreen", { fullscreen }),

  async onStateUpdate(cb: (snap: StateSnapshot) => void): Promise<() => void> {
    if (!isTauriRuntime) return () => undefined;
    return listen<StateSnapshot>("state://updated", (e) => cb(e.payload));
  },
  async onTelemetryUpdate(cb: (snap: TelemetrySnapshot) => void): Promise<() => void> {
    if (!isTauriRuntime) return () => undefined;
    return listen<TelemetrySnapshot>("telemetry://update", (e) => cb(e.payload));
  },
  async onToast(cb: (toast: ToastEvent) => void): Promise<() => void> {
    if (!isTauriRuntime) return () => undefined;
    return listen<ToastEvent>("toast://notify", (e) => cb(e.payload));
  },
  async onWindowMaximized(cb: (isMax: boolean) => void): Promise<() => void> {
    if (!isTauriRuntime) return () => undefined;
    return listen<boolean>("window://maximized", (e) => cb(e.payload));
  },
  async onWindowFullscreen(cb: (isFs: boolean) => void): Promise<() => void> {
    if (!isTauriRuntime) return () => undefined;
    return listen<boolean>("window://fullscreen", (e) => cb(e.payload));
  },
};
