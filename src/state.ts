import type { CleanReport, DrawerPanel, StateSnapshot, Tab, TelemetrySnapshot, ToastEvent } from "./types";

export interface TelemetryHistoryPoint {
  apexRamMb: number;
  cpuPct: number;
  netRxKbps: number;
}

export function faviconUrl(url: string): string | null {
  try {
    const parsed = new URL(url);
    if (parsed.protocol !== "http:" && parsed.protocol !== "https:") return null;
    if (!parsed.hostname || parsed.hostname === "localhost" || parsed.hostname === "127.0.0.1") {
      return null;
    }
    return `https://icons.duckduckgo.com/ip3/${encodeURIComponent(parsed.hostname)}.ico`;
  } catch {
    return null;
  }
}

export interface AppUIState {
  snapshot: StateSnapshot | null;
  drawer: DrawerPanel;
  omniboxOpen: boolean;
  omniboxQuery: string;
  omniboxSelectedIdx: number;
  tabsMenuOpen: boolean;
  tabsMenuQuery: string;
  lastCleanReport: CleanReport | null;
  telemetryHistory: TelemetryHistoryPoint[];
  toasts: Array<ToastEvent & { id: number }>;
}

export const store: AppUIState = {
  snapshot: null,
  drawer: null,
  omniboxOpen: false,
  omniboxQuery: "",
  omniboxSelectedIdx: -1,
  tabsMenuOpen: false,
  tabsMenuQuery: "",
  lastCleanReport: null,
  telemetryHistory: [],
  toasts: [],
};

let toastSeq = 1;

export function pushTelemetryPoint(snap: TelemetrySnapshot): void {
  store.telemetryHistory.push({
    apexRamMb: snap.apexRamMb,
    cpuPct: snap.apexCpuPct || snap.systemCpuPct,
    netRxKbps: snap.netRxKbps,
  });
  if (store.telemetryHistory.length > 48) {
    store.telemetryHistory.shift();
  }
}

export function getActiveTab(): Tab | null {
  const s = store.snapshot;
  if (!s || !s.activeTabId) return null;
  return s.tabs.find((t) => t.id === s.activeTabId) ?? null;
}

export function getWorkspaceTabs(): Tab[] {
  const s = store.snapshot;
  if (!s) return [];
  return s.tabs.filter((t) => t.workspaceId === s.activeWorkspaceId);
}

export function isInternalUrl(url: string | undefined | null): boolean {
  if (!url) return true;
  const trimmed = url.trim().toLowerCase();
  return trimmed === "" || trimmed.startsWith("apex://") || trimmed === "about:blank";
}

export function extractHostSafe(url: string): string {
  try {
    return new URL(url).hostname;
  } catch {
    return url;
  }
}

export function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function formatRate(kbps: number): string {
  if (kbps >= 1024) return `${(kbps / 1024).toFixed(2)} MB/s`;
  return `${kbps.toFixed(0)} KB/s`;
}

export function formatAge(tsSecs: number): string {
  const diff = Math.max(0, Math.floor(Date.now() / 1000) - tsSecs);
  if (diff < 60) return `${diff}s ago`;
  if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
  if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
  return `${Math.floor(diff / 86400)}d ago`;
}

export function addToast(toast: ToastEvent, onChange: () => void): void {
  const id = toastSeq++;
  store.toasts.push({ ...toast, id });
  if (store.toasts.length > 4) {
    store.toasts.shift();
  }
  onChange();
  window.setTimeout(() => {
    store.toasts = store.toasts.filter((t) => t.id !== id);
    onChange();
  }, 3800);
}
