use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use crate::AppState;

const BROWSER_CACHE_TTL: Duration = Duration::from_secs(30);

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BrowserInfo {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub supports_private: bool,
    pub is_default_fallback: bool,
}

#[derive(Clone, Debug)]
enum BrowserLaunchTarget {
    Executable(PathBuf),
    #[cfg(target_os = "macos")]
    MacApp(String),
    SystemDefault,
}

#[derive(Clone, Debug)]
struct DetectedBrowser {
    info: BrowserInfo,
    target: BrowserLaunchTarget,
    private_flag: Option<&'static str>,
}

#[derive(Default)]
pub struct BrowserRuntime {
    cache: Mutex<Option<(Instant, Vec<DetectedBrowser>)>>,
}

#[derive(Deserialize, Default)]
pub struct ListBrowsersQuery {
    pub refresh: Option<u8>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenInBrowserPayload {
    pub url: String,
    pub browser_id: String,
    #[serde(default)]
    pub private_window: bool,
}

fn classify_browser_exe(exe_name_or_label: &str) -> (&'static str, Option<&'static str>, &'static str) {
    let low = exe_name_or_label.to_ascii_lowercase();
    if low.contains("opera gx") || low.contains("operagx") {
        ("opera-gx", Some("--private"), "Opera GX")
    } else if low.contains("opera") {
        ("opera", Some("--private"), "Opera")
    } else if low.contains("brave") {
        ("brave", Some("--incognito"), "Brave")
    } else if low.contains("msedge") || low.contains("microsoft edge") || low == "edge" {
        ("edge", Some("--inprivate"), "Microsoft Edge")
    } else if low.contains("vivaldi") {
        ("vivaldi", Some("--incognito"), "Vivaldi")
    } else if low.contains("zen") {
        ("zen", Some("-private-window"), "Zen Browser")
    } else if low.contains("arc") {
        ("arc", Some("--incognito"), "Arc")
    } else if low.contains("librewolf") {
        ("firefox", Some("-private-window"), "LibreWolf")
    } else if low.contains("floorp") {
        ("firefox", Some("-private-window"), "Floorp")
    } else if low.contains("waterfox") {
        ("firefox", Some("-private-window"), "Waterfox")
    } else if low.contains("firefox") {
        ("firefox", Some("-private-window"), "Mozilla Firefox")
    } else if low.contains("chrome sxs") || low.contains("canary") {
        ("chrome", Some("--incognito"), "Google Chrome Canary")
    } else if low.contains("chromium") {
        ("chromium", Some("--incognito"), "Chromium")
    } else if low.contains("chrome") {
        ("chrome", Some("--incognito"), "Google Chrome")
    } else if low.contains("safari") {
        ("safari", None, "Safari")
    } else {
        ("browser", None, "Navegador")
    }
}

fn canonical_dedup_key(path: &Path) -> String {
    let canon = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let s = canon.to_string_lossy().replace('\\', "/");
    #[cfg(windows)]
    {
        return s.to_ascii_lowercase();
    }
    #[cfg(not(windows))]
    {
        if s.starts_with("/mnt/") {
            s.to_ascii_lowercase()
        } else {
            s
        }
    }
}

fn push_browser_candidate(
    list: &mut Vec<DetectedBrowser>,
    seen_paths: &mut HashSet<String>,
    used_ids: &mut HashSet<String>,
    preferred_id: &str,
    explicit_name: Option<&str>,
    kind: &str,
    private_flag: Option<&'static str>,
    exe_path: PathBuf,
) {
    if !exe_path.is_file() {
        return;
    }
    let key = canonical_dedup_key(&exe_path);
    if !seen_paths.insert(key) {
        return;
    }

    let mut id = preferred_id.to_string();
    let mut seq = 2usize;
    while !used_ids.insert(id.clone()) {
        id = format!("{}-{}", preferred_id, seq);
        seq += 1;
    }

    let (_, _, fallback_name) = classify_browser_exe(preferred_id);
    let name = explicit_name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(fallback_name)
        .to_string();

    list.push(DetectedBrowser {
        info: BrowserInfo {
            id,
            name,
            kind: kind.to_string(),
            supports_private: private_flag.is_some(),
            is_default_fallback: false,
        },
        target: BrowserLaunchTarget::Executable(exe_path),
        private_flag,
    });
}

#[cfg(windows)]
fn extract_exe_from_command_line(cmd_raw: &str) -> Option<PathBuf> {
    let trimmed = cmd_raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let exe_str = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next()?
    } else {
        let lower = trimmed.to_ascii_lowercase();
        if let Some(pos) = lower.find(".exe") {
            &trimmed[..pos + 4]
        } else {
            trimmed.split_whitespace().next()?
        }
    };
    let p = PathBuf::from(exe_str.trim());
    let fname = p
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if fname.is_empty() || fname == "iexplore.exe" {
        return None;
    }
    p.is_file().then_some(p)
}

