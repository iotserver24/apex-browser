use crate::models::{new_id, ExtensionItem, InstallExtensionPayload};
use serde::Deserialize;
use std::fs;
use std::path::Path;

pub fn default_extensions() -> Vec<ExtensionItem> {
    vec![
        ExtensionItem {
            id: "ext-clean-urls".to_string(),
            name: "Clean URLs".to_string(),
            version: "1.0.0".to_string(),
            author: "Apex Core".to_string(),
            description: "Strips tracking parameters (utm_*, fbclid, gclid, si, etc.) from links and navigation.".to_string(),
            kind: "builtin".to_string(),
            matches: vec!["*://*/*".to_string()],
            js: r#"(function(){
  var PARAMS=['utm_source','utm_medium','utm_campaign','utm_term','utm_content','fbclid','gclid','yclid','mc_cid','mc_eid','igshid','ref_src','ref_url'];
  function strip(href){
    try{
      var u=new URL(href,location.href);
      var changed=false;
      for(var i=0;i<PARAMS.length;i++){
        if(u.searchParams.has(PARAMS[i])){u.searchParams.delete(PARAMS[i]);changed=true;}
      }
      return changed?u.toString():null;
    }catch(_e){return null;}
  }
  var clean=strip(location.href);
  if(clean&&history.replaceState){history.replaceState(null,'',clean);}
})();"#.to_string(),
            css: String::new(),
            enabled: true,
            builtin: true,
        },
        ExtensionItem {
            id: "ext-cookie-killer".to_string(),
            name: "Cookie & Popup Shield".to_string(),
            version: "1.0.0".to_string(),
            author: "Apex Core".to_string(),
            description: "Hides common cookie banners, GDPR popups, and sticky promo overlays.".to_string(),
            kind: "builtin".to_string(),
            matches: vec!["*://*/*".to_string()],
            js: String::new(),
            css: [
                "#onetrust-consent-sdk, #onetrust-banner-sdk, #CybotCookiebotDialog,",
                ".cookie-banner, .cookie-consent, .cc-window, .qc-cmp2-container,",
                "[id*='cookie-banner'], [class*='cookie-consent'], [aria-label*='cookie' i][role='dialog']",
                "{ display: none !important; opacity: 0 !important; pointer-events: none !important; }",
            ].join(" "),
            enabled: true,
            builtin: true,
        },
        ExtensionItem {
            id: "ext-yt-focus".to_string(),
            name: "YouTube Focus".to_string(),
            version: "1.0.0".to_string(),
            author: "Apex Core".to_string(),
            description: "Hides Shorts shelves, merch cards, and end-screen overlays on YouTube.".to_string(),
            kind: "builtin".to_string(),
            matches: vec!["*://*.youtube.com/*".to_string(), "*://youtube.com/*".to_string()],
            js: String::new(),
            css: [
                "ytd-rich-section-renderer:has(ytd-rich-shelf-renderer[is-shorts]),",
                "ytd-reel-shelf-renderer, ytd-merch-shelf-renderer, .ytp-ce-element,",
                "ytd-mini-guide-entry-renderer[aria-label='Shorts'],",
                "#masthead-ad, ytd-ad-slot-renderer { display: none !important; }",
            ].join(" "),
            enabled: true,
            builtin: true,
        },
        ExtensionItem {
            id: "ext-twitch-lean".to_string(),
            name: "Twitch Lean".to_string(),
            version: "1.0.0".to_string(),
            author: "Apex Core".to_string(),
            description: "Removes promotional banners and extra overlays on Twitch to lower CPU/GPU load.".to_string(),
            kind: "builtin".to_string(),
            matches: vec!["*://*.twitch.tv/*".to_string(), "*://twitch.tv/*".to_string()],
            js: String::new(),
            css: [
                "[data-test-selector='top-nav__prime-offers-button'],",
                ".channel-info-content [data-a-target='tw-core-button-label-text']:empty,",
                ".top-nav__promo, .stream-display-ad__wrapper,",
                "[data-test-selector='sad-overlay'] { display: none !important; }",
            ].join(" "),
            enabled: true,
            builtin: true,
        },
        ExtensionItem {
            id: "ext-auto-mute-bg".to_string(),
            name: "Auto-Mute Background".to_string(),
            version: "1.0.0".to_string(),
            author: "Apex Core".to_string(),
            description: "Automatically silences media players when a tab becomes hidden.".to_string(),
            kind: "builtin".to_string(),
            matches: vec!["*://*/*".to_string()],
            js: r#"(function(){
  if(window.__APEX_BG_MUTE__) return;
  window.__APEX_BG_MUTE__ = true;
  document.addEventListener('visibilitychange', function(){
    var m = document.querySelectorAll('video, audio');
    for(var i=0;i<m.length;i++){
      if(document.hidden){
        if(!m[i].muted){ m[i].dataset.apexAutoMuted='1'; m[i].muted=true; }
      } else if(m[i].dataset.apexAutoMuted==='1'){
        delete m[i].dataset.apexAutoMuted;
        m[i].muted=false;
      }
    }
  });
})();"#.to_string(),
            css: String::new(),
            enabled: false,
            builtin: true,
        },
        ExtensionItem {
            id: "ext-yt-ambient".to_string(),
            name: "Ambient Light for YouTube".to_string(),
            version: "1.0.0".to_string(),
            author: "Apex Core".to_string(),
            description: "Cinema glow behind YouTube videos sampled onto a tiny 16x9 canvas at 6fps (ultra-low CPU).".to_string(),
            kind: "builtin".to_string(),
            matches: vec!["*://*.youtube.com/*".to_string(), "*://youtube.com/*".to_string()],
            js: r#"(function(){
  if (window.__APEX_YT_AMBIENT__) return;
  window.__APEX_YT_AMBIENT__ = true;
  var canvas = document.createElement('canvas');
  canvas.width = 16;
  canvas.height = 9;
  var ctx = canvas.getContext('2d', { willReadFrequently: true });
  var glow = document.createElement('div');
  glow.id = '__apex_yt_ambient_glow';
  glow.style.cssText = 'position:fixed;inset:0;pointer-events:none;z-index:0;opacity:0.38;transition:background 450ms ease;filter:blur(70px);';
  var lastTick = 0;
  function avgColor(v) {
    try {
      ctx.drawImage(v, 0, 0, 16, 9);
      var d = ctx.getImageData(0, 0, 16, 9).data;
      var r = 0, g = 0, b = 0, n = d.length / 4;
      for (var i = 0; i < d.length; i += 4) { r += d[i]; g += d[i+1]; b += d[i+2]; }
      return 'rgb(' + Math.round(r/n) + ',' + Math.round(g/n) + ',' + Math.round(b/n) + ')';
    } catch (_e) { return null; }
  }
  function tick(now) {
    if (now - lastTick >= 165) {
      lastTick = now;
      var v = document.querySelector('video.html5-main-video');
      var host = document.getElementById('player-theater-container') || document.getElementById('player');
      if (v && host && !v.paused && location.pathname.indexOf('/watch') === 0) {
        if (!glow.parentNode) {
          host.style.position = host.style.position || 'relative';
          glow.style.position = 'absolute';
          glow.style.inset = '-48px';
          glow.style.zIndex = '0';
          host.prepend(glow);
        }
        var col = avgColor(v);
        if (col) glow.style.background = 'radial-gradient(ellipse at center, ' + col + ' 0%, transparent 72%)';
        glow.style.display = 'block';
      } else {
        glow.style.display = 'none';
      }
    }
    if (document.body) requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
})();"#.to_string(),
            css: String::new(),
            enabled: false,
            builtin: true,
        },
        ExtensionItem {
            id: "ext-fps-hud".to_string(),
            name: "Live FPS Counter".to_string(),
            version: "1.0.0".to_string(),
            author: "Apex Core".to_string(),
            description: "Minimal corner FPS badge inside web pages to monitor rendering smoothness.".to_string(),
            kind: "builtin".to_string(),
            matches: vec!["*://*/*".to_string()],
            js: r#"(function(){
  if(document.getElementById('__apex_fps_hud')) return;
  var el=document.createElement('div');
  el.id='__apex_fps_hud';
  el.style.cssText='position:fixed;right:10px;bottom:10px;z-index:2147483647;padding:3px 7px;border-radius:4px;background:rgba(8,8,12,.82);color:#ff5b7e;font:600 11px ui-monospace,monospace;border:1px solid rgba(250,30,78,.35);pointer-events:none;letter-spacing:.04em;';
  el.textContent='-- FPS';
  (document.body||document.documentElement).appendChild(el);
  var frames=0,last=performance.now();
  function tick(now){
    if(!document.getElementById('__apex_fps_hud')) return;
    frames++;
    if(now-last>=500){
      el.textContent=Math.round(frames*1000/(now-last))+' FPS';
      frames=0;last=now;
    }
    requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
})();"#.to_string(),
            css: String::new(),
            enabled: false,
            builtin: true,
        },
    ]
}

