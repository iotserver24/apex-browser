use crate::adblock::{build_init_script, should_block_url};
use crate::core::{
    data_dir, extract_host, is_internal_url, load_state, normalize_input_to_url, now_secs,
    save_state, Bookmark, NativeState, Tab,
};
use crate::extensions::build_bundle_js;
use crate::telemetry::{read_memory_stats, MemoryStats};
use gdk::ModifierType;
use gtk::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use wry::{PageLoadEvent, WebView, WebViewBuilder, WebViewBuilderExtUnix};

const START_PAGE_NAME: &str = "__apex_start__";

#[derive(Clone, Copy, PartialEq, Eq)]
enum DrawerKind {
    Reactor,
    Extensions,
    Purge,
    Forge,
    Bookmarks,
}

fn accent_palette(name: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    // (hex, soft rgba, border rgba, light text)
    match name {
        "crimson" => ("#fa1e4e", "rgba(250,30,78,0.16)", "rgba(250,30,78,0.45)", "#ff5b7e"),
        "cyan" => ("#00e0ff", "rgba(0,224,255,0.14)", "rgba(0,224,255,0.42)", "#56ecff"),
        "amber" => ("#ff9d00", "rgba(255,157,0,0.15)", "rgba(255,157,0,0.44)", "#ffb947"),
        "violet" => ("#a855f7", "rgba(168,85,247,0.16)", "rgba(168,85,247,0.45)", "#c385fb"),
        "ice" => ("#e2e8f0", "rgba(226,232,240,0.14)", "rgba(226,232,240,0.42)", "#f8fafc"),
        _ => ("#9dff00", "rgba(157,255,0,0.14)", "rgba(157,255,0,0.42)", "#b8ff47"),
    }
}

fn build_css(accent_name: &str) -> String {
    let (acc, acc_soft, acc_bdr, acc_txt) = accent_palette(accent_name);
    format!(
        r#"
* {{
  font-family: "Inter", "Segoe UI", system-ui, sans-serif;
  font-size: 12px;
  outline-width: 0;
  text-shadow: none;
  -gtk-icon-shadow: none;
}}
window, .apex-root {{
  background-color: #08080c;
  color: #f3f4f8;
}}
button {{
  background-image: none;
  box-shadow: none;
  border-style: solid;
  border-width: 0;
  transition: background-color 120ms ease, color 120ms ease, border-color 120ms ease;
}}

/* Left Rail */
.rail {{
  background-color: #101018;
  border-right: 1px solid rgba(255,255,255,0.065);
  padding: 6px 5px 8px 5px;
  min-width: 48px;
}}
.rail-logo {{
  background-color: {acc};
  color: #09090d;
  border-radius: 5px;
  font-weight: 900;
  font-size: 14px;
  min-width: 34px;
  min-height: 28px;
  margin-bottom: 8px;
}}
.rail-logo:hover {{
  opacity: 0.9;
}}
.rail-btn {{
  background-color: transparent;
  color: #9ba0b4;
  border-radius: 6px;
  min-width: 36px;
  min-height: 32px;
  padding: 0;
  font-size: 14px;
}}
.rail-btn:hover {{
  background-color: #202030;
  color: #f3f4f8;
}}
.rail-btn.active {{
  background-color: {acc_soft};
  color: {acc_txt};
  border-left: 2px solid {acc};
}}
.rail-sep {{
  background-color: rgba(255,255,255,0.07);
  min-height: 1px;
  margin: 6px 6px;
}}
.rail-ram {{
  background-color: #171723;
  border: 1px solid rgba(255,255,255,0.08);
  border-radius: 6px;
  color: {acc_txt};
  font-family: monospace;
  font-size: 9px;
  font-weight: 700;
  padding: 5px 2px;
  min-width: 36px;
  margin-bottom: 4px;
}}
.rail-ram:hover {{
  border-color: {acc_bdr};
}}

/* Titlebar / Tab Strip (avoid .titlebar — collides with GTK3 Adwaita headerbar!) */
.apex-tabstrip {{
  background-color: #08080c;
  background-image: none;
  border-bottom: 1px solid rgba(255,255,255,0.065);
  min-height: 38px;
}}
scrolledwindow, scrolledwindow viewport, scrolledwindow undershoot, scrolledwindow overshoot {{
  background-color: transparent;
  background-image: none;
  border: none;
  box-shadow: none;
}}
.tab-pill {{
  background-color: transparent;
  border-radius: 6px 6px 0 0;
  border-top: 2px solid transparent;
  margin-top: 4px;
  padding: 0 4px 0 8px;
  min-height: 32px;
}}
.tab-pill:hover {{
  background-color: rgba(255,255,255,0.045);
}}
.tab-pill.active {{
  background-color: #13131d;
  border-top: 2px solid {acc};
}}
.tab-label-btn {{
  background-color: transparent;
  color: #9ba0b4;
  padding: 0 6px;
  min-height: 28px;
  font-size: 12px;
}}
.tab-pill.active .tab-label-btn {{
  color: #f3f4f8;
  font-weight: 600;
}}
.tab-pill.sleeping .tab-label-btn {{
  color: #60a5fa;
}}
.tab-badge {{
  font-family: monospace;
  font-size: 9px;
  color: #8f94ab;
  background-color: rgba(255,255,255,0.06);
  border-radius: 3px;
  padding: 1px 4px;
}}
.tab-close {{
  background-color: transparent;
  color: #6e7389;
  border-radius: 4px;
  min-width: 18px;
  min-height: 18px;
  padding: 0 3px;
  font-size: 12px;
}}
.tab-close:hover {{
  background-color: rgba(255,71,87,0.22);
  color: #ff6b78;
}}
.tab-add {{
  background-color: transparent;
  color: #a1a5b8;
  border-radius: 6px;
  min-width: 28px;
  min-height: 28px;
  margin: 5px 0 4px 4px;
  font-size: 16px;
}}
.tab-add:hover {{
  background-color: #202030;
  color: #ffffff;
}}
.win-btn {{
  background-color: transparent;
  color: #a1a5b8;
  min-width: 42px;
  min-height: 36px;
  padding: 0;
  border-radius: 0;
  font-size: 12px;
}}
.win-btn:hover {{
  background-color: rgba(255,255,255,0.08);
  color: #ffffff;
}}
.win-btn.close:hover {{
  background-color: #e11d48;
  color: #ffffff;
}}

/* Toolbar & Omnibox */
.toolbar {{
  background-color: #13131d;
  border-bottom: 1px solid rgba(255,255,255,0.065);
  padding: 6px 10px;
  min-height: 44px;
}}
.nav-btn {{
  background-color: transparent;
  color: #a1a5b8;
  border-radius: 6px;
  min-width: 28px;
  min-height: 28px;
  padding: 0;
  font-size: 15px;
}}
.nav-btn:hover {{
  background-color: #222234;
  color: #ffffff;
}}
.nav-btn.on {{
  background-color: {acc_soft};
  color: {acc_txt};
}}
.omnibox-wrap {{
  background-color: #08080c;
  border: 1px solid rgba(255,255,255,0.11);
  border-radius: 7px;
  padding: 0 6px 0 8px;
  min-height: 30px;
}}
.omnibox-lead {{
  color: {acc_txt};
  font-weight: 800;
  font-size: 12px;
  margin-right: 4px;
}}
.omnibox-entry {{
  background-color: transparent;
  background-image: none;
  border: none;
  color: #f3f4f8;
  font-size: 12.5px;
  min-height: 26px;
  padding: 0 4px;
  caret-color: {acc};
}}
.shield-chip {{
  background-color: rgba(34,211,123,0.12);
  color: #22d37b;
  border-radius: 4px;
  font-family: monospace;
  font-size: 10px;
  font-weight: 700;
  padding: 2px 7px;
  min-height: 20px;
}}
.shield-chip.off {{
  background-color: rgba(255,255,255,0.06);
  color: #8f94ab;
}}
.game-pill {{
  background-color: #171723;
  border: 1px solid rgba(255,255,255,0.11);
  border-radius: 5px;
  color: #b4b8cb;
  font-size: 10.5px;
  font-weight: 700;
  letter-spacing: 0.6px;
  padding: 0 12px;
  min-height: 28px;
}}
.game-pill:hover {{
  background-color: #222234;
  color: #ffffff;
}}
.game-pill.on {{
  background-color: {acc};
  border-color: {acc};
  color: #09090d;
}}

/* Side Drawer */
.drawer {{
  background-color: #101018;
  border-right: 1px solid rgba(255,255,255,0.10);
  min-width: 320px;
}}
.drawer-head {{
  border-bottom: 1px solid rgba(255,255,255,0.07);
  padding: 12px 14px;
}}
.drawer-title {{
  font-size: 16px;
  font-weight: 800;
  letter-spacing: 1px;
  color: #f3f4f8;
}}
.drawer-card {{
  background-color: #171723;
  border: 1px solid rgba(255,255,255,0.07);
  border-radius: 10px;
  padding: 12px;
}}
.drawer-card-title {{
  font-size: 12px;
  font-weight: 700;
  color: #f3f4f8;
}}
.muted {{
  color: #8f94ab;
  font-size: 11px;
}}
.mono-val {{
  font-family: monospace;
  font-size: 11.5px;
  font-weight: 700;
  color: {acc_txt};
}}
.btn-primary {{
  background-color: {acc};
  color: #09090d;
  border-radius: 6px;
  font-weight: 700;
  padding: 5px 12px;
  min-height: 28px;
}}
.btn-soft {{
  background-color: #202030;
  border: 1px solid rgba(255,255,255,0.1);
  color: #e4e6ef;
  border-radius: 6px;
  padding: 5px 10px;
  min-height: 26px;
}}
.btn-soft:hover {{
  background-color: #2a2a3f;
  color: #ffffff;
}}
.btn-ghost {{
  background-color: transparent;
  color: #a1a5b8;
  border-radius: 5px;
  padding: 3px 8px;
  font-size: 11.5px;
}}
.btn-ghost:hover {{
  background-color: #1e1e2d;
  color: #f3f4f8;
}}
.theme-chip {{
  background-color: #1e1e2d;
  border: 1px solid rgba(255,255,255,0.1);
  border-radius: 8px;
  color: #f3f4f8;
  padding: 8px 10px;
  font-weight: 600;
}}
.theme-chip.active {{
  border-color: {acc};
  background-color: {acc_soft};
}}
progressbar trough {{
  background-color: rgba(255,255,255,0.08);
  border-radius: 999px;
  min-height: 6px;
  border: none;
}}
progressbar progress {{
  background-color: {acc};
  background-image: none;
  border-radius: 999px;
  min-height: 6px;
  border: none;
}}

/* Start Page (1-to-1 Apex Look) */
.startpage {{
  background-color: #0d0d14;
  background-image: radial-gradient(ellipse at 50% 0%, {acc_soft} 0%, transparent 55%);
}}
.start-mark {{
  background-color: {acc};
  color: #09090d;
  border-radius: 6px;
  font-size: 20px;
  font-weight: 900;
  padding: 4px 11px;
}}
.start-wordmark {{
  font-size: 28px;
  font-weight: 800;
  letter-spacing: 3px;
  color: #f3f4f8;
}}
.start-search-wrap {{
  background-color: #171723;
  border: 1px solid rgba(255,255,255,0.12);
  border-radius: 10px;
  padding: 5px 7px 5px 14px;
  min-width: 560px;
  min-height: 44px;
}}
.start-search-entry {{
  background-color: transparent;
  background-image: none;
  border: none;
  color: #f3f4f8;
  font-size: 13.5px;
}}
.stat-strip {{
  background-color: rgba(255,255,255,0.025);
  border: 1px solid rgba(255,255,255,0.07);
  border-radius: 999px;
  padding: 7px 18px;
}}
.stat-text {{
  color: #9ba0b4;
  font-size: 11.5px;
}}
.stat-accent {{
  color: {acc_txt};
  font-family: monospace;
  font-weight: 700;
  font-size: 11.5px;
}}
.section-title {{
  font-size: 14px;
  font-weight: 800;
  letter-spacing: 1px;
  color: #f3f4f8;
}}
.dial-tile {{
  background-color: #171723;
  border: 1px solid rgba(255,255,255,0.07);
  border-radius: 10px;
  padding: 12px 8px;
  min-width: 112px;
  min-height: 86px;
}}
.dial-tile:hover {{
  background-color: #1f1f30;
  border-color: {acc_bdr};
}}
.dial-monogram {{
  background-color: {acc_soft};
  color: {acc_txt};
  border-radius: 7px;
  font-size: 17px;
  font-weight: 800;
  min-width: 36px;
  min-height: 36px;
}}
.dial-label {{
  color: #f3f4f8;
  font-size: 11.5px;
  font-weight: 600;
}}
.radar-panel {{
  background-color: #171723;
  border: 1px solid rgba(255,255,255,0.07);
  border-radius: 10px;
}}
.radar-row {{
  background-color: transparent;
  border-bottom: 1px solid rgba(255,255,255,0.06);
  border-radius: 0;
  padding: 10px 14px;
}}
.radar-row:hover {{
  background-color: rgba(255,255,255,0.03);
}}
.radar-row-title {{
  color: #f3f4f8;
  font-size: 12.5px;
  font-weight: 600;
}}
.radar-row-sub {{
  color: #7c8197;
  font-size: 11px;
}}
.badge-free {{
  background-color: rgba(34,211,123,0.14);
  color: #22d37b;
  border-radius: 4px;
  font-family: monospace;
  font-size: 9.5px;
  font-weight: 700;
  padding: 2px 6px;
}}
.badge-deals {{
  background-color: {acc_soft};
  color: {acc_txt};
  border-radius: 4px;
  font-family: monospace;
  font-size: 9.5px;
  font-weight: 700;
  padding: 2px 6px;
}}
.badge-drm {{
  background-color: rgba(56,189,248,0.14);
  color: #38bdf8;
  border-radius: 4px;
  font-family: monospace;
  font-size: 9.5px;
  font-weight: 700;
  padding: 2px 6px;
}}
.badge-indie {{
  background-color: rgba(245,166,35,0.14);
  color: #f5a623;
  border-radius: 4px;
  font-family: monospace;
  font-size: 9.5px;
  font-weight: 700;
  padding: 2px 6px;
}}
"#,
        acc = acc,
        acc_soft = acc_soft,
        acc_bdr = acc_bdr,
        acc_txt = acc_txt
    )
}

