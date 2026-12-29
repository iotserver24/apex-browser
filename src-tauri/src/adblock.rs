use crate::models::extract_host;
use std::sync::OnceLock;

/// Curated high-signal advertising & telemetry domains blocked locally with zero external downloads.
const BLOCKED_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "adservice.google.com",
    "pagead2.googlesyndication.com",
    "tpc.googlesyndication.com",
    "scorecardresearch.com",
    "taboola.com",
    "outbrain.com",
    "criteo.com",
    "criteo.net",
    "pubmatic.com",
    "rubiconproject.com",
    "adnxs.com",
    "openx.net",
    "casalemedia.com",
    "adsrvr.org",
    "quantserve.com",
    "quantcount.com",
    "moatads.com",
    "serving-sys.com",
    "adroll.com",
    "advertising.com",
    "media.net",
    "zedo.com",
    "popads.net",
    "popcash.net",
    "propellerads.com",
    "revcontent.com",
    "mgid.com",
    "buysellads.com",
    "amazon-adsystem.com",
    "ads.twitter.com",
    "analytics.twitter.com",
    "ads.tiktok.com",
    "analytics.tiktok.com",
    "bat.bing.com",
    "pixel.advertising.com",
    "pixel.wp.com",
    "hotjar.com",
    "hotjar.io",
    "mouseflow.com",
    "fullstory.com",
    "luckyorange.com",
    "mixpanel.com",
    "api.segment.io",
    "cdn.segment.com",
    "amplitude.com",
    "branch.io",
    "appsflyer.com",
    "adjust.com",
    "chartbeat.com",
    "parsely.com",
    "omtrdc.net",
    "2o7.net",
    "demdex.net",
    "krxd.net",
    "bluekai.com",
    "exelator.com",
    "rlcdn.com",
    "liveramp.com",
    "tapad.com",
    "sharethrough.com",
    "triplelift.com",
    "smartadserver.com",
    "yieldmo.com",
    "indexww.com",
    "bidswitch.net",
    "3lift.com",
    "adform.net",
    "teads.tv",
    "spotxchange.com",
    "springserve.com",
    "innovid.com",
    "flashtalking.com",
    "contextweb.com",
    "sovrn.com",
    "lijit.com",
    "undertone.com",
    "nativo.com",
    "zemanta.com",
    "ads-twitter.com",
    "an.facebook.com",
    "tr.snapchat.com",
    "ads.linkedin.com",
    "px.ads.linkedin.com",
    "snap.licdn.com",
];

pub fn host_matches_domain(host: &str, domain: &str) -> bool {
    let h = host.trim().to_ascii_lowercase();
    let d = domain.trim().to_ascii_lowercase();
    h == d || (h.len() > d.len() && h.ends_with(&format!(".{}", d)))
}

pub fn is_whitelisted(page_url: &str, whitelist: &[String]) -> bool {
    let Some(host) = extract_host(page_url) else {
        return false;
    };
    whitelist.iter().any(|entry| host_matches_domain(&host, entry))
}

pub fn should_block_url(url: &str, page_url: &str, enabled: bool, whitelist: &[String]) -> bool {
    if !enabled || is_whitelisted(page_url, whitelist) {
        return false;
    }
    let Some(host) = extract_host(url) else {
        return false;
    };
    BLOCKED_DOMAINS
        .iter()
        .any(|blocked| host_matches_domain(&host, blocked))
}

pub fn blocked_domains_json() -> &'static str {
    static CACHE: OnceLock<String> = OnceLock::new();
    CACHE.get_or_init(|| serde_json::to_string(BLOCKED_DOMAINS).unwrap_or_else(|_| "[]".to_string()))
}

