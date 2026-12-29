import { icons } from "../icons";
import { escapeHtml, faviconUrl, getWorkspaceTabs, isInternalUrl, store } from "../state";
import type { Tab } from "../types";

function renderTabIcon(tab: Tab): string {
  if (tab.sleeping) {
    return icons.sleep();
  }
  if (isInternalUrl(tab.url)) {
    return icons.logo();
  }
  const fav = faviconUrl(tab.url);
  if (fav) {
    return `<img class="tab-favicon" src="${escapeHtml(fav)}" alt="" loading="lazy" referrerpolicy="no-referrer" data-favicon-fallback="globe" /><span class="tab-favicon-fallback" hidden>${tab.incognito ? icons.shield() : icons.globe()}</span>`;
  }
  return tab.incognito ? icons.shield() : icons.globe();
}

export function renderTabsMenu(): string {
  if (!store.tabsMenuOpen || !store.snapshot) return "";
  const s = store.snapshot;
  const q = store.tabsMenuQuery.trim().toLowerCase();
  const filtered = s.tabs.filter(
    (t) =>
      !q ||
      t.title.toLowerCase().includes(q) ||
      t.url.toLowerCase().includes(q),
  );
  const sleepingCount = s.tabs.filter((t) => t.sleeping && !isInternalUrl(t.url)).length;

  return `
    <div class="tabs-popover" id="tabs-popover" role="dialog" aria-label="All Open Tabs">
      <div class="tabs-popover-head">
        <span style="font-weight:700;font-size:12.5px">All Tabs (${s.tabs.length})</span>
        <div style="display:flex;gap:4px">
          ${sleepingCount > 0 ? `<button class="btn btn-sm" data-action="close-sleeping" title="Close all hibernated tabs">Close Sleeping (${sleepingCount})</button>` : ""}
          <button class="btn btn-sm" data-action="close-other-tabs" title="Close other tabs in this workspace">Close Others</button>
          <button class="icon-btn" style="width:24px;height:24px" data-action="toggle-tabs-menu" aria-label="Close tab switcher">${icons.close()}</button>
        </div>
      </div>
      <div style="padding:8px 10px;border-bottom:1px solid var(--border-subtle)">
        <input
          id="tabs-search-input"
          class="gx-input"
          type="text"
          placeholder="Search open tabs…"
          value="${escapeHtml(store.tabsMenuQuery)}"
          autocomplete="off"
        />
      </div>
      <div class="tabs-popover-list">
        ${
          filtered.length === 0
            ? `<div class="empty-state" style="padding:18px">No matching tabs</div>`
            : filtered
                .map((tab) => {
                  const isActive = tab.id === s.activeTabId;
                  const ws = s.workspaces.find((w) => w.id === tab.workspaceId);
                  return `
                    <div class="tabs-pop-row ${isActive ? "active" : ""}" data-action="activate-tab-close-menu" data-tab-id="${escapeHtml(tab.id)}">
                      <span class="tab-icon">${renderTabIcon(tab)}</span>
                      <div class="tabs-pop-meta">
                        <span class="tabs-pop-title">${escapeHtml(tab.title)}</span>
                        <span class="tabs-pop-sub">
                          ${ws ? `${escapeHtml(ws.name)} · ` : ""}${tab.sleeping ? "Sleeping" : tab.estimatedRamMb > 0 ? `${tab.estimatedRamMb}M` : "Internal"} · ${escapeHtml(tab.url)}
                        </span>
                      </div>
                      <button class="tab-action always" data-action="duplicate-tab" data-tab-id="${escapeHtml(tab.id)}" title="Duplicate tab" aria-label="Duplicate tab">${icons.copy()}</button>
                      <button class="tab-action always" data-action="pin-tab" data-tab-id="${escapeHtml(tab.id)}" title="${tab.pinned ? "Unpin tab" : "Pin tab"}" aria-label="Pin tab">${icons.pin()}</button>
                      <button class="tab-action always close" data-action="close-tab" data-tab-id="${escapeHtml(tab.id)}" title="Close tab" aria-label="Close tab">${icons.close()}</button>
                    </div>
                  `;
                })
                .join("")
        }
      </div>
    </div>
  `;
}