#[cfg(windows)]
fn discover_windows_registry_browsers(
    list: &mut Vec<DetectedBrowser>,
    seen_paths: &mut HashSet<String>,
    used_ids: &mut HashSet<String>,
) {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    const HKEY_CURRENT_USER: isize = (0x8000_0001u32 as i32) as isize;
    const HKEY_LOCAL_MACHINE: isize = (0x8000_0002u32 as i32) as isize;
    const KEY_READ: u32 = 0x20019;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            hkey: isize,
            lp_sub_key: *const u16,
            ul_options: u32,
            sam_desired: u32,
            phk_result: *mut isize,
        ) -> i32;
        fn RegEnumKeyExW(
            hkey: isize,
            dw_index: u32,
            lp_name: *mut u16,
            lpcch_name: *mut u32,
            lp_reserved: *mut u32,
            lp_class: *mut u16,
            lpcch_class: *mut u32,
            lpft_last_write_time: *mut u64,
        ) -> i32;
        fn RegQueryValueExW(
            hkey: isize,
            lp_value_name: *const u16,
            lp_reserved: *const u32,
            lp_type: *mut u32,
            lp_data: *mut u8,
            lpcb_data: *mut u32,
        ) -> i32;
        fn RegCloseKey(hkey: isize) -> i32;
    }

    fn to_wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    unsafe fn read_default_reg_str(root: isize, subkey: &str) -> Option<String> {
        let wsub = to_wide(subkey);
        let mut hk: isize = 0;
        if RegOpenKeyExW(root, wsub.as_ptr(), 0, KEY_READ, &mut hk) != 0 {
            return None;
        }
        let mut len: u32 = 0;
        if RegQueryValueExW(
            hk,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut len,
        ) != 0
            || len < 4
        {
            let _ = RegCloseKey(hk);
            return None;
        }
        let mut buf: Vec<u16> = vec![0u16; (len as usize + 1) / 2];
        let st = RegQueryValueExW(
            hk,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut u8,
            &mut len,
        );
        let _ = RegCloseKey(hk);
        if st != 0 {
            return None;
        }
        let ulen = (len as usize / 2).min(buf.len());
        let end = buf[..ulen].iter().position(|&c| c == 0).unwrap_or(ulen);
        let s = std::ffi::OsString::from_wide(&buf[..end])
            .to_string_lossy()
            .trim()
            .to_string();
        (!s.is_empty()).then_some(s)
    }

    for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let base_path = r"SOFTWARE\Clients\StartMenuInternet";
        let wbase = to_wide(base_path);
        unsafe {
            let mut hk_base: isize = 0;
            if RegOpenKeyExW(root, wbase.as_ptr(), 0, KEY_READ, &mut hk_base) != 0 {
                continue;
            }
            let mut idx: u32 = 0;
            loop {
                let mut name_buf = [0u16; 260];
                let mut name_len: u32 = name_buf.len() as u32;
                let res = RegEnumKeyExW(
                    hk_base,
                    idx,
                    name_buf.as_mut_ptr(),
                    &mut name_len,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                );
                if res != 0 {
                    break;
                }
                idx += 1;
                let sub_name = std::ffi::OsString::from_wide(&name_buf[..name_len as usize])
                    .to_string_lossy()
                    .to_string();
                let cmd_subkey = format!(r"{}\{}\shell\open\command", base_path, sub_name);
                let Some(cmd_raw) = read_default_reg_str(root, &cmd_subkey) else {
                    continue;
                };
                let Some(exe_path) = extract_exe_from_command_line(&cmd_raw) else {
                    continue;
                };
                let title_subkey = format!(r"{}\{}", base_path, sub_name);
                let reg_label = read_default_reg_str(root, &title_subkey);
                let hint = format!(
                    "{} {} {}",
                    reg_label.as_deref().unwrap_or(""),
                    sub_name,
                    exe_path.to_string_lossy()
                );
                let (kind, priv_flag, classified_name) = classify_browser_exe(&hint);
                let display_name = reg_label
                    .as_deref()
                    .filter(|s| !s.is_empty() && !s.ends_with(".exe"))
                    .unwrap_or(classified_name);
                push_browser_candidate(
                    list,
                    seen_paths,
                    used_ids,
                    kind,
                    Some(display_name),
                    kind,
                    priv_flag,
                    exe_path,
                );
            }
            let _ = RegCloseKey(hk_base);
        }
    }
}

