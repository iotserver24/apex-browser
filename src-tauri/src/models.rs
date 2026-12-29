use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn new_id(prefix: &str) -> String {
    format!("{}-{}", prefix, Uuid::new_v4().simple())
}

pub fn is_internal_url(url: &str) -> bool {
    let trimmed = url.trim().to_ascii_lowercase();
    trimmed.is_empty() || trimmed.starts_with("apex://") || trimmed == "about:blank"
}

pub fn normalize_input_to_url(input: &str, search_engine_template: &str) -> String {
    let raw = input.trim();
    if raw.is_empty() {
        return "apex://start".to_string();
    }
    if raw.starts_with("apex://") {
        return raw.to_string();
    }
    if raw.starts_with("http://") || raw.starts_with("https://") {
        return raw.to_string();
    }
    if raw.starts_with("localhost")
        || raw.starts_with("127.0.0.1")
        || raw.starts_with("[::1]")
    {
        return format!("http://{}", raw);
    }

    let has_spaces = raw.contains(char::is_whitespace);
    let looks_like_host = !has_spaces
        && raw.contains('.')
        && !raw.starts_with('.')
        && !raw.ends_with('.')
        && raw
            .split('/')
            .next()
            .map(|h| h.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':')))
            .unwrap_or(false);

    if looks_like_host {
        format!("https://{}", raw)
    } else {
        let encoded = percent_encode_query(raw);
        if search_engine_template.contains("{q}") {
            search_engine_template.replace("{q}", &encoded)
        } else {
            format!("https://duckduckgo.com/?q={}", encoded)
        }
    }
}

