use crate::mini_webview::{self, MiniBrowserCmd, MiniViewportBounds};
use objc2::{
    define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, Sel},
    sel, DefinedClass, MainThreadMarker, MainThreadOnly,
};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSEventModifierFlags, NSMenu, NSMenuItem,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSString};
use std::{
    net::TcpStream,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tao::{
    dpi::LogicalSize,
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Fullscreen, Icon, Window, WindowBuilder},
};
use wry::{
    http::Request, BackgroundThrottlingPolicy, NewWindowResponse, PageLoadEvent, Rect, WebContext,
    WebView, WebViewBuilder,
};

static ICON_64_RGBA: &[u8] = include_bytes!("../assets/icon-64.rgba");
static MACOS_INFO_PLIST_TEMPLATE: &str = include_str!("../installer/macos/Info.plist");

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

/// Marks a headless daemon process (`--server-child`) as strictly background-only so
/// macOS WindowServer never considers the detached HTTP/PTY server for Dock or Menu Bar ownership.
pub fn mark_process_background_only() {
    if let Some(mtm) = MainThreadMarker::new() {
        let ns_app = NSApplication::sharedApplication(mtm);
        let _ = ns_app.setActivationPolicy(NSApplicationActivationPolicy::Prohibited);
    }
}

struct MenuTargetIvars {
    close_proxy: tao::event_loop::EventLoopProxy<UserEvent>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MdvMacMenuTarget"]
    #[ivars = MenuTargetIvars]
    struct MdvMacMenuTarget;

    unsafe impl NSObjectProtocol for MdvMacMenuTarget {}

    impl MdvMacMenuTarget {
        #[unsafe(method(requestQuit:))]
        fn request_quit(&self, _sender: Option<&AnyObject>) {
            let _ = self.ivars().close_proxy.send_event(UserEvent::CloseWindow);
        }
    }
);

impl MdvMacMenuTarget {
    fn new(
        mtm: MainThreadMarker,
        close_proxy: tao::event_loop::EventLoopProxy<UserEvent>,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(MenuTargetIvars { close_proxy });
        unsafe { msg_send![super(this), init] }
    }
}

fn build_menu_item(
    mtm: MainThreadMarker,
    title: &str,
    action: Option<Sel>,
    key_eq: &str,
) -> Retained<NSMenuItem> {
    let ns_title = NSString::from_str(title);
    let ns_key = NSString::from_str(key_eq);
    unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &ns_title,
            action,
            &ns_key,
        )
    }
}