/// Ensures newly added built-in extensions appear for existing users without losing toggles.
pub fn merge_default_extensions(existing: &mut Vec<ExtensionItem>) {
    for def in default_extensions() {
        if !existing.iter().any(|e| e.id == def.id) {
            existing.push(def);
        }
    }
}

/// Strips common tracking query parameters from external HTTP/HTTPS URLs (server-side Rust).
pub fn clean_tracking_params(raw_url: &str) -> String {
    let Ok(mut parsed) = url::Url::parse(raw_url) else {
        return raw_url.to_string();
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return raw_url.to_string();
    }
    const BLOCKED_PARAMS: &[&str] = &[
        "utm_source",
        "utm_medium",
        "utm_campaign",
        "utm_term",
        "utm_content",
        "fbclid",
        "gclid",
        "yclid",
        "mc_cid",
        "mc_eid",
        "igshid",
    ];
    let kept: Vec<(String, String)> = parsed
        .query_pairs()
        .filter(|(k, _)| !BLOCKED_PARAMS.contains(&k.to_ascii_lowercase().as_str()))
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    if kept.len() == parsed.query_pairs().count() {
        return raw_url.to_string();
    }
    if kept.is_empty() {
        parsed.set_query(None);
    } else {
        let mut pairs = parsed.query_pairs_mut();
        pairs.clear();
        for (k, v) in kept {
            pairs.append_pair(&k, &v);
        }
    }
    parsed.to_string()
}