fn known_windows_rel_specs() -> &'static [(&'static str, &'static str, &'static str, Option<&'static str>, &'static str)] {
    // (id, display_name, kind, private_flag, relative_win_path)
    &[
        ("chrome", "Google Chrome", "chrome", Some("--incognito"), r"Google\Chrome\Application\chrome.exe"),
        ("brave", "Brave", "brave", Some("--incognito"), r"BraveSoftware\Brave-Browser\Application\brave.exe"),
        ("firefox", "Mozilla Firefox", "firefox", Some("-private-window"), r"Mozilla Firefox\firefox.exe"),
        ("firefox-dev", "Firefox Developer Edition", "firefox", Some("-private-window"), r"Firefox Developer Edition\firefox.exe"),
        ("zen", "Zen Browser", "zen", Some("-private-window"), r"Zen Browser\zen.exe"),
        ("edge", "Microsoft Edge", "edge", Some("--inprivate"), r"Microsoft\Edge\Application\msedge.exe"),
        ("arc", "Arc", "arc", Some("--incognito"), r"Arc\Arc.exe"),
        ("vivaldi", "Vivaldi", "vivaldi", Some("--incognito"), r"Vivaldi\Application\vivaldi.exe"),
        ("opera-gx", "Opera GX", "opera-gx", Some("--private"), r"Programs\Opera GX\opera.exe"),
        ("opera-gx", "Opera GX", "opera-gx", Some("--private"), r"Opera GX\launcher.exe"),
        ("opera", "Opera", "opera", Some("--private"), r"Programs\Opera\opera.exe"),
        ("opera", "Opera", "opera", Some("--private"), r"Opera\launcher.exe"),
        ("librewolf", "LibreWolf", "firefox", Some("-private-window"), r"LibreWolf\librewolf.exe"),
        ("floorp", "Floorp", "firefox", Some("-private-window"), r"Ablaze Floorp\floorp.exe"),
        ("waterfox", "Waterfox", "firefox", Some("-private-window"), r"Waterfox\waterfox.exe"),
        ("chrome-canary", "Google Chrome Canary", "chrome", Some("--incognito"), r"Google\Chrome SxS\Application\chrome.exe"),
        ("chromium", "Chromium", "chromium", Some("--incognito"), r"Chromium\Application\chrome.exe"),
    ]
}