/// Builds the lightweight initialization script injected into external child WebViews.
/// Handles ad/tracker fetch filtering, cosmetic hiding, Force Dark Mode, custom GX Mod CSS,
/// audio mute control, and cooperative background timer throttling.
pub fn build_init_script(
    adblock_enabled: bool,
    force_dark: bool,
    custom_css: &str,
    muted: bool,
    cpu_throttle_enabled: bool,
    cpu_limit_pct: u8,
) -> String {
    let domains_json = blocked_domains_json();
    let custom_css_json = serde_json::to_string(custom_css).unwrap_or_else(|_| "\"\"".to_string());
    let throttle_factor = if cpu_throttle_enabled {
        let pct = cpu_limit_pct.clamp(10, 100) as f64;
        (100.0 / pct).min(8.0)
    } else {
        1.0
    };

    format!(
        r#"(function() {{
  if (window.__APEX_INITIALIZED__) return;
  window.__APEX_INITIALIZED__ = true;

  var BLOCKED = {domains_json};
  var adblockActive = {adblock_enabled};
  var forceDarkActive = {force_dark};
  var customCssText = {custom_css_json};
  var isMuted = {muted};
  var throttleFactor = {throttle_factor};

  function isBlockedUrl(raw) {{
    if (!adblockActive || !raw) return false;
    try {{
      var u = new URL(String(raw), window.location.href);
      var h = (u.hostname || '').toLowerCase();
      for (var i = 0; i < BLOCKED.length; i++) {{
        var d = BLOCKED[i];
        if (h === d || (h.length > d.length && h.slice(-(d.length + 1)) === '.' + d)) {{
          return true;
        }}
      }}
    }} catch (_e) {{}}
    return false;
  }}

  // Lightweight fetch & XHR tracker filter
  if (window.fetch) {{
    var origFetch = window.fetch.bind(window);
    window.fetch = function(input, init) {{
      var url = typeof input === 'string' ? input : (input && input.url ? input.url : '');
      if (isBlockedUrl(url)) {{
        return Promise.resolve(new Response('', {{ status: 204, statusText: 'Blocked by Apex' }}));
      }}
      return origFetch(input, init);
    }};
  }}

  if (window.XMLHttpRequest) {{
    var origOpen = XMLHttpRequest.prototype.open;
    XMLHttpRequest.prototype.open = function(method, url) {{
      this.__apexBlocked = isBlockedUrl(url);
      if (this.__apexBlocked) {{
        return origOpen.call(this, method, 'about:blank', true);
      }}
      return origOpen.apply(this, arguments);
    }};
    var origSend = XMLHttpRequest.prototype.send;
    XMLHttpRequest.prototype.send = function() {{
      if (this.__apexBlocked) return;
      return origSend.apply(this, arguments);
    }};
  }}

  // Style helpers
  function ensureStyle(id, css) {{
    var root = document.head || document.documentElement;
    if (!root) return;
    var el = document.getElementById(id);
    if (!css) {{
      if (el && el.parentNode) el.parentNode.removeChild(el);
      return;
    }}
    if (!el) {{
      el = document.createElement('style');
      el.id = id;
      root.appendChild(el);
    }}
    el.textContent = css;
  }}

  var COSMETIC_CSS = [
    'ins.adsbygoogle, [id^="google_ads_iframe"], [data-ad-slot], .adsbygoogle,',
    '.taboola-widget, .OUTBRAIN, [id^="taboola-"], .ad-container, .ad-banner,',
    '.sponsored-content, [aria-label="Advertisement"] {{ display: none !important; }}'
  ].join(' ');

  var FORCE_DARK_CSS = [
    'html {{ filter: invert(0.92) hue-rotate(180deg) !important; background: #0e0e14 !important; }}',
    'img, video, picture, canvas, svg, iframe, [style*="background-image"] {{',
    '  filter: invert(1) hue-rotate(180deg) !important;',
    '}}',
    'html::-webkit-scrollbar {{ width: 8px; height: 8px; }}',
    'html::-webkit-scrollbar-thumb {{ background: #36364a; border-radius: 4px; }}'
  ].join(' ');

  function applyStyles() {{
    ensureStyle('__apex_cosmetic', adblockActive ? COSMETIC_CSS : '');
    ensureStyle('__apex_force_dark', forceDarkActive ? FORCE_DARK_CSS : '');
    ensureStyle('__apex_custom_mod', customCssText || '');
  }}

  // Audio mute control
  function applyMute(flag) {{
    isMuted = !!flag;
    var media = document.querySelectorAll('video, audio');
    for (var i = 0; i < media.length; i++) {{
      media[i].muted = isMuted;
      if (isMuted && !media[i].paused && document.hidden) {{
        try {{ media[i].pause(); }} catch (_e) {{}}
      }}
    }}
  }}

  // Cooperative timer throttling when backgrounded or CPU limiter enabled
  var origSetTimeout = window.setTimeout.bind(window);
  window.setTimeout = function(fn, delay) {{
    var d = Number(delay) || 0;
    var args = Array.prototype.slice.call(arguments, 2);
    if (throttleFactor > 1.0 && (document.hidden || d >= 50)) {{
      d = Math.min(d * throttleFactor, 60000);
    }}
    return origSetTimeout.apply(null, [fn, d].concat(args));
  }};

  window.__apexSetForceDark = function(enabled) {{
    forceDarkActive = !!enabled;
    applyStyles();
  }};

  window.__apexSetAdblock = function(enabled) {{
    adblockActive = !!enabled;
    applyStyles();
  }};

  window.__apexSetCustomCss = function(css) {{
    customCssText = css || '';
    applyStyles();
  }};

  window.__apexSetMuted = function(muted) {{
    applyMute(muted);
  }};

  window.__apexSetThrottle = function(factor) {{
    throttleFactor = Math.max(1.0, Math.min(8.0, Number(factor) || 1.0));
  }};

  if (document.readyState === 'loading') {{
    document.addEventListener('DOMContentLoaded', function() {{
      applyStyles();
      if (isMuted) applyMute(true);
    }}, {{ once: true }});
  }} else {{
    applyStyles();
    if (isMuted) applyMute(true);
  }}
}})();"#,
        domains_json = domains_json,
        adblock_enabled = adblock_enabled,
        force_dark = force_dark,
        custom_css_json = custom_css_json,
        muted = muted,
        throttle_factor = throttle_factor
    )
}
