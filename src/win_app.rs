use crate::mini_webview::{self, MiniBrowserCmd, MiniViewportBounds};
use std::{
    ffi::OsStr,
    io::IsTerminal,
    net::TcpStream,
    os::windows::ffi::OsStrExt,
    path::PathBuf,
    process::{Command, Stdio},
    time::Instant,
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    platform::windows::WindowBuilderExtWindows,
    window::{Fullscreen, Icon, ResizeDirection, Window, WindowBuilder},
};
use webview2_com::{take_pwstr, Microsoft::Web::WebView2::Win32::*, ProcessFailedEventHandler};
use windows_core::{Interface, PWSTR};
use wry::{
    http::Request, MemoryUsageLevel, NewWindowResponse, PageLoadEvent, Rect, WebContext, WebView,
    WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows,
};

static ICON_64_RGBA: &[u8] = include_bytes!("../assets/icon-64.rgba");

const ATTACH_PARENT_PROCESS: u32 = 0xFFFFFFFF;
const ASFW_ANY: u32 = 0xFFFFFFFF;
const CREATE_NO_WINDOW: u32 = 0x08000000;
const STD_INPUT_HANDLE: u32 = (-10i32) as u32;
const FILE_TYPE_PIPE: u32 = 0x0003;
const INVALID_HANDLE_VALUE: isize = -1;
const MB_OK_ICONERROR: u32 = 0x00000010;

#[link(name = "kernel32")]
extern "system" {
    fn AttachConsole(dwProcessId: u32) -> i32;
    fn GetConsoleWindow() -> isize;
    fn GetStdHandle(nStdHandle: u32) -> isize;
    fn SetStdHandle(nStdHandle: u32, hHandle: isize) -> i32;
    fn GetFileType(hFile: isize) -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn AllowSetForegroundWindow(dwProcessId: u32) -> i32;
    fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, utype: u32) -> i32;
}

/// Attaches to the parent terminal console ONLY for foreground CLI invocations (`--help`, `--version`, etc.)
/// while preserving piped `stdin` (`Get-Content foo.md | mdv`) if present, so launching from Explorer /
/// Start Menu / WSL2 never flashes a black console window.
pub fn init_windows_process() {
    let is_gui_background = std::env::args().any(|a| {
        a == "--server-child"
            || a == "--apply-staged-update"
            || a == "--app-url"
            || a.starts_with("--app-url=")
    });
    if !is_gui_background {
        unsafe {
            let orig_stdin = GetStdHandle(STD_INPUT_HANDLE);
            let stdin_is_pipe = orig_stdin != 0
                && orig_stdin != INVALID_HANDLE_VALUE
                && GetFileType(orig_stdin) == FILE_TYPE_PIPE;
            if AttachConsole(ATTACH_PARENT_PROCESS) != 0 && stdin_is_pipe {
                let _ = SetStdHandle(STD_INPUT_HANDLE, orig_stdin);
            }
        }
    }
}

/// Returns true ONLY when `STD_INPUT_HANDLE` is an actual Win32 pipe (not NULL in GUI launches
/// and not an interactive console/PTY).
pub fn has_piped_stdin() -> bool {
    unsafe {
        let h = GetStdHandle(STD_INPUT_HANDLE);
        if h == 0 || h == INVALID_HANDLE_VALUE {
            return false;
        }
        if GetFileType(h) != FILE_TYPE_PIPE {
            return false;
        }
    }
    !std::io::stdin().is_terminal()
}

pub fn allow_foreground_activation(pid: Option<u32>) {
    unsafe {
        let _ = AllowSetForegroundWindow(pid.unwrap_or(ASFW_ANY));
    }
}

pub fn show_error_if_no_console(body: &str) {
    unsafe {
        if GetConsoleWindow() == 0 {
            let title: Vec<u16> = OsStr::new("mdv")
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let text: Vec<u16> = OsStr::new(body)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let _ = MessageBoxW(0, text.as_ptr(), title.as_ptr(), MB_OK_ICONERROR);
        }
    }
}

enum UserEvent {
    Minimize,
    ToggleMaximize,
    DragWindow,
    DragResize(ResizeDirection),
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
    RecoverCrashedWebView {
        is_mini: bool,
    },
    RecoverGpuCanvas,
    CloseWindow,
    ForceClose,
}

