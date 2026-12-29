import "./styles/tokens.css";
import "./styles/shell.css";
import "./styles/views.css";
import "./styles/motion.css";

import { api, isTauriRuntime } from "./api";
import { drawSparklines, renderGxControl } from "./components/gx-control";
import { renderExtensions } from "./components/extensions";
import {
  renderBookmarks,
  renderCleaner,
  renderDownloads,
  renderHistory,
  renderMods,
  renderSettings,
} from "./components/gx-panels";
import { renderSidebar } from "./components/sidebar";
import { renderStartPage } from "./components/startpage";
import { renderTabsMenu, renderTitlebar } from "./components/titlebar";
import { buildSuggestions, renderToolbar } from "./components/toolbar";
import { icons } from "./icons";
import { playSound, type SoundKind } from "./sounds";
import { startWallpaper, stopWallpaper } from "./wallpaper";
import {
  addToast,
  escapeHtml,
  formatRate,
  getActiveTab,
  getWorkspaceTabs,
  isInternalUrl,
  pushTelemetryPoint,
  store,
} from "./state";
import type { DrawerPanel, StateSnapshot, TelemetrySnapshot } from "./types";

const SEARCH_TEMPLATE_MAP: Record<string, string> = {
  DuckDuckGo: "https://duckduckgo.com/?q={q}",
  "Brave Search": "https://search.brave.com/search?q={q}",
  Google: "https://www.google.com/search?q={q}",
  Kagi: "https://kagi.com/search?q={q}",
};

const DRAWER_TITLES: Record<Exclude<DrawerPanel, null>, string> = {
  control: "Reactor",
  extensions: "Extensions",
  cleaner: "Purge",
  mods: "Forge",
  bookmarks: "Bookmarks",
  history: "History",
  downloads: "Downloads",
  settings: "Settings",
};

const root = document.getElementById("app") as HTMLDivElement;
let viewportObserver: ResizeObserver | null = null;
let lastBoundsKey = "";
let isFullscreen = false;

const ACCENT_HEX_MAP: Record<string, string> = {
  crimson: "#fa1e4e",
  cyan: "#00e0ff",
  lime: "#9dff00",
  amber: "#ff9d00",
  violet: "#a855f7",
  ice: "#e2e8f0",
};

function sfx(kind: SoundKind): void {
  const s = store.snapshot;
  if (!s) return;
  playSound(
    kind,
    s.settings.soundFxEnabled,
    s.settings.soundVolume,
    s.gxLimits.gameMode,
    s.settings.soundPack || "mechanical",
  );
}

