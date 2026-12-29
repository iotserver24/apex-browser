import { icons } from "../icons";
import { escapeHtml, formatAge, formatBytes, getActiveTab, isInternalUrl, store } from "../state";

const ACCENT_HEX: Record<string, string> = {
  crimson: "#fa1e4e",
  cyan: "#00e0ff",
  lime: "#9dff00",
  amber: "#ff9d00",
  violet: "#a855f7",
  ice: "#e2e8f0",
};

const SEARCH_ENGINES = [
  { name: "DuckDuckGo", template: "https://duckduckgo.com/?q={q}" },
  { name: "Brave Search", template: "https://search.brave.com/search?q={q}" },
  { name: "Google", template: "https://www.google.com/search?q={q}" },
  { name: "Kagi", template: "https://kagi.com/search?q={q}" },
];

export function renderCleaner(): string {
  const s = store.snapshot;
  if (!s) return "";
  const report = store.lastCleanReport;

  return `
    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.broom()} Clean & Reclaim</span>
        <span class="badge badge-info tabular">${s.history.length} history</span>
      </div>
      <div class="check-row">
        <span>Hibernate background tabs</span>
        <input type="checkbox" id="cln-sleep" checked />
      </div>
      <div class="check-row">
        <span>Clear browsing history (${s.history.length})</span>
        <input type="checkbox" id="cln-history" checked />
      </div>
      <div class="check-row">
        <span>Clear closed-tabs buffer (${s.closedTabsCount})</span>
        <input type="checkbox" id="cln-closed" checked />
      </div>
      <div class="check-row">
        <span>Clear downloads list (${s.downloads.length})</span>
        <input type="checkbox" id="cln-downloads" />
      </div>
      <div class="check-row">
        <span>Reset ad-block counter (${s.totalAdsBlocked})</span>
        <input type="checkbox" id="cln-ads" />
      </div>
      <button class="btn btn-primary" data-action="run-cleaner">
        ${icons.broom()} Start Cleaning
      </button>
    </div>

    ${
      report
        ? `<div class="control-section">
            <div class="control-head">
              <span class="control-label">Last Clean Report</span>
              <span class="badge badge-ok">Done</span>
            </div>
            <div class="field-row"><span class="control-hint">Tabs hibernated</span><span class="control-value tabular">${report.tabsPutToSleep}</span></div>
            <div class="field-row"><span class="control-hint">Est. RAM freed</span><span class="control-value tabular">~${report.estimatedRamFreedMb} MB</span></div>
            <div class="field-row"><span class="control-hint">History cleared</span><span class="control-value tabular">${report.historyRemoved}</span></div>
            <div class="field-row"><span class="control-hint">Closed tabs cleared</span><span class="control-value tabular">${report.closedTabsRemoved}</span></div>
          </div>`
        : ""
    }
  `;
}

