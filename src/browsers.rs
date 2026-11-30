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

fn is_valid_browser_executable(exe_path: &Path) -> bool {
    if exe_path.is_file() {
        return true;
    }
    // Windows Store / MSIX App Execution Aliases in `%LOCALAPPDATA%\Microsoft\WindowsApps\*.exe`
    // are `IO_REPARSE_TAG_APPEXECLINK` reparse points where `is_file()` fails traversal even though
    // `Command::new` launches them natively and `symlink_metadata` succeeds!
    let path_low = exe_path.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
    if path_low.contains("/microsoft/windowsapps/") && path_low.ends_with(".exe") {
        return fs::symlink_metadata(exe_path).is_ok();
    }
    false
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
    if !is_valid_browser_executable(&exe_path) {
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

fn expand_percent_env_vars(raw: &str) -> String {
    if !raw.contains('%') {
        return raw.to_string();
    }
    let mut out = String::with_capacity(raw.len() + 16);
    let mut rest = raw;
    while let Some(open_idx) = rest.find('%') {
        out.push_str(&rest[..open_idx]);
        let after_open = &rest[open_idx + 1..];
        if let Some(close_idx) = after_open.find('%') {
            let var_name = &after_open[..close_idx];
            if !var_name.is_empty() && !var_name.contains(['\\', '/', ' ']) {
                let resolved = std::env::var(var_name).ok().or_else(|| {
                    std::env::vars()
                        .find(|(k, _)| k.eq_ignore_ascii_case(var_name))
                        .map(|(_, v)| v)
                });
                if let Some(val) = resolved {
                    out.push_str(&val);
                    rest = &after_open[close_idx + 1..];
                    continue;
                }
            }
            out.push('%');
            out.push_str(var_name);
            out.push('%');
            rest = &after_open[close_idx + 1..];
        } else {
            out.push('%');
            out.push_str(after_open);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

fn parse_win_command_exe_str(cmd_raw: &str) -> Option<String> {
    let expanded = expand_percent_env_vars(cmd_raw.trim());
    let trimmed = expanded.trim();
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
    let clean = exe_str.trim().to_string();
    let fname = Path::new(&clean)
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if fname.is_empty() || fname == "iexplore.exe" || fname == "mdv.exe" {
        return None;
    }
    Some(clean)
}

#[cfg(windows)]
fn extract_exe_from_command_line(cmd_raw: &str) -> Option<PathBuf> {
    let p = PathBuf::from(parse_win_command_exe_str(cmd_raw)?);
    is_valid_browser_executable(&p).then_some(p)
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
        for base_path in [
            r"SOFTWARE\Clients\StartMenuInternet",
            r"SOFTWARE\WOW6432Node\Clients\StartMenuInternet",
        ] {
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

        // Also check Windows `App Paths` for browsers that don't populate StartMenuInternet
        for (exe_key, pref_id, disp_name, kind, priv_flag) in [
            ("chrome.exe", "chrome", "Google Chrome", "chrome", Some("--incognito")),
            ("brave.exe", "brave", "Brave", "brave", Some("--incognito")),
            ("firefox.exe", "firefox", "Mozilla Firefox", "firefox", Some("-private-window")),
            ("zen.exe", "zen", "Zen Browser", "zen", Some("-private-window")),
            ("msedge.exe", "edge", "Microsoft Edge", "edge", Some("--inprivate")),
            ("vivaldi.exe", "vivaldi", "Vivaldi", "vivaldi", Some("--incognito")),
            ("opera.exe", "opera", "Opera", "opera", Some("--private")),
            ("librewolf.exe", "librewolf", "LibreWolf", "firefox", Some("-private-window")),
            ("floorp.exe", "floorp", "Floorp", "firefox", Some("-private-window")),
            ("waterfox.exe", "waterfox", "Waterfox", "firefox", Some("-private-window")),
        ] {
            let subkey = format!(
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{}",
                exe_key
            );
            if let Some(raw_val) = unsafe { read_default_reg_str(root, &subkey) } {
                if let Some(exe_path) = extract_exe_from_command_line(&raw_val) {
                    push_browser_candidate(
                        list,
                        seen_paths,
                        used_ids,
                        pref_id,
                        Some(disp_name),
                        kind,
                        priv_flag,
                        exe_path,
                    );
                }
            }
        }
    }
}

fn known_windows_rel_specs() -> &'static [(&'static str, &'static str, &'static str, Option<&'static str>, &'static str)] {
    // (id, display_name, kind, private_flag, relative_win_path)
    &[
        ("chrome", "Google Chrome", "chrome", Some("--incognito"), r"Google\Chrome\Application\chrome.exe"),
        ("brave", "Brave", "brave", Some("--incognito"), r"BraveSoftware\Brave-Browser\Application\brave.exe"),
        ("brave", "Brave", "brave", Some("--incognito"), r"Programs\BraveSoftware\Brave-Browser\Application\brave.exe"),
        ("firefox", "Mozilla Firefox", "firefox", Some("-private-window"), r"Mozilla Firefox\firefox.exe"),
        ("firefox", "Mozilla Firefox", "firefox", Some("-private-window"), r"Programs\Mozilla Firefox\firefox.exe"),
        ("firefox-dev", "Firefox Developer Edition", "firefox", Some("-private-window"), r"Firefox Developer Edition\firefox.exe"),
        ("firefox-dev", "Firefox Developer Edition", "firefox", Some("-private-window"), r"Programs\Firefox Developer Edition\firefox.exe"),
        ("zen", "Zen Browser", "zen", Some("-private-window"), r"Zen Browser\zen.exe"),
        ("zen", "Zen Browser", "zen", Some("-private-window"), r"Programs\Zen Browser\zen.exe"),
        ("edge", "Microsoft Edge", "edge", Some("--inprivate"), r"Microsoft\Edge\Application\msedge.exe"),
        ("arc", "Arc", "arc", Some("--incognito"), r"Arc\Arc.exe"),
        ("vivaldi", "Vivaldi", "vivaldi", Some("--incognito"), r"Vivaldi\Application\vivaldi.exe"),
        ("vivaldi", "Vivaldi", "vivaldi", Some("--incognito"), r"Programs\Vivaldi\Application\vivaldi.exe"),
        ("opera-gx", "Opera GX", "opera-gx", Some("--private"), r"Programs\Opera GX\opera.exe"),
        ("opera-gx", "Opera GX", "opera-gx", Some("--private"), r"Programs\Opera GX\launcher.exe"),
        ("opera-gx", "Opera GX", "opera-gx", Some("--private"), r"Opera GX\launcher.exe"),
        ("opera", "Opera", "opera", Some("--private"), r"Programs\Opera\opera.exe"),
        ("opera", "Opera", "opera", Some("--private"), r"Programs\Opera\launcher.exe"),
        ("opera", "Opera", "opera", Some("--private"), r"Opera\launcher.exe"),
        ("librewolf", "LibreWolf", "firefox", Some("-private-window"), r"LibreWolf\librewolf.exe"),
        ("librewolf", "LibreWolf", "firefox", Some("-private-window"), r"Programs\LibreWolf\librewolf.exe"),
        ("floorp", "Floorp", "firefox", Some("-private-window"), r"Ablaze Floorp\floorp.exe"),
        ("floorp", "Floorp", "firefox", Some("-private-window"), r"Programs\Floorp\floorp.exe"),
        ("waterfox", "Waterfox", "firefox", Some("-private-window"), r"Waterfox\waterfox.exe"),
        ("waterfox", "Waterfox", "firefox", Some("-private-window"), r"Programs\Waterfox\waterfox.exe"),
        ("chrome-canary", "Google Chrome Canary", "chrome", Some("--incognito"), r"Google\Chrome SxS\Application\chrome.exe"),
        ("chromium", "Chromium", "chromium", Some("--incognito"), r"Chromium\Application\chrome.exe"),
    ]
}

#[cfg(unix)]
fn discover_wsl_registry_browsers(
    list: &mut Vec<DetectedBrowser>,
    seen_paths: &mut HashSet<String>,
    used_ids: &mut HashSet<String>,
) {
    let reg_exe = [
        "/mnt/c/Windows/System32/reg.exe",
        "/mnt/c/WINDOWS/system32/reg.exe",
    ]
    .into_iter()
    .map(Path::new)
    .find(|p| p.is_file());
    let Some(reg_bin) = reg_exe else {
        return;
    };

    for reg_root in [
        r"HKCU\SOFTWARE\Clients\StartMenuInternet",
        r"HKLM\SOFTWARE\Clients\StartMenuInternet",
        r"HKLM\SOFTWARE\WOW6432Node\Clients\StartMenuInternet",
    ] {
        let mut cmd = Command::new(reg_bin);
        cmd.args(["query", reg_root, "/s"]);
        if Path::new("/mnt/c").is_dir() {
            cmd.current_dir("/mnt/c");
        }
        cmd.stdin(Stdio::null()).stderr(Stdio::null());
        let Ok(out) = cmd.output() else {
            continue;
        };
        if !out.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let mut in_open_cmd = false;
        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with("HKEY_") {
                in_open_cmd = line.to_ascii_lowercase().ends_with(r"\shell\open\command");
                continue;
            }
            if in_open_cmd && line.contains("REG_") {
                if let Some((_, val_part)) = line.split_once("REG_SZ").or_else(|| line.split_once("REG_EXPAND_SZ")) {
                    if let Some(win_exe_str) = parse_win_command_exe_str(val_part) {
                        if let Some(wsl_p) = crate::win_path_to_wsl(&win_exe_str) {
                            let (kind, priv_flag, classified_name) = classify_browser_exe(&win_exe_str);
                            push_browser_candidate(
                                list,
                                seen_paths,
                                used_ids,
                                kind,
                                Some(classified_name),
                                kind,
                                priv_flag,
                                wsl_p,
                            );
                        }
                    }
                }
            }
        }
    }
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
            for (alias_exe, id, name, kind, priv_flag) in [
                ("Arc.exe", "arc", "Arc", "arc", Some("--incognito")),
                ("firefox.exe", "firefox", "Mozilla Firefox", "firefox", Some("-private-window")),
                ("brave.exe", "brave", "Brave", "brave", Some("--incognito")),
                ("opera.exe", "opera", "Opera", "opera", Some("--private")),
            ] {
                let alias_p = home.join(r"AppData\Local\Microsoft\WindowsApps").join(alias_exe);
                push_browser_candidate(
                    &mut list,
                    &mut seen_paths,
                    &mut used_ids,
                    id,
                    Some(name),
                    kind,
                    priv_flag,
                    alias_p,
                );
            }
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
            let mut wsl_user_homes: Vec<PathBuf> = Vec::new();
            for fixed in ["/mnt/c/Program Files", "/mnt/c/Program Files (x86)"] {
                let p = PathBuf::from(fixed);
                if p.is_dir() {
                    wsl_win_bases.push(p);
                }
            }
            if let Some(win_local) = crate::get_windows_localappdata() {
                if let Some(local_wsl) = crate::win_path_to_wsl(&win_local) {
                    if local_wsl.is_dir() && !wsl_win_bases.contains(&local_wsl) {
                        wsl_win_bases.push(local_wsl.clone());
                    }
                    if let Some(u_home) = local_wsl.parent().and_then(|p| p.parent()) {
                        if u_home.is_dir() {
                            wsl_user_homes.push(u_home.to_path_buf());
                        }
                    }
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
                    let u_path = entry.path();
                    if !wsl_user_homes.contains(&u_path) {
                        wsl_user_homes.push(u_path.clone());
                    }
                    let local_app = u_path.join("AppData/Local");
                    if local_app.is_dir() && !wsl_win_bases.contains(&local_app) {
                        wsl_win_bases.push(local_app);
                    }
                }
            }

            for base in &wsl_win_bases {
                let win_apps = base.join("Microsoft/WindowsApps");
                if win_apps.is_dir() {
                    for (alias_exe, id, name, kind, priv_flag) in [
                        ("Arc.exe", "arc", "Arc", "arc", Some("--incognito")),
                        ("firefox.exe", "firefox", "Mozilla Firefox", "firefox", Some("-private-window")),
                        ("brave.exe", "brave", "Brave", "brave", Some("--incognito")),
                        ("opera.exe", "opera", "Opera", "opera", Some("--private")),
                    ] {
                        push_browser_candidate(
                            &mut list,
                            &mut seen_paths,
                            &mut used_ids,
                            id,
                            Some(name),
                            kind,
                            priv_flag,
                            win_apps.join(alias_exe),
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

            for u_home in &wsl_user_homes {
                for (id, name, kind, priv_flag, scoop_rel) in [
                    ("firefox", "Mozilla Firefox (Scoop)", "firefox", Some("-private-window"), "scoop/apps/firefox/current/firefox.exe"),
                    ("zen", "Zen Browser (Scoop)", "zen", Some("-private-window"), "scoop/apps/zen-browser/current/zen.exe"),
                    ("brave", "Brave (Scoop)", "brave", Some("--incognito"), "scoop/apps/brave/current/brave.exe"),
                    ("googlechrome", "Google Chrome (Scoop)", "chrome", Some("--incognito"), "scoop/apps/googlechrome/current/chrome.exe"),
                    ("vivaldi", "Vivaldi (Scoop)", "vivaldi", Some("--incognito"), "scoop/apps/vivaldi/current/Application/vivaldi.exe"),
                ] {
                    push_browser_candidate(
                        &mut list,
                        &mut seen_paths,
                        &mut used_ids,
                        id,
                        Some(name),
                        kind,
                        priv_flag,
                        u_home.join(scoop_rel),
                    );
                }
            }

            discover_wsl_registry_browsers(&mut list, &mut seen_paths, &mut used_ids);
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
            "/run/current-system/sw/bin",
        ] {
            let p = PathBuf::from(extra);
            if p.is_dir() && !search_dirs.contains(&p) {
                search_dirs.push(p);
            }
        }
        if let Some(home) = dirs::home_dir() {
            for rel in [
                ".local/bin",
                ".local/share/flatpak/exports/bin",
                ".nix-profile/bin",
            ] {
                let p = home.join(rel);
                if p.is_dir() && !search_dirs.contains(&p) {
                    search_dirs.push(p);
                }
            }
        }

        let unix_specs: &[(&str, &str, &str, Option<&'static str>, &[&str])] = &[
            (
                "chrome",
                "Google Chrome",
                "chrome",
                Some("--incognito"),
                &["google-chrome-stable", "google-chrome", "com.google.Chrome"],
            ),
            (
                "brave",
                "Brave",
                "brave",
                Some("--incognito"),
                &["brave-browser-stable", "brave-browser", "brave", "com.brave.Browser"],
            ),
            (
                "firefox",
                "Mozilla Firefox",
                "firefox",
                Some("-private-window"),
                &["firefox", "firefox-esr", "org.mozilla.firefox"],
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
                &["microsoft-edge-stable", "microsoft-edge", "com.microsoft.Edge"],
            ),
            (
                "vivaldi",
                "Vivaldi",
                "vivaldi",
                Some("--incognito"),
                &["vivaldi-stable", "vivaldi", "com.vivaldi.Vivaldi"],
            ),
            (
                "opera",
                "Opera",
                "opera",
                Some("--private"),
                &["opera", "com.opera.Opera"],
            ),
            (
                "librewolf",
                "LibreWolf",
                "firefox",
                Some("-private-window"),
                &["librewolf", "io.gitlab.librewolf-community"],
            ),
            (
                "floorp",
                "Floorp",
                "firefox",
                Some("-private-window"),
                &["floorp", "one.ablaze.floorp"],
            ),
            (
                "chromium",
                "Chromium",
                "chromium",
                Some("--incognito"),
                &["chromium", "chromium-browser", "org.chromium.Chromium"],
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

        std::env::set_var("MDV_TEST_BROWSER_DIR", r"C:\Users\Test\AppData\Local");
        let parsed = parse_win_command_exe_str(
            r#""%MDV_TEST_BROWSER_DIR%\Programs\Zen Browser\zen.exe" -osint -url "%1""#,
        );
        assert_eq!(
            parsed.as_deref(),
            Some(r"C:\Users\Test\AppData\Local\Programs\Zen Browser\zen.exe")
        );
    }
}