/// Parses a `// ==UserScript==` header if present in a pasted/imported `.user.js` file.
pub fn parse_userscript_or_custom(payload: InstallExtensionPayload) -> ExtensionItem {
    let mut name = payload.name.trim().to_string();
    let mut version = payload
        .version
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "1.0.0".to_string());
    let mut description = payload
        .description
        .filter(|d| !d.trim().is_empty())
        .unwrap_or_else(|| "Custom user script / CSS extension.".to_string());
    let mut author = "Local User".to_string();
    let mut matches = payload.matches.unwrap_or_default();
    let mut is_userscript = false;

    if payload.js.contains("==UserScript==") {
        is_userscript = true;
        let mut in_header = false;
        for line in payload.js.lines() {
            let trimmed = line.trim();
            if trimmed.contains("==UserScript==") {
                in_header = true;
                continue;
            }
            if trimmed.contains("==/UserScript==") {
                break;
            }
            if !in_header || !trimmed.starts_with("//") {
                continue;
            }
            let body = trimmed.trim_start_matches('/').trim();
            if let Some(val) = body.strip_prefix("@name ") {
                if name.is_empty() {
                    name = val.trim().to_string();
                }
            } else if let Some(val) = body.strip_prefix("@version ") {
                version = val.trim().to_string();
            } else if let Some(val) = body.strip_prefix("@description ") {
                description = val.trim().to_string();
            } else if let Some(val) = body.strip_prefix("@author ") {
                author = val.trim().to_string();
            } else if let Some(val) = body.strip_prefix("@match ").or_else(|| body.strip_prefix("@include ")) {
                let pat = val.trim();
                if !pat.is_empty() {
                    matches.push(pat.to_string());
                }
            }
        }
    }

    if name.is_empty() {
        name = "Untitled Extension".to_string();
    }
    if matches.is_empty() {
        matches.push("*://*/*".to_string());
    }

    ExtensionItem {
        id: new_id("ext"),
        name,
        version,
        author,
        description,
        kind: if is_userscript {
            "userscript".to_string()
        } else {
            "userscript".to_string()
        },
        matches,
        js: payload.js,
        css: payload.css.unwrap_or_default(),
        enabled: true,
        builtin: false,
    }
}

#[derive(Debug, Deserialize)]
struct ChromeManifest {
    name: Option<String>,
    version: Option<String>,
    description: Option<String>,
    author: Option<String>,
    content_scripts: Option<Vec<ManifestContentScript>>,
}

#[derive(Debug, Deserialize)]
struct ManifestContentScript {
    matches: Option<Vec<String>>,
    js: Option<Vec<String>>,
    css: Option<Vec<String>>,
}

