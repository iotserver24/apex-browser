use crate::core::ExtensionItem;

pub fn default_extensions() -> Vec<ExtensionItem> {
    vec![
        ExtensionItem {
            id: "ext-clean-urls".into(),
            name: "Clean URLs".into(),
            description: "Strips utm_*, fbclid, gclid, and tracking parameters.".into(),
            matches: vec!["*://*/*".into()],
            js: r#"(function(){
  var P=['utm_source','utm_medium','utm_campaign','utm_term','utm_content','fbclid','gclid','yclid','mc_eid','igshid'];
  try{var u=new URL(location.href),c=false;for(var i=0;i<P.length;i++){if(u.searchParams.has(P[i])){u.searchParams.delete(P[i]);c=true;}}if(c&&history.replaceState)history.replaceState(null,'',u.toString());}catch(_e){}
})();"#.into(),
            css: String::new(),
            enabled: true,
        },
        ExtensionItem {
            id: "ext-cookie-shield".into(),
            name: "Cookie & Popup Shield".into(),
            description: "Hides GDPR/cookie banners and sticky promo overlays.".into(),
            matches: vec!["*://*/*".into()],
            js: String::new(),
            css: "#onetrust-consent-sdk,#onetrust-banner-sdk,#CybotCookiebotDialog,.cookie-banner,.cookie-consent,.cc-window{display:none!important}".into(),
            enabled: true,
        },
        ExtensionItem {
            id: "ext-yt-focus".into(),
            name: "YouTube Focus".into(),
            description: "Hides Shorts shelves, merch cards, and end-screen clutter.".into(),
            matches: vec!["*://*.youtube.com/*".into()],
            js: String::new(),
            css: "ytd-rich-section-renderer:has(ytd-rich-shelf-renderer[is-shorts]),ytd-reel-shelf-renderer,ytd-merch-shelf-renderer,.ytp-ce-element,ytd-ad-slot-renderer{display:none!important}".into(),
            enabled: true,
        },
        ExtensionItem {
            id: "ext-twitch-lean".into(),
            name: "Twitch Lean".into(),
            description: "Trims promo overlays on Twitch for lower CPU/GPU load.".into(),
            matches: vec!["*://*.twitch.tv/*".into()],
            js: String::new(),
            css: "[data-test-selector='top-nav__prime-offers-button'],.top-nav__promo,.stream-display-ad__wrapper{display:none!important}".into(),
            enabled: true,
        },
        ExtensionItem {
            id: "ext-yt-ambient".into(),
            name: "Ambient Light for YouTube".into(),
            description: "6fps low-CPU cinema glow sampled onto a 16x9 canvas.".into(),
            matches: vec!["*://*.youtube.com/*".into()],
            js: r#"(function(){
  if(window.__APEX_AMB__)return;window.__APEX_AMB__=true;
  var c=document.createElement('canvas');c.width=16;c.height=9;
  var ctx=c.getContext('2d',{willReadFrequently:true});
  var g=document.createElement('div');g.style.cssText='position:absolute;inset:-48px;pointer-events:none;z-index:0;opacity:.38;filter:blur(70px);transition:background 450ms ease';
  var last=0;
  function tick(n){if(n-last>=165){last=n;var v=document.querySelector('video.html5-main-video'),h=document.getElementById('player-theater-container')||document.getElementById('player');if(v&&h&&!v.paused&&location.pathname.indexOf('/watch')===0){if(!g.parentNode){h.style.position=h.style.position||'relative';h.prepend(g);}try{ctx.drawImage(v,0,0,16,9);var d=ctx.getImageData(0,0,16,9).data,r=0,gr=0,b=0,k=d.length/4;for(var i=0;i<d.length;i+=4){r+=d[i];gr+=d[i+1];b+=d[i+2];}g.style.background='radial-gradient(ellipse at center,rgb('+Math.round(r/k)+','+Math.round(gr/k)+','+Math.round(b/k)+') 0%,transparent 72%)';g.style.display='block';}catch(_e){}}else{g.style.display='none';}}if(document.body)requestAnimationFrame(tick);}
  requestAnimationFrame(tick);
})();"#.into(),
            css: String::new(),
            enabled: false,
        },
        ExtensionItem {
            id: "ext-auto-mute-bg".into(),
            name: "Auto-Mute Background".into(),
            description: "Mutes media elements automatically when tab is hidden.".into(),
            matches: vec!["*://*/*".into()],
            js: r#"(function(){
  document.addEventListener('visibilitychange',function(){
    var m=document.querySelectorAll('video,audio');
    for(var i=0;i<m.length;i++){
      if(document.hidden){if(!m[i].muted){m[i].dataset.axm='1';m[i].muted=true;}}
      else if(m[i].dataset.axm==='1'){delete m[i].dataset.axm;m[i].muted=false;}
    }
  });
})();"#.into(),
            css: String::new(),
            enabled: false,
        },
    ]
}

