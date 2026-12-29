import { isTauriRuntime } from "../api";
import { icons } from "../icons";
import { escapeHtml, faviconUrl, store } from "../state";

const GX_DEALS = [
  {
    title: "Epic Free Game Rotation",
    sub: "Weekly claimable PC title",
    badge: "FREE",
    badgeClass: "badge-ok",
    url: "https://store.epicgames.com/en-US/free-games",
  },
  {
    title: "Steam Special Offers",
    sub: "Daily deals & publisher sales",
    badge: "DEALS",
    badgeClass: "badge-accent",
    url: "https://store.steampowered.com/specials",
  },
  {
    title: "GOG Preservation Deals",
    sub: "DRM-free classics & discounts",
    badge: "DRM-FREE",
    badgeClass: "badge-info",
    url: "https://www.gog.com/en/games?discounted=true",
  },
  {
    title: "Itch.io Indie Bundles",
    sub: "Community games & jams",
    badge: "INDIE",
    badgeClass: "badge-warn",
    url: "https://itch.io/games/on-sale",
  },
];

const RELEASE_LINKS = [
  { title: "Steam Top Sellers & New Releases", sub: "store.steampowered.com", url: "https://store.steampowered.com/explore/new/" },
  { title: "ProtonDB Linux Compatibility", sub: "protondb.com", url: "https://www.protondb.com" },
  { title: "IsThereAnyDeal Price Tracker", sub: "isthereanydeal.com", url: "https://isthereanydeal.com" },
  { title: "PCGamingWiki Tweaks & Fixes", sub: "pcgamingwiki.com", url: "https://www.pcgamingwiki.com" },
];