fn discover_installed_browsers() -> Vec<DetectedBrowser> {
    let mut list: Vec<DetectedBrowser> = Vec::new();
    let mut seen_paths: HashSet<String> = HashSet::new();
    let mut used_ids: HashSet<String> = HashSet::new();

    #[cfg(windows)]
    {
        let mut bases: Vec<PathBuf> = Vec::new();
        for env_key in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Ok(val) = std::env::var(env_key) {
                let p = PathBuf::from(val);
                if p.is_dir() && !bases.contains(&p) {
                    bases.push(p);
                }
            }
        }
        for &(id, name, kind, priv_flag, rel) in known_windows_rel_specs() {
            for base in &bases {
                push_browser_candidate(
                    &mut list,
                    &mut seen_paths,
                    &mut used_ids,
                    id,
                    Some(name),
                    kind,
                    priv_flag,
                    base.join(rel),
                );
            }
        }
        if let Some(home) = dirs::home_dir() {
            let win_apps_arc = home.join(r"AppData\Local\Microsoft\WindowsApps\Arc.exe");
            push_browser_candidate(
                &mut list,
                &mut seen_paths,
                &mut used_ids,
                "arc",
                Some("Arc"),
                "arc",
                Some("--incognito"),
                win_apps_arc,
            );
            for (id, name, kind, priv_flag, scoop_rel) in [
                ("firefox", "Mozilla Firefox (Scoop)", "firefox", Some("-private-window"), r"scoop\apps\firefox\current\firefox.exe"),
                ("zen", "Zen Browser (Scoop)", "zen", Some("-private-window"), r"scoop\apps\zen-browser\current\zen.exe"),
                ("brave", "Brave (Scoop)", "brave", Some("--incognito"), r"scoop\apps\brave\current\brave.exe"),
                ("googlechrome", "Google Chrome (Scoop)", "chrome", Some("--incognito"), r"scoop\apps\googlechrome\current\chrome.exe"),
                ("vivaldi", "Vivaldi (Scoop)", "vivaldi", Some("--incognito"), r"scoop\apps\vivaldi\current\Application\vivaldi.exe"),
            ] {
                push_browser_candidate(
                    &mut list,
                    &mut seen_paths,
                    &mut used_ids,
                    id,
                    Some(name),
                    kind,
                    priv_flag,
                    home.join(scoop_rel),
                );
            }
        }

        // Also inspect StartMenuInternet registry keys to catch custom install drives / browsers
        discover_windows_registry_browsers(&mut list, &mut seen_paths, &mut used_ids);
    }

    #[cfg(unix)]
    {
        // 1. When running inside WSL2, detect Windows host browsers first!
        if Path::new("/mnt/c").is_dir() {
            let mut wsl_win_bases: Vec<PathBuf> = Vec::new();
            for fixed in ["/mnt/c/Program Files", "/mnt/c/Program Files (x86)"] {
                let p = PathBuf::from(fixed);
                if p.is_dir() {
                    wsl_win_bases.push(p);
                }
            }
            if let Ok(users) = fs::read_dir("/mnt/c/Users") {
                for entry in users.flatten() {
                    let uname = entry.file_name().to_string_lossy().to_string();
                    if matches!(
                        uname.as_str(),
                        "Public" | "Default" | "Default User" | "All Users" | "desktop.ini"
                    ) {
                        continue;
                    }
                    let local_app = entry.path().join("AppData/Local");
                    if local_app.is_dir() {
                        wsl_win_bases.push(local_app.clone());
                        let arc_app = local_app.join("Microsoft/WindowsApps/Arc.exe");
                        push_browser_candidate(
                            &mut list,
                            &mut seen_paths,
                            &mut used_ids,
                            "arc",
                            Some("Arc"),
                            "arc",
                            Some("--incognito"),
                            arc_app,
                        );
                    }
                }
            }

            for &(id, name, kind, priv_flag, rel_win) in known_windows_rel_specs() {
                let rel_unix = rel_win.replace('\\', "/");
                for base in &wsl_win_bases {
                    push_browser_candidate(
                        &mut list,
                        &mut seen_paths,
                        &mut used_ids,
                        id,
                        Some(name),
                        kind,
                        priv_flag,
                        base.join(&rel_unix),
                    );
                }
            }
        }

        // 2. macOS `/Applications/*.app`
        #[cfg(target_os = "macos")]
        {
            for (id, app_name, kind, priv_flag) in [
                ("chrome", "Google Chrome", "chrome", Some("--incognito")),
                ("brave", "Brave Browser", "brave", Some("--incognito")),
                ("arc", "Arc", "arc", Some("--incognito")),
                ("firefox", "Firefox", "firefox", Some("-private-window")),
                ("zen", "Zen Browser", "zen", Some("-private-window")),
                ("safari", "Safari", "safari", None),
                ("edge", "Microsoft Edge", "edge", Some("--inprivate")),
                ("vivaldi", "Vivaldi", "vivaldi", Some("--incognito")),
                ("opera", "Opera", "opera", Some("--private")),
            ] {
                let bundle = PathBuf::from(format!("/Applications/{}.app", app_name));
                if bundle.is_dir() && used_ids.insert(id.to_string()) {
                    list.push(DetectedBrowser {
                        info: BrowserInfo {
                            id: id.to_string(),
                            name: app_name.to_string(),
                            kind: kind.to_string(),
                            supports_private: priv_flag.is_some(),
                            is_default_fallback: false,
                        },
                        target: BrowserLaunchTarget::MacApp(app_name.to_string()),
                        private_flag: priv_flag,
                    });
                }
            }
        }

        // 3. Native Linux / Unix browsers in PATH and standard bin directories
        let mut search_dirs: Vec<PathBuf> = Vec::new();
        if let Ok(path_var) = std::env::var("PATH") {
            for dir in std::env::split_paths(&path_var) {
                if dir.is_dir() && !search_dirs.contains(&dir) {
                    search_dirs.push(dir);
                }
            }
        }
        for extra in [
            "/usr/bin",
            "/usr/local/bin",
            "/snap/bin",
            "/var/lib/flatpak/exports/bin",
        ] {
            let p = PathBuf::from(extra);
            if p.is_dir() && !search_dirs.contains(&p) {
                search_dirs.push(p);
            }
        }
        if let Some(home) = dirs::home_dir() {
            let local_bin = home.join(".local/bin");
            if local_bin.is_dir() && !search_dirs.contains(&local_bin) {
                search_dirs.push(local_bin);
            }
        }

        let unix_specs: &[(&str, &str, &str, Option<&'static str>, &[&str])] = &[
            (
                "chrome",
                "Google Chrome",
                "chrome",
                Some("--incognito"),
                &["google-chrome-stable", "google-chrome"],
            ),
            (
                "brave",
                "Brave",
                "brave",
                Some("--incognito"),
                &["brave-browser-stable", "brave-browser", "brave"],
            ),
            (
                "firefox",
                "Mozilla Firefox",
                "firefox",
                Some("-private-window"),
                &["firefox", "firefox-esr"],
            ),
            (
                "zen",
                "Zen Browser",
                "zen",
                Some("-private-window"),
                &["zen-browser", "zen", "app.zen_browser.zen"],
            ),
            (
                "edge",
                "Microsoft Edge",
                "edge",
                Some("--inprivate"),
                &["microsoft-edge-stable", "microsoft-edge"],
            ),
            (
                "vivaldi",
                "Vivaldi",
                "vivaldi",
                Some("--incognito"),
                &["vivaldi-stable", "vivaldi"],
            ),
            ("opera", "Opera", "opera", Some("--private"), &["opera"]),
            (
                "librewolf",
                "LibreWolf",
                "firefox",
                Some("-private-window"),
                &["librewolf"],
            ),
            (
                "chromium",
                "Chromium",
                "chromium",
                Some("--incognito"),
                &["chromium", "chromium-browser"],
            ),
        ];

        for &(id, name, kind, priv_flag, bins) in unix_specs {
            let mut found_for_spec = false;
            for bin_name in bins {
                for dir in &search_dirs {
                    let cand = dir.join(bin_name);
                    if cand.is_file() {
                        push_browser_candidate(
                            &mut list,
                            &mut seen_paths,
                            &mut used_ids,
                            id,
                            Some(name),
                            kind,
                            priv_flag,
                            cand,
                        );
                        found_for_spec = true;
                        break;
                    }
                }
                if found_for_spec {
                    break;
                }
            }
        }
    }

    list.push(DetectedBrowser {
        info: BrowserInfo {
            id: "system-default".to_string(),
            name: "Navegador predeterminado del sistema".to_string(),
            kind: "default".to_string(),
            supports_private: false,
            is_default_fallback: true,
        },
        target: BrowserLaunchTarget::SystemDefault,
        private_flag: None,
    });

    list
}