export function renderMods(): string {
  const s = store.snapshot;
  if (!s) return "";

  return `
    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.palette()} Theme Mods</span>
      </div>
      <div style="display:flex;flex-direction:column;gap:8px">
        ${s.mods
          .map((mod) => {
            const active = mod.id === s.settings.activeModId;
            return `
              <button
                class="mod-item ${active ? "active" : ""}"
                data-action="select-mod"
                data-mod-id="${escapeHtml(mod.id)}"
              >
                <span class="mod-head">
                  <span style="display:flex;align-items:center;gap:8px;font-weight:600">
                    <span class="mod-swatch" style="background:${ACCENT_HEX[mod.accent] ?? "#fa1e4e"}"></span>
                    ${escapeHtml(mod.name)}
                  </span>
                  <span class="badge">${escapeHtml(mod.soundPack)}</span>
                </span>
                <p class="mod-desc">${escapeHtml(mod.description)}</p>
              </button>`;
          })
          .join("")}
      </div>
    </div>

    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.volume()} GX Sound FX</span>
        <button
          class="toggle ${s.settings.soundFxEnabled ? "on" : ""}"
          data-action="toggle-setting"
          data-field="soundFxEnabled"
          aria-label="Toggle Sound FX"
        ></button>
      </div>
      <div class="field-row">
        <span class="control-hint">Synthesized UI volume</span>
        <span class="control-value tabular" id="val-snd-vol">${Math.round(s.settings.soundVolume * 100)}%</span>
      </div>
      <input
        class="gx-slider"
        type="range"
        min="0"
        max="100"
        step="5"
        value="${Math.round(s.settings.soundVolume * 100)}"
        style="--pct:${Math.round(s.settings.soundVolume * 100)}%"
        id="slider-snd-vol"
        ${s.settings.soundFxEnabled ? "" : "disabled"}
      />
    </div>

    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.code()} Custom Web CSS</span>
      </div>
      <p class="control-hint">Injected into every external tab WebView (zero restart).</p>
      <textarea
        id="mod-custom-css"
        class="gx-textarea"
        placeholder="/* e.g. body { scroll-behavior: smooth; } */"
      >${escapeHtml(s.settings.customCss)}</textarea>
      <button class="btn btn-sm" data-action="save-custom-css">Apply CSS Mod</button>
    </div>
  `;
}

export function renderBookmarks(): string {
  const s = store.snapshot;
  if (!s) return "";
  const activeTab = getActiveTab();
  const canAddCurrent = activeTab && !isInternalUrl(activeTab.url);

  return `
    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.plus()} Add Bookmark</span>
        ${
          canAddCurrent
            ? `<button class="btn btn-sm" data-action="toggle-bookmark">Save Current</button>`
            : ""
        }
      </div>
      <form id="add-bookmark-form" class="field-stack">
        <input class="gx-input" id="bm-title" type="text" placeholder="Site title (e.g. Nexus Mods)" required />
        <input class="gx-input" id="bm-url" type="text" placeholder="https://..." required />
        <button class="btn btn-primary btn-sm" type="submit">Add to Speed Dial</button>
      </form>
    </div>

    <div style="display:flex;flex-direction:column;gap:6px">
      ${
        s.bookmarks.length === 0
          ? `<div class="empty-state">No bookmarks saved yet.</div>`
          : s.bookmarks
              .map(
                (bm) => `
              <div class="list-item">
                <button
                  class="list-main"
                  data-action="open-url"
                  data-url="${escapeHtml(bm.url)}"
                >
                  <span class="list-title">${escapeHtml(bm.title)}</span>
                  <span class="list-sub">${escapeHtml(bm.url)}</span>
                </button>
                <button
                  class="icon-btn"
                  style="width:26px;height:26px"
                  data-action="remove-bookmark"
                  data-bookmark-id="${escapeHtml(bm.id)}"
                  title="Remove bookmark"
                >
                  ${icons.trash()}
                </button>
              </div>`,
              )
              .join("")
      }
    </div>
  `;
}

export function renderHistory(): string {
  const s = store.snapshot;
  if (!s) return "";

  return `
    <div class="field-row">
      <span class="control-hint">${s.history.length} recent pages</span>
      ${
        s.history.length > 0
          ? `<button class="btn btn-sm" data-action="clear-history">${icons.trash()} Clear All</button>`
          : ""
      }
    </div>
    <div style="display:flex;flex-direction:column;gap:6px">
      ${
        s.history.length === 0
          ? `<div class="empty-state">Browsing history is empty.</div>`
          : s.history
              .map(
                (h) => `
              <div class="list-item">
                <button
                  class="list-main"
                  data-action="open-url"
                  data-url="${escapeHtml(h.url)}"
                >
                  <span class="list-title">${escapeHtml(h.title)}</span>
                  <span class="list-sub">${escapeHtml(h.url)} · ${formatAge(h.visitedAt)}</span>
                </button>
                <button
                  class="icon-btn"
                  style="width:26px;height:26px"
                  data-action="delete-history"
                  data-history-id="${escapeHtml(h.id)}"
                  title="Delete entry"
                >
                  ${icons.close()}
                </button>
              </div>`,
              )
              .join("")
      }
    </div>
  `;
}