pub fn build_bundle_js(extensions: &[ExtensionItem]) -> String {
    #[derive(serde::Serialize)]
    struct Item<'a> {
        id: &'a str,
        matches: &'a [String],
        js: &'a str,
        css: &'a str,
    }
    let active: Vec<Item<'_>> = extensions
        .iter()
        .filter(|e| e.enabled && (!e.js.is_empty() || !e.css.is_empty()))
        .map(|e| Item { id: &e.id, matches: &e.matches, js: &e.js, css: &e.css })
        .collect();
    let json = serde_json::to_string(&active).unwrap_or_else(|_| "[]".into());
    format!(
        r#"(function(){{
  var EXTS={json};
  function matchUrl(href,pats){{
    for(var i=0;i<pats.length;i++){{
      var p=pats[i];
      if(!p||p==='<all_urls>'||p==='*://*/*') return /^https?:\/\//i.test(href);
      try{{var re=new RegExp('^'+p.replace(/[.+?^${{}}()|[\]\\]/g,'\\$&').replace(/\*/g,'.*')+'$','i');if(re.test(href))return true;}}catch(_e){{}}
    }}
    return false;
  }}
  function makeShim(id){{
    var px='__apex_st_'+id+':';
    var st={{
      get:function(k,cb){{var o={{}};try{{if(typeof k==='string'){{var v=localStorage.getItem(px+k);if(v!==null)o[k]=JSON.parse(v);}}}}catch(_e){{}}if(cb){{cb(o);return;}}return Promise.resolve(o);}},
      set:function(it,cb){{try{{Object.keys(it||{{}}).forEach(function(k){{localStorage.setItem(px+k,JSON.stringify(it[k]));}});}}catch(_e){{}}if(cb){{cb();return;}}return Promise.resolve();}}
    }};
    var noop={{addListener:function(){{}},removeListener:function(){{}}}};
    return {{id:id,runtime:{{id:id,getURL:function(p){{return p||'';}},sendMessage:function(_m,cb){{if(cb)cb();return Promise.resolve();}},onMessage:noop}},storage:{{local:st,sync:st,onChanged:noop}}}};
  }}
  function run(){{
    var href=location.href||'',root=document.head||document.documentElement;
    for(var i=0;i<EXTS.length;i++){{
      var e=EXTS[i];
      if(!matchUrl(href,e.matches||[]))continue;
      if(e.css&&root&&!document.getElementById('__ax_c_'+e.id)){{var s=document.createElement('style');s.id='__ax_c_'+e.id;s.textContent=e.css;root.appendChild(s);}}
      if(e.js&&!window['__ax_j_'+e.id]){{window['__ax_j_'+e.id]=true;try{{var sh=makeShim(e.id);new Function('chrome','browser',e.js)(sh,sh);}}catch(_err){{}}}}
    }}
  }}
  if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',run,{{once:true}});else run();
}})();"#,
        json = json
    )
}