impl BrowserRuntime {
    fn get_browsers(&self, force_refresh: bool) -> Vec<DetectedBrowser> {
        if !force_refresh {
            if let Ok(guard) = self.cache.lock() {
                if let Some((ts, ref cached)) = *guard {
                    if ts.elapsed() <= BROWSER_CACHE_TTL {
                        return cached.clone();
                    }
                }
            }
        }
        let fresh = discover_installed_browsers();
        if let Ok(mut guard) = self.cache.lock() {
            *guard = Some((Instant::now(), fresh.clone()));
        }
        fresh
    }
}

fn spawn_browser_target(browser: &DetectedBrowser, url: &str, private_window: bool) -> Result<(), String> {
    match &browser.target {
        BrowserLaunchTarget::Executable(exe) => {
            let mut cmd = Command::new(exe);
            if private_window {
                if let Some(flag) = browser.private_flag {
                    cmd.arg(flag);
                }
            }
            cmd.arg(url);
            cmd.stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            #[cfg(unix)]
            if exe
                .to_string_lossy()
                .to_ascii_lowercase()
                .ends_with(".exe")
                && Path::new("/mnt/c").is_dir()
            {
                cmd.current_dir("/mnt/c");
            }
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
            }
            cmd.spawn()
                .map(|_| ())
                .map_err(|e| format!("No se pudo lanzar {}: {}", browser.info.name, e))
        }
        #[cfg(target_os = "macos")]
        BrowserLaunchTarget::MacApp(app_name) => {
            let mut cmd = Command::new("open");
            cmd.args(["-a", app_name]);
            if private_window {
                if let Some(flag) = browser.private_flag {
                    cmd.args(["--args", flag, url]);
                } else {
                    cmd.arg(url);
                }
            } else {
                cmd.arg(url);
            }
            cmd.stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            cmd.spawn()
                .map(|_| ())
                .map_err(|e| format!("No se pudo abrir {}: {}", app_name, e))
        }
        BrowserLaunchTarget::SystemDefault => {
            crate::launch_window(url, false, false);
            Ok(())
        }
    }
}

