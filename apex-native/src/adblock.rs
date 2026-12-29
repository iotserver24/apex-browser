use crate::core::extract_host;
use std::sync::OnceLock;

const BLOCKED_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "scorecardresearch.com",
    "taboola.com",
    "outbrain.com",
    "criteo.com",
    "pubmatic.com",
    "rubiconproject.com",
    "adnxs.com",
    "openx.net",
    "adsrvr.org",
    "quantserve.com",
    "moatads.com",
    "popads.net",
    "popcash.net",
    "propellerads.com",
    "revcontent.com",
    "mgid.com",
    "amazon-adsystem.com",
    "bat.bing.com",
    "hotjar.com",
    "mixpanel.com",
    "amplitude.com",
    "demdex.net",
    "bluekai.com",
    "an.facebook.com",
    "tr.snapchat.com",
    "px.ads.linkedin.com",
];

pub fn should_block_url(url: &str, enabled: bool) -> bool {
    if !enabled {
        return false;
    }
    let Some(host) = extract_host(url) else {
        return false;
    };
    BLOCKED_DOMAINS
        .iter()
        .any(|d| host == *d || (host.len() > d.len() && host.ends_with(&format!(".{}", d))))
}

fn blocked_json() -> &'static str {
    static CACHE: OnceLock<String> = OnceLock::new();
    CACHE.get_or_init(|| serde_json::to_string(BLOCKED_DOMAINS).unwrap_or_else(|_| "[]".into()))
}

pub fn build_init_script(adblock_enabled: bool, force_dark: bool, muted: bool) -> String {
    format!(
        r#"(function(){{
  if(window.__APEX_NATIVE_INIT__) return;
  window.__APEX_NATIVE_INIT__ = true;
  var BLOCKED = {domains};
  var adblock = {adblock};
  var forceDark = {force_dark};
  var muted = {muted};
  function isBlocked(raw){{
    if(!adblock||!raw) return false;
    try{{
      var h = (new URL(String(raw), location.href).hostname||'').toLowerCase();
      for(var i=0;i<BLOCKED.length;i++){{
        var d=BLOCKED[i];
        if(h===d||(h.length>d.length&&h.slice(-(d.length+1))==='.'+d)) return true;
      }}
    }}catch(_e){{}}
    return false;
  }}
  if(window.fetch){{
    var of=window.fetch.bind(window);
    window.fetch=function(inp,init){{
      var u=typeof inp==='string'?inp:(inp&&inp.url?inp.url:'');
      if(isBlocked(u)) return Promise.resolve(new Response('',{{status:204}}));
      return of(inp,init);
    }};
  }}
  function style(id,css){{
    var root=document.head||document.documentElement;
    if(!root) return;
    var el=document.getElementById(id);
    if(!css){{ if(el&&el.parentNode) el.parentNode.removeChild(el); return; }}
    if(!el){{ el=document.createElement('style'); el.id=id; root.appendChild(el); }}
    el.textContent=css;
  }}
  var COS='ins.adsbygoogle,[data-ad-slot],.adsbygoogle,.taboola-widget,.OUTBRAIN,.ad-banner,.ad-container{{display:none!important}}';
  var DRK='html{{filter:invert(.92) hue-rotate(180deg)!important;background:#0d0d14!important}}img,video,picture,canvas,svg,iframe{{filter:invert(1) hue-rotate(180deg)!important}}';
  function apply(){{
    style('__apex_cos', adblock?COS:'');
    style('__apex_drk', forceDark?DRK:'');
  }}
  function applyMute(m){{
    muted=!!m;
    var els=document.querySelectorAll('video,audio');
    for(var i=0;i<els.length;i++) els[i].muted=muted;
  }}
  window.__apexSetForceDark=function(v){{ forceDark=!!v; apply(); }};
  window.__apexSetMuted=applyMute;
  if(document.readyState==='loading') document.addEventListener('DOMContentLoaded',function(){{apply();if(muted)applyMute(true);}},{{once:true}});
  else {{ apply(); if(muted) applyMute(true); }}
}})();"#,
        domains = blocked_json(),
        adblock = adblock_enabled,
        force_dark = force_dark,
        muted = muted
    )
}