/// Imports either a local unpacked MV2/MV3 extension folder (`manifest.json`)
/// or a single `.user.js` / `.js` / `.css` file from disk.
pub fn load_extension_from_path(raw_path: &str) -> Result<ExtensionItem, String> {
    let path = Path::new(raw_path.trim());
    if !path.exists() {
        return Err(format!("Path does not exist: {}", path.display()));
    }

    if path.is_file() {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let file_stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Local Script")
            .to_string();
        let content = fs::read_to_string(path).map_err(|e| format!("Failed to read file: {}", e))?;

        if ext == "css" {
            return Ok(parse_userscript_or_custom(InstallExtensionPayload {
                name: file_stem,
                version: Some("1.0.0".to_string()),
                description: Some(format!("Local CSS stylesheet from {}", path.display())),
                matches: Some(vec!["*://*/*".to_string()]),
                js: String::new(),
                css: Some(content),
            }));
        }

        if path.file_name().and_then(|n| n.to_str()) == Some("manifest.json") {
            let parent = path
                .parent()
                .ok_or_else(|| "Invalid manifest path".to_string())?;
            return load_manifest_folder(parent);
        }

        return Ok(parse_userscript_or_custom(InstallExtensionPayload {
            name: String::new(),
            version: None,
            description: None,
            matches: None,
            js: content,
            css: None,
        }));
    }

    load_manifest_folder(path)
}

fn load_manifest_folder(folder: &Path) -> Result<ExtensionItem, String> {
    let manifest_path = folder.join("manifest.json");
    let raw = fs::read_to_string(&manifest_path)
        .map_err(|_| format!("No manifest.json found in {}", folder.display()))?;
    let manifest: ChromeManifest =
        serde_json::from_str(&raw).map_err(|e| format!("Invalid manifest.json: {}", e))?;

    let mut matches = Vec::new();
    let mut js_parts = Vec::new();
    let mut css_parts = Vec::new();

    if let Some(scripts) = manifest.content_scripts {
        for cs in scripts {
            if let Some(m) = cs.matches {
                for pat in m {
                    if !matches.contains(&pat) {
                        matches.push(pat);
                    }
                }
            }
            if let Some(files) = cs.js {
                for rel in files {
                    let f = folder.join(&rel);
                    if let Ok(text) = fs::read_to_string(&f) {
                        js_parts.push(format!("// {}\n{}", rel, text));
                    }
                }
            }
            if let Some(files) = cs.css {
                for rel in files {
                    let f = folder.join(&rel);
                    if let Ok(text) = fs::read_to_string(&f) {
                        css_parts.push(text);
                    }
                }
            }
        }
    }

    if matches.is_empty() {
        matches.push("*://*/*".to_string());
    }

    Ok(ExtensionItem {
        id: new_id("ext"),
        name: manifest
            .name
            .unwrap_or_else(|| folder.file_name().and_then(|n| n.to_str()).unwrap_or("Extension").to_string()),
        version: manifest.version.unwrap_or_else(|| "1.0.0".to_string()),
        author: manifest.author.unwrap_or_else(|| "Unpacked MV3".to_string()),
        description: manifest
            .description
            .unwrap_or_else(|| "Imported unpacked extension content scripts.".to_string()),
        kind: "manifest".to_string(),
        matches,
        js: js_parts.join("\n\n"),
        css: css_parts.join("\n\n"),
        enabled: true,
        builtin: false,
    })
}