pub async fn api_list_browsers_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<ListBrowsersQuery>,
) -> impl IntoResponse {
    let force = q.refresh == Some(1);
    let list = tokio::task::spawn_blocking(move || state.browsers.get_browsers(force))
        .await
        .unwrap_or_default();
    let infos: Vec<BrowserInfo> = list.into_iter().map(|b| b.info).collect();
    Json(serde_json::json!({
        "ok": true,
        "browsers": infos,
    }))
}

pub async fn api_open_in_browser_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<OpenInBrowserPayload>,
) -> Response {
    let url = payload.url.trim().to_string();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": "Solo se permiten enlaces http:// o https://" })),
        )
            .into_response();
    }

    let wanted_id = payload.browser_id.trim().to_string();
    let priv_win = payload.private_window;

    let res = tokio::task::spawn_blocking(move || {
        let mut browsers = state.browsers.get_browsers(false);
        let mut found = browsers.iter().find(|b| b.info.id == wanted_id).cloned();
        if found.is_none() {
            browsers = state.browsers.get_browsers(true);
            found = browsers.into_iter().find(|b| b.info.id == wanted_id);
        }
        let Some(target_browser) = found else {
            return Err("Navegador seleccionado no disponible".to_string());
        };
        spawn_browser_target(&target_browser, &url, priv_win)
            .map(|_| target_browser.info.name.clone())
    })
    .await;

    match res {
        Ok(Ok(name)) => Json(serde_json::json!({
            "ok": true,
            "browserName": name,
        }))
        .into_response(),
        Ok(Err(msg)) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": msg })),
        )
            .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": "Error interno al abrir navegador" })),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_at_least_system_default_and_local_browsers() {
        let browsers = discover_installed_browsers();
        assert!(!browsers.is_empty());
        assert!(browsers.iter().any(|b| b.info.id == "system-default"));
        let (kind, priv_flag, name) = classify_browser_exe("BraveSoftware\\Brave-Browser\\brave.exe");
        assert_eq!(kind, "brave");
        assert_eq!(priv_flag, Some("--incognito"));
        assert_eq!(name, "Brave");
    }
}
