use crate::mini_webview::{self, MiniBrowserCmd, MiniViewportBounds};
use std::{
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Fullscreen, Icon, Window, WindowBuilder},
};
use wry::{
    http::Request, BackgroundThrottlingPolicy, NewWindowResponse, PageLoadEvent, Rect, WebContext,
    WebView, WebViewBuilder,
};

static ICON_64_RGBA: &[u8] = include_bytes!("../assets/icon-64.rgba");

enum UserEvent {
    SetTitle(String),
    SetFullscreen(bool),
    MiniBrowser(MiniBrowserCmd),
    MiniChildTopHover,
    MiniChildFullscreen(bool),
    MiniChildEscape,
    MiniChildPageFinished,
    MiniChildOpenNewWindow(String),
    MiniChildMeta {
        url: Option<String>,
        title: Option<String>,
    },
    CloseWindow,
    ForceClose,
}

fn load_window_icon() -> Option<Icon> {
    Icon::from_rgba(ICON_64_RGBA.to_vec(), 64, 64).ok()
}

fn wkwebview_data_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|base| base.join("mdv").join("wkwebview"))
}

fn mini_wkwebview_data_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|base| base.join("mdv").join("wkwebview-mini"))
}

fn compute_mac_mini_rect(window: &Window, b: &MiniViewportBounds) -> Rect {
    let logical_client = window.inner_size().to_logical::<f64>(window.scale_factor());
    let (lx, ly, lw, lh) =
        mini_webview::compute_logical_point_rect(b, logical_client.width, logical_client.height);
    Rect {
        position: wry::dpi::LogicalPosition::new(lx, ly).into(),
        size: wry::dpi::LogicalSize::new(lw, lh).into(),
    }
}

fn try_build_mini_webview(
    window: &Window,
    web_context: &mut WebContext,
    initial_url: &str,
    bounds: Rect,
    visible: bool,
    cinema_mode: bool,
    proxy: tao::event_loop::EventLoopProxy<UserEvent>,
) -> Result<WebView, wry::Error> {
    let init_js = mini_webview::build_mini_webview_init_script(cinema_mode);
    let ipc_proxy = proxy.clone();
    let load_proxy = proxy.clone();
    let title_proxy = proxy.clone();
    let new_win_proxy = proxy;

    WebViewBuilder::new_with_web_context(web_context)
        .with_url(initial_url)
        .with_bounds(bounds)
        .with_visible(visible)
        .with_autoplay(true)
        .with_clipboard(true)
        .with_focused(false)
        .with_accept_first_mouse(true)
        .with_background_throttling(BackgroundThrottlingPolicy::Throttle)
        .with_background_color((8, 10, 15, 255))
        .with_user_agent(mini_webview::MAC_SAFARI_USER_AGENT)
        .with_initialization_script(init_js)
        .with_ipc_handler(move |req: Request<String>| {
            let m = req.body().as_str();
            match m {
                "top_hover" => {
                    let _ = ipc_proxy.send_event(UserEvent::MiniChildTopHover);
                }
                "fs:1" => {
                    let _ = ipc_proxy.send_event(UserEvent::MiniChildFullscreen(true));
                }
                "fs:0" => {
                    let _ = ipc_proxy.send_event(UserEvent::MiniChildFullscreen(false));
                }
                "esc" => {
                    let _ = ipc_proxy.send_event(UserEvent::MiniChildEscape);
                }
                _ => {
                    if let Some(u) = m.strip_prefix("url:") {
                        let _ = ipc_proxy.send_event(UserEvent::MiniChildMeta {
                            url: Some(u.to_string()),
                            title: None,
                        });
                    } else if let Some(err_json) = m.strip_prefix("errlog:") {
                        crate::error_log::log_ipc_payload("native-mac-mini", err_json);
                    }
                }
            }
        })
        .with_on_page_load_handler(move |ev, url| {
            if url != "about:blank" {
                let _ = load_proxy.send_event(UserEvent::MiniChildMeta {
                    url: Some(url),
                    title: None,
                });
            }
            if matches!(ev, PageLoadEvent::Finished) {
                let _ = load_proxy.send_event(UserEvent::MiniChildPageFinished);
            }
        })
        .with_document_title_changed_handler(move |title| {
            let t = title.trim().to_string();
            if !t.is_empty() && t != "about:blank" {
                let _ = title_proxy.send_event(UserEvent::MiniChildMeta {
                    url: None,
                    title: Some(t),
                });
            }
        })
        .with_new_window_req_handler(move |ext_url, _| {
            if mini_webview::is_allowed_mini_url(&ext_url) && ext_url != "about:blank" {
                let _ = new_win_proxy.send_event(UserEvent::MiniChildOpenNewWindow(ext_url));
            } else {
                open_external_in_default_browser(&ext_url);
            }
            NewWindowResponse::Deny
        })
        .build_as_child(window)
}