fn format_webview2_failed_kind(kind: COREWEBVIEW2_PROCESS_FAILED_KIND) -> &'static str {
    if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
        "BROWSER_PROCESS_EXITED"
    } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
        "RENDER_PROCESS_EXITED"
    } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE {
        "RENDER_PROCESS_UNRESPONSIVE"
    } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED {
        "FRAME_RENDER_PROCESS_EXITED"
    } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_UTILITY_PROCESS_EXITED {
        "UTILITY_PROCESS_EXITED"
    } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_SANDBOX_HELPER_PROCESS_EXITED {
        "SANDBOX_HELPER_PROCESS_EXITED"
    } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED {
        "GPU_PROCESS_EXITED"
    } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_PPAPI_PLUGIN_PROCESS_EXITED {
        "PPAPI_PLUGIN_PROCESS_EXITED"
    } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_PPAPI_BROKER_PROCESS_EXITED {
        "PPAPI_BROKER_PROCESS_EXITED"
    } else {
        "UNKNOWN_PROCESS_EXITED"
    }
}

fn format_webview2_failed_reason(reason: COREWEBVIEW2_PROCESS_FAILED_REASON) -> &'static str {
    if reason == COREWEBVIEW2_PROCESS_FAILED_REASON_UNEXPECTED {
        "UNEXPECTED"
    } else if reason == COREWEBVIEW2_PROCESS_FAILED_REASON_UNRESPONSIVE {
        "UNRESPONSIVE"
    } else if reason == COREWEBVIEW2_PROCESS_FAILED_REASON_TERMINATED {
        "TERMINATED"
    } else if reason == COREWEBVIEW2_PROCESS_FAILED_REASON_CRASHED {
        "CRASHED"
    } else if reason == COREWEBVIEW2_PROCESS_FAILED_REASON_LAUNCH_FAILED {
        "LAUNCH_FAILED"
    } else if reason == COREWEBVIEW2_PROCESS_FAILED_REASON_OUT_OF_MEMORY {
        "OUT_OF_MEMORY"
    } else if reason == COREWEBVIEW2_PROCESS_FAILED_REASON_PROFILE_DELETED {
        "PROFILE_DELETED"
    } else {
        "UNKNOWN"
    }
}

fn attach_webview2_process_failed_logger(
    wv: &WebView,
    webview_role: &'static str,
    is_mini: bool,
    proxy: tao::event_loop::EventLoopProxy<UserEvent>,
) {
    let core_wv = wv.webview();
    let mut token: i64 = 0;
    let _ = unsafe {
        core_wv.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_, args_opt| {
                let Some(args) = args_opt else {
                    return Ok(());
                };
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                let _ = args.ProcessFailedKind(&mut kind);
                let kind_name = format_webview2_failed_kind(kind);

                let mut reason_name = "UNAVAILABLE";
                let mut reason_raw: i32 = -1;
                let mut exit_code: i32 = 0;
                let mut process_desc = String::new();
                let mut failure_module = String::new();

                if let Ok(args2) = args.cast::<ICoreWebView2ProcessFailedEventArgs2>() {
                    let mut reason = COREWEBVIEW2_PROCESS_FAILED_REASON::default();
                    if args2.Reason(&mut reason).is_ok() {
                        reason_name = format_webview2_failed_reason(reason);
                        reason_raw = reason.0;
                    }
                    let _ = args2.ExitCode(&mut exit_code);
                    let mut desc_pw = PWSTR::null();
                    if args2.ProcessDescription(&mut desc_pw).is_ok() && !desc_pw.is_null() {
                        process_desc = take_pwstr(desc_pw);
                    }
                }
                if let Ok(args3) = args.cast::<ICoreWebView2ProcessFailedEventArgs3>() {
                    let mut mod_pw = PWSTR::null();
                    if args3.FailureSourceModulePath(&mut mod_pw).is_ok() && !mod_pw.is_null() {
                        failure_module = take_pwstr(mod_pw);
                    }
                }

                let exit_hex = format!("0x{:08X}", exit_code as u32);
                let severity = if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                    || kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                {
                    "CRITICAL"
                } else {
                    "ERROR"
                };
                let msg = format!(
                    "WebView2 [{}] ProcessFailed: kind={} reason={} exit={} ({})",
                    webview_role, kind_name, reason_name, exit_hex, exit_code
                );
                crate::error_log::log_entry(
                    severity,
                    "WEBVIEW2_PROCESS_FAILED",
                    "native-win",
                    &msg,
                    Some(serde_json::json!({
                        "webview": webview_role,
                        "kind": kind_name,
                        "kindCode": kind.0,
                        "reason": reason_name,
                        "reasonCode": reason_raw,
                        "exitCode": exit_code,
                        "exitCodeHex": exit_hex,
                        "processDescription": process_desc,
                        "failureSourceModulePath": failure_module,
                    })),
                );

                if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                    || kind == COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED
                {
                    let _ = proxy.send_event(UserEvent::RecoverCrashedWebView { is_mini });
                } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED {
                    let gpu_proxy = proxy.clone();
                    let _ = std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(220));
                        let _ = gpu_proxy.send_event(UserEvent::RecoverGpuCanvas);
                    });
                }
                Ok(())
            })),
            &mut token,
        )
    };
}

