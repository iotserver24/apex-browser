use crate::adblock::{build_init_script, should_block_url};
use crate::core::{
    data_dir, extract_host, is_internal_url, load_state, normalize_input_to_url, now_secs,
    save_state, NativeState, Tab,
};
use crate::extensions::build_bundle_js;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Window, WindowBuilder};
use wry::dpi::{LogicalPosition, LogicalSize as WrySize};
use wry::{PageLoadEvent, Rect, WebView, WebViewBuilder};

const CHROME_HEIGHT: f64 = 74.0;

#[derive(Debug)]
enum UserEvent {
    Ipc(String),
    BlockedAd,
    PageUrl { tab_id: String, url: String },
    PageTitle { tab_id: String, title: String },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum IpcMsg {
    Ready,
    NewTab { url: Option<String> },
    ActivateTab { tab_id: String },
    CloseTab { tab_id: String },
    Navigate { input: String },
    Back,
    Forward,
    Reload,
    Home,
    SleepBg,
    ToggleGame,
    ToggleShield,
    ToggleDark,
    ToggleExt { ext_id: String },
    Overlay { open: bool },
}

struct WinRuntime {
    state: NativeState,
    dir: PathBuf,
    views: HashMap<String, WebView>,
    shell: WebView,
    window: Window,
    proxy: tao::event_loop::EventLoopProxy<UserEvent>,
    overlay_open: bool,
}

impl WinRuntime {
    fn logical_size(&self) -> (f64, f64) {
        let s = self.window.scale_factor().max(0.5);
        let p = self.window.inner_size();
        ((p.width as f64 / s).max(320.0), (p.height as f64 / s).max(200.0))
    }

    fn content_rect(&self) -> Rect {
        let (w, h) = self.logical_size();
        Rect {
            position: LogicalPosition::new(0.0, CHROME_HEIGHT).into(),
            size: WrySize::new(w, (h - CHROME_HEIGHT).max(1.0)).into(),
        }
    }

    fn shell_rect(&self, full: bool) -> Rect {
        let (w, h) = self.logical_size();
        Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: WrySize::new(w, if full { h } else { CHROME_HEIGHT }).into(),
        }
    }

    fn push_state(&self) {
        if let Ok(json) = serde_json::to_string(&self.state) {
            let _ = self
                .shell
                .evaluate_script(&format!("window.__apexRender && window.__apexRender({});", json));
        }
    }

    fn active_tab(&self) -> Option<&Tab> {
        let aid = self.state.active_tab_id.as_deref()?;
        self.state.tabs.iter().find(|t| t.id == aid)
    }

    fn sync_layout(&mut self) {
        let active_ext = self
            .active_tab()
            .filter(|t| !is_internal_url(&t.url) && !t.sleeping)
            .map(|t| (t.id.clone(), t.url.clone(), t.force_dark, t.muted));

        let show_full_shell = active_ext.is_none() || self.overlay_open;
        let _ = self.shell.set_bounds(self.shell_rect(show_full_shell));

        if let Some((tab_id, url, force_dark, muted)) = active_ext {
            if !self.overlay_open && !self.views.contains_key(&tab_id) {
                let init_js = format!(
                    "{}\n{}",
                    build_init_script(self.state.adblock_enabled, force_dark, muted),
                    build_bundle_js(&self.state.extensions)
                );
                let adblock_on = self.state.adblock_enabled;
                let proxy_nav = self.proxy.clone();
                let proxy_load = self.proxy.clone();
                let proxy_title = self.proxy.clone();
                let tid_load = tab_id.clone();
                let tid_title = tab_id.clone();

                let built = WebViewBuilder::new()
                    .with_url(&url)
                    .with_initialization_script(&init_js)
                    .with_bounds(self.content_rect())
                    .with_navigation_handler(move |uri| {
                        if should_block_url(&uri, adblock_on) {
                            let _ = proxy_nav.send_event(UserEvent::BlockedAd);
                            return false;
                        }
                        true
                    })
                    .with_on_page_load_handler(move |event, uri| {
                        if matches!(event, PageLoadEvent::Started | PageLoadEvent::Finished) {
                            let _ = proxy_load.send_event(UserEvent::PageUrl {
                                tab_id: tid_load.clone(),
                                url: uri,
                            });
                        }
                    })
                    .with_document_title_changed_handler(move |title| {
                        if !title.trim().is_empty() {
                            let _ = proxy_title.send_event(UserEvent::PageTitle {
                                tab_id: tid_title.clone(),
                                title,
                            });
                        }
                    })
                    .build_as_child(&self.window);

                if let Ok(wv) = built {
                    self.views.insert(tab_id.clone(), wv);
                }
            }

            let rect = self.content_rect();
            for (id, wv) in &self.views {
                if !self.overlay_open && id == &tab_id {
                    let _ = wv.set_bounds(rect);
                    let _ = wv.set_visible(true);
                } else {
                    let _ = wv.set_visible(false);
                }
            }
        } else {
            for wv in self.views.values() {
                let _ = wv.set_visible(false);
            }
        }
    }