function resolveAccentHex(): string {
  const s = store.snapshot;
  if (!s) return "#fa1e4e";
  const custom = (s.settings.customAccentHex || "").trim();
  if (/^#[0-9a-fA-F]{6}$/.test(custom)) return custom;
  return ACCENT_HEX_MAP[s.settings.accent] || "#fa1e4e";
}

function applyThemeAttrs(): void {
  const s = store.snapshot;
  if (!s) return;
  const el = document.documentElement;
  el.setAttribute("data-accent", s.settings.accent || "crimson");
  el.setAttribute("data-surface", s.settings.surfaceTheme || "obsidian");
  el.setAttribute("data-motion", s.settings.motionLevel || "dynamic");
  el.setAttribute("data-glass", s.settings.glassUi ? "true" : "false");
  const custom = (s.settings.customAccentHex || "").trim();
  if (/^#[0-9a-fA-F]{6}$/.test(custom)) {
    const r = parseInt(custom.slice(1, 3), 16);
    const g = parseInt(custom.slice(3, 5), 16);
    const b = parseInt(custom.slice(5, 7), 16);
    el.style.setProperty("--accent", custom);
    el.style.setProperty("--accent-rgb", `${r}, ${g}, ${b}`);
    el.style.setProperty("--accent-soft", `rgba(${r}, ${g}, ${b}, 0.14)`);
    el.style.setProperty("--accent-mid", `rgba(${r}, ${g}, ${b}, 0.28)`);
    el.style.setProperty("--accent-text", custom);
  } else {
    el.style.removeProperty("--accent");
    el.style.removeProperty("--accent-rgb");
    el.style.removeProperty("--accent-soft");
    el.style.removeProperty("--accent-mid");
    el.style.removeProperty("--accent-text");
  }
  el.classList.toggle(
    "game-mode",
    s.gxLimits.gameMode && s.gxLimits.suspendAnimationsInGameMode,
  );
}

function syncWallpaper(): void {
  const s = store.snapshot;
  const tab = getActiveTab();
  if (!s || (tab && !isInternalUrl(tab.url))) {
    stopWallpaper();
    return;
  }
  startWallpaper({
    mode: s.settings.wallpaperMode || "grid",
    speed: s.settings.wallpaperSpeed ?? 1,
    accent: resolveAccentHex(),
    gameMode: s.gxLimits.gameMode,
  });
}

function renderDrawer(): string {
  if (!store.drawer) return "";
  let body = "";
  switch (store.drawer) {
    case "control":
      body = renderGxControl();
      break;
    case "extensions":
      body = renderExtensions();
      break;
    case "cleaner":
      body = renderCleaner();
      break;
    case "mods":
      body = renderMods();
      break;
    case "bookmarks":
      body = renderBookmarks();
      break;
    case "history":
      body = renderHistory();
      break;
    case "downloads":
      body = renderDownloads();
      break;
    case "settings":
      body = renderSettings();
      break;
  }

  return `
    <aside class="gx-drawer" aria-label="${DRAWER_TITLES[store.drawer]}">
      <div class="drawer-header">
        <h2 class="drawer-title">${DRAWER_TITLES[store.drawer]}</h2>
        <button class="icon-btn" data-action="close-drawer" title="Close panel (Esc)" aria-label="Close panel">
          ${icons.close()}
        </button>
      </div>
      <div class="drawer-body">${body}</div>
    </aside>
  `;
}

function renderViewport(): string {
  const tab = getActiveTab();
  if (!tab || isInternalUrl(tab.url)) {
    return renderStartPage();
  }
  if (tab.sleeping) {
    return `
      <div class="sleeping-screen">
        <div class="sleeping-icon">${icons.sleep()}</div>
        <h2 style="margin:0;font-family:var(--font-display);font-size:24px;text-transform:uppercase">${escapeHtml(tab.title)} is Hibernated</h2>
        <p style="margin:0;color:var(--text-secondary);max-width:420px">
          Apex unloaded this tab's OS WebView process to save memory while it stayed idle. Click below to restore it immediately.
        </p>
        <button class="btn btn-primary" data-action="wake-tab" data-tab-id="${escapeHtml(tab.id)}">
          ${icons.zap()} Wake Tab
        </button>
      </div>
    `;
  }
  if (!isTauriRuntime) {
    return `
      <div class="webview-placeholder" style="flex-direction:column;gap:10px;padding:32px;text-align:center">
        <strong style="color:var(--text-primary);font-size:15px">Native Child WebView Viewport</strong>
        <span style="max-width:460px;color:var(--text-secondary)">
          In Tauri desktop mode, Apex renders <code>${escapeHtml(tab.url)}</code> directly as a native OS WebView (WebKitGTK / WebView2 / WKWebView) with zero iframe restrictions and true per-tab memory hibernation.
        </span>
      </div>
    `;
  }
  return `<div class="webview-placeholder">Rendering native WebView…</div>`;
}

function renderToasts(): string {
  if (store.toasts.length === 0) return "";
  return `
    <div class="toast-stack" aria-live="polite">
      ${store.toasts
        .map(
          (t) => `
        <div class="toast ${escapeHtml(t.kind)}">
          <div class="toast-title">${escapeHtml(t.title)}</div>
          <div class="toast-msg">${escapeHtml(t.message)}</div>
        </div>`,
        )
        .join("")}
    </div>
  `;
}

function render(): void {
  if (!store.snapshot) return;
  applyThemeAttrs();

  const focusId = document.activeElement?.id;
  const selStart =
    document.activeElement instanceof HTMLInputElement
      ? document.activeElement.selectionStart
      : null;

  root.innerHTML = `
    ${renderSidebar()}
    ${renderTitlebar()}
    ${renderToolbar()}
    <main class="main-area">
      ${renderDrawer()}
      <section class="viewport-slot" id="viewport-slot">
        ${renderViewport()}
      </section>
    </main>
    ${renderTabsMenu()}
    ${renderToasts()}
  `;

  if (focusId === "omnibox-input") {
    const el = document.getElementById("omnibox-input") as HTMLInputElement | null;
    if (el) {
      el.focus();
      if (selStart !== null) {
        try {
          el.setSelectionRange(selStart, selStart);
        } catch {
          // ignore
        }
      }
    }
  } else if (focusId === "tabs-search-input") {
    const el = document.getElementById("tabs-search-input") as HTMLInputElement | null;
    if (el) {
      el.focus();
      if (selStart !== null) {
        try {
          el.setSelectionRange(selStart, selStart);
        } catch {
          // ignore
        }
      }
    }
  }

  wireDynamicHandlers();
  observeViewport();
  const activeTabEl = document.querySelector(".tab-item.active");
  if (activeTabEl instanceof HTMLElement) {
    activeTabEl.scrollIntoView({ behavior: "auto", inline: "nearest", block: "nearest" });
  }
  if (store.drawer === "control") {
    drawSparklines();
  }
  syncWallpaper();
}

/** Updates only live telemetry readouts & sparklines without re-rendering DOM or dropping focus. */
function patchTelemetry(snap: TelemetrySnapshot): void {
  if (!store.snapshot) return;
  store.snapshot.telemetry = snap;
  store.snapshot.totalAdsBlocked = snap.adsBlockedTotal;
  pushTelemetryPoint(snap);

  const setTxt = (key: string, val: string) => {
    document.querySelectorAll(`[data-live="${key}"]`).forEach((el) => {
      el.textContent = val;
    });
  };

  setTxt("rail-ram", `${snap.apexRamMb}M`);
  setTxt("toolbar-blocked", `${snap.adsBlockedTotal}`);
  setTxt("start-ram", `${snap.apexRamMb} MB`);
  setTxt("start-chrome", `${snap.estimatedChromiumMb} MB`);
  setTxt("start-saved", `~${Math.max(0, snap.estimatedChromiumMb - snap.apexRamMb)} MB`);
  setTxt("start-live", `${snap.liveTabCount}`);
  setTxt("start-sleep", `${snap.sleepingTabCount}`);
  setTxt("start-ads", `${snap.adsBlockedTotal}`);
  setTxt("ctrl-procs", `${snap.apexProcessCount} proc`);
  setTxt("ctrl-apex-ram", `${snap.apexRamMb} MB`);
  setTxt("ctrl-chrome-ram", `${snap.estimatedChromiumMb} MB`);
  setTxt("ctrl-cpu", `${snap.apexCpuPct.toFixed(1)}%`);
  setTxt("ctrl-sys-cpu", `${snap.systemCpuPct.toFixed(0)}%`);
  setTxt("ctrl-net-rx", formatRate(snap.netRxKbps));
  setTxt("ctrl-net-tx", formatRate(snap.netTxKbps));

  const railBar = document.querySelector(`[data-live="rail-ram-bar"]`) as HTMLElement | null;
  if (railBar) {
    const cap = store.snapshot.gxLimits.ramLimiterEnabled
      ? store.snapshot.gxLimits.ramSoftMb
      : 2048;
    railBar.style.width = `${Math.min(100, Math.round((snap.apexRamMb / Math.max(512, cap)) * 100))}%`;
  }

  const apexBar = document.querySelector(`[data-live="ctrl-apex-bar"]`) as HTMLElement | null;
  if (apexBar) {
    const base = Math.max(snap.estimatedChromiumMb, snap.apexRamMb, 320);
    apexBar.style.width = `${Math.min(100, Math.round((snap.apexRamMb / base) * 100))}%`;
  }

  const procList = document.getElementById("ctrl-proc-list");
  if (procList && snap.processes) {
    procList.innerHTML = snap.processes
      .map(
        (p) => `
        <div class="field-row" style="font-size:11px">
          <span style="color:var(--text-secondary);overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${escapeHtml(p.name)}</span>
          <span class="tabular" style="font-family:var(--font-mono);color:var(--text-muted)">${p.ramMb} MB · ${p.cpuPct.toFixed(1)}%</span>
        </div>`,
      )
      .join("");
  }

  if (store.drawer === "control") {
    drawSparklines();
  }

  // Keep single live tab badge synced to real measured WebKitWebProcess PSS.
  if (snap.liveTabCount === 1 && snap.processes) {
    const webProcs = snap.processes
      .filter((p) => p.name.includes("WebKitWeb"))
      .map((p) => p.ramMb)
      .sort((a, b) => b - a);
    if (webProcs.length > 0) {
      const liveTab = store.snapshot.tabs.find((t) => !t.sleeping && !isInternalUrl(t.url));
      if (liveTab) {
        liveTab.estimatedRamMb = webProcs[0];
        const badge = document.querySelector(
          `.tab-item[data-tab-id="${CSS.escape(liveTab.id)}"] .tab-ram`,
        );
        if (badge) badge.textContent = `${webProcs[0]}M`;
      }
    }
  }
}

function setState(next: StateSnapshot): void {
  store.snapshot = next;
  pushTelemetryPoint(next.telemetry);
  render();
}

function syncViewportBounds(): void {
  if (!isTauriRuntime) return;
  const slot = document.getElementById("viewport-slot");
  if (!slot) return;
  const r = slot.getBoundingClientRect();
  const bounds = {
    x: Math.round(r.left),
    y: Math.round(r.top),
    width: Math.max(0, Math.round(r.width)),
    height: Math.max(0, Math.round(r.height)),
  };
  const key = `${bounds.x},${bounds.y},${bounds.width},${bounds.height}`;
  if (key === lastBoundsKey) return;
  lastBoundsKey = key;
  void api.setViewportBounds(bounds);
}

function observeViewport(): void {
  const slot = document.getElementById("viewport-slot");
  if (!slot) return;
  if (viewportObserver) {
    viewportObserver.disconnect();
  }
  viewportObserver = new ResizeObserver(() => syncViewportBounds());
  viewportObserver.observe(slot);
  requestAnimationFrame(syncViewportBounds);
}

async function setOmniboxOpen(open: boolean): Promise<void> {
  if (store.omniboxOpen === open) return;
  store.omniboxOpen = open;
  store.omniboxSelectedIdx = -1;
  if (open) store.tabsMenuOpen = false;
  if (isTauriRuntime) {
    await api.setViewportSuspended(open || store.tabsMenuOpen);
  }
  render();
}

async function setTabsMenuOpen(open: boolean): Promise<void> {
  if (store.tabsMenuOpen === open) return;
  store.tabsMenuOpen = open;
  if (!open) store.tabsMenuQuery = "";
  if (open) store.omniboxOpen = false;
  if (isTauriRuntime) {
    await api.setViewportSuspended(open || store.omniboxOpen);
  }
  render();
  if (open) {
    const inp = document.getElementById("tabs-search-input") as HTMLInputElement | null;
    inp?.focus();
  }
}

function wireDynamicHandlers(): void {
  // Smooth horizontal mouse-wheel scroll on tab strip
  const tabsScroll = document.getElementById("tabs-scroll");
  tabsScroll?.addEventListener(
    "wheel",
    (e) => {
      if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) {
        e.preventDefault();
        tabsScroll.scrollLeft += e.deltaY;
      }
    },
    { passive: false },
  );

  // All-tabs live search input
  const tabsSearch = document.getElementById("tabs-search-input") as HTMLInputElement | null;
  tabsSearch?.addEventListener("input", () => {
    store.tabsMenuQuery = tabsSearch.value;
    render();
  });
  tabsSearch?.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      e.preventDefault();
      void setTabsMenuOpen(false);
    }
  });
  // Omnibox input interactions
  const omni = document.getElementById("omnibox-input") as HTMLInputElement | null;
  if (omni) {
    omni.addEventListener("focus", () => {
      const tab = getActiveTab();
      store.omniboxQuery = tab && !isInternalUrl(tab.url) ? tab.url : "";
      if (!store.omniboxOpen) {
        void setOmniboxOpen(true).then(() => {
          const inp = document.getElementById("omnibox-input") as HTMLInputElement | null;
          inp?.select();
        });
      }
    });

    omni.addEventListener("input", () => {
      store.omniboxQuery = omni.value;
      store.omniboxSelectedIdx = -1;
      const drop = document.querySelector(".omnibox-dropdown");
      if (drop) {
        const list = buildSuggestions(store.omniboxQuery);
        drop.innerHTML = list
          .map(
            (item, idx) => `
          <button class="omni-item ${idx === store.omniboxSelectedIdx ? "selected" : ""}" data-action="pick-suggestion" data-url="${escapeHtml(item.url)}">
            <span class="omni-item-icon">${item.kind === "bookmark" ? icons.bookmark() : item.kind === "history" ? icons.history() : icons.search()}</span>
            <span class="omni-item-text">
              <span class="omni-item-title">${escapeHtml(item.title)}</span>
              <span class="omni-item-sub">${escapeHtml(item.url)}</span>
            </span>
          </button>`,
          )
          .join("");
      }
    });

    omni.addEventListener("keydown", async (e) => {
      const list = buildSuggestions(store.omniboxQuery);
      if (e.key === "ArrowDown" && list.length > 0) {
        e.preventDefault();
        store.omniboxSelectedIdx = (store.omniboxSelectedIdx + 1) % list.length;
        render();
        return;
      }
      if (e.key === "ArrowUp" && list.length > 0) {
        e.preventDefault();
        store.omniboxSelectedIdx =
          store.omniboxSelectedIdx <= 0 ? list.length - 1 : store.omniboxSelectedIdx - 1;
        render();
        return;
      }
      if (e.key === "Escape") {
        e.preventDefault();
        omni.blur();
        await setOmniboxOpen(false);
        return;
      }
      if (e.key === "Enter") {
        e.preventDefault();
        const picked =
          store.omniboxSelectedIdx >= 0 ? list[store.omniboxSelectedIdx]?.url : omni.value;
        const target = picked?.trim() || "apex://start";
        const tab = getActiveTab();
        sfx("click");
        store.omniboxOpen = false;
        if (isTauriRuntime) await api.setViewportSuspended(false);
        if (tab) {
          setState(await api.navigateTab(tab.id, target));
        } else {
          setState(await api.newTab({ url: target }));
        }
      }
    });
  }

  // Start page search form
  const startForm = document.getElementById("start-search-form");
  startForm?.addEventListener("submit", async (e) => {
    e.preventDefault();
    const input = document.getElementById("start-search-input") as HTMLInputElement | null;
    const val = input?.value.trim();
    if (!val) return;
    sfx("click");
    const tab = getActiveTab();
    if (tab) {
      setState(await api.navigateTab(tab.id, val));
    }
  });

  // Import extension from local disk path
  const importExtForm = document.getElementById("import-ext-path-form");
  importExtForm?.addEventListener("submit", async (e) => {
    e.preventDefault();
    const pEl = document.getElementById("ext-path-input") as HTMLInputElement | null;
    const path = pEl?.value.trim();
    if (!path) return;
    try {
      sfx("power");
      setState(await api.installExtensionFromPath(path));
    } catch (err) {
      addToast(
        { kind: "warning", title: "Import Failed", message: String(err) },
        render,
      );
    }
  });

  // Install inline userscript / CSS extension
  const addExtForm = document.getElementById("add-ext-form");
  addExtForm?.addEventListener("submit", async (e) => {
    e.preventDefault();
    const nameEl = document.getElementById("ext-name-input") as HTMLInputElement | null;
    const matchEl = document.getElementById("ext-match-input") as HTMLInputElement | null;
    const jsEl = document.getElementById("ext-js-input") as HTMLTextAreaElement | null;
    const cssEl = document.getElementById("ext-css-input") as HTMLTextAreaElement | null;
    const js = jsEl?.value ?? "";
    const css = cssEl?.value ?? "";
    if (!js.trim() && !css.trim()) return;
    const rawMatch = matchEl?.value.trim() ?? "";
    const matches = rawMatch
      ? rawMatch.split(",").map((m) => m.trim()).filter(Boolean)
      : [];
    sfx("power");
    setState(
      await api.installCustomExtension({
        name: nameEl?.value.trim() ?? "",
        matches,
        js,
        css,
      }),
    );
  });

  // Add bookmark form
  const bmForm = document.getElementById("add-bookmark-form");
  bmForm?.addEventListener("submit", async (e) => {
    e.preventDefault();
    const tEl = document.getElementById("bm-title") as HTMLInputElement | null;
    const uEl = document.getElementById("bm-url") as HTMLInputElement | null;
    if (!tEl || !uEl || !uEl.value.trim()) return;
    let url = uEl.value.trim();
    if (!url.startsWith("http://") && !url.startsWith("https://")) {
      url = `https://${url}`;
    }
    sfx("click");
    setState(await api.toggleBookmark(tEl.value.trim(), url, "Saved", true));
  });

  // GX Limit sliders (update smoothly while dragging, commit to Rust on change)
  document.querySelectorAll<HTMLInputElement>("[data-limit-slider]").forEach((slider) => {
    const field = slider.dataset.limitSlider as "ramSoftMb" | "ramHardMb" | "cpuLimitPct" | "networkLimitKbps";
    const labelId = slider.dataset.labelId;
    const unit = slider.dataset.unit || "";

    slider.addEventListener("input", () => {
      const val = Number(slider.value);
      const min = Number(slider.min);
      const max = Number(slider.max);
      slider.style.setProperty("--pct", `${Math.round(((val - min) / (max - min)) * 100)}%`);
      if (labelId) {
        const lbl = document.getElementById(labelId);
        if (lbl) lbl.textContent = field === "networkLimitKbps" ? formatRate(val) : `${val}${unit}`;
      }
    });

    slider.addEventListener("change", async () => {
      if (!store.snapshot) return;
      const next = { ...store.snapshot.gxLimits, [field]: Number(slider.value) };
      if (field === "ramSoftMb" && next.ramHardMb < next.ramSoftMb) {
        next.ramHardMb = next.ramSoftMb + 256;
      }
      sfx("toggle");
      setState(await api.updateGxLimits(next));
    });
  });

  // Sound FX volume slider
  const sndSlider = document.getElementById("slider-snd-vol") as HTMLInputElement | null;
  if (sndSlider) {
    sndSlider.addEventListener("input", () => {
      const pct = Number(sndSlider.value);
      sndSlider.style.setProperty("--pct", `${pct}%`);
      const lbl = document.getElementById("val-snd-vol");
      if (lbl) lbl.textContent = `${pct}%`;
    });
    sndSlider.addEventListener("change", async () => {
      if (!store.snapshot) return;
      const vol = Number(sndSlider.value) / 100;
      const next = { ...store.snapshot.settings, soundVolume: vol };
      setState(await api.updateSettings(next));
      sfx("toggle");
    });
  }

  // Wallpaper dim / blur / speed sliders
  const dimSlider = document.getElementById("slider-wp-dim") as HTMLInputElement | null;
  if (dimSlider) {
    dimSlider.addEventListener("input", () => {
      const pct = Number(dimSlider.value);
      dimSlider.style.setProperty("--pct", `${Math.round((pct / 90) * 100)}%`);
      const lbl = document.getElementById("val-wp-dim");
      if (lbl) lbl.textContent = `${pct}%`;
      const scrim = document.querySelector(".wallpaper-scrim") as HTMLElement | null;
      if (scrim) scrim.style.background = `rgba(8,8,12,${(pct / 100).toFixed(2)})`;
    });
    dimSlider.addEventListener("change", async () => {
      if (!store.snapshot) return;
      setState(await api.updateSettings({ ...store.snapshot.settings, wallpaperDim: Number(dimSlider.value) / 100 }));
    });
  }
  const blurSlider = document.getElementById("slider-wp-blur") as HTMLInputElement | null;
  if (blurSlider) {
    blurSlider.addEventListener("input", () => {
      const px = Number(blurSlider.value);
      blurSlider.style.setProperty("--pct", `${Math.round((px / 20) * 100)}%`);
      const lbl = document.getElementById("val-wp-blur");
      if (lbl) lbl.textContent = `${px}px`;
      const layer = document.querySelector(".wallpaper-canvas, .wallpaper-media") as HTMLElement | null;
      if (layer) layer.style.filter = `blur(${px}px)`;
    });
    blurSlider.addEventListener("change", async () => {
      if (!store.snapshot) return;
      setState(await api.updateSettings({ ...store.snapshot.settings, wallpaperBlur: Number(blurSlider.value) }));
    });
  }
  const speedSlider = document.getElementById("slider-wp-speed") as HTMLInputElement | null;
  if (speedSlider) {
    speedSlider.addEventListener("input", () => {
      const spd = Number(speedSlider.value) / 10;
      speedSlider.style.setProperty("--pct", `${Math.round(((speedSlider.valueAsNumber - 2) / 23) * 100)}%`);
      const lbl = document.getElementById("val-wp-speed");
      if (lbl) lbl.textContent = `${spd.toFixed(1)}x`;
    });
    speedSlider.addEventListener("change", async () => {
      if (!store.snapshot) return;
      setState(await api.updateSettings({ ...store.snapshot.settings, wallpaperSpeed: Number(speedSlider.value) / 10 }));
    });
  }

  // Auto-sleep dropdown
  document.querySelectorAll<HTMLSelectElement>('[data-action="change-auto-sleep"]').forEach((sel) => {
    sel.addEventListener("change", async () => {
      if (!store.snapshot) return;
      const next = { ...store.snapshot.gxLimits, autoSleepMinutes: Number(sel.value) };
      sfx("toggle");
      setState(await api.updateGxLimits(next));
    });
  });

  // Search engine dropdown
  document.querySelectorAll<HTMLSelectElement>('[data-action="change-search"]').forEach((sel) => {
    sel.addEventListener("change", async () => {
      if (!store.snapshot) return;
      const name = sel.value;
      const template = SEARCH_TEMPLATE_MAP[name] ?? SEARCH_TEMPLATE_MAP.DuckDuckGo;
      const next = { ...store.snapshot.settings, searchEngine: name, searchTemplate: template };
      sfx("click");
      setState(await api.updateSettings(next));
    });
  });
}

