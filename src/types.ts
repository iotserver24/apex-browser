export interface Tab {
  id: string;
  workspaceId: string;
  title: string;
  url: string;
  pinned: boolean;
  muted: boolean;
  sleeping: boolean;
  loading: boolean;
  incognito: boolean;
  forceDark: boolean;
  zoom: number;
  lastActiveAt: number;
  createdAt: number;
  blockedCount: number;
  estimatedRamMb: number;
}

export interface Workspace {
  id: string;
  name: string;
  icon: string;
  accent: string;
}

export interface Bookmark {
  id: string;
  title: string;
  url: string;
  category: string;
  shortcut: boolean;
  createdAt: number;
}

export interface HistoryEntry {
  id: string;
  title: string;
  url: string;
  visitedAt: number;
  visitCount: number;
}

export interface DownloadItem {
  id: string;
  fileName: string;
  url: string;
  sizeBytes: number;
  status: string;
  createdAt: number;
}

export interface GxLimits {
  ramLimiterEnabled: boolean;
  ramSoftMb: number;
  ramHardMb: number;
  cpuLimiterEnabled: boolean;
  cpuLimitPct: number;
  networkLimiterEnabled: boolean;
  networkLimitKbps: number;
  autoSleepMinutes: number;
  gameMode: boolean;
  suspendAnimationsInGameMode: boolean;
}

export interface GxMod {
  id: string;
  name: string;
  author: string;
  accent: string;
  soundPack: string;
  description: string;
}

export interface BrowserSettings {
  searchEngine: string;
  searchTemplate: string;
  homeUrl: string;
  adblockEnabled: boolean;
  forceDarkDefault: boolean;
  soundFxEnabled: boolean;
  soundVolume: number;
  accent: string;
  customAccentHex?: string;
  surfaceTheme?: string;
  wallpaperMode?: string;
  wallpaperUrl?: string;
  wallpaperDim?: number;
  wallpaperBlur?: number;
  wallpaperSpeed?: number;
  soundPack?: string;
  motionLevel?: string;
  clickFx?: string;
  glassUi?: boolean;
  activeModId: string;
  customCss: string;
  showGxCorner: boolean;
  showMemoryBadges: boolean;
  restoreTabsAsSleeping: boolean;
  compactTabs: boolean;
  adblockWhitelist: string[];
}

export interface ProcessMemoryEntry {
  pid: number;
  name: string;
  ramMb: number;
  cpuPct: number;
}

export interface TelemetrySnapshot {
  timestamp: number;
  systemCpuPct: number;
  systemRamUsedMb: number;
  systemRamTotalMb: number;
  apexRamMb: number;
  apexCpuPct: number;
  apexProcessCount: number;
  processes?: ProcessMemoryEntry[];
  netRxKbps: number;
  netTxKbps: number;
  estimatedChromiumMb: number;
  liveTabCount: number;
  sleepingTabCount: number;
  adsBlockedTotal: number;
  ramLimitTriggered: boolean;
}

export interface ExtensionItem {
  id: string;
  name: string;
  version: string;
  author: string;
  description: string;
  kind: "builtin" | "userscript" | "manifest" | string;
  matches: string[];
  js: string;
  css: string;
  enabled: boolean;
  builtin: boolean;
}

export interface InstallExtensionPayload {
  name: string;
  version?: string;
  description?: string;
  matches?: string[];
  js: string;
  css?: string;
}

export interface StateSnapshot {
  workspaces: Workspace[];
  activeWorkspaceId: string;
  tabs: Tab[];
  activeTabId: string | null;
  secondaryTabId: string | null;
  splitRatio: number;
  closedTabsCount: number;
  bookmarks: Bookmark[];
  history: HistoryEntry[];
  downloads: DownloadItem[];
  settings: BrowserSettings;
  gxLimits: GxLimits;
  mods: GxMod[];
  extensions: ExtensionItem[];
  totalAdsBlocked: number;
  telemetry: TelemetrySnapshot;
  isMaximized: boolean;
}

export interface ViewportBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface CleanerOptions {
  clearHistory: boolean;
  clearDownloads: boolean;
  clearClosedTabs: boolean;
  sleepAllBackground: boolean;
  resetAdCounter: boolean;
}

export interface CleanReport {
  historyRemoved: number;
  downloadsRemoved: number;
  closedTabsRemoved: number;
  tabsPutToSleep: number;
  estimatedRamFreedMb: number;
  completedAt: number;
}

export interface ToastEvent {
  kind: "info" | "success" | "warning" | "error" | string;
  title: string;
  message: string;
}

export type DrawerPanel =
  | null
  | "control"
  | "extensions"
  | "cleaner"
  | "mods"
  | "bookmarks"
  | "history"
  | "downloads"
  | "settings";