    fn handle_ipc(&mut self, raw: &str) {
        let Ok(msg) = serde_json::from_str::<IpcMsg>(raw) else {
            return;
        };
        match msg {
            IpcMsg::Ready => {}
            IpcMsg::NewTab { url } => {
                let resolved = normalize_input_to_url(
                    url.as_deref().unwrap_or("apex://start"),
                    &self.state.search_template,
                );
                let tab = Tab::new(resolved, false);
                let id = tab.id.clone();
                self.state.tabs.push(tab);
                self.state.active_tab_id = Some(id);
                self.overlay_open = false;
                save_state(&self.dir, &self.state);
            }
            IpcMsg::ActivateTab { tab_id } => {
                if let Some(t) = self.state.tabs.iter_mut().find(|x| x.id == tab_id) {
                    t.sleeping = false;
                    t.last_active_at = now_secs();
                    self.state.active_tab_id = Some(tab_id);
                    self.overlay_open = false;
                    save_state(&self.dir, &self.state);
                }
            }
            IpcMsg::CloseTab { tab_id } => {
                self.views.remove(&tab_id);
                self.state.tabs.retain(|t| t.id != tab_id);
                if self.state.tabs.is_empty() {
                    let home = Tab::new("apex://start".into(), false);
                    self.state.active_tab_id = Some(home.id.clone());
                    self.state.tabs.push(home);
                } else if self.state.active_tab_id.as_deref() == Some(tab_id.as_str()) {
                    self.state.active_tab_id = self.state.tabs.last().map(|t| t.id.clone());
                }
                save_state(&self.dir, &self.state);
            }
            IpcMsg::Navigate { input } => {
                self.overlay_open = false;
                if let Some(aid) = self.state.active_tab_id.clone() {
                    let resolved = normalize_input_to_url(&input, &self.state.search_template);
                    let mut was_int = true;
                    if let Some(t) = self.state.tabs.iter_mut().find(|x| x.id == aid) {
                        was_int = is_internal_url(&t.url);
                        t.url = resolved.clone();
                        t.sleeping = false;
                        t.last_active_at = now_secs();
                        t.title = if is_internal_url(&resolved) {
                            "Speed Dial".into()
                        } else {
                            extract_host(&resolved).unwrap_or_else(|| "Tab".into())
                        };
                    }
                    if is_internal_url(&resolved) {
                        self.views.remove(&aid);
                    } else if !was_int {
                        if let Some(wv) = self.views.get(&aid) {
                            let _ = wv.load_url(&resolved);
                        }
                    }
                    save_state(&self.dir, &self.state);
                }
            }
            IpcMsg::Back => {
                if let Some(aid) = &self.state.active_tab_id {
                    if let Some(wv) = self.views.get(aid) {
                        let _ = wv.evaluate_script("window.history.back()");
                    }
                }
            }
            IpcMsg::Forward => {
                if let Some(aid) = &self.state.active_tab_id {
                    if let Some(wv) = self.views.get(aid) {
                        let _ = wv.evaluate_script("window.history.forward()");
                    }
                }
            }
            IpcMsg::Reload => {
                if let Some(aid) = &self.state.active_tab_id {
                    if let Some(wv) = self.views.get(aid) {
                        let _ = wv.evaluate_script("window.location.reload()");
                    }
                }
            }
            IpcMsg::Home => {
                self.handle_ipc(r#"{"cmd":"navigate","input":"apex://start"}"#);
                return;
            }
            IpcMsg::SleepBg => {
                let aid = self.state.active_tab_id.clone();
                let mut slept = Vec::new();
                for t in &mut self.state.tabs {
                    if Some(t.id.as_str()) != aid.as_deref() && !is_internal_url(&t.url) && !t.sleeping {
                        t.sleeping = true;
                        slept.push(t.id.clone());
                    }
                }
                for id in slept {
                    self.views.remove(&id);
                }
                save_state(&self.dir, &self.state);
            }
            IpcMsg::ToggleGame => {
                self.state.game_mode = !self.state.game_mode;
                if self.state.game_mode {
                    let aid = self.state.active_tab_id.clone();
                    let mut slept = Vec::new();
                    for t in &mut self.state.tabs {
                        if Some(t.id.as_str()) != aid.as_deref() && !is_internal_url(&t.url) && !t.sleeping {
                            t.sleeping = true;
                            slept.push(t.id.clone());
                        }
                    }
                    for id in slept {
                        self.views.remove(&id);
                    }
                }
                save_state(&self.dir, &self.state);
            }
            IpcMsg::ToggleShield => {
                self.state.adblock_enabled = !self.state.adblock_enabled;
                save_state(&self.dir, &self.state);
            }
            IpcMsg::ToggleDark => {
                if let Some(aid) = self.state.active_tab_id.clone() {
                    let mut next = false;
                    if let Some(t) = self.state.tabs.iter_mut().find(|x| x.id == aid) {
                        t.force_dark = !t.force_dark;
                        next = t.force_dark;
                    }
                    if let Some(wv) = self.views.get(&aid) {
                        let _ = wv.evaluate_script(&format!(
                            "window.__apexSetForceDark && window.__apexSetForceDark({})",
                            next
                        ));
                    }
                    save_state(&self.dir, &self.state);
                }
            }
            IpcMsg::ToggleExt { ext_id } => {
                if let Some(e) = self.state.extensions.iter_mut().find(|x| x.id == ext_id) {
                    e.enabled = !e.enabled;
                }
                save_state(&self.dir, &self.state);
            }
            IpcMsg::Overlay { open } => {
                self.overlay_open = open;
            }
        }
        self.sync_layout();
        self.push_state();
    }
}

pub fn run() {
    let dir = data_dir();
    let state = load_state(&dir);
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("Apex Native — Pure Rust Browser")
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .build(&event_loop)
        .expect("Failed to create window");

    let init_w = 1280.0;
    let init_h = 820.0;
    let ipc_proxy = proxy.clone();
    let shell = WebViewBuilder::new()
        .with_html(SHELL_HTML)
        .with_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: WrySize::new(init_w, init_h).into(),
        })
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.body().to_string()));
        })
        .build_as_child(&window)
        .expect("Failed to create WebView2 shell");

    let mut rt = WinRuntime {
        state,
        dir,
        views: HashMap::new(),
        shell,
        window,
        proxy,
        overlay_open: false,
    };
    rt.sync_layout();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    rt.sync_layout();
                }
                WindowEvent::CloseRequested => {
                    save_state(&rt.dir, &rt.state);
                    *control_flow = ControlFlow::Exit;
                }
                _ => {}
            },
            Event::UserEvent(ue) => match ue {
                UserEvent::Ipc(raw) => rt.handle_ipc(&raw),
                UserEvent::BlockedAd => {
                    rt.state.total_ads_blocked += 1;
                    rt.push_state();
                }
                UserEvent::PageUrl { tab_id, url } => {
                    if let Some(t) = rt.state.tabs.iter_mut().find(|x| x.id == tab_id) {
                        t.url = url;
                    }
                    rt.push_state();
                }
                UserEvent::PageTitle { tab_id, title } => {
                    if let Some(t) = rt.state.tabs.iter_mut().find(|x| x.id == tab_id) {
                        t.title = title;
                    }
                    rt.push_state();
                }
            },
            _ => {}
        }
    });
}