const fxLayer = document.createElement("div");
fxLayer.className = "fx-layer";
fxLayer.setAttribute("aria-hidden", "true");
document.body.appendChild(fxLayer);

function spawnClickFx(x: number, y: number): void {
  const s = store.snapshot;
  if (!s || s.gxLimits.gameMode) return;
  const mode = s.settings.clickFx || "sparks";
  if (mode === "none") return;

  const removeOnEnd = (el: HTMLElement) => {
    el.addEventListener("animationend", () => el.remove(), { once: true });
    window.setTimeout(() => el.remove(), 650);
  };

  if (mode === "ripple") {
    const ring = document.createElement("span");
    ring.className = "fx-ripple";
    ring.style.left = `${x}px`;
    ring.style.top = `${y}px`;
    fxLayer.appendChild(ring);
    removeOnEnd(ring);
  } else if (mode === "shockwave") {
    for (const cls of ["fx-shockwave", "fx-shockwave inner"]) {
      const ring = document.createElement("span");
      ring.className = cls;
      ring.style.left = `${x}px`;
      ring.style.top = `${y}px`;
      fxLayer.appendChild(ring);
      removeOnEnd(ring);
    }
  } else if (mode === "pulse") {
    const flash = document.createElement("span");
    flash.className = "fx-pulse";
    flash.style.left = `${x}px`;
    flash.style.top = `${y}px`;
    fxLayer.appendChild(flash);
    removeOnEnd(flash);
  } else if (mode === "sparks") {
    const count = s.settings.motionLevel === "hyper" ? 12 : s.settings.motionLevel === "subtle" ? 6 : 8;
    const distBase = s.settings.motionLevel === "hyper" ? 44 : s.settings.motionLevel === "subtle" ? 22 : 32;
    for (let i = 0; i < count; i++) {
      const sp = document.createElement("span");
      const angle = Math.round((360 / count) * i + (Math.random() - 0.5) * 18);
      const dist = Math.round(distBase + Math.random() * 14);
      sp.className = i % 3 === 0 ? "fx-spark alt" : "fx-spark";
      sp.style.left = `${x}px`;
      sp.style.top = `${y}px`;
      sp.style.setProperty("--ang", `${angle}deg`);
      sp.style.setProperty("--dist", `${dist}px`);
      fxLayer.appendChild(sp);
      removeOnEnd(sp);
    }
  }
}

