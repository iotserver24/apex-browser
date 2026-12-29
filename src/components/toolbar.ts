import { icons } from "../icons";
import { escapeHtml, extractHostSafe, getActiveTab, isInternalUrl, store } from "../state";

export interface OmniSuggestion {
  title: string;
  url: string;
  kind: "bookmark" | "history" | "search" | "internal";
}

export function buildSuggestions(query: string): OmniSuggestion[] {
  const s = store.snapshot;
  if (!s) return [];
  const q = query.trim().toLowerCase();
  const out: OmniSuggestion[] = [];

  if (!q) {
    for (const bm of s.bookmarks.slice(0, 6)) {
      out.push({ title: bm.title, url: bm.url, kind: "bookmark" });
    }
    return out;
  }

  for (const bm of s.bookmarks) {
    if (bm.title.toLowerCase().includes(q) || bm.url.toLowerCase().includes(q)) {
      out.push({ title: bm.title, url: bm.url, kind: "bookmark" });
    }
    if (out.length >= 4) break;
  }

  for (const h of s.history) {
    if (
      (h.title.toLowerCase().includes(q) || h.url.toLowerCase().includes(q)) &&
      !out.some((x) => x.url === h.url)
    ) {
      out.push({ title: h.title, url: h.url, kind: "history" });
    }
    if (out.length >= 8) break;
  }

  const looksLikeUrl = !q.includes(" ") && (q.includes(".") || q.startsWith("http") || q.startsWith("apex://"));
  if (looksLikeUrl) {
    out.unshift({ title: `Go to ${query.trim()}`, url: query.trim(), kind: "internal" });
  } else {
    out.unshift({
      title: `Search ${s.settings.searchEngine} for "${query.trim()}"`,
      url: query.trim(),
      kind: "search",
    });
  }

  return out.slice(0, 8);
}

export function renderToolbar(): string {
  const s = store.snapshot;
  if (!s) return `<div class="toolbar"></div>`;

  const tab = getActiveTab();
  const url = tab?.url ?? "apex://start";
  const internal = isInternalUrl(url);
  const secure = url.startsWith("https://");
  const isBookmarked = !internal && s.bookmarks.some((b) => b.url === url);
  const host = internal ? "" : extractHostSafe(url);
  const whitelisted = Boolean(host && s.settings.adblockWhitelist.includes(host.toLowerCase()));
  const shieldOn = s.settings.adblockEnabled && !whitelisted;
  const splitActive = Boolean(s.secondaryTabId);

  const displayValue = store.omniboxOpen ? store.omniboxQuery : internal ? "" : url;
  const suggestions = store.omniboxOpen ? buildSuggestions(store.omniboxQuery) : [];

  return `
    <div class="toolbar">
      <div class="nav-controls">
        <button class="icon-btn" data-action="nav-back" title="Back (Alt+Left)" aria-label="Back">
          ${icons.back()}
        </button>
        <button class="icon-btn" data-action="nav-forward" title="Forward (Alt+Right)" aria-label="Forward">
          ${icons.forward()}
        </button>
        <button class="icon-btn" data-action="nav-reload" title="Reload (Ctrl+R)" aria-label="Reload">
          ${icons.reload()}
        </button>
        <button class="icon-btn" data-action="go-home" title="Speed Dial" aria-label="Home">
          ${icons.home()}
        </button>
      </div>

      <div class="omnibox-wrap">
        <span class="omnibox-lead ${internal ? "internal" : secure ? "secure" : ""}">
          ${internal ? icons.logo() : secure ? icons.lock() : icons.search()}
        </span>
        <input
          id="omnibox-input"
          class="omnibox-input"
          type="text"
          spellcheck="false"
          autocomplete="off"
          placeholder="Search ${escapeHtml(s.settings.searchEngine)} or enter URL (Ctrl+L)"
          value="${escapeHtml(displayValue)}"
          aria-label="Address bar"
        />
        ${
          !internal && host
            ? `<button
                class="omnibox-chip ${shieldOn ? "on" : ""}"
                data-action="toggle-site-shield"
                data-host="${escapeHtml(host)}"
                title="${shieldOn ? "Ad & Tracker Shield active — click to pause for this site" : "Shield paused — click to enable"}"
              >
                ${shieldOn ? icons.shield() : icons.shieldOff()}
                <span class="tabular" data-live="toolbar-blocked">${s.totalAdsBlocked}</span>
              </button>`
            : `<button
                class="omnibox-chip ${s.settings.adblockEnabled ? "on" : ""}"
                data-action="toggle-global-shield"
                title="Built-in Ad & Tracker Blocker"
              >
                ${s.settings.adblockEnabled ? icons.shield() : icons.shieldOff()}
                <span class="tabular" data-live="toolbar-blocked">${s.totalAdsBlocked}</span>
              </button>`
        }
        ${
          !internal
            ? `<button
                class="icon-btn ${isBookmarked ? "active" : ""}"
                style="width:24px;height:24px"
                data-action="toggle-bookmark"
                title="${isBookmarked ? "Remove bookmark (Ctrl+D)" : "Bookmark page (Ctrl+D)"}"
                aria-label="Toggle bookmark"
              >
                ${icons.star(isBookmarked)}
              </button>`
            : ""
        }
        ${
          store.omniboxOpen && suggestions.length > 0
            ? `<div class="omnibox-dropdown" role="listbox">
                ${suggestions
                  .map(
                    (item, idx) => `
                  <button
                    class="omni-item ${idx === store.omniboxSelectedIdx ? "selected" : ""}"
                    data-action="pick-suggestion"
                    data-url="${escapeHtml(item.url)}"
                  >
                    <span class="omni-item-icon">
                      ${
                        item.kind === "bookmark"
                          ? icons.bookmark()
                          : item.kind === "history"
                            ? icons.history()
                            : icons.search()
                      }
                    </span>
                    <span class="omni-item-text">
                      <span class="omni-item-title">${escapeHtml(item.title)}</span>
                      <span class="omni-item-sub">${escapeHtml(item.url)}</span>
                    </span>
                  </button>`,
                  )
                  .join("")}
              </div>`
            : ""
        }
      </div>

      <div class="toolbar-actions">
        <button
          class="icon-btn ${tab?.forceDark ? "active" : ""}"
          data-action="toggle-force-dark"
          title="Force Dark Page"
          aria-label="Force Dark Page"
          ${internal ? "disabled" : ""}
        >
          ${icons.moon()}
        </button>
        <button
          class="icon-btn ${splitActive ? "active" : ""}"
          data-action="toggle-split"
          title="Split Screen View (Ctrl+\\)"
          aria-label="Toggle Split Screen"
        >
          ${icons.split()}
        </button>
        <button
          class="icon-btn"
          data-action="sleep-bg"
          title="Hibernate all background tabs to reclaim RAM"
          aria-label="Hibernate background tabs"
        >
          ${icons.sleep()}
        </button>
        <button
          class="game-pill ${s.gxLimits.gameMode ? "active" : ""}"
          data-action="toggle-game-mode"
          title="Game Mode (Ctrl+Shift+G): sleep background tabs & pause UI animations"
          aria-pressed="${s.gxLimits.gameMode}"
        >
          ${icons.zap()}
          <span>${s.gxLimits.gameMode ? "Game On" : "Game Mode"}</span>
        </button>
      </div>
    </div>
  `;
}