fn percent_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub fn extract_host(url: &str) -> Option<String> {
    url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tab {
    pub id: String,
    pub workspace_id: String,
    pub title: String,
    pub url: String,
    pub pinned: bool,
    pub muted: bool,
    pub sleeping: bool,
    pub loading: bool,
    pub incognito: bool,
    pub force_dark: bool,
    pub zoom: f64,
    pub last_active_at: u64,
    pub created_at: u64,
    pub blocked_count: u64,
    pub estimated_ram_mb: u32,
}

impl Tab {
    pub fn new(workspace_id: String, url: String, incognito: bool, force_dark: bool) -> Self {
        let ts = now_secs();
        let title = if is_internal_url(&url) {
            internal_title(&url).to_string()
        } else {
            extract_host(&url).unwrap_or_else(|| "New Tab".to_string())
        };
        Self {
            id: new_id("tab"),
            workspace_id,
            title,
            url,
            pinned: false,
            muted: false,
            sleeping: false,
            loading: false,
            incognito,
            force_dark,
            zoom: 1.0,
            last_active_at: ts,
            created_at: ts,
            blocked_count: 0,
            estimated_ram_mb: 0,
        }
    }
}

pub fn internal_title(url: &str) -> &'static str {
    match url.trim().to_ascii_lowercase().as_str() {
        "apex://start" | "" => "Speed Dial",
        "apex://gx-control" => "GX Control",
        "apex://cleaner" => "GX Cleaner",
        "apex://mods" => "GX Mods",
        "apex://bookmarks" => "Bookmarks",
        "apex://history" => "History",
        "apex://downloads" => "Downloads",
        "apex://settings" => "Settings",
        _ => "Speed Dial",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub accent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bookmark {
    pub id: String,
    pub title: String,
    pub url: String,
    pub category: String,
    pub shortcut: bool,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub title: String,
    pub url: String,
    pub visited_at: u64,
    pub visit_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadItem {
    pub id: String,
    pub file_name: String,
    pub url: String,
    pub size_bytes: u64,
    pub status: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GxLimits {
    pub ram_limiter_enabled: bool,
    pub ram_soft_mb: u64,
    pub ram_hard_mb: u64,
    pub cpu_limiter_enabled: bool,
    pub cpu_limit_pct: u8,
    pub network_limiter_enabled: bool,
    pub network_limit_kbps: u64,
    pub auto_sleep_minutes: u32,
    pub game_mode: bool,
    pub suspend_animations_in_game_mode: bool,
}

impl Default for GxLimits {
    fn default() -> Self {
        Self {
            ram_limiter_enabled: false,
            ram_soft_mb: 1536,
            ram_hard_mb: 2560,
            cpu_limiter_enabled: false,
            cpu_limit_pct: 50,
            network_limiter_enabled: false,
            network_limit_kbps: 2048,
            auto_sleep_minutes: 10,
            game_mode: false,
            suspend_animations_in_game_mode: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GxMod {
    pub id: String,
    pub name: String,
    pub author: String,
    pub accent: String,
    pub sound_pack: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserSettings {
    pub search_engine: String,
    pub search_template: String,
    pub home_url: String,
    pub adblock_enabled: bool,
    pub force_dark_default: bool,
    pub sound_fx_enabled: bool,
    pub sound_volume: f32,
    pub accent: String,
    #[serde(default)]
    pub custom_accent_hex: String,
    #[serde(default = "default_surface_theme")]
    pub surface_theme: String,
    #[serde(default = "default_wallpaper_mode")]
    pub wallpaper_mode: String,
    #[serde(default)]
    pub wallpaper_url: String,
    #[serde(default = "default_wallpaper_dim")]
    pub wallpaper_dim: f32,
    #[serde(default)]
    pub wallpaper_blur: u8,
    #[serde(default = "default_wallpaper_speed")]
    pub wallpaper_speed: f32,
    #[serde(default = "default_sound_pack")]
    pub sound_pack: String,
    #[serde(default = "default_motion_level")]
    pub motion_level: String,
    #[serde(default = "default_click_fx")]
    pub click_fx: String,
    #[serde(default)]
    pub glass_ui: bool,
    pub active_mod_id: String,
    pub custom_css: String,
    pub show_gx_corner: bool,
    pub show_memory_badges: bool,
    pub restore_tabs_as_sleeping: bool,
    pub compact_tabs: bool,
    pub adblock_whitelist: Vec<String>,
}

fn default_surface_theme() -> String {
    "obsidian".to_string()
}

fn default_wallpaper_mode() -> String {
    "grid".to_string()
}

fn default_wallpaper_dim() -> f32 {
    0.45
}

fn default_wallpaper_speed() -> f32 {
    1.0
}

fn default_sound_pack() -> String {
    "mechanical".to_string()
}

fn default_motion_level() -> String {
    "dynamic".to_string()
}

fn default_click_fx() -> String {
    "sparks".to_string()
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            search_engine: "DuckDuckGo".to_string(),
            search_template: "https://duckduckgo.com/?q={q}".to_string(),
            home_url: "apex://start".to_string(),
            adblock_enabled: true,
            force_dark_default: false,
            sound_fx_enabled: true,
            sound_volume: 0.35,
            accent: "crimson".to_string(),
            custom_accent_hex: String::new(),
            surface_theme: default_surface_theme(),
            wallpaper_mode: default_wallpaper_mode(),
            wallpaper_url: String::new(),
            wallpaper_dim: default_wallpaper_dim(),
            wallpaper_blur: 0,
            wallpaper_speed: default_wallpaper_speed(),
            sound_pack: default_sound_pack(),
            motion_level: default_motion_level(),
            click_fx: default_click_fx(),
            glass_ui: false,
            active_mod_id: "mod-gx-crimson".to_string(),
            custom_css: String::new(),
            show_gx_corner: true,
            show_memory_badges: true,
            restore_tabs_as_sleeping: true,
            compact_tabs: false,
            adblock_whitelist: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionItem {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub kind: String, // "builtin" | "userscript" | "manifest"
    pub matches: Vec<String>,
    pub js: String,
    pub css: String,
    pub enabled: bool,
    pub builtin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallExtensionPayload {
    pub name: String,
    pub version: Option<String>,
    pub description: Option<String>,
    pub matches: Option<Vec<String>>,
    pub js: String,
    pub css: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedState {
    pub version: u32,
    pub workspaces: Vec<Workspace>,
    pub active_workspace_id: String,
    pub tabs: Vec<Tab>,
    pub active_tab_id: Option<String>,
    pub secondary_tab_id: Option<String>,
    pub split_ratio: f64,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub downloads: Vec<DownloadItem>,
    pub settings: BrowserSettings,
    pub gx_limits: GxLimits,
    pub mods: Vec<GxMod>,
    #[serde(default)]
    pub extensions: Vec<ExtensionItem>,
    pub total_ads_blocked: u64,
}

impl Default for PersistedState {
    fn default() -> Self {
        let workspaces = vec![
            Workspace {
                id: "ws-gaming".to_string(),
                name: "Gaming".to_string(),
                icon: "gamepad".to_string(),
                accent: "crimson".to_string(),
            },
            Workspace {
                id: "ws-media".to_string(),
                name: "Stream".to_string(),
                icon: "play".to_string(),
                accent: "cyan".to_string(),
            },
            Workspace {
                id: "ws-dev".to_string(),
                name: "Dev".to_string(),
                icon: "terminal".to_string(),
                accent: "lime".to_string(),
            },
        ];

        let home_tab = Tab::new("ws-gaming".to_string(), "apex://start".to_string(), false, false);
        let active_tab_id = Some(home_tab.id.clone());
        let ts = now_secs();

        let bookmarks = vec![
            Bookmark {
                id: "bm-1".to_string(),
                title: "Discord".to_string(),
                url: "https://discord.com/app".to_string(),
                category: "Social".to_string(),
                shortcut: true,
                created_at: ts,
            },
            Bookmark {
                id: "bm-2".to_string(),
                title: "Twitch".to_string(),
                url: "https://www.twitch.tv".to_string(),
                category: "Stream".to_string(),
                shortcut: true,
                created_at: ts,
            },
            Bookmark {
                id: "bm-3".to_string(),
                title: "YouTube".to_string(),
                url: "https://www.youtube.com".to_string(),
                category: "Media".to_string(),
                shortcut: true,
                created_at: ts,
            },
            Bookmark {
                id: "bm-4".to_string(),
                title: "Steam Store".to_string(),
                url: "https://store.steampowered.com".to_string(),
                category: "Gaming".to_string(),
                shortcut: true,
                created_at: ts,
            },
            Bookmark {
                id: "bm-5".to_string(),
                title: "Epic Games".to_string(),
                url: "https://store.epicgames.com".to_string(),
                category: "Gaming".to_string(),
                shortcut: true,
                created_at: ts,
            },
            Bookmark {
                id: "bm-6".to_string(),
                title: "GitHub".to_string(),
                url: "https://github.com".to_string(),
                category: "Dev".to_string(),
                shortcut: true,
                created_at: ts,
            },
            Bookmark {
                id: "bm-7".to_string(),
                title: "Reddit Gaming".to_string(),
                url: "https://www.reddit.com/r/gaming".to_string(),
                category: "Community".to_string(),
                shortcut: true,
                created_at: ts,
            },
            Bookmark {
                id: "bm-8".to_string(),
                title: "ProtonDB".to_string(),
                url: "https://www.protondb.com".to_string(),
                category: "Gaming".to_string(),
                shortcut: true,
                created_at: ts,
            },
        ];

        let mods = vec![
            GxMod {
                id: "mod-gx-crimson".to_string(),
                name: "Apex Crimson".to_string(),
                author: "Apex Core".to_string(),
                accent: "crimson".to_string(),
                sound_pack: "mechanical".to_string(),
                description: "Matte obsidian chassis with sharp signal-red active edges and tactile switch audio.".to_string(),
            },
            GxMod {
                id: "mod-cyber-cyan".to_string(),
                name: "Cryo Circuit".to_string(),
                author: "Apex Core".to_string(),
                accent: "cyan".to_string(),
                sound_pack: "synth".to_string(),
                description: "Cold tactical cyan telemetry aesthetic with restrained crystalline UI clicks.".to_string(),
            },
            GxMod {
                id: "mod-acid-lime".to_string(),
                name: "Phosphor Lab".to_string(),
                author: "Apex Core".to_string(),
                accent: "lime".to_string(),
                sound_pack: "console".to_string(),
                description: "High-visibility phosphor green highlights built for late-night low-glare sessions.".to_string(),
            },
            GxMod {
                id: "mod-solar-amber".to_string(),
                name: "Foundry Amber".to_string(),
                author: "Apex Core".to_string(),
                accent: "amber".to_string(),
                sound_pack: "mechanical".to_string(),
                description: "Warm cockpit instrument amber with crisp dark slate surfaces.".to_string(),
            },
            GxMod {
                id: "mod-ultraviolet".to_string(),
                name: "Zero Point".to_string(),
                author: "Apex Core".to_string(),
                accent: "violet".to_string(),
                sound_pack: "synth".to_string(),
                description: "Deep ultraviolet trim paired with soft atmospheric synth interactions.".to_string(),
            },
            GxMod {
                id: "mod-stealth".to_string(),
                name: "Monochrome Stealth".to_string(),
                author: "Apex Core".to_string(),
                accent: "ice".to_string(),
                sound_pack: "minimal".to_string(),
                description: "Pure neutral aluminum contrast with near-silent feedback for maximum focus.".to_string(),
            },
        ];

        Self {
            version: 1,
            workspaces,
            active_workspace_id: "ws-gaming".to_string(),
            tabs: vec![home_tab],
            active_tab_id,
            secondary_tab_id: None,
            split_ratio: 0.5,
            bookmarks,
            history: Vec::new(),
            downloads: Vec::new(),
            settings: BrowserSettings::default(),
            gx_limits: GxLimits::default(),
            mods,
            extensions: crate::extensions::default_extensions(),
            total_ads_blocked: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ViewportBounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessMemoryEntry {
    pub pid: u32,
    pub name: String,
    pub ram_mb: u64,
    pub cpu_pct: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetrySnapshot {
    pub timestamp: u64,
    pub system_cpu_pct: f32,
    pub system_ram_used_mb: u64,
    pub system_ram_total_mb: u64,
    pub apex_ram_mb: u64,
    pub apex_cpu_pct: f32,
    pub apex_process_count: u32,
    #[serde(default)]
    pub processes: Vec<ProcessMemoryEntry>,
    pub net_rx_kbps: f64,
    pub net_tx_kbps: f64,
    pub estimated_chromium_mb: u64,
    pub live_tab_count: u32,
    pub sleeping_tab_count: u32,
    pub ads_blocked_total: u64,
    pub ram_limit_triggered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanerOptions {
    pub clear_history: bool,
    pub clear_downloads: bool,
    pub clear_closed_tabs: bool,
    pub sleep_all_background: bool,
    pub reset_ad_counter: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanReport {
    pub history_removed: u32,
    pub downloads_removed: u32,
    pub closed_tabs_removed: u32,
    pub tabs_put_to_sleep: u32,
    pub estimated_ram_freed_mb: u64,
    pub completed_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StateSnapshot {
    pub workspaces: Vec<Workspace>,
    pub active_workspace_id: String,
    pub tabs: Vec<Tab>,
    pub active_tab_id: Option<String>,
    pub secondary_tab_id: Option<String>,
    pub split_ratio: f64,
    pub closed_tabs_count: u32,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub downloads: Vec<DownloadItem>,
    pub settings: BrowserSettings,
    pub gx_limits: GxLimits,
    pub mods: Vec<GxMod>,
    pub extensions: Vec<ExtensionItem>,
    pub total_ads_blocked: u64,
    pub telemetry: TelemetrySnapshot,
    pub is_maximized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToastEvent {
    pub kind: String,
    pub title: String,
    pub message: String,
}