fn strip_native_params(url: &str) -> String {
    let Some((base, query)) = url.split_once('?') else {
        return url.to_string();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|kv| !kv.starts_with("native_win=") && !kv.starts_with("native_mac=") && !kv.starts_with("max="))
        .collect();
    if kept.is_empty() {
        base.to_string()
    } else {
        format!("{}?{}", base, kept.join("&"))
    }
}

fn notify_local_server_quit(url: &str) {
    let stripped = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
        .unwrap_or(url);
    let host_port = stripped.split(['/', '?']).next().unwrap_or("");
    if host_port.starts_with("127.0.0.1:") || host_port.starts_with("localhost:") {
        if let Ok(mut stream) = TcpStream::connect(host_port) {
            use std::io::Write;
            let _ = stream.set_write_timeout(Some(std::time::Duration::from_millis(180)));
            let req = format!(
                "POST /api/app-quit HTTP/1.1\r\nHost: {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                host_port
            );
            let _ = stream.write_all(req.as_bytes());
            let _ = stream.flush();
        }
    }
}

fn open_external_in_default_browser(url: &str) {
    if url.starts_with("https://") || url.starts_with("http://") {
        let _ = Command::new("/usr/bin/open")
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

/// When launched from inside `mdv.app/Contents/MacOS/mdv` (e.g. `.dmg` drag-and-drop into `/Applications`),
/// automatically expose `~/.local/bin/mdv` symlink so CLI usage works out of the box too.
pub fn ensure_app_bundle_cli_symlink() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    if !exe.to_string_lossy().contains(".app/Contents/MacOS/") {
        return;
    }
    let Some(home) = dirs::home_dir() else {
        return;
    };
    let bin_dir = home.join(".local").join("bin");
    if std::fs::create_dir_all(&bin_dir).is_err() {
        return;
    }
    let link_path = bin_dir.join("mdv");
    let needs_update = match std::fs::read_link(&link_path) {
        Ok(existing) => existing != exe,
        Err(_) => !link_path.exists(),
    };
    if needs_update {
        let _ = std::fs::remove_file(&link_path);
        let _ = std::os::unix::fs::symlink(&exe, &link_path);
    }
    let zshrc = home.join(".zshrc");
    if let Ok(raw) = std::fs::read_to_string(&zshrc) {
        if !raw.contains(".local/bin") {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(&zshrc) {
                let _ = writeln!(f, "\n# mdv CLI\nexport PATH=\"$HOME/.local/bin:$PATH\"");
            }
        }
    }
}

pub fn is_macos_bundle_or_root_cwd(cwd: &Path) -> bool {
    if cwd == Path::new("/") {
        return true;
    }
    let s = cwd.to_string_lossy();
    s == "/Applications" || s.starts_with("/Applications/") || s.contains(".app/Contents")
}

fn try_build_webview(
    window: &Window,
    data_dir: Option<PathBuf>,
    target_url: &str,
    init_script: &str,
    proxy: tao::event_loop::EventLoopProxy<UserEvent>,
) -> Result<WebView, wry::Error> {
    if let Some(ref dir) = data_dir {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut web_context = WebContext::new(data_dir);
    let ipc_handler = move |req: Request<String>| {
        let msg = req.body().as_str();
        match msg {
            "close" => {
                let _ = proxy.send_event(UserEvent::CloseWindow);
            }
            "force_close" => {
                let _ = proxy.send_event(UserEvent::ForceClose);
            }
            _ => {
                if let Some(rest) = msg.strip_prefix("errlog:") {
                    crate::error_log::log_ipc_payload("native-mac", rest);
                } else if let Some(rest) = msg.strip_prefix("title:") {
                    let _ = proxy.send_event(UserEvent::SetTitle(rest.to_string()));
                } else if let Some(fs_val) = msg.strip_prefix("fullscreen:") {
                    let on = fs_val.trim() == "1" || fs_val.trim().eq_ignore_ascii_case("true");
                    let _ = proxy.send_event(UserEvent::SetFullscreen(on));
                } else if let Some(cmd) = mini_webview::parse_mini_ipc_msg(msg) {
                    let _ = proxy.send_event(UserEvent::MiniBrowser(cmd));
                }
            }
        }
    };

    WebViewBuilder::new_with_web_context(&mut web_context)
        .with_url(target_url)
        .with_background_color((15, 17, 26, 255))
        .with_clipboard(true)
        .with_initialization_script(init_script)
        .with_ipc_handler(ipc_handler)
        .with_accept_first_mouse(true)
        .with_background_throttling(BackgroundThrottlingPolicy::Disabled)
        .with_new_window_req_handler(|ext_url, _| {
            open_external_in_default_browser(&ext_url);
            NewWindowResponse::Deny
        })
        .build(window)
}

pub fn run_native_window(
    url: &str,
    initial_title: &str,
    maximized: bool,
    notify_remote_quit: bool,
    stdin_cleanup: Option<PathBuf>,
) -> ! {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let icon = load_window_icon();

    let window = match WindowBuilder::new()
        .with_title(initial_title)
        .with_window_icon(icon)
        .with_inner_size(LogicalSize::new(1440.0, 900.0))
        .with_min_inner_size(LogicalSize::new(760.0, 480.0))
        .with_maximized(maximized)
        .build(&event_loop)
    {
        Ok(w) => w,
        Err(_) => {
            crate::launch_browser_window(&strip_native_params(url), true, maximized);
            std::process::exit(0);
        }
    };

    let init_script = r#"window.__MDV_NATIVE_MAC__ = true;
window.__MDV_NATIVE_MINI_WEBVIEW__ = true;
window.__MDV_CLIPBOARD_READY__ = true;"#;

    let target_url = url.to_string();
    let proxy = event_loop.create_proxy();
    let close_proxy = proxy.clone();
    let mini_proxy = proxy.clone();

    let webview = match try_build_webview(
        &window,
        wkwebview_data_dir(),
        &target_url,
        init_script,
        proxy.clone(),
    )
    .or_else(|e1| {
        crate::error_log::log_warn(
            "WKWEBVIEW_INIT_RETRY",
            "native-mac",
            &format!("Primary WKWebView profile init failed, retrying temp dir: {}", e1),
            None,
        );
        let fallback_dir = std::env::temp_dir().join(format!("mdv-wk-{}", std::process::id()));
        try_build_webview(&window, Some(fallback_dir), &target_url, init_script, proxy)
    }) {
        Ok(wv) => wv,
        Err(e2) => {
            crate::error_log::log_error(
                "WKWEBVIEW_INIT_FAILED",
                "native-mac",
                &format!("WKWebView unavailable, falling back to browser --app: {}", e2),
                None,
            );
            window.set_visible(false);
            drop(window);
            crate::launch_browser_window(&strip_native_params(&target_url), true, maximized);
            std::process::exit(0);
        }
    };

    window.set_visible(true);
    window.set_focus();

    let mut webview_opt = Some(webview);
    let mut mini_web_context = {
        let dir = mini_wkwebview_data_dir()
            .unwrap_or_else(|| std::env::temp_dir().join(format!("mdv-wk-mini-{}", std::process::id())));
        let _ = std::fs::create_dir_all(&dir);
        WebContext::new(Some(dir))
    };
    let mut mini_webview_opt: Option<WebView> = None;
    let mut mini_bounds = MiniViewportBounds::default();
    let mut mini_cinema_mode = true;
    let mut was_minimized = window.is_minimized();
    let mut closing_in_progress = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                let is_min = window.is_minimized();
                if was_minimized && !is_min {
                    if let Some(ref wv) = webview_opt {
                        let _ = wv.evaluate_script(
                            "if (window.__mdvOnNativeWindowRestore) window.__mdvOnNativeWindowRestore(true);",
                        );
                    }
                }
                was_minimized = is_min;
                if !is_min && mini_bounds.visible {
                    if let Some(ref wv) = webview_opt {
                        let _ = wv.evaluate_script(
                            "if (window.__mdvSyncNativeMiniBounds) window.__mdvSyncNativeMiniBounds();",
                        );
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => {
                let is_min = window.is_minimized();
                let from_min = was_minimized && !is_min;
                was_minimized = is_min;
                if !is_min {
                    if let Some(ref wv) = webview_opt {
                        let js = if from_min {
                            "if (window.__mdvOnNativeWindowRestore) window.__mdvOnNativeWindowRestore(true);"
                        } else {
                            "if (window.__mdvOnNativeWindowRestore) window.__mdvOnNativeWindowRestore(false);"
                        };
                        let _ = wv.evaluate_script(js);
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            }
            | Event::UserEvent(UserEvent::CloseWindow) => {
                if !closing_in_progress {
                    closing_in_progress = true;
                    window.set_visible(false);
                    if let Some(ref wv) = webview_opt {
                        let flush_js = "if (window.__mdvFlushBeforeNativeClose) { window.__mdvFlushBeforeNativeClose(); } else if (window.ipc && window.ipc.postMessage) { window.ipc.postMessage('force_close'); }";
                        if wv.evaluate_script(flush_js).is_ok() {
                            let fallback_proxy = close_proxy.clone();
                            let _ = std::thread::spawn(move || {
                                std::thread::sleep(std::time::Duration::from_millis(550));
                                let _ = fallback_proxy.send_event(UserEvent::ForceClose);
                            });
                            return;
                        }
                    }
                }
                let _ = mini_webview_opt.take();
                let _ = webview_opt.take();
                if let Some(ref tmp) = stdin_cleanup {
                    let _ = std::fs::remove_file(tmp);
                }
                if notify_remote_quit {
                    notify_local_server_quit(&target_url);
                }
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::ForceClose) => {
                let _ = mini_webview_opt.take();
                let _ = webview_opt.take();
                if let Some(ref tmp) = stdin_cleanup {
                    let _ = std::fs::remove_file(tmp);
                }
                if notify_remote_quit {
                    notify_local_server_quit(&target_url);
                }
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::SetTitle(title)) => {
                window.set_title(&title);
            }
            Event::UserEvent(UserEvent::SetFullscreen(on)) => {
                window.set_fullscreen(if on {
                    Some(Fullscreen::Borderless(None))
                } else {
                    None
                });
            }
            Event::UserEvent(UserEvent::MiniBrowser(cmd)) => match cmd {
                MiniBrowserCmd::SetBounds(b) => {
                    mini_bounds = b;
                    if let Some(ref mwv) = mini_webview_opt {
                        if !b.visible {
                            let _ = mwv.set_visible(false);
                        } else {
                            let rect = compute_mac_mini_rect(&window, &b);
                            let _ = mwv.set_bounds(rect);
                            let _ = mwv.set_visible(true);
                        }
                    }
                }
                MiniBrowserCmd::Navigate { cinema, url } => {
                    mini_cinema_mode = cinema;
                    if let Some(ref mwv) = mini_webview_opt {
                        let c_js = format!(
                            "if (window.__mdvSetCinemaMode) window.__mdvSetCinemaMode({});",
                            if cinema { "true" } else { "false" }
                        );
                        let _ = mwv.evaluate_script(&c_js);
                        let _ = mwv.load_url(&url);
                        if mini_bounds.visible {
                            let rect = compute_mac_mini_rect(&window, &mini_bounds);
                            let _ = mwv.set_bounds(rect);
                            let _ = mwv.set_visible(true);
                        }
                    } else {
                        let rect = compute_mac_mini_rect(&window, &mini_bounds);
                        let built = try_build_mini_webview(
                            &window,
                            &mut mini_web_context,
                            &url,
                            rect,
                            mini_bounds.visible,
                            cinema,
                            mini_proxy.clone(),
                        )
                        .or_else(|_| {
                            let fb = std::env::temp_dir()
                                .join(format!("mdv-wk-mini-fb-{}", std::process::id()));
                            let _ = std::fs::create_dir_all(&fb);
                            mini_web_context = WebContext::new(Some(fb));
                            try_build_mini_webview(
                                &window,
                                &mut mini_web_context,
                                &url,
                                rect,
                                mini_bounds.visible,
                                cinema,
                                mini_proxy.clone(),
                            )
                        });
                        match built {
                            Ok(mwv) => {
                                mini_webview_opt = Some(mwv);
                            }
                            Err(e2) => {
                                crate::error_log::log_error(
                                    "MINI_WKWEBVIEW_INIT_FAILED",
                                    "native-mac",
                                    &format!("Failed to initialize Mini Browser WKWebView: {}", e2),
                                    None,
                                );
                            }
                        }
                    }
                }
                MiniBrowserCmd::SetCinema(on) => {
                    mini_cinema_mode = on;
                    if let Some(ref mwv) = mini_webview_opt {
                        let js = format!(
                            "if (window.__mdvSetCinemaMode) window.__mdvSetCinemaMode({});",
                            if on { "true" } else { "false" }
                        );
                        let _ = mwv.evaluate_script(&js);
                    }
                }
                MiniBrowserCmd::Reload => {
                    if let Some(ref mwv) = mini_webview_opt {
                        let _ = mwv.reload();
                    }
                }
                MiniBrowserCmd::Back => {
                    if let Some(ref mwv) = mini_webview_opt {
                        let _ = mwv.go_back();
                    }
                }
                MiniBrowserCmd::Forward => {
                    if let Some(ref mwv) = mini_webview_opt {
                        let _ = mwv.go_forward();
                    }
                }
                MiniBrowserCmd::Close => {
                    mini_bounds.visible = false;
                    // Destroy child WKWebView & release its WebContent process completely when closed!
                    let _ = mini_webview_opt.take();
                    if let Some(ref wv) = webview_opt {
                        let _ = wv.focus();
                    }
                }
                MiniBrowserCmd::FocusMain => {
                    if let Some(ref wv) = webview_opt {
                        let _ = wv.focus();
                    }
                }
            },
            Event::UserEvent(UserEvent::MiniChildTopHover) => {
                if let Some(ref wv) = webview_opt {
                    let _ = wv.evaluate_script(
                        "if (window.__mdvOnMiniChildTopHover) window.__mdvOnMiniChildTopHover();",
                    );
                }
            }
            Event::UserEvent(UserEvent::MiniChildFullscreen(on)) => {
                if let Some(ref wv) = webview_opt {
                    let js = format!(
                        "if (window.__mdvOnMiniChildFullscreen) window.__mdvOnMiniChildFullscreen({});",
                        if on { "true" } else { "false" }
                    );
                    let _ = wv.evaluate_script(&js);
                }
            }
            Event::UserEvent(UserEvent::MiniChildEscape) => {
                if let Some(ref wv) = webview_opt {
                    let _ = wv.evaluate_script(
                        "if (window.__mdvOnMiniChildEscape) window.__mdvOnMiniChildEscape();",
                    );
                }
            }
            Event::UserEvent(UserEvent::MiniChildPageFinished) => {
                if let Some(ref mwv) = mini_webview_opt {
                    let js = format!(
                        "if (window.__mdvSetCinemaMode) window.__mdvSetCinemaMode({});",
                        if mini_cinema_mode { "true" } else { "false" }
                    );
                    let _ = mwv.evaluate_script(&js);
                }
            }
            Event::UserEvent(UserEvent::MiniChildOpenNewWindow(new_url)) => {
                if let Some(ref mwv) = mini_webview_opt {
                    let _ = mwv.load_url(&new_url);
                }
            }
            Event::UserEvent(UserEvent::MiniChildMeta { url, title }) => {
                if let Some(ref wv) = webview_opt {
                    let payload = serde_json::json!({
                        "url": url,
                        "title": title,
                    });
                    let js = format!(
                        "if (window.__mdvOnMiniChildMeta) window.__mdvOnMiniChildMeta({});",
                        payload
                    );
                    let _ = wv.evaluate_script(&js);
                }
            }
            _ => {}
        }
    });
}