document.addEventListener(
  "pointerdown",
  (e) => {
    if (e.button !== 0) return;
    spawnClickFx(e.clientX, e.clientY);
  },
  { passive: true },
);

// Delegated Click Handler
root.addEventListener("click", async (e) => {
  const target = (e.target as HTMLElement | null)?.closest<HTMLElement>("[data-action]");
  if (!target) {
    if (store.omniboxOpen && !(e.target as HTMLElement)?.closest(".omnibox-wrap")) {
      await setOmniboxOpen(false);
    }
    if (store.tabsMenuOpen && !(e.target as HTMLElement)?.closest("#tabs-popover")) {
      await setTabsMenuOpen(false);
    }
    return;
  }

  const action = target.dataset.action;
  const s = store.snapshot;
  if (!s || !action) return;

  const activeTab = getActiveTab();

  switch (action) {
    case "drag-window":
      return;
    case "win-min":
      await api.windowMinimize();
      return;
    case "win-max": {
      const isMax = await api.windowToggleMaximize();
      s.isMaximized = isMax;
      render();
      return;
    }
    case "win-close":
      await api.windowClose();
      return;
    case "new-tab":
      sfx("tab");
      setState(await api.newTab({ url: "apex://start" }));
      return;
    case "new-incognito":
      sfx("tab");
      setState(await api.newTab({ url: "apex://start", incognito: true }));
      return;
    case "activate-tab":
      if (target.dataset.tabId) {
        sfx("tab");
        setState(await api.activateTab(target.dataset.tabId));
      }
      return;
    case "activate-tab-close-menu":
      if (target.dataset.tabId) {
        sfx("tab");
        store.tabsMenuOpen = false;
        store.tabsMenuQuery = "";
        if (isTauriRuntime) await api.setViewportSuspended(false);
        setState(await api.activateTab(target.dataset.tabId));
      }
      return;
    case "toggle-tabs-menu":
      sfx("click");
      await setTabsMenuOpen(!store.tabsMenuOpen);
      return;
    case "duplicate-tab":
      e.stopPropagation();
      if (target.dataset.tabId) {
        sfx("tab");
        store.tabsMenuOpen = false;
        if (isTauriRuntime) await api.setViewportSuspended(false);
        setState(await api.duplicateTab(target.dataset.tabId));
      }
      return;
    case "pin-tab":
      e.stopPropagation();
      if (target.dataset.tabId) {
        sfx("toggle");
        setState(await api.togglePinTab(target.dataset.tabId));
      }
      return;
    case "close-other-tabs":
      if (activeTab) {
        sfx("clean");
        store.tabsMenuOpen = false;
        if (isTauriRuntime) await api.setViewportSuspended(false);
        setState(await api.closeOtherTabs(activeTab.id));
      }
      return;
    case "close-sleeping":
      sfx("clean");
      setState(await api.closeSleepingTabs());
      return;
    case "close-tab":
      e.stopPropagation();
      if (target.dataset.tabId) {
        sfx("click");
        setState(await api.closeTab(target.dataset.tabId));
      }
      return;
    case "mute-tab":
      e.stopPropagation();
      if (target.dataset.tabId) {
        sfx("toggle");
        setState(await api.toggleMuteTab(target.dataset.tabId));
      }
      return;
    case "sleep-tab":
      if (target.dataset.tabId) {
        sfx("click");
        setState(await api.sleepTab(target.dataset.tabId));
      }
      return;
    case "wake-tab":
      if (target.dataset.tabId) {
        sfx("power");
        setState(await api.wakeTab(target.dataset.tabId));
      }
      return;
    case "sleep-bg":
      sfx("clean");
      setState(await api.sleepBackgroundTabs(false));
      return;
    case "go-home":
      sfx("click");
      if (activeTab) {
        setState(await api.navigateTab(activeTab.id, "apex://start"));
      }
      return;
    case "nav-back":
      if (activeTab) await api.historyBack(activeTab.id);
      return;
    case "nav-forward":
      if (activeTab) await api.historyForward(activeTab.id);
      return;
    case "nav-reload":
      target.classList.remove("spinning");
      void target.offsetWidth;
      target.classList.add("spinning");
      if (activeTab) await api.reloadTab(activeTab.id);
      return;
    case "switch-workspace":
      if (target.dataset.workspaceId) {
        sfx("tab");
        setState(await api.setActiveWorkspace(target.dataset.workspaceId));
      }
      return;
    case "toggle-drawer": {
      const next = (target.dataset.drawer as DrawerPanel) ?? null;
      sfx("click");
      store.drawer = store.drawer === next ? null : next;
      render();
      return;
    }
    case "close-drawer":
      sfx("click");
      store.drawer = null;
      render();
      return;
    case "open-url":
      if (target.dataset.url) {
        sfx("tab");
        setState(await api.newTab({ url: target.dataset.url }));
      }
      return;
    case "navigate-current":
      if (target.dataset.url && activeTab) {
        sfx("click");
        setState(await api.navigateTab(activeTab.id, target.dataset.url));
      }
      return;
    case "pick-suggestion":
      if (target.dataset.url) {
        sfx("click");
        store.omniboxOpen = false;
        if (isTauriRuntime) await api.setViewportSuspended(false);
        if (activeTab) {
          setState(await api.navigateTab(activeTab.id, target.dataset.url));
        }
      }
      return;
    case "toggle-bookmark":
      if (activeTab && !isInternalUrl(activeTab.url)) {
        sfx("click");
        setState(await api.toggleBookmark(activeTab.title, activeTab.url));
      }
      return;
    case "remove-bookmark":
      if (target.dataset.bookmarkId) {
        sfx("click");
        setState(await api.removeBookmark(target.dataset.bookmarkId));
      }
      return;
    case "delete-history":
      if (target.dataset.historyId) {
        setState(await api.deleteHistoryItem(target.dataset.historyId));
      }
      return;
    case "clear-history":
      sfx("clean");
      setState(await api.clearHistory());
      return;
    case "toggle-site-shield":
      if (target.dataset.host) {
        sfx("toggle");
        setState(await api.toggleAdblockWhitelist(target.dataset.host));
      }
      return;
    case "toggle-global-shield":
      sfx("toggle");
      setState(await api.updateSettings({ ...s.settings, adblockEnabled: !s.settings.adblockEnabled }));
      return;
    case "toggle-force-dark":
      if (activeTab && !isInternalUrl(activeTab.url)) {
        sfx("toggle");
        setState(await api.toggleTabForceDark(activeTab.id));
      }
      return;
    case "toggle-split": {
      sfx("click");
      if (s.secondaryTabId) {
        setState(await api.setSplitView(null));
      } else {
        const wsTabs = getWorkspaceTabs();
        const candidate = wsTabs.find((t) => t.id !== s.activeTabId && !isInternalUrl(t.url));
        if (candidate) {
          setState(await api.setSplitView(candidate.id, 0.5));
        } else {
          addToast(
            { kind: "info", title: "Split View", message: "Open a second web tab first to split side-by-side." },
            render,
          );
        }
      }
      return;
    }
    case "toggle-game-mode":
      sfx("power");
      setState(await api.toggleGameMode());
      return;
    case "toggle-limit": {
      const field = target.dataset.field as "ramLimiterEnabled" | "cpuLimiterEnabled" | "networkLimiterEnabled";
      if (!field) return;
      sfx("toggle");
      setState(await api.updateGxLimits({ ...s.gxLimits, [field]: !s.gxLimits[field] }));
      return;
    }
    case "toggle-setting": {
      const field = target.dataset.field as keyof typeof s.settings;
      if (!field) return;
      sfx("toggle");
      setState(await api.updateSettings({ ...s.settings, [field]: !s.settings[field] }));
      return;
    }
    case "toggle-extension":
      if (target.dataset.extId) {
        sfx("toggle");
        setState(await api.toggleExtension(target.dataset.extId));
      }
      return;
    case "remove-extension":
      if (target.dataset.extId) {
        sfx("click");
        setState(await api.removeExtension(target.dataset.extId));
      }
      return;
    case "select-mod":
      if (target.dataset.modId) {
        sfx("power");
        setState(await api.setActiveMod(target.dataset.modId));
      }
      return;
    case "apply-custom-accent": {
      const picker = document.getElementById("custom-accent-picker") as HTMLInputElement | null;
      if (picker && /^#[0-9a-fA-F]{6}$/.test(picker.value)) {
        sfx("power");
        setState(await api.updateSettings({ ...s.settings, customAccentHex: picker.value }));
      }
      return;
    }
    case "clear-custom-accent":
      sfx("click");
      setState(await api.updateSettings({ ...s.settings, customAccentHex: "" }));
      return;
    case "set-surface":
      if (target.dataset.surface) {
        sfx("toggle");
        setState(await api.updateSettings({ ...s.settings, surfaceTheme: target.dataset.surface }));
      }
      return;
    case "set-wallpaper":
      if (target.dataset.wallpaper) {
        sfx("toggle");
        setState(await api.updateSettings({ ...s.settings, wallpaperMode: target.dataset.wallpaper }));
      }
      return;
    case "save-wallpaper-url": {
      const inp = document.getElementById("wp-url-input") as HTMLInputElement | null;
      sfx("click");
      setState(await api.updateSettings({ ...s.settings, wallpaperUrl: inp?.value.trim() ?? "" }));
      return;
    }
    case "set-sound-pack":
      if (target.dataset.pack) {
        setState(await api.updateSettings({ ...s.settings, soundPack: target.dataset.pack }));
        sfx("power");
      }
      return;
    case "set-motion-level":
      if (target.dataset.level) {
        sfx("toggle");
        setState(await api.updateSettings({ ...s.settings, motionLevel: target.dataset.level }));
      }
      return;
    case "set-click-fx":
      if (target.dataset.fx) {
        sfx("power");
        setState(await api.updateSettings({ ...s.settings, clickFx: target.dataset.fx }));
      }
      return;
    case "test-sound":
      sfx("clean");
      return;
    case "save-custom-css": {
      const ta = document.getElementById("mod-custom-css") as HTMLTextAreaElement | null;
      sfx("click");
      setState(await api.updateSettings({ ...s.settings, customCss: ta?.value ?? "" }));
      addToast({ kind: "success", title: "CSS Mod Applied", message: "Custom styles pushed to live tabs." }, render);
      return;
    }
    case "run-cleaner": {
      const sleepAllBackground = (document.getElementById("cln-sleep") as HTMLInputElement | null)?.checked ?? true;
      const clearHistory = (document.getElementById("cln-history") as HTMLInputElement | null)?.checked ?? true;
      const clearClosedTabs = (document.getElementById("cln-closed") as HTMLInputElement | null)?.checked ?? true;
      const clearDownloads = (document.getElementById("cln-downloads") as HTMLInputElement | null)?.checked ?? false;
      const resetAdCounter = (document.getElementById("cln-ads") as HTMLInputElement | null)?.checked ?? false;
      sfx("clean");
      const report = await api.runCleaner({
        clearHistory,
        clearDownloads,
        clearClosedTabs,
        sleepAllBackground,
        resetAdCounter,
      });
      store.lastCleanReport = report;
      setState(await api.bootstrap());
      addToast(
        {
          kind: "success",
          title: "GX Cleaner Complete",
          message: `Slept ${report.tabsPutToSleep} tab(s), cleared ${report.historyRemoved} history item(s).`,
        },
        render,
      );
      return;
    }
    case "toggle-devtools":
      await api.toggleDevtools(activeTab && !isInternalUrl(activeTab.url) ? activeTab.id : undefined);
      return;
  }
});