fn load_window_icon() -> Option<Icon> {
    Icon::from_rgba(ICON_64_RGBA.to_vec(), 64, 64).ok()
}

fn webview2_data_dir() -> Option<PathBuf> {
    std::env::var("LOCALAPPDATA")
        .ok()
        .map(|base| PathBuf::from(base).join("mdv").join("webview2"))
}

fn mini_webview2_data_dir() -> Option<PathBuf> {
    std::env::var("LOCALAPPDATA")
        .ok()
        .map(|base| PathBuf::from(base).join("mdv").join("webview2-mini"))
}

fn compute_win_mini_rect(window: &Window, b: &MiniViewportBounds) -> Rect {
    let client = window.inner_size();
    let (px, py, pw, ph) = mini_webview::compute_physical_pixel_rect(
        b,
        client.width,
        client.height,
        window.scale_factor(),
    );
    Rect {
        position: wry::dpi::PhysicalPosition::new(px, py).into(),
        size: wry::dpi::PhysicalSize::new(pw, ph).into(),
    }
}

fn try_build_mini_webview(
    window: &Window,
    main_webview: Option<&WebView>,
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

    // Share the main WebView2 `ICoreWebView2Environment` with an isolated `"mini"` profile so
    // both WebViews share ONE Chromium GPU process & Viz compositor queue (avoiding dual-GPU-process
    // DXGI/DWM contention that slows down terminal 2D Canvas rendering) while keeping cookies,
    // storage, cache, and cross-origin site-isolated renderer processes completely separated!
    let builder = if let Some(main_wv) = main_webview {
        WebViewBuilder::new()
            .with_environment(main_wv.environment())
            .with_profile_name("mini")
    } else {
        WebViewBuilder::new_with_web_context(web_context)
    };

    builder
        .with_url(initial_url)
        .with_bounds(bounds)
        .with_visible(visible)
        .with_autoplay(true)
        .with_clipboard(true)
        .with_focused(false)
        .with_background_color((8, 10, 15, 255))
        .with_user_agent(mini_webview::WIN_CHROME_USER_AGENT)
        .with_browser_accelerator_keys(true)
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
                        crate::error_log::log_ipc_payload("native-win-mini", err_json);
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

fn strip_native_win_params(url: &str) -> String {
    let Some((base, query)) = url.split_once('?') else {
        return url.to_string();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|kv| !kv.starts_with("native_win=") && !kv.starts_with("max="))
        .collect();
    if kept.is_empty() {
        base.to_string()
    } else {
        format!("{}?{}", base, kept.join("&"))
    }
}

fn parse_resize_dir(code: &str) -> Option<ResizeDirection> {
    match code {
        "N" => Some(ResizeDirection::North),
        "S" => Some(ResizeDirection::South),
        "E" => Some(ResizeDirection::East),
        "W" => Some(ResizeDirection::West),
        "NE" => Some(ResizeDirection::NorthEast),
        "NW" => Some(ResizeDirection::NorthWest),
        "SE" => Some(ResizeDirection::SouthEast),
        "SW" => Some(ResizeDirection::SouthWest),
        _ => None,
    }
}

fn notify_local_server_quit(url: &str) {
    // Parse host:port from http://127.0.0.1:<port>...
    let stripped = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
        .unwrap_or(url);
    let host_port = stripped.split(['/', '?']).next().unwrap_or("");
    if host_port.starts_with("127.0.0.1:") || host_port.starts_with("localhost:") {
        if let Ok(mut stream) = TcpStream::connect(host_port) {
            use std::io::Write;
            let _ = stream.set_write_timeout(Some(std::time::Duration::from_millis(150)));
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
    use std::os::windows::process::CommandExt;
    if url.starts_with("https://") || url.starts_with("http://") {
        let _ = Command::new("cmd")
            .args(["/c", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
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
            "minimize" => {
                let _ = proxy.send_event(UserEvent::Minimize);
            }
            "toggle_maximize" => {
                let _ = proxy.send_event(UserEvent::ToggleMaximize);
            }
            "drag" => {
                let _ = proxy.send_event(UserEvent::DragWindow);
            }
            "close" => {
                let _ = proxy.send_event(UserEvent::CloseWindow);
            }
            "force_close" => {
                let _ = proxy.send_event(UserEvent::ForceClose);
            }
            _ => {
                if let Some(rest) = msg.strip_prefix("errlog:") {
                    crate::error_log::log_ipc_payload("native-win", rest);
                } else if let Some(rest) = msg.strip_prefix("title:") {
                    let _ = proxy.send_event(UserEvent::SetTitle(rest.to_string()));
                } else if let Some(fs_val) = msg.strip_prefix("fullscreen:") {
                    let on = fs_val.trim() == "1" || fs_val.trim().eq_ignore_ascii_case("true");
                    let _ = proxy.send_event(UserEvent::SetFullscreen(on));
                } else if let Some(dir_code) = msg.strip_prefix("resize:") {
                    if let Some(dir) = parse_resize_dir(dir_code) {
                        let _ = proxy.send_event(UserEvent::DragResize(dir));
                    }
                } else if let Some(cmd) = mini_webview::parse_mini_ipc_msg(msg) {
                    let _ = proxy.send_event(UserEvent::MiniBrowser(cmd));
                }
            }
        }
    };

    WebViewBuilder::new_with_web_context(&mut web_context)
        .with_url(target_url)
        .with_background_color((15, 17, 26, 255))
        .with_autoplay(true)
        .with_clipboard(true)
        .with_browser_accelerator_keys(false)
        .with_initialization_script(init_script)
        .with_ipc_handler(ipc_handler)
        .with_accept_first_mouse(true)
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
        .with_window_icon(icon.clone())
        .with_taskbar_icon(icon)
        .with_decorations(false)
        .with_undecorated_shadow(true)
        .with_inner_size(LogicalSize::new(1440.0, 900.0))
        .with_min_inner_size(LogicalSize::new(760.0, 480.0))
        .with_maximized(maximized)
        .build(&event_loop)
    {
        Ok(w) => w,
        Err(_) => {
            crate::launch_browser_window(&strip_native_win_params(url), true, maximized);
            std::process::exit(0);
        }
    };

    let init_script = format!(
        r#"window.__MDV_NATIVE_WIN__ = true;
window.__MDV_NATIVE_MINI_WEBVIEW__ = true;
window.__MDV_CLIPBOARD_READY__ = true;
window.__MDV_WIN_MAXIMIZED__ = {max_bool};
(function applyMdvWinState() {{
  if (document.documentElement) {{
    document.documentElement.classList.add('is-native-win');
    document.documentElement.setAttribute('data-win-maximized', window.__MDV_WIN_MAXIMIZED__ ? 'true' : 'false');
  }} else {{
    document.addEventListener('DOMContentLoaded', applyMdvWinState, {{ once: true }});
  }}
}})();"#,
        max_bool = if maximized { "true" } else { "false" }
    );

    let target_url = url.to_string();
    let proxy = event_loop.create_proxy();
    let close_proxy = proxy.clone();
    let mini_proxy = proxy.clone();

    let crash_proxy = proxy.clone();
    let webview = match try_build_webview(
        &window,
        webview2_data_dir(),
        &target_url,
        &init_script,
        proxy.clone(),
    )
    .or_else(|e1| {
        crate::error_log::log_warn(
            "WEBVIEW2_INIT_RETRY",
            "native-win",
            &format!("Primary WebView2 profile init failed, retrying temp dir: {}", e1),
            None,
        );
        let fallback_dir = std::env::temp_dir().join(format!("mdv-wv2-{}", std::process::id()));
        try_build_webview(&window, Some(fallback_dir), &target_url, &init_script, proxy)
    }) {
        Ok(wv) => wv,
        Err(e2) => {
            crate::error_log::log_error(
                "WEBVIEW2_INIT_FAILED",
                "native-win",
                &format!("WebView2 unavailable, falling back to browser --app: {}", e2),
                None,
            );
            // Microsoft Edge WebView2 Runtime missing or unavailable: fall back cleanly to Chromium/Edge --app
            window.set_visible(false);
            drop(window);
            crate::launch_browser_window(&strip_native_win_params(&target_url), true, maximized);
            std::process::exit(0);
        }
    };
    attach_webview2_process_failed_logger(&webview, "main", false, crash_proxy);

    window.set_visible(true);
    window.set_focus();
    let _ = webview.focus();

    let mut webview_opt = Some(webview);
    let mut mini_web_context = {
        let dir = mini_webview2_data_dir()
            .unwrap_or_else(|| std::env::temp_dir().join(format!("mdv-wv2-mini-{}", std::process::id())));
        let _ = std::fs::create_dir_all(&dir);
        WebContext::new(Some(dir))
    };
    let mut mini_webview_opt: Option<WebView> = None;
    let mut mini_bounds = MiniViewportBounds::default();
    let mut mini_cinema_mode = true;
    let mut last_max = window.is_maximized();
    let mut was_minimized = window.is_minimized();
    let mut closing_in_progress = false;
    let mut crash_reload_times: Vec<Instant> = Vec::new();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                let is_min = window.is_minimized();
                let restored_from_min = was_minimized && !is_min;
                was_minimized = is_min;
                let is_max = window.is_maximized();
                if is_max != last_max || restored_from_min {
                    last_max = is_max;
                    if let Some(ref wv) = webview_opt {
                        let js = format!(
                            "window.__MDV_WIN_MAXIMIZED__ = {b}; if (document.documentElement) document.documentElement.setAttribute('data-win-maximized', '{s}');{restore_call}",
                            b = if is_max { "true" } else { "false" },
                            s = if is_max { "true" } else { "false" },
                            restore_call = if restored_from_min {
                                " if (window.__mdvOnNativeWindowRestore) window.__mdvOnNativeWindowRestore(true);"
                            } else {
                                ""
                            }
                        );
                        let _ = wv.evaluate_script(&js);
                    }
                }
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
                        // Move Win32 keyboard focus directly into WebView2's child HWND immediately so
                        // `Win+V` (Windows Clipboard History) and `Win+.` synthesized keystrokes reach xterm/inputs!
                        let _ = wv.focus();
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
            Event::UserEvent(ue) => match ue {
                UserEvent::Minimize => window.set_minimized(true),
                UserEvent::ToggleMaximize => {
                    let next = !window.is_maximized();
                    window.set_maximized(next);
                }
                UserEvent::DragWindow => {
                    let _ = window.drag_window();
                }
                UserEvent::DragResize(dir) => {
                    let _ = window.drag_resize_window(dir);
                }
                UserEvent::SetTitle(title) => {
                    window.set_title(&title);
                }
                UserEvent::SetFullscreen(on) => {
                    window.set_fullscreen(if on {
                        Some(Fullscreen::Borderless(None))
                    } else {
                        None
                    });
                }
                UserEvent::MiniBrowser(cmd) => match cmd {
                    MiniBrowserCmd::SetBounds(b) => {
                        let prev_parked = mini_bounds.parked;
                        mini_bounds = b;
                        if let Some(ref mwv) = mini_webview_opt {
                            if !b.visible {
                                let _ = mwv.set_visible(false);
                                let _ = mwv.set_memory_usage_level(MemoryUsageLevel::Low);
                            } else {
                                if b.parked != prev_parked {
                                    let _ = mwv.set_memory_usage_level(if b.parked {
                                        MemoryUsageLevel::Low
                                    } else {
                                        MemoryUsageLevel::Normal
                                    });
                                }
                                let rect = compute_win_mini_rect(&window, &b);
                                let _ = mwv.set_bounds(rect);
                                let _ = mwv.set_visible(true);
                            }
                        }
                    }
                    MiniBrowserCmd::Navigate { cinema, url } => {
                        mini_cinema_mode = cinema;
                        if let Some(ref mwv) = mini_webview_opt {
                            let _ = mwv.set_memory_usage_level(if mini_bounds.parked {
                                MemoryUsageLevel::Low
                            } else {
                                MemoryUsageLevel::Normal
                            });
                            let c_js = format!(
                                "if (window.__mdvSetCinemaMode) window.__mdvSetCinemaMode({});",
                                if cinema { "true" } else { "false" }
                            );
                            let _ = mwv.evaluate_script(&c_js);
                            let _ = mwv.load_url(&url);
                            if mini_bounds.visible {
                                let rect = compute_win_mini_rect(&window, &mini_bounds);
                                let _ = mwv.set_bounds(rect);
                                let _ = mwv.set_visible(true);
                            }
                        } else {
                            let rect = compute_win_mini_rect(&window, &mini_bounds);
                            let built = try_build_mini_webview(
                                &window,
                                webview_opt.as_ref(),
                                &mut mini_web_context,
                                &url,
                                rect,
                                mini_bounds.visible,
                                cinema,
                                mini_proxy.clone(),
                            )
                            .or_else(|e1| {
                                crate::error_log::log_warn(
                                    "MINI_WEBVIEW2_INIT_RETRY",
                                    "native-win",
                                    &format!("Mini WebView2 shared-env init failed, retrying dedicated WebContext: {}", e1),
                                    None,
                                );
                                let fb = std::env::temp_dir()
                                    .join(format!("mdv-wv2-mini-fb-{}", std::process::id()));
                                let _ = std::fs::create_dir_all(&fb);
                                mini_web_context = WebContext::new(Some(fb));
                                try_build_mini_webview(
                                    &window,
                                    None,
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
                                    attach_webview2_process_failed_logger(
                                        &mwv,
                                        "mini-browser",
                                        true,
                                        mini_proxy.clone(),
                                    );
                                    if mini_bounds.parked {
                                        let _ = mwv.set_memory_usage_level(MemoryUsageLevel::Low);
                                    }
                                    mini_webview_opt = Some(mwv);
                                }
                                Err(e2) => {
                                    crate::error_log::log_error(
                                        "MINI_WEBVIEW2_INIT_FAILED",
                                        "native-win",
                                        &format!("Failed to initialize Mini Browser WebView2: {}", e2),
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
                        // Completely drop & destroy the child WebView HWND + renderer process when closed!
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
                UserEvent::MiniChildTopHover => {
                    if let Some(ref wv) = webview_opt {
                        let _ = wv.evaluate_script(
                            "if (window.__mdvOnMiniChildTopHover) window.__mdvOnMiniChildTopHover();",
                        );
                    }
                }
                UserEvent::MiniChildFullscreen(on) => {
                    if let Some(ref wv) = webview_opt {
                        let js = format!(
                            "if (window.__mdvOnMiniChildFullscreen) window.__mdvOnMiniChildFullscreen({});",
                            if on { "true" } else { "false" }
                        );
                        let _ = wv.evaluate_script(&js);
                    }
                }
                UserEvent::MiniChildEscape => {
                    if let Some(ref wv) = webview_opt {
                        let _ = wv.evaluate_script(
                            "if (window.__mdvOnMiniChildEscape) window.__mdvOnMiniChildEscape();",
                        );
                    }
                }
                UserEvent::MiniChildPageFinished => {
                    if let Some(ref mwv) = mini_webview_opt {
                        let js = format!(
                            "if (window.__mdvSetCinemaMode) window.__mdvSetCinemaMode({});",
                            if mini_cinema_mode { "true" } else { "false" }
                        );
                        let _ = mwv.evaluate_script(&js);
                    }
                }
                UserEvent::MiniChildOpenNewWindow(new_url) => {
                    if let Some(ref mwv) = mini_webview_opt {
                        let _ = mwv.load_url(&new_url);
                    }
                }
                UserEvent::MiniChildMeta { url, title } => {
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
                UserEvent::RecoverCrashedWebView { is_mini } => {
                    let now = Instant::now();
                    crash_reload_times
                        .retain(|t| now.duration_since(*t) < std::time::Duration::from_secs(25));
                    if crash_reload_times.len() < 3 {
                        crash_reload_times.push(now);
                        if is_mini {
                            if let Some(ref mwv) = mini_webview_opt {
                                let _ = mwv.reload();
                            }
                        } else if let Some(ref wv) = webview_opt {
                            crate::error_log::log_warn(
                                "WEBVIEW2_AUTO_RELOAD",
                                "native-win",
                                "Auto-reloading main WebView2 after renderer crash to recover live PTY sessions",
                                None,
                            );
                            let _ = wv.reload();
                        }
                    } else {
                        crate::error_log::log_error(
                            "WEBVIEW2_RELOAD_THROTTLED",
                            "native-win",
                            "Skipped WebView2 auto-reload because >=3 crashes occurred within 25s",
                            Some(serde_json::json!({ "isMini": is_mini })),
                        );
                    }
                }
                UserEvent::RecoverGpuCanvas => {
                    if let Some(ref wv) = webview_opt {
                        let _ = wv.evaluate_script(
                            "if (window.__mdvRecoverAfterGpuReset) { window.__mdvRecoverAfterGpuReset(); } else if (window.__mdvOnNativeWindowRestore) { window.__mdvOnNativeWindowRestore(true); }",
                        );
                    }
                }
                UserEvent::CloseWindow | UserEvent::ForceClose => {}
            },
            _ => {}
        }
    });
}