export function renderTitlebar(): string {
  const s = store.snapshot;
  if (!s) return `<header class="titlebar"></header>`;

  const tabs = getWorkspaceTabs();
  const totalCount = s.tabs.length;
  const showRam = s.settings.showMemoryBadges;
  const compact = s.settings.compactTabs || tabs.length >= 7;
  const ultraCompact = tabs.length >= 12;

  return `
    <header class="titlebar">
      <div class="tabs-scroll" id="tabs-scroll" role="tablist" aria-label="Browser Tabs">
        ${tabs
          .map((tab) => {
            const isActive = tab.id === s.activeTabId;
            const isSecondary = tab.id === s.secondaryTabId;
            const classes = [
              "tab-item",
              isActive ? "active" : "",
              isSecondary ? "secondary" : "",
              tab.pinned ? "pinned" : "",
              tab.sleeping ? "sleeping" : "",
              compact ? "compact" : "",
              ultraCompact ? "ultra-compact" : "",
            ]
              .filter(Boolean)
              .join(" ");

            const iconHtml = renderTabIcon(tab);

            const ramBadge =
              showRam && !tab.pinned && !ultraCompact && !isInternalUrl(tab.url)
                ? tab.sleeping
                  ? `<span class="tab-ram">ZZZ</span>`
                  : tab.estimatedRamMb > 0
                    ? `<span class="tab-ram tabular">${tab.estimatedRamMb}M</span>`
                    : ""
                : "";

            const muteBtn =
              !tab.pinned && !isInternalUrl(tab.url) && tab.muted
                ? `<button class="tab-action always" data-action="mute-tab" data-tab-id="${escapeHtml(tab.id)}" title="Unmute tab" aria-label="Unmute tab">${icons.volumeMute()}</button>`
                : "";

            if (tab.pinned) {
              return `
                <div
                  class="${classes}"
                  role="tab"
                  aria-selected="${isActive}"
                  data-action="activate-tab"
                  data-tab-id="${escapeHtml(tab.id)}"
                  title="${escapeHtml(tab.title)}${tab.sleeping ? " (Hibernated)" : ""}"
                >
                  <span class="tab-icon">${iconHtml}</span>
                </div>
              `;
            }

            return `
              <div
                class="${classes}"
                role="tab"
                aria-selected="${isActive}"
                data-action="activate-tab"
                data-tab-id="${escapeHtml(tab.id)}"
                title="${escapeHtml(tab.title)} — ${escapeHtml(tab.url)}${tab.sleeping ? " (Hibernated)" : ""}"
              >
                <span class="tab-icon">${iconHtml}</span>
                <span class="tab-title">${escapeHtml(tab.title)}</span>
                ${ramBadge}
                ${muteBtn}
                <button
                  class="tab-action close"
                  data-action="close-tab"
                  data-tab-id="${escapeHtml(tab.id)}"
                  title="Close tab (Ctrl+W)"
                  aria-label="Close tab ${escapeHtml(tab.title)}"
                >
                  ${icons.close()}
                </button>
              </div>
            `;
          })
          .join("")}
      </div>

      <div class="titlebar-tab-tools">
        <button
          class="tab-add-btn"
          data-action="new-tab"
          title="New Tab (Ctrl+T)"
          aria-label="New Tab"
        >
          ${icons.plus()}
        </button>
        <button
          class="tab-count-btn ${store.tabsMenuOpen ? "active" : ""}"
          data-action="toggle-tabs-menu"
          title="Search & manage all ${totalCount} open tab(s) (Ctrl+Shift+A)"
          aria-label="All open tabs"
        >
          <span class="tabular">${totalCount}</span>
          ${icons.chevronDown()}
        </button>
      </div>

      <div class="titlebar-drag" data-action="drag-window" title="Drag window"></div>

      <div class="window-controls">
        <button class="win-btn" data-action="win-min" title="Minimize" aria-label="Minimize window">
          ${icons.minimize()}
        </button>
        <button
          class="win-btn"
          data-action="win-max"
          title="${s.isMaximized ? "Restore" : "Maximize"}"
          aria-label="${s.isMaximized ? "Restore window" : "Maximize window"}"
        >
          ${s.isMaximized ? icons.restore() : icons.maximize()}
        </button>
        <button class="win-btn close" data-action="win-close" title="Close" aria-label="Close window">
          ${icons.close()}
        </button>
      </div>
    </header>
  `;
}
