use crate::extensions::merge_default_extensions;
use crate::models::{is_internal_url, PersistedState};
use std::fs;
use std::path::{Path, PathBuf};

const STATE_FILE: &str = "apex_state.json";

pub fn state_path(data_dir: &Path) -> PathBuf {
    data_dir.join(STATE_FILE)
}

pub fn load_state(data_dir: &Path) -> PersistedState {
    if let Err(err) = fs::create_dir_all(data_dir) {
        eprintln!("[apex] failed to create data dir {}: {}", data_dir.display(), err);
        return PersistedState::default();
    }

    let path = state_path(data_dir);
    let content = match fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return PersistedState::default(),
    };

    let mut state: PersistedState = match serde_json::from_str(&content) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("[apex] state parse failed, resetting to defaults: {}", err);
            return PersistedState::default();
        }
    };

    if state.workspaces.is_empty() {
        return PersistedState::default();
    }

    merge_default_extensions(&mut state.extensions);

    if state.tabs.is_empty() {
        let fallback = PersistedState::default();
        state.tabs = fallback.tabs;
        state.active_tab_id = fallback.active_tab_id;
    }

    // Apply lazy-restore RAM savings: restored external tabs start hibernated until activated.
    if state.settings.restore_tabs_as_sleeping {
        let active_id = state.active_tab_id.clone();
        let secondary_id = state.secondary_tab_id.clone();
        for tab in &mut state.tabs {
            let is_visible = Some(tab.id.as_str()) == active_id.as_deref()
                || Some(tab.id.as_str()) == secondary_id.as_deref();
            tab.loading = false;
            if !is_internal_url(&tab.url) && !is_visible {
                tab.sleeping = true;
            }
        }
    }

    // Drop ephemeral incognito tabs on startup.
    state.tabs.retain(|t| !t.incognito);
    if state.tabs.is_empty() {
        let fallback = PersistedState::default();
        state.tabs = fallback.tabs;
        state.active_tab_id = fallback.active_tab_id;
    }

    state
}

pub fn save_state(data_dir: &Path, state: &PersistedState) -> Result<(), String> {
    fs::create_dir_all(data_dir).map_err(|e| format!("create_dir_all: {}", e))?;

    let mut clean = state.clone();
    // Never persist incognito tabs to disk.
    clean.tabs.retain(|t| !t.incognito);
    if clean.history.len() > 2000 {
        clean.history.truncate(2000);
    }

    let path = state_path(data_dir);
    let tmp = data_dir.join(format!("{}.tmp", STATE_FILE));
    let json = serde_json::to_string_pretty(&clean).map_err(|e| format!("serialize: {}", e))?;
    fs::write(&tmp, json).map_err(|e| format!("write tmp: {}", e))?;
    fs::rename(&tmp, &path).map_err(|e| format!("rename tmp: {}", e))?;
    Ok(())
}