/// Installs a native macOS `NSMenu` bar (`mdv` + `Edición` + `Ventana`) on `NSApp`.
///
/// NOTE: `tao 0.38` does NOT set `[NSApp mainMenu]` at all (`mainMenu == nil`), which leaves
/// the macOS top `` menu bar stuck displaying the previous/minimized application's name and
/// unresponsive to clicks.
/// We bind `Edición -> Pegar` (`paste:`, `⌘V`), `Cortar` (`cut:`, `⌘X`), `Deshacer` (`undo:`, `⌘Z`),
/// and `Rehacer` (`redo:`, `⇧⌘Z`) so `WKWebView` reliably receives native `paste` DOM events with
/// `clipboardData` (both in xterm.js and in `<input>`/`<textarea>`/mini-browser) with zero Safari
/// Paste popup. We intentionally keep `⌘C`/`⌘A`/`⌘W`/`⌘T`/`⌘N`/`⌘K` unbound in `NSMenu` so
/// xterm.js canvas selection and terminal shortcuts stay handled directly in JS.
fn install_macos_main_menu(
    close_proxy: tao::event_loop::EventLoopProxy<UserEvent>,
) -> Option<Retained<MdvMacMenuTarget>> {
    let mtm = MainThreadMarker::new()?;
    let ns_app = NSApplication::sharedApplication(mtm);
    let menu_target = MdvMacMenuTarget::new(mtm, close_proxy);

    let empty = NSString::from_str("");
    let menubar = NSMenu::initWithTitle(NSMenu::alloc(mtm), &empty);

    // 1. Application menu (`mdv`)
    let app_menu_root = build_menu_item(mtm, "mdv", None, "");
    let app_menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str("mdv"));

    let about_item = build_menu_item(
        mtm,
        "Acerca de mdv",
        Some(sel!(orderFrontStandardAboutPanel:)),
        "",
    );
    app_menu.addItem(&about_item);
    app_menu.addItem(&NSMenuItem::separatorItem(mtm));

    let hide_item = build_menu_item(mtm, "Ocultar mdv", Some(sel!(hide:)), "h");
    app_menu.addItem(&hide_item);

    let hide_others_item =
        build_menu_item(mtm, "Ocultar otros", Some(sel!(hideOtherApplications:)), "h");
    hide_others_item.setKeyEquivalentModifierMask(
        NSEventModifierFlags::Command | NSEventModifierFlags::Option,
    );
    app_menu.addItem(&hide_others_item);

    let show_all_item = build_menu_item(
        mtm,
        "Mostrar todo",
        Some(sel!(unhideAllApplications:)),
        "",
    );
    app_menu.addItem(&show_all_item);
    app_menu.addItem(&NSMenuItem::separatorItem(mtm));

    let quit_item = build_menu_item(mtm, "Salir de mdv", Some(sel!(requestQuit:)), "q");
    let target_obj: &AnyObject = &menu_target;
    unsafe {
        quit_item.setTarget(Some(target_obj));
    }
    app_menu.addItem(&quit_item);

    app_menu_root.setSubmenu(Some(&app_menu));
    menubar.addItem(&app_menu_root);

    // 2. Edit menu (`Edición`) — required by macOS WKWebView responder chain for `⌘V` (`paste:`)
    let edit_menu_root = build_menu_item(mtm, "Edición", None, "");
    let edit_menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str("Edición"));

    let undo_item = build_menu_item(mtm, "Deshacer", Some(sel!(undo:)), "z");
    edit_menu.addItem(&undo_item);

    let redo_item = build_menu_item(mtm, "Rehacer", Some(sel!(redo:)), "Z");
    redo_item.setKeyEquivalentModifierMask(
        NSEventModifierFlags::Command | NSEventModifierFlags::Shift,
    );
    edit_menu.addItem(&redo_item);
    edit_menu.addItem(&NSMenuItem::separatorItem(mtm));

    let cut_item = build_menu_item(mtm, "Cortar", Some(sel!(cut:)), "x");
    edit_menu.addItem(&cut_item);

    let paste_item = build_menu_item(mtm, "Pegar", Some(sel!(paste:)), "v");
    edit_menu.addItem(&paste_item);

    edit_menu_root.setSubmenu(Some(&edit_menu));
    menubar.addItem(&edit_menu_root);

    // 3. Window menu (`Ventana`)
    let win_menu_root = build_menu_item(mtm, "Ventana", None, "");
    let win_menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str("Ventana"));

    let min_item = build_menu_item(mtm, "Minimizar", Some(sel!(performMiniaturize:)), "m");
    win_menu.addItem(&min_item);

    let zoom_item = build_menu_item(mtm, "Zoom", Some(sel!(performZoom:)), "");
    win_menu.addItem(&zoom_item);
    win_menu.addItem(&NSMenuItem::separatorItem(mtm));

    let front_item = build_menu_item(
        mtm,
        "Traer todo al frente",
        Some(sel!(arrangeInFront:)),
        "",
    );
    win_menu.addItem(&front_item);

    win_menu_root.setSubmenu(Some(&win_menu));
    menubar.addItem(&win_menu_root);

    ns_app.setMainMenu(Some(&menubar));
    ns_app.setWindowsMenu(Some(&win_menu));

    Some(menu_target)
}

/// Activates `mdv` as the foreground regular GUI app AFTER `applicationDidFinishLaunching:`.
/// Calling `activateIgnoringOtherApps` or `window.set_focus()` *before* `applicationDidFinishLaunching:`
/// leaves the macOS top menu bar unresponsive; always run this from `StartCause::Init` / `Event::Reopen`.
fn activate_macos_foreground_app(window: &Window) {
    if let Some(mtm) = MainThreadMarker::new() {
        let ns_app = NSApplication::sharedApplication(mtm);
        let _ = ns_app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        NSMenu::setMenuBarVisible(true, mtm);
        unsafe {
            let responds: bool = msg_send![&*ns_app, respondsToSelector: sel!(activate)];
            if responds {
                ns_app.activate();
            }
        }
        #[allow(deprecated)]
        ns_app.activateIgnoringOtherApps(true);
    }
    window.set_focus();
}

fn enclosing_app_bundle(exe: &Path) -> Option<PathBuf> {
    let macos_dir = exe.parent()?;
    if macos_dir.file_name().and_then(|n| n.to_str()) != Some("MacOS") {
        return None;
    }
    let contents_dir = macos_dir.parent()?;
    if contents_dir.file_name().and_then(|n| n.to_str()) != Some("Contents") {
        return None;
    }
    let app_dir = contents_dir.parent()?;
    let is_app = app_dir
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("app"))
        .unwrap_or(false);
    if is_app && contents_dir.join("Info.plist").is_file() {
        Some(app_dir.to_path_buf())
    } else {
        None
    }
}