// CSP-safe favicon error fallback (swaps failed <img> to crisp SVG globe or monogram).
root.addEventListener(
  "error",
  (e) => {
    const el = e.target;
    if (el instanceof HTMLImageElement && el.dataset.faviconFallback) {
      el.hidden = true;
      el.style.display = "none";
      const fb = el.nextElementSibling;
      if (fb instanceof HTMLElement) {
        fb.hidden = false;
      }
    }
  },
  true,
);

// Window drag on titlebar mousedown
root.addEventListener("mousedown", (e) => {
  const dragEl = (e.target as HTMLElement | null)?.closest('[data-action="drag-window"]');
  if (dragEl && e.button === 0) {
    void api.windowStartDrag();
  }
});

// Global Keyboard Shortcuts
window.addEventListener("keydown", async (e) => {
  const s = store.snapshot;
  if (!s) return;
  const ctrl = e.ctrlKey || e.metaKey;
  const activeTab = getActiveTab();

  if (ctrl && !e.shiftKey && e.key.toLowerCase() === "t") {
    e.preventDefault();
    sfx("tab");
    setState(await api.newTab({ url: "apex://start" }));
  } else if (ctrl && e.shiftKey && e.key.toLowerCase() === "t") {
    e.preventDefault();
    sfx("tab");
    setState(await api.restoreClosedTab());
  } else if (ctrl && e.key.toLowerCase() === "w") {
    e.preventDefault();
    if (activeTab) {
      sfx("click");
      setState(await api.closeTab(activeTab.id));
    }
  } else if (ctrl && e.key.toLowerCase() === "l") {
    e.preventDefault();
    await setOmniboxOpen(true);
    const inp = document.getElementById("omnibox-input") as HTMLInputElement | null;
    inp?.focus();
    inp?.select();
  } else if (ctrl && e.key.toLowerCase() === "r") {
    e.preventDefault();
    if (activeTab) await api.reloadTab(activeTab.id);
  } else if (ctrl && e.key.toLowerCase() === "d") {
    e.preventDefault();
    if (activeTab && !isInternalUrl(activeTab.url)) {
      sfx("click");
      setState(await api.toggleBookmark(activeTab.title, activeTab.url));
    }
  } else if (ctrl && e.shiftKey && e.key.toLowerCase() === "g") {
    e.preventDefault();
    sfx("power");
    setState(await api.toggleGameMode());
  } else if (ctrl && e.shiftKey && e.key.toLowerCase() === "e") {
    e.preventDefault();
    store.drawer = store.drawer === "extensions" ? null : "extensions";
    render();
  } else if (ctrl && e.shiftKey && e.key.toLowerCase() === "a") {
    e.preventDefault();
    await setTabsMenuOpen(!store.tabsMenuOpen);
  } else if (ctrl && e.key.toLowerCase() === "h") {
    e.preventDefault();
    store.drawer = store.drawer === "history" ? null : "history";
    render();
  } else if (ctrl && e.key.toLowerCase() === "j") {
    e.preventDefault();
    store.drawer = store.drawer === "downloads" ? null : "downloads";
    render();
  } else if (ctrl && e.key.toLowerCase() === "b") {
    e.preventDefault();
    store.drawer = store.drawer === "bookmarks" ? null : "bookmarks";
    render();
  } else if (ctrl && e.key === "\\") {
    e.preventDefault();
    const wsTabs = getWorkspaceTabs();
    const candidate = wsTabs.find((t) => t.id !== s.activeTabId && !isInternalUrl(t.url));
    setState(await api.setSplitView(s.secondaryTabId ? null : candidate?.id ?? null, 0.5));
  } else if (ctrl && e.key === "Tab") {
    e.preventDefault();
    const wsTabs = getWorkspaceTabs();
    if (wsTabs.length < 2) return;
    const idx = wsTabs.findIndex((t) => t.id === s.activeTabId);
    const nextIdx = e.shiftKey
      ? (idx - 1 + wsTabs.length) % wsTabs.length
      : (idx + 1) % wsTabs.length;
    setState(await api.activateTab(wsTabs[nextIdx].id));
  } else if (ctrl && /^[1-9]$/.test(e.key)) {
    e.preventDefault();
    const wsTabs = getWorkspaceTabs();
    const target = e.key === "9" ? wsTabs[wsTabs.length - 1] : wsTabs[Number(e.key) - 1];
    if (target) setState(await api.activateTab(target.id));
  } else if (e.altKey && e.key === "ArrowLeft") {
    e.preventDefault();
    if (activeTab) await api.historyBack(activeTab.id);
  } else if (e.altKey && e.key === "ArrowRight") {
    e.preventDefault();
    if (activeTab) await api.historyForward(activeTab.id);
  } else if (e.key === "F11") {
    e.preventDefault();
    isFullscreen = await api.windowToggleFullscreen();
    requestAnimationFrame(syncViewportBounds);
  } else if (e.key === "F12") {
    e.preventDefault();
    await api.toggleDevtools(activeTab && !isInternalUrl(activeTab.url) ? activeTab.id : undefined);
  } else if (e.key === "Escape") {
    if (store.tabsMenuOpen) {
      await setTabsMenuOpen(false);
    } else if (store.omniboxOpen) {
      await setOmniboxOpen(false);
    } else if (isFullscreen) {
      isFullscreen = await api.windowSetFullscreen(false);
      requestAnimationFrame(syncViewportBounds);
    } else if (store.drawer) {
      store.drawer = null;
      render();
    }
  }
});