const SHELL_HTML: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8"/>
<style>
  :root { color-scheme: dark; --bg:#0a0a0f; --bar:#13131d; --surf:#171723; --bdr:rgba(255,255,255,.1); --txt:#f3f4f8; --mut:#8e94ab; --acc:#9dff00; }
  *{box-sizing:border-box;margin:0;padding:0;font-family:"Segoe UI",system-ui,sans-serif;user-select:none}
  html,body{width:100%;height:100%;background:var(--bg);color:var(--txt);overflow:hidden;font-size:12px}
  button{background:none;border:none;color:inherit;cursor:pointer;font-size:12px}
  .tabbar{display:flex;align-items:center;gap:4px;height:34px;padding:4px 6px 0;background:#08080c;border-bottom:1px solid var(--bdr);overflow-x:auto}
  .tab{display:flex;align-items:center;gap:6px;height:28px;padding:0 10px;border-radius:6px 6px 0 0;color:var(--mut);max-width:190px;white-space:nowrap}
  .tab.active{background:var(--bar);color:var(--txt);border-top:2px solid var(--acc)}
  .tab.sleep{color:#60a5fa}
  .tab span{overflow:hidden;text-overflow:ellipsis}
  .btn{height:26px;padding:0 9px;border-radius:6px;background:#1b1b29;border:1px solid var(--bdr);color:var(--txt)}
  .btn:hover{background:#26263a}
  .btn.on{background:var(--acc);border-color:var(--acc);color:#09090d;font-weight:700}
  .toolbar{display:flex;align-items:center;gap:5px;height:40px;padding:0 8px;background:var(--bar);border-bottom:1px solid var(--bdr)}
  .omni{flex:1;height:28px;padding:0 10px;border-radius:6px;border:1px solid var(--bdr);background:#08080c;color:var(--txt);outline:none;user-select:text}
  .omni:focus{border-color:var(--acc)}
  .page{height:calc(100vh - 74px);display:flex;flex-direction:column;align-items:center;justify-content:center;gap:16px;padding:24px;overflow:auto}
  .brand{font-size:32px;font-weight:800;letter-spacing:4px}
  .sub{color:var(--mut)}
  .search{display:flex;gap:8px;width:100%;max-width:540px}
  .search input{flex:1;height:40px;padding:0 14px;border-radius:8px;border:1px solid var(--bdr);background:var(--surf);color:var(--txt);outline:none;font-size:14px;user-select:text}
  .grid{display:grid;grid-template-columns:repeat(4,minmax(110px,136px));gap:10px}
  .dial{padding:16px 10px;border-radius:10px;background:var(--surf);border:1px solid var(--bdr);font-weight:600}
  .dial:hover{border-color:var(--acc);background:#1f1f30}
  .ext-list{width:100%;max-width:480px;display:flex;flex-direction:column;gap:8px}
  .ext-row{display:flex;align-items:center;justify-content:space-between;gap:10px;padding:10px 12px;border-radius:8px;background:var(--surf);border:1px solid var(--bdr)}
  .ext-row p{color:var(--mut);font-size:11px;margin-top:2px}
</style>
</head>
<body>
  <div class="tabbar" id="tabbar"></div>
  <div class="toolbar">
    <button class="btn" onclick="send({cmd:'back'})">&lt;</button>
    <button class="btn" onclick="send({cmd:'forward'})">&gt;</button>
    <button class="btn" onclick="send({cmd:'reload'})">R</button>
    <button class="btn" onclick="send({cmd:'home'})">Home</button>
    <input class="omni" id="omni" placeholder="Search DuckDuckGo or enter URL (Ctrl+L)"/>
    <button class="btn" id="shield" onclick="send({cmd:'toggle_shield'})">Shield</button>
    <button class="btn" id="dark" onclick="send({cmd:'toggle_dark'})">Dark</button>
    <button class="btn" onclick="toggleExtPanel()">Ext</button>
    <button class="btn" onclick="send({cmd:'sleep_bg'})" title="Hibernate background tabs">ZZZ</button>
    <button class="btn" id="game" onclick="send({cmd:'toggle_game'})">GAME</button>
  </div>
  <div class="page" id="page"></div>
<script>
  let S = null, extOpen = false;
  function send(msg){ window.ipc.postMessage(JSON.stringify(msg)); }
  function esc(s){ return String(s||'').replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c])); }
  function toggleExtPanel(){ extOpen = !extOpen; send({cmd:'overlay', open: extOpen}); render(); }
  function isInt(u){ return !u || u.startsWith('apex://') || u === 'about:blank'; }
  function render(){
    if(!S) return;
    const tb = document.getElementById('tabbar');
    tb.innerHTML = S.tabs.map(t => {
      const a = t.id === S.activeTabId ? 'active' : '';
      const sl = t.sleeping ? 'sleep' : '';
      const lbl = (t.sleeping ? 'ZZZ ' : '') + (t.title || 'Tab');
      return `<div class="tab ${a} ${sl}" onclick="send({cmd:'activate_tab',tab_id:'${t.id}'})"><span>${esc(lbl)}</span><button onclick="event.stopPropagation();send({cmd:'close_tab',tab_id:'${t.id}'})">&times;</button></div>`;
    }).join('') + `<button class="btn" onclick="send({cmd:'new_tab'})">+</button>`;
    const act = S.tabs.find(t => t.id === S.activeTabId);
    const omni = document.getElementById('omni');
    if(document.activeElement !== omni) omni.value = act && !isInt(act.url) ? act.url : '';
    document.getElementById('shield').textContent = (S.adblockEnabled ? 'Shield ' : 'Off ') + S.totalAdsBlocked;
    document.getElementById('game').className = 'btn ' + (S.gameMode ? 'on' : '');
    document.getElementById('game').textContent = S.gameMode ? 'GAME ON' : 'GAME';
    document.getElementById('dark').className = 'btn ' + (act && act.forceDark ? 'on' : '');
    const page = document.getElementById('page');
    if(extOpen){
      page.innerHTML = `<div class="brand" style="font-size:20px;letter-spacing:2px">EXTENSIONS</div>
        <div class="ext-list">${S.extensions.map(e => `<div class="ext-row"><div><strong>${esc(e.name)}</strong><p>${esc(e.description)}</p></div><button class="btn ${e.enabled?'on':''}" onclick="send({cmd:'toggle_ext',ext_id:'${e.id}'})">${e.enabled?'ON':'OFF'}</button></div>`).join('')}</div>
        <button class="btn" onclick="toggleExtPanel()">Close</button>`;
    } else if(!act || isInt(act.url)){
      page.innerHTML = `<div class="brand">APEX NATIVE</div>
        <div class="sub">Pure Rust + WebView2 · Adblock + Extensions + Tab Hibernation</div>
        <form class="search" onsubmit="event.preventDefault();const v=document.getElementById('ss').value;if(v.trim())send({cmd:'navigate',input:v});">
          <input id="ss" placeholder="Search the web or enter URL..." autocomplete="off"/>
          <button class="btn on" type="submit" style="height:40px;padding:0 16px">Go</button>
        </form>
        <div class="grid">${S.bookmarks.slice(0,8).map(b => `<button class="dial" onclick="send({cmd:'navigate',input:'${esc(b.url)}'})">${esc(b.title)}</button>`).join('')}</div>`;
    } else {
      page.innerHTML = '';
    }
  }
  window.__apexRender = function(next){ S = next; render(); };
  document.getElementById('omni').addEventListener('keydown', e => {
    if(e.key === 'Enter') send({cmd:'navigate', input: e.target.value});
  });
  window.addEventListener('keydown', e => {
    if(e.ctrlKey && e.key.toLowerCase() === 't'){ e.preventDefault(); send({cmd:'new_tab'}); }
    else if(e.ctrlKey && e.key.toLowerCase() === 'l'){ e.preventDefault(); const o=document.getElementById('omni'); o.focus(); o.select(); }
    else if(e.ctrlKey && e.key.toLowerCase() === 'r'){ e.preventDefault(); send({cmd:'reload'}); }
    else if(e.ctrlKey && e.shiftKey && e.key.toLowerCase() === 'g'){ e.preventDefault(); send({cmd:'toggle_game'}); }
  });
  send({cmd:'ready'});
</script>
</body>
</html>"#;
