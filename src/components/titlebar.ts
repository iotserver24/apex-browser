import { icons } from "../icons";
import { escapeHtml, getWorkspaceTabs, isInternalUrl, store } from "../state";

export function renderTitlebar(): string {
  const s = store.snapshot;
  if (!s) return `<header class="titlebar"></header>`;

  const tabs = getWorkspaceTabs();
  const showRam = s.settings.showMemoryBadges;
  const compact = s.settings.compactTabs;

  return `
    <header class="titlebar">
      <div class="tabs-scroll" role="tablist" aria-label="Browser Tabs">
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
            ]
              .filter(Boolean)
              .join(" ");

            const iconHtml = tab.sleeping
              ? icons.sleep()
              : isInternalUrl(tab.url)
                ? icons.logo()
                : tab.incognito
                  ? icons.shield()
                  : icons.globe();

            const ramBadge =
              showRam && !tab.pinned && !isInternalUrl(tab.url)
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
        <button
          class="tab-add-btn"
          data-action="new-tab"
          title="New Tab (Ctrl+T)"
          aria-label="New Tab"
        >
          ${icons.plus()}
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
