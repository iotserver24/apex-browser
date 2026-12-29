use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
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
    let t = url.trim().to_ascii_lowercase();
    t.is_empty() || t.starts_with("apex://") || t == "about:blank"
}

pub fn extract_host(url: &str) -> Option<String> {
    url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
}

pub fn normalize_input_to_url(input: &str, search_template: &str) -> String {
    let raw = input.trim();
    if raw.is_empty() {
        return "apex://start".to_string();
    }
    if raw.starts_with("apex://") || raw.starts_with("http://") || raw.starts_with("https://") {
        return raw.to_string();
    }
    if raw.starts_with("localhost") || raw.starts_with("127.0.0.1") {
        return format!("http://{}", raw);
    }
    let looks_like_host = !raw.contains(char::is_whitespace)
        && raw.contains('.')
        && !raw.starts_with('.')
        && !raw.ends_with('.');
    if looks_like_host {
        format!("https://{}", raw)
    } else {
        let mut encoded = String::with_capacity(raw.len() * 2);
        for b in raw.bytes() {
            match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    encoded.push(b as char);
                }
                b' ' => encoded.push('+'),
                _ => encoded.push_str(&format!("%{:02X}", b)),
            }
        }
        search_template.replace("{q}", &encoded)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tab {
    pub id: String,
    pub title: String,
    pub url: String,
    pub sleeping: bool,
    pub muted: bool,
    pub force_dark: bool,
    pub last_active_at: u64,
}

impl Tab {
    pub fn new(url: String, force_dark: bool) -> Self {
        let title = if is_internal_url(&url) {
            "Speed Dial".to_string()
        } else {
            extract_host(&url).unwrap_or_else(|| "Tab".to_string())
        };
        Self {
            id: new_id("tab"),
            title,
            url,
            sleeping: false,
            muted: false,
            force_dark,
            last_active_at: now_secs(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub matches: Vec<String>,
    pub js: String,
    pub css: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeState {
    pub tabs: Vec<Tab>,
    pub active_tab_id: Option<String>,
    pub bookmarks: Vec<Bookmark>,
    pub extensions: Vec<ExtensionItem>,
    pub adblock_enabled: bool,
    pub game_mode: bool,
    pub accent: String,
    pub search_template: String,
    pub total_ads_blocked: u64,
    pub auto_sleep_secs: u64,
}

impl Default for NativeState {
    fn default() -> Self {
        let home = Tab::new("apex://start".to_string(), false);
        let active_tab_id = Some(home.id.clone());
        Self {
            tabs: vec![home],
            active_tab_id,
            bookmarks: vec![
                Bookmark { title: "Discord".into(), url: "https://discord.com/app".into() },
                Bookmark { title: "Twitch".into(), url: "https://www.twitch.tv".into() },
                Bookmark { title: "YouTube".into(), url: "https://www.youtube.com".into() },
                Bookmark { title: "Steam".into(), url: "https://store.steampowered.com".into() },
                Bookmark { title: "Epic Games".into(), url: "https://store.epicgames.com".into() },
                Bookmark { title: "GitHub".into(), url: "https://github.com".into() },
                Bookmark { title: "Reddit".into(), url: "https://www.reddit.com/r/gaming".into() },
                Bookmark { title: "ProtonDB".into(), url: "https://www.protondb.com".into() },
            ],
            extensions: crate::extensions::default_extensions(),
            adblock_enabled: true,
            game_mode: false,
            accent: "lime".into(),
            search_template: "https://duckduckgo.com/?q={q}".into(),
            total_ads_blocked: 0,
            auto_sleep_secs: 600,
        }
    }
}

pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            return PathBuf::from(xdg).join("apex-native");
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".local/share/apex-native");
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("apex-native");
        }
    }
    std::env::temp_dir().join("apex-native")
}

pub fn load_state(dir: &Path) -> NativeState {
    let _ = fs::create_dir_all(dir);
    let path = dir.join("state.json");
    let Ok(raw) = fs::read_to_string(&path) else {
        return NativeState::default();
    };
    let mut state: NativeState = serde_json::from_str(&raw).unwrap_or_default();
    if state.tabs.is_empty() {
        let home = Tab::new("apex://start".to_string(), false);
        state.active_tab_id = Some(home.id.clone());
        state.tabs.push(home);
    }
    // Lazy-restore: all non-active external tabs start hibernated (0 MB WebView RAM).
    let active = state.active_tab_id.clone();
    for tab in &mut state.tabs {
        if !is_internal_url(&tab.url) && Some(tab.id.as_str()) != active.as_deref() {
            tab.sleeping = true;
        }
    }
    state
}

pub fn save_state(dir: &Path, state: &NativeState) {
    let _ = fs::create_dir_all(dir);
    let path = dir.join("state.json");
    let tmp = dir.join("state.json.tmp");
    if let Ok(json) = serde_json::to_string_pretty(state) {
        if fs::write(&tmp, json).is_ok() {
            let _ = fs::rename(&tmp, &path);
        }
    }
}
