use crate::browser::{
    apply_js_to_all_webviews, build_snapshot, close_tab_webview, create_workspace_internal,
    emit_toast, push_closed_tab, run_cleaner_internal, sleep_background_tabs_internal,
    sleep_tab_internal, sync_webviews, update_tab_navigation_state, upsert_bookmark,
    wake_tab_internal, BrowserState, MAIN_WINDOW_LABEL,
};
use crate::extensions::{load_extension_from_path, parse_userscript_or_custom};
use crate::models::{
    is_internal_url, normalize_input_to_url, BrowserSettings, CleanReport, CleanerOptions,
    ExtensionItem, GxLimits, InstallExtensionPayload, StateSnapshot, Tab, TelemetrySnapshot,
    ViewportBounds,
};
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub fn bootstrap(app: AppHandle, state: State<'_, BrowserState>) -> StateSnapshot {
    sync_webviews(&app);
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn new_tab(
    app: AppHandle,
    state: State<'_, BrowserState>,
    url: Option<String>,
    workspace_id: Option<String>,
    incognito: Option<bool>,
    activate: Option<bool>,
) -> StateSnapshot {
    let should_activate = activate.unwrap_or(true);
    let is_incognito = incognito.unwrap_or(false);

    {
        let mut inner = state.lock_inner();
        let ws_id = workspace_id
            .filter(|id| inner.persisted.workspaces.iter().any(|w| &w.id == id))
            .unwrap_or_else(|| inner.persisted.active_workspace_id.clone());
        let raw_url = url.unwrap_or_else(|| inner.persisted.settings.home_url.clone());
        let resolved = normalize_input_to_url(&raw_url, &inner.persisted.settings.search_template);
        let force_dark = inner.persisted.settings.force_dark_default;
        let tab = Tab::new(ws_id.clone(), resolved, is_incognito, force_dark);
        let tab_id = tab.id.clone();
        inner.persisted.tabs.push(tab);
        if should_activate {
            inner.persisted.active_workspace_id = ws_id;
            inner.persisted.active_tab_id = Some(tab_id);
        }
        inner.dirty = true;
    }

    state.save_if_dirty();
    sync_webviews(&app);
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn activate_tab(
    app: AppHandle,
    state: State<'_, BrowserState>,
    tab_id: String,
) -> StateSnapshot {
    {
        let mut inner = state.lock_inner();
        if let Some(tab) = inner.persisted.tabs.iter_mut().find(|t| t.id == tab_id) {
            tab.sleeping = false;
            tab.last_active_at = crate::models::now_secs();
            if tab.estimated_ram_mb == 0 && !is_internal_url(&tab.url) {
                tab.estimated_ram_mb = crate::browser::estimate_site_ram(&tab.url);
            }
            let ws_id = tab.workspace_id.clone();
            inner.persisted.active_workspace_id = ws_id;
            inner.persisted.active_tab_id = Some(tab_id);
            inner.dirty = true;
        }
    }

    sync_webviews(&app);
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn close_tab(
    app: AppHandle,
    state: State<'_, BrowserState>,
    tab_id: String,
) -> StateSnapshot {
    close_tab_webview(&app, &tab_id);

    {
        let mut inner = state.lock_inner();
        if let Some(pos) = inner.persisted.tabs.iter().position(|t| t.id == tab_id) {
            let removed = inner.persisted.tabs.remove(pos);
            if !is_internal_url(&removed.url) {
                push_closed_tab(&mut inner, removed);
            }
        }

        if inner.persisted.secondary_tab_id.as_deref() == Some(tab_id.as_str()) {
            inner.persisted.secondary_tab_id = None;
        }

        let active_ws = inner.persisted.active_workspace_id.clone();
        if inner.persisted.tabs.iter().all(|t| t.workspace_id != active_ws) {
            let home = inner.persisted.settings.home_url.clone();
            let fd = inner.persisted.settings.force_dark_default;
            let new_t = Tab::new(active_ws.clone(), home, false, fd);
            let new_id = new_t.id.clone();
            inner.persisted.tabs.push(new_t);
            inner.persisted.active_tab_id = Some(new_id);
        } else if inner.persisted.active_tab_id.as_deref() == Some(tab_id.as_str()) {
            let next_id = inner
                .persisted
                .tabs
                .iter()
                .rev()
                .find(|t| t.workspace_id == active_ws)
                .map(|t| t.id.clone());
            inner.persisted.active_tab_id = next_id;
        }
        inner.dirty = true;
    }

    state.save_if_dirty();
    sync_webviews(&app);
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn restore_closed_tab(
    app: AppHandle,
    state: State<'_, BrowserState>,
) -> StateSnapshot {
    let restored = {
        let mut inner = state.lock_inner();
        if let Some(mut tab) = inner.closed_tabs.first().cloned() {
            inner.closed_tabs.remove(0);
            tab.sleeping = false;
            tab.loading = false;
            tab.last_active_at = crate::models::now_secs();
            let ws_exists = inner
                .persisted
                .workspaces
                .iter()
                .any(|w| w.id == tab.workspace_id);
            if !ws_exists {
                tab.workspace_id = inner.persisted.active_workspace_id.clone();
            }
            let id = tab.id.clone();
            let ws = tab.workspace_id.clone();
            inner.persisted.tabs.push(tab);
            inner.persisted.active_workspace_id = ws;
            inner.persisted.active_tab_id = Some(id);
            inner.dirty = true;
            true
        } else {
            false
        }
    };

    if restored {
        state.save_if_dirty();
        sync_webviews(&app);
    }
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn navigate_tab(
    app: AppHandle,
    state: State<'_, BrowserState>,
    tab_id: String,
    input: String,
) -> StateSnapshot {
    let (resolved, was_internal, now_internal) = {
        let mut inner = state.lock_inner();
        let template = inner.persisted.settings.search_template.clone();
        let target = normalize_input_to_url(&input, &template);
        let now_int = is_internal_url(&target);
        let mut was_int = true;
        if let Some(tab) = inner.persisted.tabs.iter_mut().find(|t| t.id == tab_id) {
            was_int = is_internal_url(&tab.url);
            update_tab_navigation_state(tab, target.clone());
            inner.dirty = true;
        }
        (target, was_int, now_int)
    };

    if now_internal {
        close_tab_webview(&app, &tab_id);
    } else if !was_internal {
        if let Some(wv) = app.get_webview(&tab_id) {
            if let Ok(parsed) = tauri::Url::parse(&resolved) {
                let _ = wv.navigate(parsed);
            }
        }
    }

    sync_webviews(&app);
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn duplicate_tab(
    app: AppHandle,
    state: State<'_, BrowserState>,
    tab_id: String,
) -> StateSnapshot {
    {
        let mut inner = state.lock_inner();
        if let Some(orig) = inner.persisted.tabs.iter().find(|t| t.id == tab_id).cloned() {
            let mut copy = Tab::new(orig.workspace_id, orig.url, orig.incognito, orig.force_dark);
            copy.title = orig.title;
            let new_id = copy.id.clone();
            if let Some(pos) = inner.persisted.tabs.iter().position(|t| t.id == tab_id) {
                inner.persisted.tabs.insert(pos + 1, copy);
            } else {
                inner.persisted.tabs.push(copy);
            }
            inner.persisted.active_tab_id = Some(new_id);
            inner.dirty = true;
        }
    }
    state.save_if_dirty();
    sync_webviews(&app);
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn close_other_tabs(
    app: AppHandle,
    state: State<'_, BrowserState>,
    keep_tab_id: String,
) -> StateSnapshot {
    let to_close: Vec<String> = {
        let mut inner = state.lock_inner();
        let active_ws = inner.persisted.active_workspace_id.clone();
        let mut victims = Vec::new();
        let mut kept = Vec::new();
        for tab in inner.persisted.tabs.drain(..) {
            if tab.workspace_id == active_ws && tab.id != keep_tab_id && !tab.pinned {
                victims.push(tab);
            } else {
                kept.push(tab);
            }
        }
        let ids: Vec<String> = victims.iter().map(|t| t.id.clone()).collect();
        for v in victims {
            if !is_internal_url(&v.url) {
                push_closed_tab(&mut inner, v);
            }
        }
        inner.persisted.tabs = kept;
        inner.persisted.active_tab_id = Some(keep_tab_id);
        inner.persisted.secondary_tab_id = None;
        inner.dirty = true;
        ids
    };
    for id in to_close {
        close_tab_webview(&app, &id);
    }
    state.save_if_dirty();
    sync_webviews(&app);
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn close_sleeping_tabs(
    app: AppHandle,
    state: State<'_, BrowserState>,
) -> StateSnapshot {
    let removed_count = {
        let mut inner = state.lock_inner();
        let active_id = inner.persisted.active_tab_id.clone();
        let before = inner.persisted.tabs.len();
        let mut kept = Vec::new();
        let mut dropped = Vec::new();
        for tab in inner.persisted.tabs.drain(..) {
            if tab.sleeping && !tab.pinned && Some(tab.id.as_str()) != active_id.as_deref() {
                dropped.push(tab);
            } else {
                kept.push(tab);
            }
        }
        for d in dropped {
            if !is_internal_url(&d.url) {
                push_closed_tab(&mut inner, d);
            }
        }
        inner.persisted.tabs = kept;
        let diff = before.saturating_sub(inner.persisted.tabs.len());
        if diff > 0 {
            inner.dirty = true;
        }
        diff
    };
    if removed_count > 0 {
        emit_toast(
            &app,
            "success",
            "Tabs Cleaned",
            &format!("Closed {} sleeping tab(s).", removed_count),
        );
    }
    state.save_if_dirty();
    sync_webviews(&app);
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn reload_tab(app: AppHandle, tab_id: String) {
    if let Some(wv) = app.get_webview(&tab_id) {
        let _ = wv.eval("window.location.reload()");
    }
}

#[tauri::command]
pub fn history_back(app: AppHandle, tab_id: String) {
    if let Some(wv) = app.get_webview(&tab_id) {
        let _ = wv.eval("window.history.back()");
    }
}

#[tauri::command]
pub fn history_forward(app: AppHandle, tab_id: String) {
    if let Some(wv) = app.get_webview(&tab_id) {
        let _ = wv.eval("window.history.forward()");
    }
}

#[tauri::command]
pub fn toggle_pin_tab(
    app: AppHandle,
    state: State<'_, BrowserState>,
    tab_id: String,
) -> StateSnapshot {
    {
        let mut inner = state.lock_inner();
        if let Some(tab) = inner.persisted.tabs.iter_mut().find(|t| t.id == tab_id) {
            tab.pinned = !tab.pinned;
            inner.dirty = true;
        }
        inner.persisted.tabs.sort_by_key(|t| !t.pinned);
    }
    state.save_if_dirty();
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn toggle_mute_tab(
    app: AppHandle,
    state: State<'_, BrowserState>,
    tab_id: String,
) -> StateSnapshot {
    let muted = {
        let mut inner = state.lock_inner();
        let mut next = false;
        if let Some(tab) = inner.persisted.tabs.iter_mut().find(|t| t.id == tab_id) {
            tab.muted = !tab.muted;
            next = tab.muted;
            inner.dirty = true;
        }
        next
    };

    if let Some(wv) = app.get_webview(&tab_id) {
        let _ = wv.eval(&format!("window.__apexSetMuted && window.__apexSetMuted({})", muted));
    }
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn toggle_tab_force_dark(
    app: AppHandle,
    state: State<'_, BrowserState>,
    tab_id: String,
) -> StateSnapshot {
    let enabled = {
        let mut inner = state.lock_inner();
        let mut next = false;
        if let Some(tab) = inner.persisted.tabs.iter_mut().find(|t| t.id == tab_id) {
            tab.force_dark = !tab.force_dark;
            next = tab.force_dark;
            inner.dirty = true;
        }
        next
    };

    if let Some(wv) = app.get_webview(&tab_id) {
        let _ = wv.eval(&format!(
            "window.__apexSetForceDark && window.__apexSetForceDark({})",
            enabled
        ));
    }
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn sleep_tab(
    app: AppHandle,
    state: State<'_, BrowserState>,
    tab_id: String,
) -> StateSnapshot {
    sleep_tab_internal(&app, &state, &tab_id);
    state.save_if_dirty();
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn wake_tab(
    app: AppHandle,
    state: State<'_, BrowserState>,
    tab_id: String,
) -> StateSnapshot {
    let _ = wake_tab_internal(&app, &state, &tab_id);
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn sleep_background_tabs(
    app: AppHandle,
    state: State<'_, BrowserState>,
    include_pinned: Option<bool>,
) -> StateSnapshot {
    let (count, freed) = sleep_background_tabs_internal(&app, &state, include_pinned.unwrap_or(false));
    if count > 0 {
        emit_toast(
            &app,
            "success",
            "RAM Reclaimed",
            &format!("Slept {} background tab(s) (~{} MB freed).", count, freed),
        );
    } else {
        emit_toast(
            &app,
            "info",
            "Already Lean",
            "No active background tabs to hibernate.",
        );
    }
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn set_split_view(
    app: AppHandle,
    state: State<'_, BrowserState>,
    secondary_tab_id: Option<String>,
    ratio: Option<f64>,
) -> StateSnapshot {
    {
        let mut inner = state.lock_inner();
        inner.persisted.secondary_tab_id = secondary_tab_id.clone();
        if let Some(r) = ratio {
            inner.persisted.split_ratio = r.clamp(0.25, 0.75);
        }
        if let Some(sec_id) = secondary_tab_id {
            if let Some(tab) = inner.persisted.tabs.iter_mut().find(|t| t.id == sec_id) {
                tab.sleeping = false;
                tab.last_active_at = crate::models::now_secs();
            }
        }
        inner.dirty = true;
    }
    sync_webviews(&app);
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn set_viewport_bounds(
    app: AppHandle,
    state: State<'_, BrowserState>,
    bounds: ViewportBounds,
) {
    {
        let mut inner = state.lock_inner();
        inner.viewport = bounds;
    }
    sync_webviews(&app);
}

#[tauri::command]
pub fn set_viewport_suspended(
    app: AppHandle,
    state: State<'_, BrowserState>,
    suspended: bool,
) {
    {
        let mut inner = state.lock_inner();
        inner.viewport_suspended = suspended;
    }
    sync_webviews(&app);
}

#[tauri::command]
pub fn set_active_workspace(
    app: AppHandle,
    state: State<'_, BrowserState>,
    workspace_id: String,
) -> StateSnapshot {
    {
        let mut inner = state.lock_inner();
        if inner.persisted.workspaces.iter().any(|w| w.id == workspace_id) {
            inner.persisted.active_workspace_id = workspace_id.clone();
            let has_active_in_ws = inner
                .persisted
                .active_tab_id
                .as_ref()
                .and_then(|aid| inner.persisted.tabs.iter().find(|t| &t.id == aid))
                .map(|t| t.workspace_id == workspace_id)
                .unwrap_or(false);
            if !has_active_in_ws {
                if let Some(existing) = inner
                    .persisted
                    .tabs
                    .iter()
                    .find(|t| t.workspace_id == workspace_id)
                    .map(|t| t.id.clone())
                {
                    inner.persisted.active_tab_id = Some(existing);
                } else {
                    let home = inner.persisted.settings.home_url.clone();
                    let fd = inner.persisted.settings.force_dark_default;
                    let tab = Tab::new(workspace_id, home, false, fd);
                    let id = tab.id.clone();
                    inner.persisted.tabs.push(tab);
                    inner.persisted.active_tab_id = Some(id);
                }
            }
            inner.dirty = true;
        }
    }
    state.save_if_dirty();
    sync_webviews(&app);
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn create_workspace(
    app: AppHandle,
    state: State<'_, BrowserState>,
    name: String,
    icon: String,
    accent: String,
) -> StateSnapshot {
    let ws = create_workspace_internal(&state, name, icon, accent);
    {
        let mut inner = state.lock_inner();
        let home = inner.persisted.settings.home_url.clone();
        let fd = inner.persisted.settings.force_dark_default;
        let tab = Tab::new(ws.id.clone(), home, false, fd);
        let id = tab.id.clone();
        inner.persisted.tabs.push(tab);
        inner.persisted.active_workspace_id = ws.id;
        inner.persisted.active_tab_id = Some(id);
        inner.dirty = true;
    }
    state.save_if_dirty();
    sync_webviews(&app);
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn toggle_bookmark(
    app: AppHandle,
    state: State<'_, BrowserState>,
    title: String,
    url: String,
    category: Option<String>,
    shortcut: Option<bool>,
) -> StateSnapshot {
    let added = upsert_bookmark(
        &state,
        title,
        url,
        category.unwrap_or_else(|| "Saved".to_string()),
        shortcut.unwrap_or(true),
    );
    state.save_if_dirty();
    emit_toast(
        &app,
        "info",
        if added { "Bookmarked" } else { "Removed" },
        if added {
            "Added to your Speed Dial bookmarks."
        } else {
            "Removed from bookmarks."
        },
    );
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn remove_bookmark(
    app: AppHandle,
    state: State<'_, BrowserState>,
    bookmark_id: String,
) -> StateSnapshot {
    {
        let mut inner = state.lock_inner();
        inner.persisted.bookmarks.retain(|b| b.id != bookmark_id);
        inner.dirty = true;
    }
    state.save_if_dirty();
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn delete_history_item(
    app: AppHandle,
    state: State<'_, BrowserState>,
    history_id: String,
) -> StateSnapshot {
    {
        let mut inner = state.lock_inner();
        inner.persisted.history.retain(|h| h.id != history_id);
        inner.dirty = true;
    }
    state.save_if_dirty();
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn clear_history(app: AppHandle, state: State<'_, BrowserState>) -> StateSnapshot {
    {
        let mut inner = state.lock_inner();
        inner.persisted.history.clear();
        inner.dirty = true;
    }
    state.save_if_dirty();
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    state: State<'_, BrowserState>,
    settings: BrowserSettings,
) -> StateSnapshot {
    let (adblock_enabled, custom_css) = {
        let mut inner = state.lock_inner();
        inner.persisted.settings = settings.clone();
        inner.dirty = true;
        (settings.adblock_enabled, settings.custom_css)
    };
    let css_json = serde_json::to_string(&custom_css).unwrap_or_else(|_| "\"\"".to_string());
    apply_js_to_all_webviews(
        &app,
        &format!(
            "window.__apexSetAdblock && window.__apexSetAdblock({}); window.__apexSetCustomCss && window.__apexSetCustomCss({});",
            adblock_enabled, css_json
        ),
    );
    state.save_if_dirty();
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn update_gx_limits(
    app: AppHandle,
    state: State<'_, BrowserState>,
    limits: GxLimits,
) -> StateSnapshot {
    let factor = if limits.cpu_limiter_enabled {
        (100.0 / (limits.cpu_limit_pct.clamp(10, 100) as f64)).min(8.0)
    } else {
        1.0
    };
    {
        let mut inner = state.lock_inner();
        inner.persisted.gx_limits = limits;
        inner.dirty = true;
    }
    apply_js_to_all_webviews(
        &app,
        &format!("window.__apexSetThrottle && window.__apexSetThrottle({});", factor),
    );
    state.save_if_dirty();
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn toggle_game_mode(
    app: AppHandle,
    state: State<'_, BrowserState>,
) -> StateSnapshot {
    let enabled = {
        let mut inner = state.lock_inner();
        inner.persisted.gx_limits.game_mode = !inner.persisted.gx_limits.game_mode;
        inner.dirty = true;
        inner.persisted.gx_limits.game_mode
    };
    if enabled {
        let (slept, freed) = sleep_background_tabs_internal(&app, &state, false);
        let msg = if slept > 0 {
            format!("Slept {} background tab(s) (~{} MB freed). Animations paused.", slept, freed)
        } else {
            "UI animations suspended & telemetry polling reduced.".to_string()
        };
        emit_toast(&app, "success", "Game Mode Active", &msg);
    } else {
        emit_toast(&app, "info", "Game Mode Off", "Normal browser performance restored.");
    }
    state.save_if_dirty();
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn set_active_mod(
    app: AppHandle,
    state: State<'_, BrowserState>,
    mod_id: String,
) -> StateSnapshot {
    {
        let mut inner = state.lock_inner();
        if let Some(found) = inner.persisted.mods.iter().find(|m| m.id == mod_id).cloned() {
            inner.persisted.settings.active_mod_id = found.id;
            inner.persisted.settings.accent = found.accent;
            inner.persisted.settings.custom_accent_hex.clear();
            inner.persisted.settings.sound_pack = found.sound_pack;
            inner.dirty = true;
        }
    }
    state.save_if_dirty();
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn toggle_adblock_whitelist(
    app: AppHandle,
    state: State<'_, BrowserState>,
    domain: String,
) -> StateSnapshot {
    let normalized = domain.trim().to_ascii_lowercase();
    let is_now_whitelisted = {
        let mut inner = state.lock_inner();
        let list = &mut inner.persisted.settings.adblock_whitelist;
        let present = if let Some(pos) = list.iter().position(|d| d == &normalized) {
            list.remove(pos);
            false
        } else {
            if !normalized.is_empty() {
                list.push(normalized.clone());
            }
            true
        };
        inner.dirty = true;
        present
    };
    state.save_if_dirty();
    emit_toast(
        &app,
        "info",
        if is_now_whitelisted { "Shield Paused" } else { "Shield Active" },
        &format!(
            "Ad & tracker blocking {} for {}.",
            if is_now_whitelisted { "paused" } else { "enabled" },
            normalized
        ),
    );
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn run_cleaner(
    app: AppHandle,
    state: State<'_, BrowserState>,
    options: CleanerOptions,
) -> CleanReport {
    run_cleaner_internal(&app, &state, options)
}

#[tauri::command]
pub fn get_telemetry(state: State<'_, BrowserState>) -> TelemetrySnapshot {
    state.lock_inner().telemetry.last()
}

#[tauri::command]
pub fn set_tab_zoom(
    app: AppHandle,
    state: State<'_, BrowserState>,
    tab_id: String,
    zoom: f64,
) -> StateSnapshot {
    let clamped = zoom.clamp(0.5, 2.5);
    {
        let mut inner = state.lock_inner();
        if let Some(tab) = inner.persisted.tabs.iter_mut().find(|t| t.id == tab_id) {
            tab.zoom = clamped;
            inner.dirty = true;
        }
    }
    if let Some(wv) = app.get_webview(&tab_id) {
        let _ = wv.set_zoom(clamped);
    }
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn find_in_page(app: AppHandle, tab_id: String, query: String, backwards: Option<bool>) {
    if let Some(wv) = app.get_webview(&tab_id) {
        let escaped = serde_json::to_string(&query).unwrap_or_else(|_| "\"\"".to_string());
        let rev = backwards.unwrap_or(false);
        let _ = wv.eval(&format!("window.find({}, false, {}, true)", escaped, rev));
    }
}

#[tauri::command]
pub fn toggle_devtools(app: AppHandle, tab_id: Option<String>) {
    #[cfg(any(debug_assertions, feature = "devtools"))]
    {
        let target = tab_id.unwrap_or_else(|| crate::browser::SHELL_WEBVIEW_LABEL.to_string());
        if let Some(wv) = app.get_webview(&target) {
            if wv.is_devtools_open() {
                wv.close_devtools();
            } else {
                wv.open_devtools();
            }
        }
    }
    #[cfg(not(any(debug_assertions, feature = "devtools")))]
    {
        let _ = tab_id;
        emit_toast(
            &app,
            "info",
            "DevTools Disabled",
            "Build with --features devtools to enable web inspector in release mode.",
        );
    }
}

#[tauri::command]
pub fn toggle_extension(
    app: AppHandle,
    state: State<'_, BrowserState>,
    extension_id: String,
) -> StateSnapshot {
    let extensions: Vec<ExtensionItem> = {
        let mut inner = state.lock_inner();
        if let Some(ext) = inner
            .persisted
            .extensions
            .iter_mut()
            .find(|e| e.id == extension_id)
        {
            ext.enabled = !ext.enabled;
            inner.dirty = true;
        }
        inner.persisted.extensions.clone()
    };
    push_extensions_to_webviews(&app, &extensions);
    state.save_if_dirty();
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn install_custom_extension(
    app: AppHandle,
    state: State<'_, BrowserState>,
    payload: InstallExtensionPayload,
) -> StateSnapshot {
    let ext = parse_userscript_or_custom(payload);
    let name = ext.name.clone();
    let extensions: Vec<ExtensionItem> = {
        let mut inner = state.lock_inner();
        inner.persisted.extensions.push(ext);
        inner.dirty = true;
        inner.persisted.extensions.clone()
    };
    push_extensions_to_webviews(&app, &extensions);
    state.save_if_dirty();
    emit_toast(&app, "success", "Extension Installed", &format!("\"{}\" is now active.", name));
    build_snapshot(&app, &state)
}

#[tauri::command]
pub fn install_extension_from_path(
    app: AppHandle,
    state: State<'_, BrowserState>,
    path: String,
) -> Result<StateSnapshot, String> {
    let ext = load_extension_from_path(&path)?;
    let name = ext.name.clone();
    let kind = ext.kind.clone();
    let extensions: Vec<ExtensionItem> = {
        let mut inner = state.lock_inner();
        inner.persisted.extensions.push(ext);
        inner.dirty = true;
        inner.persisted.extensions.clone()
    };
    push_extensions_to_webviews(&app, &extensions);
    state.save_if_dirty();
    emit_toast(
        &app,
        "success",
        "Extension Loaded",
        &format!("Imported \"{}\" ({}).", name, kind),
    );
    Ok(build_snapshot(&app, &state))
}

#[tauri::command]
pub fn remove_extension(
    app: AppHandle,
    state: State<'_, BrowserState>,
    extension_id: String,
) -> StateSnapshot {
    let extensions: Vec<ExtensionItem> = {
        let mut inner = state.lock_inner();
        inner
            .persisted
            .extensions
            .retain(|e| e.id != extension_id || e.builtin);
        inner.dirty = true;
        inner.persisted.extensions.clone()
    };
    push_extensions_to_webviews(&app, &extensions);
    state.save_if_dirty();
    build_snapshot(&app, &state)
}

fn push_extensions_to_webviews(app: &AppHandle, extensions: &[ExtensionItem]) {
    #[derive(serde::Serialize)]
    struct RuntimeExt<'a> {
        id: &'a str,
        matches: &'a [String],
        js: &'a str,
        css: &'a str,
    }
    let active: Vec<RuntimeExt<'_>> = extensions
        .iter()
        .filter(|e| e.enabled && (!e.js.is_empty() || !e.css.is_empty()))
        .map(|e| RuntimeExt {
            id: &e.id,
            matches: &e.matches,
            js: &e.js,
            css: &e.css,
        })
        .collect();
    let json = serde_json::to_string(&active).unwrap_or_else(|_| "[]".to_string());
    apply_js_to_all_webviews(
        app,
        &format!("window.__apexApplyExtensions && window.__apexApplyExtensions({});", json),
    );
}

#[tauri::command]
pub fn window_minimize(app: AppHandle) {
    if let Some(win) = app.get_window(MAIN_WINDOW_LABEL) {
        let _ = win.minimize();
    }
}

#[tauri::command]
pub fn window_toggle_maximize(app: AppHandle) -> bool {
    if let Some(win) = app.get_window(MAIN_WINDOW_LABEL) {
        let maximized = win.is_maximized().unwrap_or(false);
        let next = if maximized {
            let _ = win.unmaximize();
            false
        } else {
            let _ = win.maximize();
            true
        };
        crate::fit_shell_to_window(&app);
        return next;
    }
    false
}

#[tauri::command]
pub fn window_close(app: AppHandle, state: State<'_, BrowserState>) {
    state.force_save();
    if let Some(win) = app.get_window(MAIN_WINDOW_LABEL) {
        let _ = win.close();
    }
}

#[tauri::command]
pub fn window_start_drag(app: AppHandle) {
    if let Some(win) = app.get_window(MAIN_WINDOW_LABEL) {
        let _ = win.start_dragging();
    }
}

#[tauri::command]
pub fn window_toggle_fullscreen(app: AppHandle) -> bool {
    if let Some(win) = app.get_window(MAIN_WINDOW_LABEL) {
        let next = !win.is_fullscreen().unwrap_or(false);
        let _ = win.set_fullscreen(next);
        crate::fit_shell_to_window(&app);
        return next;
    }
    false
}

#[tauri::command]
pub fn window_set_fullscreen(app: AppHandle, fullscreen: bool) -> bool {
    if let Some(win) = app.get_window(MAIN_WINDOW_LABEL) {
        let _ = win.set_fullscreen(fullscreen);
        crate::fit_shell_to_window(&app);
        return fullscreen;
    }
    false
}
