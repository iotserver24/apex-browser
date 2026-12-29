use crate::adblock::{build_init_script, is_whitelisted, should_block_url};
use crate::extensions::{build_extensions_bundle_js, clean_tracking_params};
use crate::models::{
    extract_host, internal_title, is_internal_url, new_id, now_secs, Bookmark, BrowserSettings,
    CleanReport, CleanerOptions, ExtensionItem, GxLimits, HistoryEntry, PersistedState,
    StateSnapshot, Tab, TelemetrySnapshot, ToastEvent, ViewportBounds, Workspace,
};
use crate::storage::{load_state, save_state};
use crate::telemetry::TelemetryCollector;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::webview::{PageLoadEvent, WebviewBuilder};
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Position, Rect, Size, Url, WebviewUrl};

pub const MAIN_WINDOW_LABEL: &str = "main";
pub const SHELL_WEBVIEW_LABEL: &str = "shell";
const MAX_CLOSED_TABS: usize = 25;

pub struct InnerState {
    pub persisted: PersistedState,
    pub closed_tabs: Vec<Tab>,
    pub viewport: ViewportBounds,
    pub viewport_suspended: bool,
    pub data_dir: PathBuf,
    pub telemetry: TelemetryCollector,
    pub last_ram_enforced_at: u64,
    pub dirty: bool,
}

pub struct BrowserState(pub Mutex<InnerState>);

impl BrowserState {
    pub fn new(data_dir: PathBuf) -> Self {
        let persisted = load_state(&data_dir);
        Self(Mutex::new(InnerState {
            persisted,
            closed_tabs: Vec::new(),
            viewport: ViewportBounds {
                x: 56.0,
                y: 84.0,
                width: 1200.0,
                height: 760.0,
            },
            viewport_suspended: false,
            data_dir,
            telemetry: TelemetryCollector::new(),
            last_ram_enforced_at: 0,
            dirty: false,
        }))
    }

    pub fn lock_inner(&self) -> std::sync::MutexGuard<'_, InnerState> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn save_if_dirty(&self) {
        let (dir, snapshot) = {
            let mut inner = self.lock_inner();
            if !inner.dirty {
                return;
            }
            inner.dirty = false;
            (inner.data_dir.clone(), inner.persisted.clone())
        };
        if let Err(err) = save_state(&dir, &snapshot) {
            eprintln!("[apex] save_state failed: {}", err);
        }
    }

    pub fn force_save(&self) {
        let (dir, snapshot) = {
            let mut inner = self.lock_inner();
            inner.dirty = false;
            (inner.data_dir.clone(), inner.persisted.clone())
        };
        if let Err(err) = save_state(&dir, &snapshot) {
            eprintln!("[apex] force_save failed: {}", err);
        }
    }
}

pub fn build_snapshot(app: &AppHandle, state: &BrowserState) -> StateSnapshot {
    let is_maximized = app
        .get_window(MAIN_WINDOW_LABEL)
        .and_then(|w| w.is_maximized().ok())
        .unwrap_or(false);
    let inner = state.lock_inner();
    let p = &inner.persisted;
    StateSnapshot {
        workspaces: p.workspaces.clone(),
        active_workspace_id: p.active_workspace_id.clone(),
        tabs: p.tabs.clone(),
        active_tab_id: p.active_tab_id.clone(),
        secondary_tab_id: p.secondary_tab_id.clone(),
        split_ratio: p.split_ratio,
        closed_tabs_count: inner.closed_tabs.len() as u32,
        bookmarks: p.bookmarks.clone(),
        history: p.history.iter().take(250).cloned().collect(),
        downloads: p.downloads.clone(),
        settings: p.settings.clone(),
        gx_limits: p.gx_limits.clone(),
        mods: p.mods.clone(),
        extensions: p.extensions.clone(),
        total_ads_blocked: p.total_ads_blocked,
        telemetry: inner.telemetry.last(),
        is_maximized,
    }
}

pub fn emit_state(app: &AppHandle) {
    if let Some(state) = app.try_state::<BrowserState>() {
        let snap = build_snapshot(app, &state);
        let _ = app.emit("state://updated", snap);
    }
}

