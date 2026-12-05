use axum::{
    body::Body,
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};

pub static STYLES_CSS: &[u8] = include_bytes!("../assets/styles.css");
pub static APP_JS: &[u8] = include_bytes!("../assets/app.js");
pub static LOGO_SVG: &[u8] = include_bytes!("../assets/logo.svg");
pub static LOGO_SVG_STR: &str = include_str!("../assets/logo.svg");
pub static ICON_ICO: &[u8] = include_bytes!("../assets/icon.ico");

pub static WEB_MANIFEST_JSON: &[u8] = br##"{
  "name": "mdv",
  "short_name": "mdv",
  "start_url": "/",
  "display": "standalone",
  "display_override": ["window-controls-overlay", "standalone"],
  "background_color": "#0f111a",
  "theme_color": "#161926",
  "icons": [
    { "src": "/assets/icon-64.png", "sizes": "64x64", "type": "image/png" },
    { "src": "/assets/icon-128.png", "sizes": "128x128", "type": "image/png" },
    { "src": "/assets/icon-256.png", "sizes": "256x256", "type": "image/png", "purpose": "any" },
    { "src": "/assets/logo.svg", "sizes": "any", "type": "image/svg+xml" }
  ]
}"##;

pub static OVERLAYSCROLLBARS_CSS: &[u8] = include_bytes!("../assets/vendor/overlayscrollbars.min.css");
pub static OVERLAYSCROLLBARS_JS_GZ: &[u8] =
    include_bytes!("../assets/vendor/overlayscrollbars.browser.es6.min.js.gz");

pub static XTERM_CSS: &[u8] = include_bytes!("../assets/vendor/xterm.css");
pub static XTERM_JS_GZ: &[u8] = include_bytes!("../assets/vendor/xterm.js.gz");
pub static XTERM_FIT_JS: &[u8] = include_bytes!("../assets/vendor/addon-fit.js");
/// fzf v0.5.2 (BSD-3-Clause, licencia en assets/vendor/fzf.LICENSE.txt): búsqueda fuzzy del buscador Alt+M.
pub static FZF_JS: &[u8] = include_bytes!("../assets/vendor/fzf.umd.js");

pub static MERMAID_JS_GZ: &[u8] = include_bytes!("../assets/vendor/mermaid.min.js.gz");
pub static HIGHLIGHT_JS_GZ: &[u8] = include_bytes!("../assets/vendor/highlight.min.js.gz");

pub static KATEX_CSS: &[u8] = include_bytes!("../assets/vendor/katex.min.css");
pub static KATEX_JS_GZ: &[u8] = include_bytes!("../assets/vendor/katex.min.js.gz");

pub fn get_katex_font(name: &str) -> Option<&'static [u8]> {
    match name {
        "KaTeX_AMS-Regular.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_AMS-Regular.woff2")),
        "KaTeX_Caligraphic-Bold.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Caligraphic-Bold.woff2")),
        "KaTeX_Caligraphic-Regular.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Caligraphic-Regular.woff2")),
        "KaTeX_Fraktur-Bold.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Fraktur-Bold.woff2")),
        "KaTeX_Fraktur-Regular.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Fraktur-Regular.woff2")),
        "KaTeX_Main-Bold.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Main-Bold.woff2")),
        "KaTeX_Main-BoldItalic.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Main-BoldItalic.woff2")),
        "KaTeX_Main-Italic.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Main-Italic.woff2")),
        "KaTeX_Main-Regular.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Main-Regular.woff2")),
        "KaTeX_Math-BoldItalic.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Math-BoldItalic.woff2")),
        "KaTeX_Math-Italic.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Math-Italic.woff2")),
        "KaTeX_SansSerif-Bold.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_SansSerif-Bold.woff2")),
        "KaTeX_SansSerif-Italic.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_SansSerif-Italic.woff2")),
        "KaTeX_SansSerif-Regular.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_SansSerif-Regular.woff2")),
        "KaTeX_Script-Regular.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Script-Regular.woff2")),
        "KaTeX_Size1-Regular.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Size1-Regular.woff2")),
        "KaTeX_Size2-Regular.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Size2-Regular.woff2")),
        "KaTeX_Size3-Regular.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Size3-Regular.woff2")),
        "KaTeX_Size4-Regular.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Size4-Regular.woff2")),
        "KaTeX_Typewriter-Regular.woff2" => Some(include_bytes!("../assets/vendor/fonts/KaTeX_Typewriter-Regular.woff2")),
        _ => None,
    }
}

pub fn serve_bytes(bytes: &'static [u8], content_type: &'static str, gzipped: bool) -> Response {
    let mut res = Response::new(Body::from(bytes));
    let headers = res.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    if gzipped {
        headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
    }
    res
}

/// Extracts an embedded PNG frame (`16`, `24`, `32`, `48`, `64`, `128`, or `256`) directly from `ICON_ICO`
/// so Chromium/Edge `--app` mode and browsers get genuine raster `image/png` icons for OS titlebar & taskbar.
pub fn serve_ico_png_frame(target_width: u32) -> Response {
    if ICON_ICO.len() >= 6 {
        let count = u16::from_le_bytes([ICON_ICO[4], ICON_ICO[5]]) as usize;
        let mut fallback_slice: Option<&'static [u8]> = None;
        for i in 0..count {
            let entry_off = 6 + i * 16;
            if entry_off + 16 > ICON_ICO.len() {
                break;
            }
            let raw_w = ICON_ICO[entry_off] as u32;
            let width = if raw_w == 0 { 256 } else { raw_w };
            let size = u32::from_le_bytes([
                ICON_ICO[entry_off + 8],
                ICON_ICO[entry_off + 9],
                ICON_ICO[entry_off + 10],
                ICON_ICO[entry_off + 11],
            ]) as usize;
            let data_off = u32::from_le_bytes([
                ICON_ICO[entry_off + 12],
                ICON_ICO[entry_off + 13],
                ICON_ICO[entry_off + 14],
                ICON_ICO[entry_off + 15],
            ]) as usize;
            if data_off + size <= ICON_ICO.len() && size >= 8 {
                let slice = &ICON_ICO[data_off..data_off + size];
                if slice.starts_with(b"\x89PNG\r\n\x1a\n") {
                    fallback_slice = Some(slice);
                    if width == target_width {
                        return serve_bytes(slice, "image/png", false);
                    }
                }
            }
        }
        if let Some(last_png) = fallback_slice {
            return serve_bytes(last_png, "image/png", false);
        }
    }
    (StatusCode::NOT_FOUND, "Icon frame not found").into_response()
}

pub fn serve_katex_asset(rel: &str) -> Response {
    if rel == "katex.min.css" {
        return serve_bytes(KATEX_CSS, "text/css; charset=utf-8", false);
    }
    if rel == "katex.min.js" {
        return serve_bytes(KATEX_JS_GZ, "application/javascript; charset=utf-8", true);
    }
    if let Some(font_name) = rel.strip_prefix("fonts/") {
        if let Some(font_bytes) = get_katex_font(font_name) {
            return serve_bytes(font_bytes, "font/woff2", false);
        }
        // Gracefully return 404 for legacy .woff/.ttf requests if any
    }
    (StatusCode::NOT_FOUND, "Not found").into_response()
}