/// Resolves the `.app` bundle containing the current executable, or auto-materializes/updates
/// `~/Applications/mdv.app` when `mdv` was installed as a standalone CLI binary (`cargo install`,
/// `tar.gz`, etc.) so LaunchServices (`/usr/bin/open -n -a`) always activates a real `APPL` bundle
/// with a valid `Info.plist` and functional macOS Menu Bar.
fn resolve_or_ensure_app_bundle() -> Option<PathBuf> {
    let self_exe = std::env::current_exe().ok()?;
    let canonical_exe = std::fs::canonicalize(&self_exe).unwrap_or(self_exe);
    if let Some(existing_bundle) = enclosing_app_bundle(&canonical_exe) {
        return Some(existing_bundle);
    }

    let base_apps_dir = dirs::home_dir()
        .map(|h| h.join("Applications"))
        .or_else(|| dirs::data_local_dir().map(|d| d.join("mdv")))?;
    let app_dir = base_apps_dir.join("mdv.app");
    let contents_dir = app_dir.join("Contents");
    let macos_dir = contents_dir.join("MacOS");
    let resources_dir = contents_dir.join("Resources");
    std::fs::create_dir_all(&macos_dir).ok()?;
    let _ = std::fs::create_dir_all(&resources_dir);

    let plist_path = contents_dir.join("Info.plist");
    let expected_plist =
        MACOS_INFO_PLIST_TEMPLATE.replace("__APP_VERSION__", env!("CARGO_PKG_VERSION"));
    let plist_changed = match std::fs::read_to_string(&plist_path) {
        Ok(cur) => cur != expected_plist,
        Err(_) => true,
    };
    if plist_changed {
        std::fs::write(&plist_path, expected_plist).ok()?;
    }

    let bundle_bin = macos_dir.join("mdv");
    let src_meta = std::fs::metadata(&canonical_exe).ok()?;
    let bin_needs_sync = match std::fs::metadata(&bundle_bin) {
        Ok(dst_meta) => {
            dst_meta.len() != src_meta.len()
                || src_meta
                    .modified()
                    .ok()
                    .zip(dst_meta.modified().ok())
                    .map(|(src_t, dst_t)| src_t > dst_t)
                    .unwrap_or(false)
        }
        Err(_) => true,
    };

    if bin_needs_sync {
        let tmp_bin = macos_dir.join(format!(".mdv.sync.{}", std::process::id()));
        std::fs::copy(&canonical_exe, &tmp_bin).ok()?;
        let _ = std::fs::set_permissions(&tmp_bin, std::fs::Permissions::from_mode(0o755));
        if std::fs::rename(&tmp_bin, &bundle_bin).is_err() {
            let _ = std::fs::remove_file(&tmp_bin);
            return None;
        }
    }

    if plist_changed || bin_needs_sync {
        let _ = Command::new("/usr/bin/xattr")
            .arg("-cr")
            .arg(&app_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = Command::new("/usr/bin/codesign")
            .args(["--force", "--deep", "--sign", "-"])
            .arg(&app_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    Some(app_dir)
}

/// Spawns the native macOS GUI window via LaunchServices (`/usr/bin/open -n -a <mdv.app> --args ...`)
/// so WindowServer grants official foreground activation and Menu Bar ownership even when launched
/// from a background `--server-child` daemon or CLI terminal.
pub fn spawn_native_window_process(native_url: &str, maximized: bool) -> bool {
    if Path::new("/usr/bin/open").is_file() {
        if let Some(app_bundle) = resolve_or_ensure_app_bundle() {
            let mut open_cmd = Command::new("/usr/bin/open");
            open_cmd
                .arg("-n")
                .arg("-a")
                .arg(&app_bundle)
                .arg("--args")
                .arg("--app-url")
                .arg(native_url);
            if !maximized {
                open_cmd.arg("--windowed");
            }
            open_cmd
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            if open_cmd.status().map(|s| s.success()).unwrap_or(false) {
                return true;
            }
        }
    }

    if let Ok(self_exe) = std::env::current_exe() {
        let mut cmd = Command::new(self_exe);
        cmd.arg("--app-url").arg(native_url);
        if !maximized {
            cmd.arg("--windowed");
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if cmd.spawn().is_ok() {
            return true;
        }
    }

    false
}

/// When launched from inside `mdv.app/Contents/MacOS/mdv` (e.g. `.dmg` drag-and-drop into `/Applications`),
/// automatically expose `~/.local/bin/mdv` symlink so CLI usage works out of the box too.
pub fn ensure_app_bundle_cli_symlink() {
    if std::env::args().any(|a| a == "--server-child" || a == "--app-url" || a.starts_with("--app-url=")) {
        return;
    }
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
    let proxy = event_loop.create_proxy();
    let close_proxy = proxy.clone();
    let mini_proxy = proxy.clone();
    let menu_target = install_macos_main_menu(close_proxy.clone());
    let icon = load_window_icon();

    // Keep the window invisible until `StartCause::Init` (`applicationDidFinishLaunching:`):
    // showing or focusing an `NSWindow` before `tao` finishes `applicationDidFinishLaunching:`
    // triggers premature `activateIgnoringOtherApps(true)` and freezes the macOS top menu bar!
    let window = match WindowBuilder::new()
        .with_title(initial_title)
        .with_window_icon(icon)
        .with_inner_size(LogicalSize::new(1440.0, 900.0))
        .with_min_inner_size(LogicalSize::new(760.0, 480.0))
        .with_maximized(maximized)
        .with_visible(false)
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
        let _keep_menu_target = &menu_target;
        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(StartCause::Init) => {
                window.set_visible(true);
                if maximized {
                    window.set_maximized(true);
                }
                activate_macos_foreground_app(&window);
            }
            Event::Reopen { .. } => {
                if window.is_minimized() {
                    window.set_minimized(false);
                }
                window.set_visible(true);
                activate_macos_foreground_app(&window);
            }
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