export function renderStartPage(): string {
  const s = store.snapshot;
  if (!s) return "";

  const shortcuts = s.bookmarks.filter((b) => b.shortcut).slice(0, 8);
  const t = s.telemetry;
  const savedMb = Math.max(0, t.estimatedChromiumMb - t.apexRamMb);
  const activeExts = s.extensions.filter((e) => e.enabled).length;
  const wpMode = s.settings.wallpaperMode || "grid";
  const wpUrl = (s.settings.wallpaperUrl || "").trim();
  const wpDim = Math.min(0.92, Math.max(0, s.settings.wallpaperDim ?? 0.45));
  const wpBlur = Math.min(20, Math.max(0, s.settings.wallpaperBlur ?? 0));
  const isVideo = /\.(mp4|webm|ogg)(\?.*)?$/i.test(wpUrl);

  const wpMediaHtml =
    wpMode === "custom" && wpUrl
      ? isVideo
        ? `<video class="wallpaper-media" src="${escapeHtml(wpUrl)}" autoplay loop muted playsinline style="filter:blur(${wpBlur}px)"></video>`
        : `<img class="wallpaper-media" src="${escapeHtml(wpUrl)}" alt="" style="filter:blur(${wpBlur}px)" />`
      : wpMode !== "none" && !s.gxLimits.gameMode
        ? `<canvas id="apex-wallpaper" class="wallpaper-canvas" style="filter:blur(${wpBlur}px)"></canvas>`
        : "";

  return `
    <div class="startpage">
      <div class="wallpaper-layer" aria-hidden="true">
        ${wpMediaHtml}
        <div class="wallpaper-scrim" style="background:rgba(8,8,12,${wpDim.toFixed(2)})"></div>
      </div>
      <div class="start-inner">
        <section class="start-hero">
          <div class="start-brand">
            <span class="start-mark">${icons.logo()}</span>
            <h1 class="start-wordmark">Apex</h1>
          </div>

          <form class="start-search" id="start-search-form">
            ${icons.search()}
            <input
              id="start-search-input"
              type="text"
              placeholder="Search ${escapeHtml(s.settings.searchEngine)} or type a website address"
              autocomplete="off"
            />
            <button type="submit" class="btn btn-primary btn-sm">Go</button>
          </form>

          <div class="start-telemetry-strip">
            <span class="stat-pair accent">Apex PSS<strong class="tabular" data-live="start-ram">${t.apexRamMb} MB</strong></span>
            <span class="stat-pair">Est. Chromium<strong class="tabular" data-live="start-chrome">${t.estimatedChromiumMb} MB</strong></span>
            <span class="stat-pair">Saved<strong class="tabular" data-live="start-saved">~${savedMb} MB</strong></span>
            <span class="stat-pair">Live<strong class="tabular" data-live="start-live">${t.liveTabCount}</strong></span>
            <span class="stat-pair">Sleeping<strong class="tabular" data-live="start-sleep">${t.sleepingTabCount}</strong></span>
            <span class="stat-pair">Extensions<strong class="tabular">${activeExts}</strong></span>
            <span class="stat-pair">Blocked<strong class="tabular" data-live="start-ads">${t.adsBlockedTotal}</strong></span>
            ${!isTauriRuntime ? `<span class="badge badge-warn">Browser Preview</span>` : ""}
          </div>
        </section>

        <section>
          <div class="section-head">
            <h2 class="section-title">Speed Dial</h2>
            <div style="display:flex;gap:6px">
              <button class="btn btn-ghost btn-sm" data-action="toggle-drawer" data-drawer="extensions">
                ${icons.puzzle()} Extensions (${activeExts})
              </button>
              <button class="btn btn-ghost btn-sm" data-action="toggle-drawer" data-drawer="bookmarks">
                ${icons.plus()} Add / Manage
              </button>
            </div>
          </div>
          <div class="dial-grid">
            ${shortcuts
              .map((bm) => {
                const monogram = (bm.title.trim()[0] || "A").toUpperCase();
                const fav = faviconUrl(bm.url);
                return `
                  <button
                    class="dial-tile"
                    data-action="navigate-current"
                    data-url="${escapeHtml(bm.url)}"
                    title="${escapeHtml(bm.url)}"
                  >
                    <span class="dial-monogram">
                      ${
                        fav
                          ? `<img class="dial-favicon" src="${escapeHtml(fav)}" alt="" loading="lazy" referrerpolicy="no-referrer" data-favicon-fallback="mono" /><span class="dial-mono-fallback" hidden>${escapeHtml(monogram)}</span>`
                          : escapeHtml(monogram)
                      }
                    </span>
                    <span class="dial-label">${escapeHtml(bm.title)}</span>
                  </button>
                `;
              })
              .join("")}
          </div>
        </section>

        ${
          s.settings.showGxCorner
            ? `<section class="corner-grid">
                <div>
                  <div class="section-head">
                    <h2 class="section-title">Apex Radar · Deals</h2>
                    <span class="badge badge-accent">Live Links</span>
                  </div>
                  <div class="panel-surface">
                    ${GX_DEALS.map(
                      (deal) => `
                      <button
                        class="panel-row"
                        style="width:100%;text-align:left"
                        data-action="navigate-current"
                        data-url="${escapeHtml(deal.url)}"
                      >
                        <span class="deal-meta">
                          <span class="deal-title">${escapeHtml(deal.title)}</span>
                          <span class="deal-sub">${escapeHtml(deal.sub)}</span>
                        </span>
                        <span class="badge ${deal.badgeClass}">${escapeHtml(deal.badge)}</span>
                      </button>`,
                    ).join("")}
                  </div>
                </div>

                <div>
                  <div class="section-head">
                    <h2 class="section-title">Launch Deck</h2>
                    <button class="btn btn-ghost btn-sm" data-action="toggle-drawer" data-drawer="control">
                      Open Reactor
                    </button>
                  </div>
                  <div class="panel-surface">
                    ${RELEASE_LINKS.map(
                      (item) => `
                      <button
                        class="panel-row"
                        style="width:100%;text-align:left"
                        data-action="navigate-current"
                        data-url="${escapeHtml(item.url)}"
                      >
                        <span class="deal-meta">
                          <span class="deal-title">${escapeHtml(item.title)}</span>
                          <span class="deal-sub">${escapeHtml(item.sub)}</span>
                        </span>
                        <span style="color:var(--text-muted);width:14px;height:14px">${icons.external()}</span>
                      </button>`,
                    ).join("")}
                  </div>
                </div>
              </section>`
            : ""
        }
      </div>
    </div>
  `;
}