export function renderDownloads(): string {
  const s = store.snapshot;
  if (!s) return "";

  if (s.downloads.length === 0) {
    return `<div class="empty-state">No downloads recorded yet. Files triggered inside tabs are handled by the system WebView engine.</div>`;
  }

  return `
    <div style="display:flex;flex-direction:column;gap:6px">
      ${s.downloads
        .map(
          (d) => `
        <div class="list-item">
          <div class="list-main">
            <span class="list-title">${escapeHtml(d.fileName)}</span>
            <span class="list-sub tabular">${formatBytes(d.sizeBytes)} · ${escapeHtml(d.status)}</span>
          </div>
        </div>`,
        )
        .join("")}
    </div>
  `;
}

export function renderSettings(): string {
  const s = store.snapshot;
  if (!s) return "";
  const cfg = s.settings;

  return `
    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.search()} Search Engine</span>
      </div>
      <select class="gx-select" data-action="change-search">
        ${SEARCH_ENGINES.map(
          (eng) =>
            `<option value="${escapeHtml(eng.name)}" ${cfg.searchEngine === eng.name ? "selected" : ""}>${escapeHtml(eng.name)}</option>`,
        ).join("")}
      </select>
    </div>

    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.shield()} Privacy & Performance</span>
      </div>
      <div class="check-row">
        <span>Built-in Ad & Tracker Blocker</span>
        <button class="toggle ${cfg.adblockEnabled ? "on" : ""}" data-action="toggle-setting" data-field="adblockEnabled"></button>
      </div>
      <div class="check-row">
        <span>Lazy-restore tabs sleeping (low RAM)</span>
        <button class="toggle ${cfg.restoreTabsAsSleeping ? "on" : ""}" data-action="toggle-setting" data-field="restoreTabsAsSleeping"></button>
      </div>
      <div class="check-row">
        <span>Force Dark Mode by default</span>
        <button class="toggle ${cfg.forceDarkDefault ? "on" : ""}" data-action="toggle-setting" data-field="forceDarkDefault"></button>
      </div>
      <div class="check-row">
        <span>Show RAM badges on tabs</span>
        <button class="toggle ${cfg.showMemoryBadges ? "on" : ""}" data-action="toggle-setting" data-field="showMemoryBadges"></button>
      </div>
      <div class="check-row">
        <span>Compact tab width</span>
        <button class="toggle ${cfg.compactTabs ? "on" : ""}" data-action="toggle-setting" data-field="compactTabs"></button>
      </div>
      <div class="check-row">
        <span>Show Apex Radar on Speed Dial</span>
        <button class="toggle ${cfg.showGxCorner ? "on" : ""}" data-action="toggle-setting" data-field="showGxCorner"></button>
      </div>
    </div>

    <div class="control-section">
      <div class="control-head">
        <span class="control-label">${icons.terminal()} Shortcuts & Diagnostics</span>
      </div>
      <div class="field-row"><span class="control-hint">Game Mode</span><span class="badge">Ctrl+Shift+G</span></div>
      <div class="field-row"><span class="control-hint">Extensions</span><span class="badge">Ctrl+Shift+E</span></div>
      <div class="field-row"><span class="control-hint">Split View</span><span class="badge">Ctrl+\\</span></div>
      <div class="field-row"><span class="control-hint">Reopen Closed Tab</span><span class="badge">Ctrl+Shift+T</span></div>
      <div class="field-row"><span class="control-hint">Focus Address Bar</span><span class="badge">Ctrl+L</span></div>
      <div style="display:flex;gap:8px;margin-top:4px">
        <button class="btn btn-sm" style="flex:1" data-action="new-incognito">Private Tab</button>
        <button class="btn btn-sm" style="flex:1" data-action="toggle-devtools">DevTools</button>
      </div>
    </div>
  `;
}