/// Builds a lightweight JS runner that evaluates all enabled matching extensions inside a WebView.
pub fn build_extensions_bundle_js(extensions: &[ExtensionItem]) -> String {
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

    let payload = serde_json::to_string(&active).unwrap_or_else(|_| "[]".to_string());
    format!(
        r#"(function(){{
  var EXTENSIONS = {payload};
  function globToRegex(pat) {{
    if (!pat || pat === '<all_urls>' || pat === '*://*/*') return /^https?:\/\//i;
    var esc = pat.replace(/[.+?^${{}}()|[\]\\]/g, '\\$&').replace(/\*/g, '.*');
    return new RegExp('^' + esc + '$', 'i');
  }}
  function urlMatches(href, list) {{
    for (var i = 0; i < list.length; i++) {{
      try {{ if (globToRegex(list[i]).test(href)) return true; }} catch (_e) {{}}
    }}
    return false;
  }}
  function makeChromeShim(extId) {{
    var prefix = '__apex_ext_store_' + extId + ':';
    function getItems(keys) {{
      var out = {{}};
      try {{
        if (keys == null) {{
          for (var i = 0; i < localStorage.length; i++) {{
            var k = localStorage.key(i);
            if (k && k.indexOf(prefix) === 0) {{
              out[k.slice(prefix.length)] = JSON.parse(localStorage.getItem(k));
            }}
          }}
        }} else if (typeof keys === 'string') {{
          var v = localStorage.getItem(prefix + keys);
          if (v !== null) out[keys] = JSON.parse(v);
        }} else if (Array.isArray(keys)) {{
          for (var j = 0; j < keys.length; j++) {{
            var vj = localStorage.getItem(prefix + keys[j]);
            if (vj !== null) out[keys[j]] = JSON.parse(vj);
          }}
        }} else if (typeof keys === 'object') {{
          var ks = Object.keys(keys);
          for (var m = 0; m < ks.length; m++) {{
            var km = ks[m];
            var vm = localStorage.getItem(prefix + km);
            out[km] = vm !== null ? JSON.parse(vm) : keys[km];
          }}
        }}
      }} catch (_e) {{}}
      return out;
    }}
    var storageLocal = {{
      get: function(keys, cb) {{
        var res = getItems(keys);
        if (typeof cb === 'function') {{ cb(res); return; }}
        return Promise.resolve(res);
      }},
      set: function(items, cb) {{
        try {{
          var ks = Object.keys(items || {{}});
          for (var i = 0; i < ks.length; i++) {{
            localStorage.setItem(prefix + ks[i], JSON.stringify(items[ks[i]]));
          }}
        }} catch (_e) {{}}
        if (typeof cb === 'function') {{ cb(); return; }}
        return Promise.resolve();
      }},
      remove: function(keys, cb) {{
        var list = Array.isArray(keys) ? keys : [keys];
        try {{
          for (var i = 0; i < list.length; i++) localStorage.removeItem(prefix + list[i]);
        }} catch (_e) {{}}
        if (typeof cb === 'function') {{ cb(); return; }}
        return Promise.resolve();
      }},
      clear: function(cb) {{
        try {{
          var rm = [];
          for (var i = 0; i < localStorage.length; i++) {{
            var k = localStorage.key(i);
            if (k && k.indexOf(prefix) === 0) rm.push(k);
          }}
          for (var j = 0; j < rm.length; j++) localStorage.removeItem(rm[j]);
        }} catch (_e) {{}}
        if (typeof cb === 'function') {{ cb(); return; }}
        return Promise.resolve();
      }}
    }};
    var noopEvent = {{ addListener: function() {{}}, removeListener: function() {{}}, hasListener: function() {{ return false; }} }};
    return {{
      id: extId,
      runtime: {{
        id: extId,
        lastError: null,
        getURL: function(p) {{ return p || ''; }},
        sendMessage: function(_msg, cb) {{
          if (typeof cb === 'function') {{ cb(undefined); return; }}
          return Promise.resolve(undefined);
        }},
        onMessage: noopEvent,
        onInstalled: noopEvent
      }},
      storage: {{
        local: storageLocal,
        sync: storageLocal,
        onChanged: noopEvent
      }},
      i18n: {{ getMessage: function(k) {{ return k || ''; }} }}
    }};
  }}
  function applyExt(ext) {{
    var styleId = '__apex_ext_css_' + ext.id;
    var root = document.head || document.documentElement;
    if (ext.css && root && !document.getElementById(styleId)) {{
      var st = document.createElement('style');
      st.id = styleId;
      st.textContent = ext.css;
      root.appendChild(st);
    }}
    if (ext.js) {{
      var flag = '__apex_ext_ran_' + ext.id;
      if (window[flag]) return;
      window[flag] = true;
      try {{
        var shim = makeChromeShim(ext.id);
        var fn = new Function('chrome', 'browser', ext.js);
        fn(shim, shim);
      }} catch (err) {{ console.warn('[Apex ext]', ext.id, err); }}
    }}
  }}
  function runAll() {{
    var href = location.href || '';
    for (var i = 0; i < EXTENSIONS.length; i++) {{
      var ext = EXTENSIONS[i];
      if (urlMatches(href, ext.matches || [])) applyExt(ext);
    }}
  }}
  window.__apexApplyExtensions = function(nextList) {{
    EXTENSIONS = Array.isArray(nextList) ? nextList : [];
    // Clear styles for removed/disabled extensions
    var existing = document.querySelectorAll('style[id^="__apex_ext_css_"]');
    var keep = Object.create(null);
    for (var i = 0; i < EXTENSIONS.length; i++) keep['__apex_ext_css_' + EXTENSIONS[i].id] = true;
    for (var j = 0; j < existing.length; j++) {{
      if (!keep[existing[j].id] && existing[j].parentNode) existing[j].parentNode.removeChild(existing[j]);
    }}
    runAll();
  }};
  if (document.readyState === 'loading') {{
    document.addEventListener('DOMContentLoaded', runAll, {{ once: true }});
  }} else {{
    runAll();
  }}
}})();"#,
        payload = payload
    )
}