// Boot
async function boot(): Promise<void> {
  const initial = await api.bootstrap();
  setState(initial);

  await api.onStateUpdate((snap) => {
    store.snapshot = snap;
    render();
  });

  await api.onTelemetryUpdate((snap) => {
    patchTelemetry(snap);
  });

  await api.onToast((toast) => {
    if (toast.kind === "warning") sfx("alert");
    addToast(toast, render);
  });

  await api.onWindowMaximized((isMax) => {
    if (!store.snapshot) return;
    store.snapshot.isMaximized = isMax;
    render();
  });

  await api.onWindowFullscreen((isFs) => {
    isFullscreen = isFs;
    requestAnimationFrame(syncViewportBounds);
  });

  // Pause live wallpaper automatically when window is hidden/minimized.
  document.addEventListener("visibilitychange", () => {
    syncWallpaper();
  });

  // Gentle simulated telemetry pulse in browser-only preview mode.
  if (!isTauriRuntime) {
    window.setInterval(() => {
      if (!store.snapshot) return;
      const base = store.snapshot.telemetry;
      const liveTabs = store.snapshot.tabs.filter((t) => !t.sleeping && !isInternalUrl(t.url)).length;
      const nextRam = Math.max(96, 108 + liveTabs * 92 + Math.round((Math.random() - 0.5) * 14));
      patchTelemetry({
        ...base,
        timestamp: Math.floor(Date.now() / 1000),
        apexRamMb: nextRam,
        apexCpuPct: Number((0.8 + liveTabs * 0.6 + Math.random() * 1.1).toFixed(1)),
        systemCpuPct: Number((10 + Math.random() * 8).toFixed(1)),
        netRxKbps: Number((12 + Math.random() * 95).toFixed(1)),
        netTxKbps: Number((3 + Math.random() * 18).toFixed(1)),
        estimatedChromiumMb: 320 + store.snapshot.tabs.length * 165,
        liveTabCount: liveTabs,
        sleepingTabCount: store.snapshot.tabs.filter((t) => t.sleeping).length,
      });
    }, 1500);
  }
}

void boot();
