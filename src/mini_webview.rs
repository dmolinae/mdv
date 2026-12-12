#![allow(dead_code)]
/// Shared protocol, coordinate math, and YouTube full-bleed cinema helper script
/// for the native child `WebView` mini-browser (`src/win_app.rs` & `src/mac_app.rs`).

#[allow(dead_code)]
pub const WIN_CHROME_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[allow(dead_code)]
pub const MAC_SAFARI_USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.2 Safari/605.1.15";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MiniViewportBounds {
    pub visible: bool,
    pub parked: bool,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub vp_w: f64,
    pub vp_h: f64,
}

impl Default for MiniViewportBounds {
    fn default() -> Self {
        Self {
            visible: false,
            parked: false,
            x: 0.0,
            y: 0.0,
            w: 420.0,
            h: 236.0,
            vp_w: 1440.0,
            vp_h: 900.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MiniBrowserCmd {
    Navigate { cinema: bool, url: String },
    SetBounds(MiniViewportBounds),
    SetCinema(bool),
    Reload,
    Back,
    Forward,
    Close,
    FocusMain,
}

pub fn is_allowed_mini_url(url: &str) -> bool {
    url == "about:blank" || url.starts_with("https://") || url.starts_with("http://")
}

pub fn parse_mini_ipc_msg(msg: &str) -> Option<MiniBrowserCmd> {
    let rest = msg.strip_prefix("mb:")?;
    match rest {
        "reload" => return Some(MiniBrowserCmd::Reload),
        "back" => return Some(MiniBrowserCmd::Back),
        "forward" => return Some(MiniBrowserCmd::Forward),
        "close" => return Some(MiniBrowserCmd::Close),
        "focus_main" => return Some(MiniBrowserCmd::FocusMain),
        _ => {}
    }
    if let Some(val) = rest.strip_prefix("cinema:") {
        let on = val.trim() == "1" || val.trim().eq_ignore_ascii_case("true");
        return Some(MiniBrowserCmd::SetCinema(on));
    }
    if let Some(nav_spec) = rest.strip_prefix("nav:") {
        let (flag, raw_url) = nav_spec.split_once(':')?;
        let url = raw_url.trim();
        if !is_allowed_mini_url(url) {
            return None;
        }
        let cinema = flag.trim() == "1" || flag.trim().eq_ignore_ascii_case("true");
        return Some(MiniBrowserCmd::Navigate {
            cinema,
            url: url.to_string(),
        });
    }
    if let Some(b_spec) = rest.strip_prefix("bounds:") {
        let parts: Vec<&str> = b_spec.split(',').collect();
        if parts.len() < 8 {
            return None;
        }
        let visible = parts[0].trim() == "1";
        let parked = parts[1].trim() == "1";
        let x: f64 = parts[2].trim().parse().ok()?;
        let y: f64 = parts[3].trim().parse().ok()?;
        let w: f64 = parts[4].trim().parse().ok()?;
        let h: f64 = parts[5].trim().parse().ok()?;
        let vp_w: f64 = parts[6].trim().parse().ok()?;
        let vp_h: f64 = parts[7].trim().parse().ok()?;
        if !x.is_finite()
            || !y.is_finite()
            || !w.is_finite()
            || !h.is_finite()
            || !vp_w.is_finite()
            || !vp_h.is_finite()
        {
            return None;
        }
        return Some(MiniBrowserCmd::SetBounds(MiniViewportBounds {
            visible,
            parked,
            x,
            y,
            w: w.max(0.0),
            h: h.max(0.0),
            vp_w: vp_w.max(1.0),
            vp_h: vp_h.max(1.0),
        }));
    }
    None
}

/// Computes physical pixel `(x, y, width, height)` inside the parent Win32 client area.
/// When `parked` is true (e.g. minimized keeping background audio alive or temporarily
/// occluded by a modal), returns a 1x1 off-client-area rectangle `(-4, -4, 1, 1)` so
/// WebView2 stays active without painting over the main workspace UI.
pub fn compute_physical_pixel_rect(
    b: &MiniViewportBounds,
    client_phys_w: u32,
    client_phys_h: u32,
    fallback_scale: f64,
) -> (i32, i32, u32, u32) {
    if b.parked {
        return (-4, -4, 1, 1);
    }
    let sx = if b.vp_w > 1.0 && client_phys_w > 0 {
        client_phys_w as f64 / b.vp_w
    } else {
        fallback_scale.max(0.5)
    };
    let sy = if b.vp_h > 1.0 && client_phys_h > 0 {
        client_phys_h as f64 / b.vp_h
    } else {
        fallback_scale.max(0.5)
    };
    let px_x = (b.x * sx).round() as i32;
    let px_y = (b.y * sy).round() as i32;
    let px_w = ((b.w * sx).round() as i32).max(1) as u32;
    let px_h = ((b.h * sy).round() as i32).max(1) as u32;
    (px_x, px_y, px_w, px_h)
}

/// Computes logical point `(x, y, width, height)` inside the parent macOS `NSView`.
pub fn compute_logical_point_rect(
    b: &MiniViewportBounds,
    client_logical_w: f64,
    client_logical_h: f64,
) -> (f64, f64, f64, f64) {
    if b.parked {
        return (-4.0, -4.0, 1.0, 1.0);
    }
    let sx = if b.vp_w > 1.0 && client_logical_w > 1.0 {
        client_logical_w / b.vp_w
    } else {
        1.0
    };
    let sy = if b.vp_h > 1.0 && client_logical_h > 1.0 {
        client_logical_h / b.vp_h
    } else {
        1.0
    };
    (
        (b.x * sx).round(),
        (b.y * sy).round(),
        (b.w * sx).round().max(1.0),
        (b.h * sy).round().max(1.0),
    )
}

#[allow(dead_code)]
pub fn build_mini_webview_init_script(initial_cinema: bool) -> String {
    let boot_flag = if initial_cinema { "true" } else { "false" };
    format!(
        r#"(function() {{
  if (window !== window.top) return;
  if (window.__MDV_MINI_CHILD_BOOTED__) return;
  window.__MDV_MINI_CHILD_BOOTED__ = true;

  function postHost(msg) {{
    try {{
      if (window.ipc && typeof window.ipc.postMessage === 'function') {{
        window.ipc.postMessage(String(msg));
      }}
    }} catch (_) {{}}
  }}

  let cinemaEnabled = {boot_flag};
  try {{
    const saved = sessionStorage.getItem('__mdv_cinema');
    if (saved === '1') cinemaEnabled = true;
    else if (saved === '0') cinemaEnabled = false;
  }} catch (_) {{}}

  const CINEMA_CSS = `
    html[data-mdv-yt-cinema="watch"],
    html[data-mdv-yt-cinema="watch"] body {{
      overflow: hidden !important;
      background: #000 !important;
      scrollbar-width: none !important;
    }}
    html[data-mdv-yt-cinema="watch"]::-webkit-scrollbar,
    html[data-mdv-yt-cinema="watch"] body::-webkit-scrollbar {{
      display: none !important;
    }}
    html[data-mdv-yt-cinema="watch"] #masthead-container,
    html[data-mdv-yt-cinema="watch"] ytd-masthead,
    html[data-mdv-yt-cinema="watch"] #secondary,
    html[data-mdv-yt-cinema="watch"] #secondary-inner,
    html[data-mdv-yt-cinema="watch"] #below,
    html[data-mdv-yt-cinema="watch"] #comments,
    html[data-mdv-yt-cinema="watch"] #related,
    html[data-mdv-yt-cinema="watch"] #chat-container,
    html[data-mdv-yt-cinema="watch"] ytd-live-chat-frame,
    html[data-mdv-yt-cinema="watch"] #cinematics,
    html[data-mdv-yt-cinema="watch"] #cinematics-container,
    html[data-mdv-yt-cinema="watch"] ytd-cinematics,
    html[data-mdv-yt-cinema="watch"] .ytp-cinematics,
    html[data-mdv-yt-cinema="watch"] .ytp-cinematics-container,
    html[data-mdv-yt-cinema="watch"] ytd-merch-shelf-renderer,
    html[data-mdv-yt-cinema="watch"] ytd-miniplayer,
    html[data-mdv-yt-cinema="watch"] tp-yt-app-drawer,
    html[data-mdv-yt-cinema="watch"] #guide,
    html[data-mdv-yt-cinema="watch"] ytd-mini-guide-renderer {{
      display: none !important;
    }}
    html[data-mdv-yt-cinema="watch"] #content,
    html[data-mdv-yt-cinema="watch"] #page-manager,
    html[data-mdv-yt-cinema="watch"] ytd-watch-flexy,
    html[data-mdv-yt-cinema="watch"] #columns,
    html[data-mdv-yt-cinema="watch"] #primary,
    html[data-mdv-yt-cinema="watch"] #primary-inner {{
      margin: 0 !important;
      padding: 0 !important;
      top: 0 !important;
      max-width: none !important;
    }}
    html[data-mdv-yt-cinema="watch"] #movie_player,
    html[data-mdv-yt-cinema="watch"] #ytd-player,
    html[data-mdv-yt-cinema="watch"] #full-bleed-container,
    html[data-mdv-yt-cinema="watch"] #player-bleed-container,
    html[data-mdv-yt-cinema="watch"] #player-full-bleed-container {{
      position: fixed !important;
      inset: 0 !important;
      top: 0 !important;
      left: 0 !important;
      width: 100vw !important;
      height: 100vh !important;
      max-width: 100vw !important;
      max-height: 100vh !important;
      min-width: 0 !important;
      min-height: 0 !important;
      margin: 0 !important;
      padding: 0 !important;
      border-radius: 0 !important;
      z-index: 2000 !important;
      background: #000 !important;
    }}
    html[data-mdv-yt-cinema="watch"] #movie_player .html5-video-container {{
      width: 100% !important;
      height: 100% !important;
    }}
    html[data-mdv-yt-cinema="watch"] #movie_player video.html5-main-video {{
      width: 100vw !important;
      height: 100vh !important;
      left: 0 !important;
      top: 0 !important;
      object-fit: contain !important;
    }}
    html[data-mdv-yt-cinema="watch"] #movie_player .ytp-chrome-bottom {{
      width: calc(100vw - 24px) !important;
      left: 12px !important;
    }}
    html[data-mdv-yt-cinema="shorts"] #masthead-container,
    html[data-mdv-yt-cinema="shorts"] ytd-masthead,
    html[data-mdv-yt-cinema="shorts"] tp-yt-app-drawer,
    html[data-mdv-yt-cinema="shorts"] #guide,
    html[data-mdv-yt-cinema="shorts"] ytd-mini-guide-renderer {{
      display: none !important;
    }}
    html[data-mdv-yt-cinema="shorts"] #page-manager {{
      margin-top: 0 !important;
    }}
  `;

  function detectYouTubeCinemaKind() {{
    const host = (location.hostname || '').toLowerCase();
    if (host !== 'www.youtube.com' && host !== 'youtube.com' && host !== 'm.youtube.com') {{
      return '';
    }}
    const p = location.pathname || '';
    if (p === '/watch' || p.startsWith('/live/')) return 'watch';
    if (p.startsWith('/shorts/')) return 'shorts';
    return '';
  }}

  function ensureCinemaStyle() {{
    const root = document.documentElement;
    if (!root) return;
    if (!document.getElementById('__mdv_yt_cinema_style')) {{
      const st = document.createElement('style');
      st.id = '__mdv_yt_cinema_style';
      st.textContent = CINEMA_CSS;
      (document.head || root).appendChild(st);
    }}
  }}

  let lastQualityBucket = '';
  function optimizeYouTubeBackgroundLoad(activeCinemaWatch) {{
    try {{
      // 1) Shut down YouTube Live Chat iframe WebSocket & 60fps Polymer ticker when hidden in cinema mode
      const chatIframe = document.querySelector('ytd-live-chat-frame iframe#chatframe, iframe#chatframe');
      if (chatIframe) {{
        const curSrc = chatIframe.getAttribute('src') || '';
        if (activeCinemaWatch) {{
          if (curSrc && curSrc !== 'about:blank') {{
            chatIframe.setAttribute('data-mdv-orig-src', curSrc);
            chatIframe.setAttribute('src', 'about:blank');
          }}
        }} else if (curSrc === 'about:blank') {{
          const orig = chatIframe.getAttribute('data-mdv-orig-src');
          if (orig) {{
            chatIframe.removeAttribute('data-mdv-orig-src');
            chatIframe.setAttribute('src', orig);
          }}
        }}
      }}
      // 2) Strip hidden Ambient Mode (`#cinematics`) canvases so YouTube stops its 60fps GPU blur shader loop
      if (activeCinemaWatch) {{
        const cin = document.getElementById('cinematics');
        if (cin && cin.firstChild) {{
          cin.textContent = '';
        }}
      }}
      // 3) Match max video decode resolution to mini-player viewport height so YouTube doesn't decode 1440p60/4K60
      // VP9/AV1 inside a 420x236 box and starve the main terminal GPU compositor!
      const mp = document.getElementById('movie_player');
      if (mp && typeof mp.setPlaybackQualityRange === 'function') {{
        const vh = window.innerHeight || 300;
        const bucket = !activeCinemaWatch || vh > 620 ? 'full' : vh <= 340 ? 'compact' : 'hd720';
        if (bucket !== lastQualityBucket) {{
          lastQualityBucket = bucket;
          if (bucket === 'compact') {{
            mp.setPlaybackQualityRange('small', 'large');
          }} else if (bucket === 'hd720') {{
            mp.setPlaybackQualityRange('small', 'hd720');
          }} else {{
            mp.setPlaybackQualityRange('default', 'highres');
          }}
        }}
      }}
    }} catch (_) {{}}
  }}

  function notifyPlayerResize() {{
    try {{
      const mp = document.getElementById('movie_player');
      if (mp && typeof mp.setInternalSize === 'function') {{
        mp.setInternalSize();
      }}
      optimizeYouTubeBackgroundLoad(Boolean(cinemaEnabled && detectYouTubeCinemaKind() === 'watch'));
      window.dispatchEvent(new Event('resize'));
    }} catch (_) {{}}
  }}

  function applyCinemaLayout() {{
    const root = document.documentElement;
    if (!root) return;
    const kind = cinemaEnabled ? detectYouTubeCinemaKind() : '';
    if (kind) {{
      ensureCinemaStyle();
      if (root.getAttribute('data-mdv-yt-cinema') !== kind) {{
        root.setAttribute('data-mdv-yt-cinema', kind);
        setTimeout(notifyPlayerResize, 30);
        setTimeout(notifyPlayerResize, 260);
        setTimeout(() => optimizeYouTubeBackgroundLoad(kind === 'watch'), 1400);
      }} else {{
        optimizeYouTubeBackgroundLoad(kind === 'watch');
      }}
    }} else if (root.hasAttribute('data-mdv-yt-cinema')) {{
      root.removeAttribute('data-mdv-yt-cinema');
      optimizeYouTubeBackgroundLoad(false);
      setTimeout(notifyPlayerResize, 30);
    }}
  }}

  window.__mdvSetCinemaMode = function(on) {{
    cinemaEnabled = Boolean(on);
    lastQualityBucket = '';
    try {{
      sessionStorage.setItem('__mdv_cinema', cinemaEnabled ? '1' : '0');
    }} catch (_) {{}}
    applyCinemaLayout();
  }};

  let lastReportedUrl = '';
  function reportUrlIfChanged(forceLayout) {{
    const href = String(location.href || '');
    const changed = Boolean(href && href !== 'about:blank' && href !== lastReportedUrl);
    if (changed) {{
      lastReportedUrl = href;
      lastQualityBucket = '';
      postHost('url:' + href);
    }}
    if (changed || forceLayout === true) {{
      applyCinemaLayout();
    }}
  }}

  document.addEventListener('DOMContentLoaded', () => {{
    reportUrlIfChanged(true);
    setTimeout(notifyPlayerResize, 120);
  }});
  window.addEventListener('load', () => {{
    reportUrlIfChanged(true);
    setTimeout(notifyPlayerResize, 220);
    setTimeout(() => optimizeYouTubeBackgroundLoad(Boolean(cinemaEnabled && detectYouTubeCinemaKind() === 'watch')), 1500);
  }});
  window.addEventListener('yt-navigate-finish', () => {{
    reportUrlIfChanged(true);
    setTimeout(notifyPlayerResize, 90);
    setTimeout(notifyPlayerResize, 450);
    setTimeout(() => optimizeYouTubeBackgroundLoad(Boolean(cinemaEnabled && detectYouTubeCinemaKind() === 'watch')), 1600);
  }});
  window.addEventListener('resize', () => {{
    optimizeYouTubeBackgroundLoad(Boolean(cinemaEnabled && detectYouTubeCinemaKind() === 'watch'));
  }}, {{ passive: true }});
  window.addEventListener('popstate', () => reportUrlIfChanged(true));
  window.addEventListener('hashchange', () => reportUrlIfChanged(true));
  setInterval(() => reportUrlIfChanged(false), 3000);

  let lastTopHoverSent = 0;
  window.addEventListener('mousemove', (ev) => {{
    if (ev.clientY <= 14) {{
      const now = Date.now();
      if (now - lastTopHoverSent > 350) {{
        lastTopHoverSent = now;
        postHost('top_hover');
      }}
    }}
  }}, {{ passive: true }});

  function onFsChange() {{
    const isFs = Boolean(document.fullscreenElement || document.webkitFullscreenElement);
    postHost(isFs ? 'fs:1' : 'fs:0');
    setTimeout(notifyPlayerResize, 60);
  }}
  document.addEventListener('fullscreenchange', onFsChange);
  document.addEventListener('webkitfullscreenchange', onFsChange);

  window.addEventListener('keydown', (ev) => {{
    if (ev.key === 'Escape' && !document.fullscreenElement && !document.webkitFullscreenElement) {{
      postHost('esc');
    }}
  }}, false);

  applyCinemaLayout();
}})();"#,
        boot_flag = boot_flag
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mini_browser_ipc_commands_and_scales_coordinates() {
        assert_eq!(
            parse_mini_ipc_msg("mb:nav:1:https://www.youtube.com/watch?v=dQw4w9WgXcQ"),
            Some(MiniBrowserCmd::Navigate {
                cinema: true,
                url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
            })
        );
        assert_eq!(parse_mini_ipc_msg("mb:nav:1:javascript:alert(1)"), None);
        assert_eq!(parse_mini_ipc_msg("mb:cinema:0"), Some(MiniBrowserCmd::SetCinema(false)));
        assert_eq!(parse_mini_ipc_msg("mb:back"), Some(MiniBrowserCmd::Back));
        assert_eq!(parse_mini_ipc_msg("mb:forward"), Some(MiniBrowserCmd::Forward));
        assert_eq!(parse_mini_ipc_msg("mb:reload"), Some(MiniBrowserCmd::Reload));
        assert_eq!(parse_mini_ipc_msg("mb:close"), Some(MiniBrowserCmd::Close));

        let Some(MiniBrowserCmd::SetBounds(b)) =
            parse_mini_ipc_msg("mb:bounds:1,0,1000,600,420,250,1440,900")
        else {
            panic!("expected SetBounds");
        };
        assert!(b.visible);
        assert!(!b.parked);

        // 1.5x HiDPI Windows physical client area (2160 x 1350)
        assert_eq!(
            compute_physical_pixel_rect(&b, 2160, 1350, 1.5),
            (1500, 900, 630, 375)
        );
        // macOS Retina logical client area stays in logical points (1440 x 900)
        assert_eq!(
            compute_logical_point_rect(&b, 1440.0, 900.0),
            (1000.0, 600.0, 420.0, 250.0)
        );

        // Parked (minimized / modal occluded) parks off-client at (-4, -4, 1, 1)
        let mut parked = b;
        parked.parked = true;
        assert_eq!(compute_physical_pixel_rect(&parked, 2160, 1350, 1.5), (-4, -4, 1, 1));
        assert_eq!(
            compute_logical_point_rect(&parked, 1440.0, 900.0),
            (-4.0, -4.0, 1.0, 1.0)
        );

        let init_js = build_mini_webview_init_script(true);
        assert!(init_js.contains("let cinemaEnabled = true;"));
        if let Ok(status) = std::process::Command::new("node")
            .args(["-e", "new Function(process.argv[1]);", &init_js])
            .status()
        {
            assert!(status.success(), "MINI_WEBVIEW_INIT_SCRIPT must be valid JS");
        }
    }
}