pub fn emit_toast(app: &AppHandle, kind: &str, title: &str, message: &str) {
    let _ = app.emit(
        "toast://notify",
        ToastEvent {
            kind: kind.to_string(),
            title: title.to_string(),
            message: message.to_string(),
        },
    );
}

pub fn ensure_tab_webview(
    app: &AppHandle,
    tab: &Tab,
    settings: &BrowserSettings,
    limits: &GxLimits,
    extensions: &[ExtensionItem],
) -> Result<(), String> {
    if is_internal_url(&tab.url) {
        return Ok(());
    }
    if app.get_webview(&tab.id).is_some() {
        return Ok(());
    }

    let clean_urls_on = extensions.iter().any(|e| e.id == "ext-clean-urls" && e.enabled);
    let target_url = if clean_urls_on {
        clean_tracking_params(&tab.url)
    } else {
        tab.url.clone()
    };
    let parsed = Url::parse(&target_url).map_err(|e| format!("Invalid URL '{}': {}", target_url, e))?;
    let window = app
        .get_window(MAIN_WINDOW_LABEL)
        .ok_or_else(|| "Main window not available".to_string())?;

    let adblock_active = settings.adblock_enabled && !is_whitelisted(&target_url, &settings.adblock_whitelist);
    let init_js = format!(
        "{}\n{}",
        build_init_script(
            adblock_active,
            tab.force_dark,
            &settings.custom_css,
            tab.muted,
            limits.cpu_limiter_enabled,
            limits.cpu_limit_pct,
        ),
        build_extensions_bundle_js(extensions),
    );

    let tab_id_nav = tab.id.clone();
    let app_nav = app.clone();
    let tab_id_load = tab.id.clone();
    let app_load = app.clone();
    let tab_id_title = tab.id.clone();
    let app_title = app.clone();

    let builder = WebviewBuilder::new(tab.id.clone(), WebviewUrl::External(parsed))
        .initialization_script(init_js)
        .incognito(tab.incognito)
        .on_navigation(move |url| {
            let url_str = url.as_str();
            if url_str.starts_with("about:") || url_str.starts_with("data:") {
                return true;
            }
            if let Some(state) = app_nav.try_state::<BrowserState>() {
                let mut inner = state.lock_inner();
                let current_page = inner
                    .persisted
                    .tabs
                    .iter()
                    .find(|t| t.id == tab_id_nav)
                    .map(|t| t.url.clone())
                    .unwrap_or_default();
                let enabled = inner.persisted.settings.adblock_enabled;
                let whitelist = inner.persisted.settings.adblock_whitelist.clone();
                if should_block_url(url_str, &current_page, enabled, &whitelist) {
                    inner.persisted.total_ads_blocked =
                        inner.persisted.total_ads_blocked.saturating_add(1);
                    if let Some(t) = inner.persisted.tabs.iter_mut().find(|t| t.id == tab_id_nav) {
                        t.blocked_count = t.blocked_count.saturating_add(1);
                    }
                    inner.dirty = true;
                    return false;
                }
            }
            true
        })
        .on_page_load(move |_webview, payload| {
            let loaded_url = payload.url().as_str().to_string();
            let event = payload.event();
            if let Some(state) = app_load.try_state::<BrowserState>() {
                let mut should_emit = false;
                {
                    let mut inner = state.lock_inner();
                    let mut record_history: Option<(String, String, bool)> = None;
                    if let Some(tab) = inner.persisted.tabs.iter_mut().find(|t| t.id == tab_id_load) {
                        match event {
                            PageLoadEvent::Started => {
                                tab.loading = true;
                                tab.url = loaded_url.clone();
                                if let Some(host) = extract_host(&loaded_url) {
                                    if tab.title.is_empty() || tab.title == "Speed Dial" {
                                        tab.title = host;
                                    }
                                }
                                should_emit = true;
                            }
                            PageLoadEvent::Finished => {
                                tab.loading = false;
                                tab.url = loaded_url.clone();
                                if tab.estimated_ram_mb == 0 {
                                    tab.estimated_ram_mb = estimate_site_ram(&loaded_url);
                                }
                                record_history = Some((tab.title.clone(), loaded_url.clone(), tab.incognito));
                                inner.dirty = true;
                                should_emit = true;
                            }
                        }
                    }
                    if let Some((title, url, incognito)) = record_history {
                        if !incognito && !is_internal_url(&url) {
                            push_history_entry(&mut inner.persisted.history, title, url);
                        }
                    }
                }
                if should_emit {
                    emit_state(&app_load);
                }
            }
        })
        .on_document_title_changed(move |_webview, title| {
            if let Some(state) = app_title.try_state::<BrowserState>() {
                let changed = {
                    let mut inner = state.lock_inner();
                    if let Some(tab) = inner.persisted.tabs.iter_mut().find(|t| t.id == tab_id_title) {
                        let next_title = if title.trim().is_empty() {
                            extract_host(&tab.url).unwrap_or_else(|| "Tab".to_string())
                        } else {
                            title
                        };
                        if tab.title != next_title {
                            tab.title = next_title.clone();
                            let tab_url = tab.url.clone();
                            // Update most recent history item title if matching URL.
                            if let Some(entry) = inner
                                .persisted
                                .history
                                .first_mut()
                                .filter(|h| h.url == tab_url)
                            {
                                entry.title = next_title;
                            }
                            inner.dirty = true;
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                };
                if changed {
                    emit_state(&app_title);
                }
            }
        });

    let bounds = app
        .try_state::<BrowserState>()
        .map(|s| s.lock_inner().viewport)
        .unwrap_or(ViewportBounds {
            x: 56.0,
            y: 84.0,
            width: 1100.0,
            height: 700.0,
        });

    let wv = window
        .add_child(
            builder,
            LogicalPosition::new(bounds.x, bounds.y),
            LogicalSize::new(bounds.width.max(1.0), bounds.height.max(1.0)),
        )
        .map_err(|e| format!("add_child failed: {}", e))?;

    if (tab.zoom - 1.0).abs() > 0.01 {
        let _ = wv.set_zoom(tab.zoom);
    }

    Ok(())
}

/// Synchronizes native child WebViews with the active tab, split-view state, and viewport bounds.
pub fn sync_webviews(app: &AppHandle) {
    let Some(state) = app.try_state::<BrowserState>() else {
        return;
    };

    let (
        all_tab_ids,
        active_tab,
        secondary_tab,
        split_ratio,
        viewport,
        suspended,
        settings,
        limits,
        extensions,
    ) = {
        let inner = state.lock_inner();
        let active_tab = inner
            .persisted
            .active_tab_id
            .as_ref()
            .and_then(|id| inner.persisted.tabs.iter().find(|t| &t.id == id))
            .cloned();
        let secondary_tab = inner
            .persisted
            .secondary_tab_id
            .as_ref()
            .and_then(|id| inner.persisted.tabs.iter().find(|t| &t.id == id))
            .cloned();
        (
            inner
                .persisted
                .tabs
                .iter()
                .map(|t| t.id.clone())
                .collect::<Vec<_>>(),
            active_tab,
            secondary_tab,
            inner.persisted.split_ratio.clamp(0.25, 0.75),
            inner.viewport,
            inner.viewport_suspended,
            inner.persisted.settings.clone(),
            inner.persisted.gx_limits.clone(),
            inner.persisted.extensions.clone(),
        )
    };

    let active_ext = active_tab
        .as_ref()
        .filter(|t| !is_internal_url(&t.url) && !t.sleeping);
    let secondary_ext = secondary_tab
        .as_ref()
        .filter(|t| {
            !is_internal_url(&t.url)
                && !t.sleeping
                && active_tab.as_ref().map(|a| a.id != t.id).unwrap_or(false)
        });

    let too_small = viewport.width < 12.0 || viewport.height < 12.0;

    // Ensure visible external webviews exist before laying them out.
    if !suspended && !too_small {
        if let Some(tab) = active_ext {
            if let Err(err) = ensure_tab_webview(app, tab, &settings, &limits, &extensions) {
                eprintln!("[apex] ensure active webview error: {}", err);
            }
        }
        if let Some(tab) = secondary_ext {
            if let Err(err) = ensure_tab_webview(app, tab, &settings, &limits, &extensions) {
                eprintln!("[apex] ensure secondary webview error: {}", err);
            }
        }
    }

    let primary_id = active_ext.map(|t| t.id.as_str());
    let second_id = secondary_ext.map(|t| t.id.as_str());
    let split_active = primary_id.is_some() && second_id.is_some();

    for id in all_tab_ids {
        let Some(wv) = app.get_webview(&id) else {
            continue;
        };
        if suspended || too_small {
            let _ = wv.hide();
            continue;
        }
        if Some(id.as_str()) == primary_id {
            let width = if split_active {
                (viewport.width * split_ratio - 2.0).max(120.0)
            } else {
                viewport.width.max(1.0)
            };
            let _ = wv.set_bounds(Rect {
                position: Position::Logical(LogicalPosition::new(viewport.x, viewport.y)),
                size: Size::Logical(LogicalSize::new(width, viewport.height.max(1.0))),
            });
            let _ = wv.show();
        } else if Some(id.as_str()) == second_id {
            let gap = 4.0;
            let primary_w = (viewport.width * split_ratio - 2.0).max(120.0);
            let x = viewport.x + primary_w + gap;
            let width = (viewport.width - primary_w - gap).max(120.0);
            let _ = wv.set_bounds(Rect {
                position: Position::Logical(LogicalPosition::new(x, viewport.y)),
                size: Size::Logical(LogicalSize::new(width, viewport.height.max(1.0))),
            });
            let _ = wv.show();
        } else {
            let _ = wv.hide();
        }
    }
}

pub fn close_tab_webview(app: &AppHandle, tab_id: &str) {
    if let Some(wv) = app.get_webview(tab_id) {
        let _ = wv.close();
    }
}

pub fn push_history_entry(history: &mut Vec<HistoryEntry>, title: String, url: String) {
    let ts = now_secs();
    if let Some(pos) = history.iter().position(|h| h.url == url) {
        let mut entry = history.remove(pos);
        entry.visited_at = ts;
        entry.visit_count = entry.visit_count.saturating_add(1);
        if !title.trim().is_empty() {
            entry.title = title;
        }
        history.insert(0, entry);
    } else {
        history.insert(
            0,
            HistoryEntry {
                id: new_id("his"),
                title: if title.trim().is_empty() {
                    extract_host(&url).unwrap_or_else(|| url.clone())
                } else {
                    title
                },
                url,
                visited_at: ts,
                visit_count: 1,
            },
        );
    }
    if history.len() > 2000 {
        history.truncate(2000);
    }
}

pub fn estimate_site_ram(url: &str) -> u32 {
    let host = extract_host(url).unwrap_or_default();
    if host.contains("youtube") || host.contains("twitch") || host.contains("netflix") {
        280
    } else if host.contains("discord") || host.contains("slack") || host.contains("figma") {
        240
    } else if host.contains("reddit") || host.contains("twitter") || host.contains("x.com") {
        175
    } else if host.contains("steam") || host.contains("epicgames") || host.contains("github") {
        130
    } else if is_internal_url(url) {
        0
    } else {
        95
    }
}

pub fn sleep_tab_internal(app: &AppHandle, state: &BrowserState, tab_id: &str) -> bool {
    let should_close = {
        let mut inner = state.lock_inner();
        let Some(tab) = inner.persisted.tabs.iter_mut().find(|t| t.id == tab_id) else {
            return false;
        };
        if is_internal_url(&tab.url) || tab.sleeping {
            return false;
        }
        tab.sleeping = true;
        tab.loading = false;
        tab.estimated_ram_mb = 0;
        inner.dirty = true;
        true
    };

    if should_close {
        close_tab_webview(app, tab_id);
        sync_webviews(app);
    }
    should_close
}

pub fn wake_tab_internal(app: &AppHandle, state: &BrowserState, tab_id: &str) -> Result<(), String> {
    {
        let mut inner = state.lock_inner();
        let Some(tab) = inner.persisted.tabs.iter_mut().find(|t| t.id == tab_id) else {
            return Err("Tab not found".to_string());
        };
        tab.sleeping = false;
        tab.last_active_at = now_secs();
        tab.estimated_ram_mb = estimate_site_ram(&tab.url);
        inner.dirty = true;
    }
    sync_webviews(app);
    Ok(())
}

pub fn sleep_background_tabs_internal(app: &AppHandle, state: &BrowserState, include_pinned: bool) -> (u32, u64) {
    let targets: Vec<(String, u64)> = {
        let mut inner = state.lock_inner();
        let active_id = inner.persisted.active_tab_id.clone();
        let secondary_id = inner.persisted.secondary_tab_id.clone();
        let mut list = Vec::new();
        for tab in &mut inner.persisted.tabs {
            let visible = Some(tab.id.as_str()) == active_id.as_deref()
                || Some(tab.id.as_str()) == secondary_id.as_deref();
            if !visible
                && !tab.sleeping
                && !is_internal_url(&tab.url)
                && (include_pinned || !tab.pinned)
            {
                let saved = tab.estimated_ram_mb as u64;
                tab.sleeping = true;
                tab.loading = false;
                tab.estimated_ram_mb = 0;
                list.push((tab.id.clone(), saved.max(95)));
            }
        }
        if !list.is_empty() {
            inner.dirty = true;
        }
        list
    };

    let count = targets.len() as u32;
    let freed_mb: u64 = targets.iter().map(|(_, mb)| *mb).sum();
    for (id, _) in targets {
        close_tab_webview(app, &id);
    }
    if count > 0 {
        sync_webviews(app);
    }
    (count, freed_mb)
}

pub fn run_cleaner_internal(app: &AppHandle, state: &BrowserState, opts: CleanerOptions) -> CleanReport {
    let (history_removed, downloads_removed, closed_tabs_removed) = {
        let mut inner = state.lock_inner();
        let hr = if opts.clear_history {
            let n = inner.persisted.history.len() as u32;
            inner.persisted.history.clear();
            n
        } else {
            0
        };
        let dr = if opts.clear_downloads {
            let n = inner.persisted.downloads.len() as u32;
            inner.persisted.downloads.clear();
            n
        } else {
            0
        };
        let cr = if opts.clear_closed_tabs {
            let n = inner.closed_tabs.len() as u32;
            inner.closed_tabs.clear();
            n
        } else {
            0
        };
        if opts.reset_ad_counter {
            inner.persisted.total_ads_blocked = 0;
            for t in &mut inner.persisted.tabs {
                t.blocked_count = 0;
            }
        }
        inner.dirty = true;
        (hr, dr, cr)
    };

    let (tabs_put_to_sleep, estimated_ram_freed_mb) = if opts.sleep_all_background {
        sleep_background_tabs_internal(app, state, false)
    } else {
        (0, 0)
    };

    state.force_save();

    CleanReport {
        history_removed,
        downloads_removed,
        closed_tabs_removed,
        tabs_put_to_sleep,
        estimated_ram_freed_mb,
        completed_at: now_secs(),
    }
}

pub fn update_tab_navigation_state(tab: &mut Tab, url: String) {
    tab.url = url.clone();
    tab.last_active_at = now_secs();
    tab.sleeping = false;
    if is_internal_url(&url) {
        tab.title = internal_title(&url).to_string();
        tab.loading = false;
        tab.estimated_ram_mb = 0;
    } else {
        tab.title = extract_host(&url).unwrap_or_else(|| "Loading...".to_string());
        tab.loading = true;
        tab.estimated_ram_mb = estimate_site_ram(&url);
    }
}

pub fn push_closed_tab(inner: &mut InnerState, tab: Tab) {
    if tab.incognito {
        return;
    }
    inner.closed_tabs.insert(0, tab);
    if inner.closed_tabs.len() > MAX_CLOSED_TABS {
        inner.closed_tabs.truncate(MAX_CLOSED_TABS);
    }
}

pub fn apply_js_to_all_webviews(app: &AppHandle, js: &str) {
    let tab_ids: Vec<String> = app
        .try_state::<BrowserState>()
        .map(|s| {
            s.lock_inner()
                .persisted
                .tabs
                .iter()
                .filter(|t| !t.sleeping && !is_internal_url(&t.url))
                .map(|t| t.id.clone())
                .collect()
        })
        .unwrap_or_default();

    for id in tab_ids {
        if let Some(wv) = app.get_webview(&id) {
            let _ = wv.eval(js);
        }
    }
}

pub fn create_workspace_internal(state: &BrowserState, name: String, icon: String, accent: String) -> Workspace {
    let mut inner = state.lock_inner();
    let ws = Workspace {
        id: new_id("ws"),
        name: name.trim().to_string(),
        icon: if icon.trim().is_empty() { "gamepad".to_string() } else { icon },
        accent: if accent.trim().is_empty() { "crimson".to_string() } else { accent },
    };
    inner.persisted.workspaces.push(ws.clone());
    inner.dirty = true;
    ws
}

pub fn upsert_bookmark(state: &BrowserState, title: String, url: String, category: String, shortcut: bool) -> bool {
    let mut inner = state.lock_inner();
    if let Some(pos) = inner.persisted.bookmarks.iter().position(|b| b.url == url) {
        inner.persisted.bookmarks.remove(pos);
        inner.dirty = true;
        false
    } else {
        inner.persisted.bookmarks.push(Bookmark {
            id: new_id("bm"),
            title: if title.trim().is_empty() {
                extract_host(&url).unwrap_or_else(|| url.clone())
            } else {
                title
            },
            url,
            category: if category.trim().is_empty() { "Saved".to_string() } else { category },
            shortcut,
            created_at: now_secs(),
        });
        inner.dirty = true;
        true
    }
}

/// Periodic background tick for real system telemetry, Auto-Sleep, and RAM Limiter enforcement.
pub fn run_monitor_tick(app: &AppHandle) -> (TelemetrySnapshot, bool) {
    let Some(state) = app.try_state::<BrowserState>() else {
        return (
            TelemetrySnapshot {
                timestamp: now_secs(),
                system_cpu_pct: 0.0,
                system_ram_used_mb: 0,
                system_ram_total_mb: 0,
                apex_ram_mb: 0,
                apex_cpu_pct: 0.0,
                apex_process_count: 1,
                processes: Vec::new(),
                net_rx_kbps: 0.0,
                net_tx_kbps: 0.0,
                estimated_chromium_mb: 0,
                live_tab_count: 0,
                sleeping_tab_count: 0,
                ads_blocked_total: 0,
                ram_limit_triggered: false,
            },
            false,
        );
    };

    // 1. Auto-sleep idle background tabs.
    let auto_sleep_targets: Vec<String> = {
        let mut inner = state.lock_inner();
        let mins = inner.persisted.gx_limits.auto_sleep_minutes;
        if mins == 0 {
            Vec::new()
        } else {
            let threshold = now_secs().saturating_sub((mins as u64) * 60);
            let active_id = inner.persisted.active_tab_id.clone();
            let secondary_id = inner.persisted.secondary_tab_id.clone();
            let mut ids = Vec::new();
            for tab in &mut inner.persisted.tabs {
                let visible = Some(tab.id.as_str()) == active_id.as_deref()
                    || Some(tab.id.as_str()) == secondary_id.as_deref();
                if !visible
                    && !tab.pinned
                    && !tab.sleeping
                    && !is_internal_url(&tab.url)
                    && tab.last_active_at < threshold
                {
                    tab.sleeping = true;
                    tab.loading = false;
                    tab.estimated_ram_mb = 0;
                    ids.push(tab.id.clone());
                }
            }
            if !ids.is_empty() {
                inner.dirty = true;
            }
            ids
        }
    };

    let auto_slept = !auto_sleep_targets.is_empty();
    for id in auto_sleep_targets {
        close_tab_webview(app, &id);
    }

    // 2. Sample real OS telemetry.
    let (snapshot, ram_enabled, ram_soft, ram_hard, last_enforced, game_mode) = {
        let mut inner = state.lock_inner();
        let live = inner
            .persisted
            .tabs
            .iter()
            .filter(|t| !t.sleeping && !is_internal_url(&t.url))
            .count() as u32;
        let sleeping = inner
            .persisted
            .tabs
            .iter()
            .filter(|t| t.sleeping && !is_internal_url(&t.url))
            .count() as u32;
        let ads = inner.persisted.total_ads_blocked;
        let soft = inner.persisted.gx_limits.ram_soft_mb;
        let hard = inner.persisted.gx_limits.ram_hard_mb;
        let enabled = inner.persisted.gx_limits.ram_limiter_enabled;
        let triggered = enabled && inner.telemetry.last().apex_ram_mb >= soft;
        let snap = inner.telemetry.sample(live, sleeping, ads, triggered);

        // When exactly 1 external tab is live, replace the rough estimate with the real largest
        // WebKitWebProcess PSS reading so the tab badge reflects actual memory instead of a guess.
        if live == 1 {
            let mut web_procs: Vec<u64> = snap
                .processes
                .iter()
                .filter(|p| p.name.contains("WebKitWeb"))
                .map(|p| p.ram_mb)
                .collect();
            web_procs.sort_unstable_by(|a, b| b.cmp(a));
            if let Some(&real_tab_mb) = web_procs.first() {
                if let Some(tab) = inner
                    .persisted
                    .tabs
                    .iter_mut()
                    .find(|t| !t.sleeping && !is_internal_url(&t.url))
                {
                    tab.estimated_ram_mb = real_tab_mb as u32;
                }
            }
        }

        (
            snap,
            enabled,
            soft,
            hard,
            inner.last_ram_enforced_at,
            inner.persisted.gx_limits.game_mode,
        )
    };

    // 3. Enforce RAM Limiter by hibernating least-recently-used background tab(s).
    let mut ram_action_taken = false;
    let now = now_secs();
    if ram_enabled && snapshot.apex_ram_mb >= ram_soft && now.saturating_sub(last_enforced) >= 6 {
        let include_pinned = snapshot.apex_ram_mb >= ram_hard;
        let victim_id: Option<(String, String)> = {
            let mut inner = state.lock_inner();
            let active_id = inner.persisted.active_tab_id.clone();
            let secondary_id = inner.persisted.secondary_tab_id.clone();
            let candidate = inner
                .persisted
                .tabs
                .iter()
                .filter(|t| {
                    let visible = Some(t.id.as_str()) == active_id.as_deref()
                        || Some(t.id.as_str()) == secondary_id.as_deref();
                    !visible && !t.sleeping && !is_internal_url(&t.url) && (include_pinned || !t.pinned)
                })
                .min_by_key(|t| t.last_active_at)
                .map(|t| (t.id.clone(), t.title.clone()));

            if let Some((ref id, _)) = candidate {
                if let Some(t) = inner.persisted.tabs.iter_mut().find(|x| &x.id == id) {
                    t.sleeping = true;
                    t.loading = false;
                    t.estimated_ram_mb = 0;
                    inner.dirty = true;
                }
                inner.last_ram_enforced_at = now;
            }
            candidate
        };

        if let Some((id, title)) = victim_id {
            close_tab_webview(app, &id);
            ram_action_taken = true;
            let level = if include_pinned { "Hard" } else { "Soft" };
            emit_toast(
                app,
                "warning",
                &format!("RAM Limiter ({})", level),
                &format!("Hibernated \"{}\" to stay under {} MB.", title, if include_pinned { ram_hard } else { ram_soft }),
            );
        }
    }

    if auto_slept || ram_action_taken {
        sync_webviews(app);
        emit_state(app);
    }

    state.save_if_dirty();
    (snapshot, game_mode)
}
