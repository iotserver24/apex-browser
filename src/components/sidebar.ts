import { icons, workspaceIcon } from "../icons";
import { escapeHtml, store } from "../state";
import type { DrawerPanel } from "../types";

const QUICK_LAUNCH = [
  { label: "Discord", url: "https://discord.com/app", icon: icons.message() },
  { label: "Twitch", url: "https://www.twitch.tv", icon: icons.play() },
];

export function renderSidebar(): string {
  const s = store.snapshot;
  if (!s) return `<aside class="gx-rail"></aside>`;

  const ramPct = Math.min(
    100,
    Math.round(
      (s.telemetry.apexRamMb /
        Math.max(512, s.gxLimits.ramLimiterEnabled ? s.gxLimits.ramSoftMb : 2048)) *
        100,
    ),
  );
  const isOver = s.gxLimits.ramLimiterEnabled && s.telemetry.apexRamMb >= s.gxLimits.ramSoftMb;

  const panelButtons: Array<{ id: Exclude<DrawerPanel, null>; title: string; icon: string }> = [
    { id: "control", title: "Reactor — Performance & Limiters", icon: icons.gauge() },
    { id: "extensions", title: "Extensions & Userscripts (Ctrl+Shift+E)", icon: icons.puzzle() },
    { id: "cleaner", title: "Purge — Memory & Cleanup", icon: icons.broom() },
    { id: "mods", title: "Forge — Themes, CSS & Audio", icon: icons.palette() },
  ];

  const toolButtons: Array<{ id: Exclude<DrawerPanel, null>; title: string; icon: string }> = [
    { id: "bookmarks", title: "Bookmarks (Ctrl+B)", icon: icons.bookmark() },
    { id: "history", title: "History (Ctrl+H)", icon: icons.history() },
    { id: "downloads", title: "Downloads (Ctrl+J)", icon: icons.download() },
  ];

  return `
    <aside class="gx-rail" aria-label="Apex Sidebar">
      <button class="rail-logo" data-action="go-home" title="Apex Speed Dial" aria-label="Apex Speed Dial">
        ${icons.logo()}
      </button>

      <div class="rail-group" aria-label="Workspaces">
        ${s.workspaces
          .map(
            (ws) => `
          <button
            class="rail-btn ${ws.id === s.activeWorkspaceId ? "active" : ""}"
            data-action="switch-workspace"
            data-workspace-id="${escapeHtml(ws.id)}"
            title="Workspace: ${escapeHtml(ws.name)}"
            aria-label="Workspace ${escapeHtml(ws.name)}"
          >
            ${workspaceIcon(ws.icon)}
          </button>`,
          )
          .join("")}
      </div>

      <div class="rail-sep"></div>

      <div class="rail-group" aria-label="GX Tools">
        ${panelButtons
          .map(
            (p) => `
          <button
            class="rail-btn ${store.drawer === p.id ? "active" : ""}"
            data-action="toggle-drawer"
            data-drawer="${p.id}"
            title="${p.title}"
            aria-label="${p.title}"
          >
            ${p.icon}
          </button>`,
          )
          .join("")}
      </div>

      <div class="rail-sep"></div>

      <div class="rail-group" aria-label="Quick Messengers">
        ${QUICK_LAUNCH.map(
          (q) => `
          <button
            class="rail-btn"
            data-action="open-url"
            data-url="${escapeHtml(q.url)}"
            title="Open ${escapeHtml(q.label)}"
            aria-label="Open ${escapeHtml(q.label)}"
          >
            ${q.icon}
          </button>`,
        ).join("")}
      </div>

      <div class="rail-spacer"></div>

      <button
        class="rail-meter ${isOver ? "over" : ""}"
        data-action="toggle-drawer"
        data-drawer="control"
        title="Apex Process Tree Memory — click to open GX Control"
        aria-label="Open GX Control"
      >
        <span data-live="rail-ram">${s.telemetry.apexRamMb}M</span>
        <span class="rail-meter-bar">
          <span class="rail-meter-fill" data-live="rail-ram-bar" style="width:${ramPct}%"></span>
        </span>
      </button>

      <div class="rail-group">
        ${toolButtons
          .map(
            (p) => `
          <button
            class="rail-btn ${store.drawer === p.id ? "active" : ""}"
            data-action="toggle-drawer"
            data-drawer="${p.id}"
            title="${p.title}"
            aria-label="${p.title}"
          >
            ${p.icon}
          </button>`,
          )
          .join("")}
        <button
          class="rail-btn ${store.drawer === "settings" ? "active" : ""}"
          data-action="toggle-drawer"
          data-drawer="settings"
          title="Settings"
          aria-label="Settings"
        >
          ${icons.settings()}
        </button>
      </div>
    </aside>
  `;
}