struct LiveTabView {
    container: gtk::Box,
    webview: WebView,
}

struct Runtime {
    state: NativeState,
    dir: PathBuf,
    views: HashMap<String, LiveTabView>,
    stack: gtk::Stack,
    tabs_box: gtk::Box,
    omnibox: gtk::Entry,
    shield_btn: gtk::Button,
    game_btn: gtk::Button,
    dark_btn: gtk::Button,
    rail_ram_btn: gtk::Button,
    stat_strip_lbl: gtk::Label,
    stat_pss_lbl: gtk::Label,
    drawer_revealer: gtk::Revealer,
    drawer_title: gtk::Label,
    drawer_body: gtk::Box,
    open_drawer: Option<DrawerKind>,
    dial_grid: gtk::Grid,
    css_provider: gtk::CssProvider,
    window: gtk::Window,
    max_btn: gtk::Button,
    rail_buttons: HashMap<&'static str, gtk::Button>,
    cached_stats: Arc<Mutex<MemoryStats>>,
    is_fullscreen: bool,
}

pub fn run() {
    gtk::init().expect("Failed to initialize GTK3");

    if let Some(settings) = gtk::Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(true);
    }

    let dir = data_dir();
    let state = load_state(&dir);

    let css_provider = gtk::CssProvider::new();
    let _ = css_provider.load_from_data(build_css(&state.accent).as_bytes());
    if let Some(screen) = gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &css_provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Apex Browser");
    window.set_default_size(1400, 860);
    window.set_decorated(false);

    let root = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    root.style_context().add_class("apex-root");

    // ── LEFT RAIL (48px) ──
    let rail = gtk::Box::new(gtk::Orientation::Vertical, 3);
    rail.style_context().add_class("rail");
    rail.set_halign(gtk::Align::Center);

    let logo_btn = styled_btn("A", "rail-logo");
    logo_btn.set_tooltip_text(Some("Apex Speed Dial"));
    rail.pack_start(&logo_btn, false, false, 0);

    let ws_game = styled_btn("◈", "rail-btn");
    ws_game.style_context().add_class("active");
    ws_game.set_tooltip_text(Some("Workspace: Gaming"));
    let ws_media = styled_btn("▷", "rail-btn");
    ws_media.set_tooltip_text(Some("Workspace: Stream"));
    let ws_dev = styled_btn(">_", "rail-btn");
    ws_dev.set_tooltip_text(Some("Workspace: Dev"));
    rail.pack_start(&ws_game, false, false, 0);
    rail.pack_start(&ws_media, false, false, 0);
    rail.pack_start(&ws_dev, false, false, 0);
    rail.pack_start(&sep(), false, false, 2);

    let btn_reactor = styled_btn("◔", "rail-btn");
    btn_reactor.set_tooltip_text(Some("Reactor — Performance & PSS Memory"));
    let btn_ext = styled_btn("⊞", "rail-btn");
    btn_ext.set_tooltip_text(Some("Extensions & Userscripts"));
    let btn_purge = styled_btn("⌫", "rail-btn");
    btn_purge.set_tooltip_text(Some("Purge — Clean & Hibernate"));
    let btn_forge = styled_btn("◐", "rail-btn");
    btn_forge.set_tooltip_text(Some("Forge — Themes"));
    rail.pack_start(&btn_reactor, false, false, 0);
    rail.pack_start(&btn_ext, false, false, 0);
    rail.pack_start(&btn_purge, false, false, 0);
    rail.pack_start(&btn_forge, false, false, 0);
    rail.pack_start(&sep(), false, false, 2);

    let btn_discord = styled_btn("D", "rail-btn");
    btn_discord.set_tooltip_text(Some("Open Discord"));
    let btn_twitch = styled_btn("T", "rail-btn");
    btn_twitch.set_tooltip_text(Some("Open Twitch"));
    rail.pack_start(&btn_discord, false, false, 0);
    rail.pack_start(&btn_twitch, false, false, 0);

    let rail_spacer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    rail.pack_start(&rail_spacer, true, true, 0);

    let rail_ram_btn = styled_btn("26M", "rail-ram");
    rail_ram_btn.set_tooltip_text(Some("Measured Linux PSS — click for Reactor"));
    let btn_bm = styled_btn("☆", "rail-btn");
    btn_bm.set_tooltip_text(Some("Bookmarks"));
    rail.pack_start(&rail_ram_btn, false, false, 2);
    rail.pack_start(&btn_bm, false, false, 0);

    let mut rail_buttons = HashMap::new();
    rail_buttons.insert("reactor", btn_reactor.clone());
    rail_buttons.insert("ext", btn_ext.clone());
    rail_buttons.insert("purge", btn_purge.clone());
    rail_buttons.insert("forge", btn_forge.clone());
    rail_buttons.insert("bm", btn_bm.clone());

    // ── RIGHT COLUMN (Titlebar + Toolbar + Drawer/Content) ──
    let right_col = gtk::Box::new(gtk::Orientation::Vertical, 0);
    right_col.set_hexpand(true);
    right_col.set_vexpand(true);

    // Titlebar / Tab Strip (renamed away from GTK's built-in .titlebar class)
    let titlebar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    titlebar.style_context().add_class("apex-tabstrip");

    let tabs_scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_width(true)
        .propagate_natural_height(true)
        .min_content_height(34)
        .build();
    let tabs_box = gtk::Box::new(gtk::Orientation::Horizontal, 3);
    tabs_box.set_margin_start(6);
    tabs_scroll.add(&tabs_box);
    let add_tab_btn = styled_btn("+", "tab-add");
    add_tab_btn.set_tooltip_text(Some("New Tab (Ctrl+T)"));

    let drag_area = gtk::EventBox::new();
    drag_area.set_hexpand(true);
    drag_area.set_visible_window(false);

    let min_btn = styled_btn("—", "win-btn");
    let max_btn = styled_btn("□", "win-btn");
    let close_win_btn = styled_btn("×", "win-btn");
    close_win_btn.style_context().add_class("close");

    titlebar.pack_start(&tabs_scroll, false, false, 0);
    titlebar.pack_start(&add_tab_btn, false, false, 0);
    titlebar.pack_start(&drag_area, true, true, 0);
    titlebar.pack_start(&min_btn, false, false, 0);
    titlebar.pack_start(&max_btn, false, false, 0);
    titlebar.pack_start(&close_win_btn, false, false, 0);

    // Toolbar
    let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 5);
    toolbar.style_context().add_class("toolbar");

    let back_btn = styled_btn("‹", "nav-btn");
    let fwd_btn = styled_btn("›", "nav-btn");
    let reload_btn = styled_btn("↻", "nav-btn");
    let home_btn = styled_btn("⌂", "nav-btn");

    let omni_wrap = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    omni_wrap.style_context().add_class("omnibox-wrap");
    omni_wrap.set_hexpand(true);
    let omni_lead = gtk::Label::new(Some("A"));
    omni_lead.style_context().add_class("omnibox-lead");
    let omnibox = gtk::Entry::new();
    omnibox.style_context().add_class("omnibox-entry");
    omnibox.set_has_frame(false);
    omnibox.set_placeholder_text(Some("Search DuckDuckGo or enter URL (Ctrl+L)"));
    omnibox.set_hexpand(true);
    let shield_btn = styled_btn(&format!("🛡 {}", state.total_ads_blocked), "shield-chip");
    shield_btn.set_tooltip_text(Some("Toggle built-in Ad & Tracker Shield"));
    omni_wrap.pack_start(&omni_lead, false, false, 0);
    omni_wrap.pack_start(&omnibox, true, true, 0);
    omni_wrap.pack_start(&shield_btn, false, false, 0);

    let dark_btn = styled_btn("☾", "nav-btn");
    dark_btn.set_tooltip_text(Some("Force Dark Page"));
    let sleep_bg_btn = styled_btn("zz", "nav-btn");
    sleep_bg_btn.set_tooltip_text(Some("Hibernate all background tabs"));
    let game_btn = styled_btn(if state.game_mode { "⚡ GAME ON" } else { "⚡ GAME MODE" }, "game-pill");

    toolbar.pack_start(&back_btn, false, false, 0);
    toolbar.pack_start(&fwd_btn, false, false, 0);
    toolbar.pack_start(&reload_btn, false, false, 0);
    toolbar.pack_start(&home_btn, false, false, 0);
    toolbar.pack_start(&omni_wrap, true, true, 4);
    toolbar.pack_start(&dark_btn, false, false, 0);
    toolbar.pack_start(&sleep_bg_btn, false, false, 0);
    toolbar.pack_start(&game_btn, false, false, 2);

    // Main Area (Optional Left Drawer + Content Stack)
    let main_area = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    main_area.set_vexpand(true);
    main_area.set_hexpand(true);

    let drawer_revealer = gtk::Revealer::new();
    drawer_revealer.set_transition_type(gtk::RevealerTransitionType::SlideRight);
    drawer_revealer.set_transition_duration(if state.game_mode { 0 } else { 150 });
    drawer_revealer.set_reveal_child(false);

    let drawer_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    drawer_box.style_context().add_class("drawer");
    let drawer_head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    drawer_head.style_context().add_class("drawer-head");
    let drawer_title = gtk::Label::new(Some("REACTOR"));
    drawer_title.style_context().add_class("drawer-title");
    let drawer_close = styled_btn("×", "nav-btn");
    drawer_head.pack_start(&drawer_title, false, false, 0);
    drawer_head.pack_end(&drawer_close, false, false, 0);
    let drawer_scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .vexpand(true)
        .build();
    let drawer_body = gtk::Box::new(gtk::Orientation::Vertical, 10);
    drawer_body.set_margin_top(12);
    drawer_body.set_margin_bottom(16);
    drawer_body.set_margin_start(12);
    drawer_body.set_margin_end(12);
    drawer_scroll.add(&drawer_body);
    drawer_box.pack_start(&drawer_head, false, false, 0);
    drawer_box.pack_start(&drawer_scroll, true, true, 0);
    drawer_revealer.add(&drawer_box);

    // Start Page (1-to-1 Apex Visual Clone — ZERO WebView!)
    let stack = gtk::Stack::new();
    stack.set_hexpand(true);
    stack.set_vexpand(true);
    stack.set_transition_type(if state.game_mode {
        gtk::StackTransitionType::None
    } else {
        gtk::StackTransitionType::Crossfade
    });
    stack.set_transition_duration(110);

    let start_scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .build();
    let start_bg = gtk::Box::new(gtk::Orientation::Vertical, 0);
    start_bg.style_context().add_class("startpage");
    let start_inner = gtk::Box::new(gtk::Orientation::Vertical, 26);
    start_inner.set_halign(gtk::Align::Center);
    start_inner.set_valign(gtk::Align::Start);
    start_inner.set_margin_top(48);
    start_inner.set_margin_bottom(48);
    start_inner.set_margin_start(28);
    start_inner.set_margin_end(28);

    // Hero
    let hero = gtk::Box::new(gtk::Orientation::Vertical, 16);
    hero.set_halign(gtk::Align::Center);
    let brand_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    brand_row.set_halign(gtk::Align::Center);
    let mark = gtk::Label::new(Some("A"));
    mark.style_context().add_class("start-mark");
    let wordmark = gtk::Label::new(Some("APEX"));
    wordmark.style_context().add_class("start-wordmark");
    brand_row.pack_start(&mark, false, false, 0);
    brand_row.pack_start(&wordmark, false, false, 0);

    let search_wrap = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    search_wrap.style_context().add_class("start-search-wrap");
    let start_entry = gtk::Entry::new();
    start_entry.style_context().add_class("start-search-entry");
    start_entry.set_has_frame(false);
    start_entry.set_placeholder_text(Some("Search DuckDuckGo or type a website address"));
    start_entry.set_hexpand(true);
    let start_go = styled_btn("Go", "btn-primary");
    search_wrap.pack_start(&start_entry, true, true, 0);
    search_wrap.pack_start(&start_go, false, false, 0);

    let stat_strip = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    stat_strip.style_context().add_class("stat-strip");
    stat_strip.set_halign(gtk::Align::Center);
    let stat_pss_lbl = gtk::Label::new(Some("Apex PSS 26 MB"));
    stat_pss_lbl.style_context().add_class("stat-accent");
    let stat_strip_lbl = gtk::Label::new(Some("Est. Chromium 360 MB   ·   Saved ~334 MB   ·   Live 0   ·   Sleeping 0   ·   Blocked 0"));
    stat_strip_lbl.style_context().add_class("stat-text");
    stat_strip.pack_start(&stat_pss_lbl, false, false, 0);
    stat_strip.pack_start(&stat_strip_lbl, false, false, 0);

    hero.pack_start(&brand_row, false, false, 0);
    hero.pack_start(&search_wrap, false, false, 0);
    hero.pack_start(&stat_strip, false, false, 0);

    // Speed Dial (balanced 8×1 row with monogram squares!)
    let dial_section = gtk::Box::new(gtk::Orientation::Vertical, 10);
    let dial_head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let dial_title = gtk::Label::new(Some("SPEED DIAL"));
    dial_title.style_context().add_class("section-title");
    let dial_ext_btn = styled_btn("⊞ Extensions", "btn-ghost");
    let dial_bm_btn = styled_btn("+ Add / Manage", "btn-ghost");
    dial_head.pack_start(&dial_title, false, false, 0);
    dial_head.pack_end(&dial_bm_btn, false, false, 0);
    dial_head.pack_end(&dial_ext_btn, false, false, 0);

    let dial_grid = gtk::Grid::new();
    dial_grid.set_column_spacing(10);
    dial_grid.set_row_spacing(10);
    dial_grid.set_column_homogeneous(true);
    dial_section.pack_start(&dial_head, false, false, 0);
    dial_section.pack_start(&dial_grid, false, false, 0);

    // Bottom 2-Column Command Deck (Apex Radar · Deals + Launch Deck)
    let deck = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    deck.set_homogeneous(false);

    let deals_col = gtk::Box::new(gtk::Orientation::Vertical, 10);
    deals_col.set_hexpand(true);
    let deals_head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let deals_title = gtk::Label::new(Some("APEX RADAR · DEALS"));
    deals_title.style_context().add_class("section-title");
    let deals_badge = gtk::Label::new(Some("Live Links"));
    deals_badge.style_context().add_class("badge-deals");
    deals_head.pack_start(&deals_title, false, false, 0);
    deals_head.pack_end(&deals_badge, false, false, 0);
    let deals_panel = gtk::Box::new(gtk::Orientation::Vertical, 0);
    deals_panel.style_context().add_class("radar-panel");
    deals_col.pack_start(&deals_head, false, false, 0);
    deals_col.pack_start(&deals_panel, false, false, 0);

    let launch_col = gtk::Box::new(gtk::Orientation::Vertical, 10);
    launch_col.set_hexpand(true);
    let launch_head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let launch_title = gtk::Label::new(Some("LAUNCH DECK"));
    launch_title.style_context().add_class("section-title");
    let open_reactor_btn = styled_btn("Open Reactor", "btn-ghost");
    launch_head.pack_start(&launch_title, false, false, 0);
    launch_head.pack_end(&open_reactor_btn, false, false, 0);
    let launch_panel = gtk::Box::new(gtk::Orientation::Vertical, 0);
    launch_panel.style_context().add_class("radar-panel");
    launch_col.pack_start(&launch_head, false, false, 0);
    launch_col.pack_start(&launch_panel, false, false, 0);

    deck.pack_start(&deals_col, true, true, 0);
    deck.pack_start(&launch_col, true, true, 0);

    start_inner.pack_start(&hero, false, false, 0);
    start_inner.pack_start(&dial_section, false, false, 0);
    start_inner.pack_start(&deck, false, false, 0);
    start_bg.pack_start(&start_inner, false, false, 0);
    start_scroll.add(&start_bg);
    stack.add_named(&start_scroll, START_PAGE_NAME);

    main_area.pack_start(&drawer_revealer, false, false, 0);
    main_area.pack_start(&stack, true, true, 0);

    right_col.pack_start(&titlebar, false, false, 0);
    right_col.pack_start(&toolbar, false, false, 0);
    right_col.pack_start(&main_area, true, true, 0);

    root.pack_start(&rail, false, false, 0);
    root.pack_start(&right_col, true, true, 0);
    window.add(&root);

    // Background /proc PSS sampler so GTK main thread NEVER blocks on kernel smaps_rollup reads!
    let cached_stats = Arc::new(Mutex::new(read_memory_stats()));
    {
        let stats_bg = Arc::clone(&cached_stats);
        let _ = std::thread::Builder::new()
            .name("apex-pss".into())
            .spawn(move || loop {
                std::thread::sleep(Duration::from_secs(3));
                let next = read_memory_stats();
                if let Ok(mut guard) = stats_bg.lock() {
                    *guard = next;
                }
            });
    }

    let rt = Rc::new(RefCell::new(Runtime {
        state,
        dir,
        views: HashMap::new(),
        stack,
        tabs_box,
        omnibox: omnibox.clone(),
        shield_btn: shield_btn.clone(),
        game_btn: game_btn.clone(),
        dark_btn: dark_btn.clone(),
        rail_ram_btn: rail_ram_btn.clone(),
        stat_strip_lbl,
        stat_pss_lbl,
        drawer_revealer,
        drawer_title,
        drawer_body,
        open_drawer: None,
        dial_grid,
        css_provider,
        window: window.clone(),
        max_btn: max_btn.clone(),
        rail_buttons,
        cached_stats,
        is_fullscreen: false,
    }));

    // Populate Deals & Launch Deck
    let deals = [
        ("Epic Free Game Rotation", "Weekly claimable PC title", "FREE", "badge-free", "https://store.epicgames.com/en-US/free-games"),
        ("Steam Special Offers", "Daily deals & publisher sales", "DEALS", "badge-deals", "https://store.steampowered.com/specials"),
        ("GOG Preservation Deals", "DRM-free classics & discounts", "DRM-FREE", "badge-drm", "https://www.gog.com/en/games?discounted=true"),
        ("Itch.io Indie Bundles", "Community games & jams", "INDIE", "badge-indie", "https://itch.io/games/on-sale"),
    ];
    for (title, sub, badge, bcls, url) in deals {
        let row = make_radar_row(title, sub, badge, bcls);
        let rt_c = rt.clone();
        let u = url.to_string();
        row.connect_clicked(move |_| navigate_active(&rt_c, &u));
        deals_panel.pack_start(&row, false, false, 0);
    }

    let tools = [
        ("Steam Top Sellers & New Releases", "store.steampowered.com", "https://store.steampowered.com/explore/new/"),
        ("ProtonDB Linux Compatibility", "protondb.com", "https://www.protondb.com"),
        ("IsThereAnyDeal Price Tracker", "isthereanydeal.com", "https://isthereanydeal.com"),
        ("PCGamingWiki Tweaks & Fixes", "pcgamingwiki.com", "https://www.pcgamingwiki.com"),
    ];
    for (title, sub, url) in tools {
        let row = make_radar_row(title, sub, "↗", "muted");
        let rt_c = rt.clone();
        let u = url.to_string();
        row.connect_clicked(move |_| navigate_active(&rt_c, &u));
        launch_panel.pack_start(&row, false, false, 0);
    }

    // Wire window dragging & controls
    {
        let w = window.clone();
        drag_area.connect_button_press_event(move |_, ev| {
            if ev.button() == 1 {
                if ev.event_type() == gdk::EventType::DoubleButtonPress {
                    if w.is_maximized() { w.unmaximize(); } else { w.maximize(); }
                } else {
                    let (rx, ry) = ev.root();
                    w.begin_move_drag(1, rx as i32, ry as i32, ev.time());
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }
    {
        let w = window.clone();
        min_btn.connect_clicked(move |_| w.iconify());
    }
    {
        let rt_c = rt.clone();
        max_btn.connect_clicked(move |_| {
            let r = rt_c.borrow();
            if r.window.is_maximized() {
                r.window.unmaximize();
                r.max_btn.set_label("□");
            } else {
                r.window.maximize();
                r.max_btn.set_label("❐");
            }
        });
    }
    {
        let rt_c = rt.clone();
        close_win_btn.connect_clicked(move |_| {
            let r = rt_c.borrow();
            save_state(&r.dir, &r.state);
            gtk::main_quit();
        });
    }

    // Wire drawer toggles
    wire_drawer_btn(&btn_reactor, &rt, DrawerKind::Reactor);
    wire_drawer_btn(&rail_ram_btn, &rt, DrawerKind::Reactor);
    wire_drawer_btn(&open_reactor_btn, &rt, DrawerKind::Reactor);
    wire_drawer_btn(&btn_ext, &rt, DrawerKind::Extensions);
    wire_drawer_btn(&dial_ext_btn, &rt, DrawerKind::Extensions);
    wire_drawer_btn(&btn_purge, &rt, DrawerKind::Purge);
    wire_drawer_btn(&btn_forge, &rt, DrawerKind::Forge);
    wire_drawer_btn(&btn_bm, &rt, DrawerKind::Bookmarks);
    wire_drawer_btn(&dial_bm_btn, &rt, DrawerKind::Bookmarks);
    {
        let rt_c = rt.clone();
        drawer_close.connect_clicked(move |_| {
            rt_c.borrow_mut().open_drawer = None;
            refresh_drawer(&rt_c);
        });
    }

    // Quick launchers
    {
        let rt_c = rt.clone();
        btn_discord.connect_clicked(move |_| new_tab(&rt_c, "https://discord.com/app"));
    }
    {
        let rt_c = rt.clone();
        btn_twitch.connect_clicked(move |_| new_tab(&rt_c, "https://www.twitch.tv"));
    }

    // Navigation & actions
    {
        let rt_c = rt.clone();
        logo_btn.connect_clicked(move |_| navigate_active(&rt_c, "apex://start"));
    }
    {
        let rt_c = rt.clone();
        home_btn.connect_clicked(move |_| navigate_active(&rt_c, "apex://start"));
    }
    {
        let rt_c = rt.clone();
        add_tab_btn.connect_clicked(move |_| new_tab(&rt_c, "apex://start"));
    }
    {
        let rt_c = rt.clone();
        back_btn.connect_clicked(move |_| eval_active(&rt_c, "window.history.back()"));
    }
    {
        let rt_c = rt.clone();
        fwd_btn.connect_clicked(move |_| eval_active(&rt_c, "window.history.forward()"));
    }
    {
        let rt_c = rt.clone();
        reload_btn.connect_clicked(move |_| eval_active(&rt_c, "window.location.reload()"));
    }
    {
        let rt_c = rt.clone();
        sleep_bg_btn.connect_clicked(move |_| sleep_background(&rt_c));
    }
    {
        let rt_c = rt.clone();
        game_btn.connect_clicked(move |_| toggle_game_mode(&rt_c));
    }
    {
        let rt_c = rt.clone();
        shield_btn.connect_clicked(move |_| {
            {
                let mut r = rt_c.borrow_mut();
                r.state.adblock_enabled = !r.state.adblock_enabled;
                save_state(&r.dir, &r.state);
            }
            refresh_ui(&rt_c);
        });
    }
    {
        let rt_c = rt.clone();
        dark_btn.connect_clicked(move |_| {
            let (tab_id, next_dark) = {
                let mut r = rt_c.borrow_mut();
                let Some(aid) = r.state.active_tab_id.clone() else { return };
                let mut v = false;
                if let Some(t) = r.state.tabs.iter_mut().find(|t| t.id == aid) {
                    t.force_dark = !t.force_dark;
                    v = t.force_dark;
                }
                save_state(&r.dir, &r.state);
                (aid, v)
            };
            if let Some(lv) = rt_c.borrow().views.get(&tab_id) {
                let _ = lv.webview.evaluate_script(&format!(
                    "window.__apexSetForceDark && window.__apexSetForceDark({})", next_dark
                ));
            }
            refresh_ui(&rt_c);
        });
    }
    {
        let rt_c = rt.clone();
        omnibox.connect_activate(move |e| navigate_active(&rt_c, &e.text()));
    }
    {
        let rt_c = rt.clone();
        start_entry.connect_activate(move |e| {
            let txt = e.text().to_string();
            e.set_text("");
            navigate_active(&rt_c, &txt);
        });
    }
    {
        let rt_c = rt.clone();
        let se = start_entry.clone();
        start_go.connect_clicked(move |_| {
            let txt = se.text().to_string();
            se.set_text("");
            navigate_active(&rt_c, &txt);
        });
    }

    // Shortcuts
    {
        let rt_c = rt.clone();
        let omni_c = omnibox.clone();
        window.connect_key_press_event(move |win, ev| {
            let ctrl = ev.state().contains(ModifierType::CONTROL_MASK);
            let shift = ev.state().contains(ModifierType::SHIFT_MASK);
            let alt = ev.state().contains(ModifierType::MOD1_MASK);
            let key = ev.keyval().to_unicode().map(|c| c.to_ascii_lowercase());
            if ctrl && !shift && key == Some('t') { new_tab(&rt_c, "apex://start"); return gtk::glib::Propagation::Stop; }
            if ctrl && !shift && key == Some('w') {
                let aid = rt_c.borrow().state.active_tab_id.clone();
                if let Some(id) = aid { close_tab(&rt_c, &id); }
                return gtk::glib::Propagation::Stop;
            }
            if ctrl && !shift && key == Some('l') {
                omni_c.grab_focus(); omni_c.select_region(0, -1);
                return gtk::glib::Propagation::Stop;
            }
            if ctrl && !shift && key == Some('r') { eval_active(&rt_c, "window.location.reload()"); return gtk::glib::Propagation::Stop; }
            if ctrl && shift && key == Some('g') { toggle_game_mode(&rt_c); return gtk::glib::Propagation::Stop; }
            if ctrl && shift && key == Some('e') { toggle_drawer(&rt_c, DrawerKind::Extensions); return gtk::glib::Propagation::Stop; }
            if alt && ev.keyval() == gdk::keys::constants::Left { eval_active(&rt_c, "window.history.back()"); return gtk::glib::Propagation::Stop; }
            if alt && ev.keyval() == gdk::keys::constants::Right { eval_active(&rt_c, "window.history.forward()"); return gtk::glib::Propagation::Stop; }
            if ev.keyval() == gdk::keys::constants::F11 {
                let next = !rt_c.borrow().is_fullscreen;
                rt_c.borrow_mut().is_fullscreen = next;
                if next { win.fullscreen(); } else { win.unfullscreen(); }
                return gtk::glib::Propagation::Stop;
            }
            if ev.keyval() == gdk::keys::constants::Escape {
                if rt_c.borrow().is_fullscreen {
                    rt_c.borrow_mut().is_fullscreen = false;
                    win.unfullscreen();
                    return gtk::glib::Propagation::Stop;
                }
                if rt_c.borrow().open_drawer.is_some() {
                    rt_c.borrow_mut().open_drawer = None;
                    refresh_drawer(&rt_c);
                    return gtk::glib::Propagation::Stop;
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }

    {
        let rt_c = rt.clone();
        window.connect_delete_event(move |_, _| {
            let r = rt_c.borrow();
            save_state(&r.dir, &r.state);
            gtk::main_quit();
            gtk::glib::Propagation::Proceed
        });
    }

    // Pure /proc telemetry timer (3s, zero sysinfo!)
    {
        let rt_c = rt.clone();
        update_telemetry(&rt_c);
        gtk::glib::timeout_add_local(Duration::from_secs(3), move || {
            update_telemetry(&rt_c);
            gtk::glib::ControlFlow::Continue
        });
    }

    refresh_dial(&rt);
    refresh_ui(&rt);
    sync_visible_tab(&rt);
    window.show_all();
    gtk::main();
}

fn styled_btn(label: &str, class: &str) -> gtk::Button {
    let b = gtk::Button::with_label(label);
    b.style_context().add_class(class);
    b
}

fn sep() -> gtk::Box {
    let s = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    s.style_context().add_class("rail-sep");
    s
}

fn make_radar_row(title: &str, sub: &str, badge: &str, badge_class: &str) -> gtk::Button {
    let btn = gtk::Button::new();
    btn.style_context().add_class("radar-row");
    let h = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let v = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let t = gtk::Label::new(Some(title));
    t.style_context().add_class("radar-row-title");
    t.set_halign(gtk::Align::Start);
    let s = gtk::Label::new(Some(sub));
    s.style_context().add_class("radar-row-sub");
    s.set_halign(gtk::Align::Start);
    v.pack_start(&t, false, false, 0);
    v.pack_start(&s, false, false, 0);
    let b = gtk::Label::new(Some(badge));
    b.style_context().add_class(badge_class);
    b.set_valign(gtk::Align::Center);
    h.pack_start(&v, true, true, 0);
    h.pack_end(&b, false, false, 0);
    btn.add(&h);
    btn
}

fn wire_drawer_btn(btn: &gtk::Button, rt: &Rc<RefCell<Runtime>>, kind: DrawerKind) {
    let rt_c = rt.clone();
    btn.connect_clicked(move |_| toggle_drawer(&rt_c, kind));
}

fn toggle_drawer(rt: &Rc<RefCell<Runtime>>, kind: DrawerKind) {
    {
        let mut r = rt.borrow_mut();
        r.open_drawer = if r.open_drawer == Some(kind) { None } else { Some(kind) };
    }
    refresh_drawer(rt);
}

fn refresh_dial(rt: &Rc<RefCell<Runtime>>) {
    let (grid, bookmarks) = {
        let r = rt.borrow();
        (r.dial_grid.clone(), r.state.bookmarks.clone())
    };
    for c in grid.children() { grid.remove(&c); }
    for (idx, bm) in bookmarks.iter().take(8).enumerate() {
        let btn = gtk::Button::new();
        btn.style_context().add_class("dial-tile");
        let v = gtk::Box::new(gtk::Orientation::Vertical, 8);
        v.set_halign(gtk::Align::Center);
        v.set_valign(gtk::Align::Center);
        let mono_txt = bm.title.chars().next().unwrap_or('A').to_uppercase().to_string();
        let mono = gtk::Label::new(Some(&mono_txt));
        mono.style_context().add_class("dial-monogram");
        mono.set_halign(gtk::Align::Center);
        let lbl = gtk::Label::new(Some(&bm.title));
        lbl.style_context().add_class("dial-label");
        lbl.set_halign(gtk::Align::Center);
        v.pack_start(&mono, false, false, 0);
        v.pack_start(&lbl, false, false, 0);
        btn.add(&v);
        btn.set_tooltip_text(Some(&bm.url));
        let u = bm.url.clone();
        let rt_c = rt.clone();
        btn.connect_clicked(move |_| navigate_active(&rt_c, &u));
        grid.attach(&btn, idx as i32, 0, 1, 1);
    }
    grid.show_all();
}

fn refresh_drawer(rt: &Rc<RefCell<Runtime>>) {
    let (open, body, title_lbl, revealer, rail_btns) = {
        let r = rt.borrow();
        (
            r.open_drawer,
            r.drawer_body.clone(),
            r.drawer_title.clone(),
            r.drawer_revealer.clone(),
            r.rail_buttons.clone(),
        )
    };

    for (k, btn) in &rail_btns {
        let active = matches!(
            (*k, open),
            ("reactor", Some(DrawerKind::Reactor))
                | ("ext", Some(DrawerKind::Extensions))
                | ("purge", Some(DrawerKind::Purge))
                | ("forge", Some(DrawerKind::Forge))
                | ("bm", Some(DrawerKind::Bookmarks))
        );
        if active { btn.style_context().add_class("active"); } else { btn.style_context().remove_class("active"); }
    }

    let Some(kind) = open else {
        revealer.set_reveal_child(false);
        return;
    };

    for c in body.children() { body.remove(&c); }

    match kind {
        DrawerKind::Reactor => {
            title_lbl.set_text("REACTOR");
            let stats = rt
                .borrow()
                .cached_stats
                .lock()
                .map(|g| g.clone())
                .unwrap_or_default();
            let (tabs, live, sleeping) = {
                let r = rt.borrow();
                let live = r.state.tabs.iter().filter(|t| !t.sleeping && !is_internal_url(&t.url)).count();
                let sleeping = r.state.tabs.iter().filter(|t| t.sleeping && !is_internal_url(&t.url)).count();
                (r.state.tabs.clone(), live, sleeping)
            };
            let est_chrome = 360 + ((live + sleeping) as u64) * 165;

            let card = gtk::Box::new(gtk::Orientation::Vertical, 8);
            card.style_context().add_class("drawer-card");
            let top = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            let lbl = gtk::Label::new(Some("Apex vs Chromium"));
            lbl.style_context().add_class("drawer-card-title");
            let pc = gtk::Label::new(Some(&format!("{} proc", stats.process_count)));
            pc.style_context().add_class("muted");
            top.pack_start(&lbl, false, false, 0);
            top.pack_end(&pc, false, false, 0);

            let r1 = gtk::Box::new(gtk::Orientation::Horizontal, 4);
            let a_lbl = gtk::Label::new(Some("Apex (measured PSS)"));
            a_lbl.style_context().add_class("muted");
            let a_val = gtk::Label::new(Some(&format!("{} MB", stats.total_pss_mb)));
            a_val.style_context().add_class("mono-val");
            r1.pack_start(&a_lbl, false, false, 0);
            r1.pack_end(&a_val, false, false, 0);

            let bar = gtk::ProgressBar::new();
            bar.set_fraction((stats.total_pss_mb as f64 / est_chrome.max(360) as f64).min(1.0));

            let note = gtk::Label::new(Some(&format!("Est. Chromium: ~{} MB · Saved ~{} MB", est_chrome, est_chrome.saturating_sub(stats.total_pss_mb))));
            note.style_context().add_class("muted");
            note.set_halign(gtk::Align::Start);

            let sleep_all = styled_btn("Sleep Background Tabs Now", "btn-primary");
            let rt_s = rt.clone();
            sleep_all.connect_clicked(move |_| { sleep_background(&rt_s); refresh_drawer(&rt_s); });

            card.pack_start(&top, false, false, 0);
            card.pack_start(&r1, false, false, 0);
            card.pack_start(&bar, false, false, 0);
            card.pack_start(&note, false, false, 2);
            card.pack_start(&sleep_all, false, false, 4);
            body.pack_start(&card, false, false, 0);

            let ht = gtk::Box::new(gtk::Orientation::Vertical, 6);
            ht.style_context().add_class("drawer-card");
            let ht_lbl = gtk::Label::new(Some("Open Tabs"));
            ht_lbl.style_context().add_class("drawer-card-title");
            ht_lbl.set_halign(gtk::Align::Start);
            ht.pack_start(&ht_lbl, false, false, 0);
            for t in tabs.into_iter().filter(|t| !is_internal_url(&t.url)) {
                let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
                let name = gtk::Label::new(Some(&t.title));
                name.set_ellipsize(gtk::pango::EllipsizeMode::End);
                name.set_halign(gtk::Align::Start);
                let st = styled_btn(if t.sleeping { "Wake" } else { "Sleep" }, "btn-soft");
                let tid = t.id.clone();
                let rt_t = rt.clone();
                st.connect_clicked(move |_| {
                    if t.sleeping {
                        rt_t.borrow_mut().state.active_tab_id = Some(tid.clone());
                        if let Some(x) = rt_t.borrow_mut().state.tabs.iter_mut().find(|x| x.id == tid) { x.sleeping = false; }
                        sync_visible_tab(&rt_t);
                    } else {
                        let rem = {
                            let mut r = rt_t.borrow_mut();
                            if let Some(x) = r.state.tabs.iter_mut().find(|x| x.id == tid) { x.sleeping = true; }
                            r.views.remove(&tid)
                        };
                        if let Some(lv) = rem { rt_t.borrow().stack.remove(&lv.container); }
                    }
                    refresh_ui(&rt_t);
                    refresh_drawer(&rt_t);
                });
                row.pack_start(&name, true, true, 0);
                row.pack_end(&st, false, false, 0);
                ht.pack_start(&row, false, false, 0);
            }
            body.pack_start(&ht, false, false, 0);
        }
        DrawerKind::Extensions => {
            title_lbl.set_text("EXTENSIONS");
            let exts = rt.borrow().state.extensions.clone();
            for ext in exts {
                let card = gtk::Box::new(gtk::Orientation::Vertical, 4);
                card.style_context().add_class("drawer-card");
                let top = gtk::Box::new(gtk::Orientation::Horizontal, 6);
                let nm = gtk::Label::new(Some(&ext.name));
                nm.style_context().add_class("drawer-card-title");
                nm.set_halign(gtk::Align::Start);
                let sw = gtk::Switch::new();
                sw.set_active(ext.enabled);
                let eid = ext.id.clone();
                let rt_t = rt.clone();
                sw.connect_active_notify(move |s| {
                    let mut r = rt_t.borrow_mut();
                    if let Some(x) = r.state.extensions.iter_mut().find(|x| x.id == eid) {
                        x.enabled = s.is_active();
                    }
                    save_state(&r.dir, &r.state);
                });
                top.pack_start(&nm, true, true, 0);
                top.pack_end(&sw, false, false, 0);
                let desc = gtk::Label::new(Some(&ext.description));
                desc.style_context().add_class("muted");
                desc.set_line_wrap(true);
                desc.set_halign(gtk::Align::Start);
                card.pack_start(&top, false, false, 0);
                card.pack_start(&desc, false, false, 0);
                body.pack_start(&card, false, false, 0);
            }
        }
        DrawerKind::Purge => {
            title_lbl.set_text("PURGE");
            let card = gtk::Box::new(gtk::Orientation::Vertical, 10);
            card.style_context().add_class("drawer-card");
            let b1 = styled_btn("Hibernate All Background Tabs", "btn-primary");
            let rt_1 = rt.clone();
            b1.connect_clicked(move |_| { sleep_background(&rt_1); refresh_drawer(&rt_1); });
            let b2 = styled_btn("Reset Ad-Block Counter", "btn-soft");
            let rt_2 = rt.clone();
            b2.connect_clicked(move |_| {
                {
                    let mut r = rt_2.borrow_mut();
                    r.state.total_ads_blocked = 0;
                    save_state(&r.dir, &r.state);
                }
                refresh_ui(&rt_2);
            });
            card.pack_start(&b1, false, false, 0);
            card.pack_start(&b2, false, false, 0);
            body.pack_start(&card, false, false, 0);
        }
        DrawerKind::Forge => {
            title_lbl.set_text("FORGE");
            let card = gtk::Box::new(gtk::Orientation::Vertical, 8);
            card.style_context().add_class("drawer-card");
            let lbl = gtk::Label::new(Some("Theme Accent Packs"));
            lbl.style_context().add_class("drawer-card-title");
            lbl.set_halign(gtk::Align::Start);
            card.pack_start(&lbl, false, false, 0);
            let cur = rt.borrow().state.accent.clone();
            for (id, name) in [
                ("lime", "Phosphor Lime"),
                ("crimson", "Apex Crimson"),
                ("cyan", "Cryo Cyan"),
                ("amber", "Foundry Amber"),
                ("violet", "Zero Point Violet"),
                ("ice", "Monochrome Stealth"),
            ] {
                let b = styled_btn(name, "theme-chip");
                if cur == id { b.style_context().add_class("active"); }
                let rt_t = rt.clone();
                let acc_id = id.to_string();
                b.connect_clicked(move |_| {
                    {
                        let mut r = rt_t.borrow_mut();
                        r.state.accent = acc_id.clone();
                        let _ = r.css_provider.load_from_data(build_css(&acc_id).as_bytes());
                        save_state(&r.dir, &r.state);
                    }
                    refresh_drawer(&rt_t);
                });
                card.pack_start(&b, false, false, 0);
            }
            body.pack_start(&card, false, false, 0);
        }
        DrawerKind::Bookmarks => {
            title_lbl.set_text("BOOKMARKS");
            let add_card = gtk::Box::new(gtk::Orientation::Vertical, 6);
            add_card.style_context().add_class("drawer-card");
            let t_in = gtk::Entry::new();
            t_in.style_context().add_class("omnibox-entry");
            t_in.set_placeholder_text(Some("Site title"));
            let u_in = gtk::Entry::new();
            u_in.style_context().add_class("omnibox-entry");
            u_in.set_placeholder_text(Some("https://..."));
            let add_b = styled_btn("Add to Speed Dial", "btn-primary");
            let rt_a = rt.clone();
            let t_in_c = t_in.clone();
            let u_in_c = u_in.clone();
            add_b.connect_clicked(move |_| {
                let t = t_in_c.text().trim().to_string();
                let u = u_in_c.text().trim().to_string();
                if t.is_empty() || u.is_empty() { return; }
                let url = if u.starts_with("http") { u } else { format!("https://{}", u) };
                {
                    let mut r = rt_a.borrow_mut();
                    r.state.bookmarks.push(Bookmark { title: t, url });
                    save_state(&r.dir, &r.state);
                }
                refresh_dial(&rt_a);
                refresh_drawer(&rt_a);
            });
            add_card.pack_start(&t_in, false, false, 0);
            add_card.pack_start(&u_in, false, false, 0);
            add_card.pack_start(&add_b, false, false, 0);
            body.pack_start(&add_card, false, false, 0);

            let list = rt.borrow().state.bookmarks.clone();
            for (i, bm) in list.into_iter().enumerate() {
                let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
                row.style_context().add_class("drawer-card");
                let open_b = styled_btn(&bm.title, "btn-ghost");
                open_b.set_halign(gtk::Align::Start);
                let rt_o = rt.clone();
                let url = bm.url.clone();
                open_b.connect_clicked(move |_| navigate_active(&rt_o, &url));
                let del_b = styled_btn("×", "tab-close");
                let rt_d = rt.clone();
                del_b.connect_clicked(move |_| {
                    {
                        let mut r = rt_d.borrow_mut();
                        if i < r.state.bookmarks.len() { r.state.bookmarks.remove(i); }
                        save_state(&r.dir, &r.state);
                    }
                    refresh_dial(&rt_d);
                    refresh_drawer(&rt_d);
                });
                row.pack_start(&open_b, true, true, 0);
                row.pack_end(&del_b, false, false, 0);
                body.pack_start(&row, false, false, 0);
            }
        }
    }

    revealer.show_all();
    revealer.set_reveal_child(true);
}

fn new_tab(rt: &Rc<RefCell<Runtime>>, raw_url: &str) {
    {
        let mut r = rt.borrow_mut();
        let resolved = normalize_input_to_url(raw_url, &r.state.search_template);
        let tab = Tab::new(resolved, false);
        let id = tab.id.clone();
        r.state.tabs.push(tab);
        r.state.active_tab_id = Some(id);
        save_state(&r.dir, &r.state);
    }
    refresh_ui(rt);
    sync_visible_tab(rt);
}

fn close_tab(rt: &Rc<RefCell<Runtime>>, tab_id: &str) {
    let removed_view = {
        let mut r = rt.borrow_mut();
        let view = r.views.remove(tab_id);
        r.state.tabs.retain(|t| t.id != tab_id);
        if r.state.tabs.is_empty() {
            let home = Tab::new("apex://start".into(), false);
            r.state.active_tab_id = Some(home.id.clone());
            r.state.tabs.push(home);
        } else if r.state.active_tab_id.as_deref() == Some(tab_id) {
            r.state.active_tab_id = r.state.tabs.last().map(|t| t.id.clone());
        }
        save_state(&r.dir, &r.state);
        view
    };
    if let Some(lv) = removed_view {
        rt.borrow().stack.remove(&lv.container);
    }
    refresh_ui(rt);
    sync_visible_tab(rt);
}

fn navigate_active(rt: &Rc<RefCell<Runtime>>, input: &str) {
    let (tab_id, resolved, was_internal) = {
        let mut r = rt.borrow_mut();
        let Some(aid) = r.state.active_tab_id.clone() else { return };
        let resolved = normalize_input_to_url(input, &r.state.search_template);
        let mut was_int = true;
        if let Some(tab) = r.state.tabs.iter_mut().find(|t| t.id == aid) {
            was_int = is_internal_url(&tab.url);
            tab.url = resolved.clone();
            tab.sleeping = false;
            tab.last_active_at = now_secs();
            tab.title = if is_internal_url(&resolved) {
                "Speed Dial".into()
            } else {
                extract_host(&resolved).unwrap_or_else(|| "Tab".into())
            };
        }
        save_state(&r.dir, &r.state);
        (aid, resolved, was_int)
    };
    if is_internal_url(&resolved) {
        let removed = rt.borrow_mut().views.remove(&tab_id);
        if let Some(lv) = removed {
            rt.borrow().stack.remove(&lv.container);
        }
    } else if !was_internal {
        if let Some(lv) = rt.borrow().views.get(&tab_id) {
            let _ = lv.webview.load_url(&resolved);
        }
    }
    refresh_ui(rt);
    sync_visible_tab(rt);
}

fn eval_active(rt: &Rc<RefCell<Runtime>>, js: &str) {
    let r = rt.borrow();
    if let Some(aid) = &r.state.active_tab_id {
        if let Some(lv) = r.views.get(aid) {
            let _ = lv.webview.evaluate_script(js);
        }
    }
}

fn sleep_background(rt: &Rc<RefCell<Runtime>>) {
    let targets: Vec<String> = {
        let mut r = rt.borrow_mut();
        let aid = r.state.active_tab_id.clone();
        let mut ids = Vec::new();
        for tab in &mut r.state.tabs {
            if Some(tab.id.as_str()) != aid.as_deref() && !is_internal_url(&tab.url) && !tab.sleeping {
                tab.sleeping = true;
                ids.push(tab.id.clone());
            }
        }
        save_state(&r.dir, &r.state);
        ids
    };
    for id in targets {
        let removed = rt.borrow_mut().views.remove(&id);
        if let Some(lv) = removed {
            rt.borrow().stack.remove(&lv.container);
        }
    }
    refresh_ui(rt);
}

fn toggle_game_mode(rt: &Rc<RefCell<Runtime>>) {
    let enabled = {
        let mut r = rt.borrow_mut();
        r.state.game_mode = !r.state.game_mode;
        let gm = r.state.game_mode;
        r.stack.set_transition_type(if gm {
            gtk::StackTransitionType::None
        } else {
            gtk::StackTransitionType::Crossfade
        });
        r.drawer_revealer.set_transition_duration(if gm { 0 } else { 150 });
        save_state(&r.dir, &r.state);
        gm
    };
    if enabled { sleep_background(rt); }
    refresh_ui(rt);
}

fn sync_visible_tab(rt: &Rc<RefCell<Runtime>>) {
    let (active_opt, adblock, exts, has_view) = {
        let r = rt.borrow();
        let active = r.state.active_tab_id.as_ref().and_then(|aid| r.state.tabs.iter().find(|t| &t.id == aid)).cloned();
        let exists = active.as_ref().map(|t| r.views.contains_key(&t.id)).unwrap_or(false);
        (active, r.state.adblock_enabled, r.state.extensions.clone(), exists)
    };
    let Some(tab) = active_opt else {
        rt.borrow().stack.set_visible_child_name(START_PAGE_NAME);
        return;
    };
    if is_internal_url(&tab.url) {
        rt.borrow().stack.set_visible_child_name(START_PAGE_NAME);
        return;
    }
    if !has_view {
        let container = gtk::Box::new(gtk::Orientation::Vertical, 0);
        container.set_hexpand(true);
        container.set_vexpand(true);
        let init_js = format!("{}\n{}", build_init_script(adblock, tab.force_dark, tab.muted), build_bundle_js(&exts));
        let rt_nav = rt.clone();
        let rt_load = rt.clone();
        let rt_title = rt.clone();
        let tid_load = tab.id.clone();
        let tid_title = tab.id.clone();
        let builder = WebViewBuilder::new()
            .with_url(&tab.url)
            .with_initialization_script(&init_js)
            .with_navigation_handler(move |uri| {
                let en = rt_nav.borrow().state.adblock_enabled;
                if should_block_url(&uri, en) {
                    rt_nav.borrow_mut().state.total_ads_blocked += 1;
                    return false;
                }
                true
            })
            .with_on_page_load_handler(move |event, uri| {
                if matches!(event, PageLoadEvent::Started | PageLoadEvent::Finished) {
                    let changed = {
                        let mut r = rt_load.borrow_mut();
                        if let Some(t) = r.state.tabs.iter_mut().find(|x| x.id == tid_load) {
                            if t.url != uri {
                                t.url = uri.clone();
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    };
                    if changed { refresh_ui(&rt_load); }
                }
            })
            .with_document_title_changed_handler(move |title| {
                let changed = {
                    let mut r = rt_title.borrow_mut();
                    if let Some(t) = r.state.tabs.iter_mut().find(|x| x.id == tid_title) {
                        if !title.trim().is_empty() && t.title != title {
                            t.title = title;
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                };
                if changed { refresh_ui(&rt_title); }
            });
        match builder.build_gtk(&container) {
            Ok(webview) => {
                rt.borrow().stack.add_named(&container, &tab.id);
                container.show_all();
                rt.borrow_mut().views.insert(tab.id.clone(), LiveTabView { container, webview });
            }
            Err(err) => {
                eprintln!("[apex-native] WebView error: {}", err);
                rt.borrow().stack.set_visible_child_name(START_PAGE_NAME);
                return;
            }
        }
    }
    rt.borrow().stack.set_visible_child_name(&tab.id);
}

fn refresh_ui(rt: &Rc<RefCell<Runtime>>) {
    let (tabs, active_id, active_url, adblock, ads, game_mode, active_dark) = {
        let r = rt.borrow();
        let active = r.state.active_tab_id.as_ref().and_then(|aid| r.state.tabs.iter().find(|t| &t.id == aid));
        (
            r.state.tabs.clone(),
            r.state.active_tab_id.clone(),
            active.map(|t| t.url.clone()).unwrap_or_default(),
            r.state.adblock_enabled,
            r.state.total_ads_blocked,
            r.state.game_mode,
            active.map(|t| t.force_dark).unwrap_or(false),
        )
    };
    let (tabs_box, omnibox, shield_btn, game_btn, dark_btn) = {
        let r = rt.borrow();
        (r.tabs_box.clone(), r.omnibox.clone(), r.shield_btn.clone(), r.game_btn.clone(), r.dark_btn.clone())
    };
    for c in tabs_box.children() { tabs_box.remove(&c); }
    for tab in tabs {
        let pill = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        pill.style_context().add_class("tab-pill");
        if Some(tab.id.as_str()) == active_id.as_deref() { pill.style_context().add_class("active"); }
        if tab.sleeping { pill.style_context().add_class("sleeping"); }
        let short = if tab.title.chars().count() > 20 {
            format!("{}…", tab.title.chars().take(19).collect::<String>())
        } else { tab.title.clone() };
        let btn = styled_btn(&short, "tab-label-btn");
        let tid = tab.id.clone();
        let rt_a = rt.clone();
        btn.connect_clicked(move |_| {
            {
                let mut r = rt_a.borrow_mut();
                r.state.active_tab_id = Some(tid.clone());
                if let Some(t) = r.state.tabs.iter_mut().find(|x| x.id == tid) {
                    t.sleeping = false;
                    t.last_active_at = now_secs();
                }
            }
            refresh_ui(&rt_a);
            sync_visible_tab(&rt_a);
        });
        pill.pack_start(&btn, false, false, 0);
        if tab.sleeping {
            let z = gtk::Label::new(Some("ZZZ"));
            z.style_context().add_class("tab-badge");
            pill.pack_start(&z, false, false, 0);
        }
        let close = styled_btn("×", "tab-close");
        let tid_c = tab.id.clone();
        let rt_c = rt.clone();
        close.connect_clicked(move |_| close_tab(&rt_c, &tid_c));
        pill.pack_start(&close, false, false, 0);
        tabs_box.pack_start(&pill, false, false, 0);
    }
    tabs_box.show_all();

    if !omnibox.has_focus() {
        omnibox.set_text(if is_internal_url(&active_url) { "" } else { &active_url });
    }
    shield_btn.set_label(&format!("🛡 {}", ads));
    if adblock { shield_btn.style_context().remove_class("off"); } else { shield_btn.style_context().add_class("off"); }
    game_btn.set_label(if game_mode { "⚡ GAME ON" } else { "⚡ GAME MODE" });
    if game_mode { game_btn.style_context().add_class("on"); } else { game_btn.style_context().remove_class("on"); }
    if active_dark { dark_btn.style_context().add_class("on"); } else { dark_btn.style_context().remove_class("on"); }
}

fn update_telemetry(rt: &Rc<RefCell<Runtime>>) {
    let (stats, live, sleeping, ads, ext_on) = {
        let r = rt.borrow();
        let stats = r
            .cached_stats
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();
        let live = r.state.tabs.iter().filter(|t| !t.sleeping && !is_internal_url(&t.url)).count();
        let sleeping = r.state.tabs.iter().filter(|t| t.sleeping && !is_internal_url(&t.url)).count();
        let ext_on = r.state.extensions.iter().filter(|e| e.enabled).count();
        (stats, live, sleeping, r.state.total_ads_blocked, ext_on)
    };
    let est_chrome = 360 + ((live + sleeping) as u64) * 165;
    let saved = est_chrome.saturating_sub(stats.total_pss_mb);
    let r = rt.borrow();
    r.rail_ram_btn.set_label(&format!("{}M", stats.total_pss_mb));
    r.stat_pss_lbl.set_text(&format!("Apex PSS {} MB", stats.total_pss_mb));
    r.stat_strip_lbl.set_text(&format!(
        "Est. Chromium {} MB   ·   Saved ~{} MB   ·   Live {}   ·   Sleeping {}   ·   Extensions {}   ·   Blocked {}",
        est_chrome, saved, live, sleeping, ext_on, ads
    ));
}
