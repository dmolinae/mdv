use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use crate::AppState;

const REPO: &str = "dmolinae/mdv";
const CHECK_CACHE_TTL: Duration = Duration::from_secs(15 * 60);

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub ok: bool,
    pub current_version: String,
    pub latest_version: String,
    pub tag_name: String,
    pub update_available: bool,
    pub release_name: String,
    pub release_notes: String,
    pub release_notes_html: String,
    pub release_url: String,
    pub published_at: Option<String>,
}

struct CachedUpdateCheck {
    result: UpdateCheckResult,
    checked_at: Instant,
}

#[derive(Default)]
pub struct UpdaterRuntime {
    cached: Mutex<Option<CachedUpdateCheck>>,
    installing: Mutex<bool>,
}

#[derive(Deserialize, Default)]
pub struct CheckUpdateQuery {
    pub force: Option<u8>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct InstallUpdatePayload {
    pub tag_name: Option<String>,
}

fn find_curl_bin() -> &'static str {
    #[cfg(windows)]
    {
        if Path::new(r"C:\Windows\System32\curl.exe").is_file() {
            return r"C:\Windows\System32\curl.exe";
        }
        "curl.exe"
    }
    #[cfg(not(windows))]
    {
        "curl"
    }
}

pub fn parse_semver_tuple(raw: &str) -> Option<(u32, u32, u32)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next().unwrap_or(trimmed);
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    Some((major, minor, patch))
}

fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_semver_tuple(latest), parse_semver_tuple(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

fn expected_asset_name() -> &'static str {
    #[cfg(windows)]
    {
        "mdv-windows-x86_64.zip"
    }
    #[cfg(target_os = "macos")]
    {
        "mdv-macos-universal.tar.gz"
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        "mdv-linux-x86_64.tar.gz"
    }
}

fn configure_hidden_cmd(cmd: &mut Command) {
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
}

fn optional_github_token() -> Option<String> {
    for key in ["GITHUB_TOKEN", "GH_TOKEN"] {
        if let Ok(val) = std::env::var(key) {
            let t = val.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    None
}

fn verify_asset_reachable(tag: &str, asset_name: &str) -> bool {
    let url = format!(
        "https://github.com/{}/releases/download/{}/{}",
        REPO, tag, asset_name
    );
    let mut cmd = Command::new(find_curl_bin());
    configure_hidden_cmd(&mut cmd);
    cmd.args([
        "-fsSLI",
        "--max-time",
        "8",
        "-o",
        if cfg!(windows) { "NUL" } else { "/dev/null" },
        "-w",
        "%{http_code}",
        &url,
    ]);
    if let Ok(out) = cmd.output() {
        let code = String::from_utf8_lossy(&out.stdout);
        return out.status.success() && code.trim().starts_with('2');
    }
    false
}

fn fetch_latest_release_via_api() -> Option<UpdateCheckResult> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let api_url = format!("https://api.github.com/repos/{}/releases/latest", REPO);

    let mut cmd = Command::new(find_curl_bin());
    configure_hidden_cmd(&mut cmd);
    cmd.args([
        "-fsSL",
        "--max-time",
        "8",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: mdv-updater",
    ]);
    if let Some(tok) = optional_github_token() {
        cmd.arg("-H").arg(format!("Authorization: Bearer {}", tok));
    }
    cmd.arg(&api_url);

    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let val: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let tag_name = val.get("tag_name")?.as_str()?.trim().to_string();
    if tag_name.is_empty() {
        return None;
    }

    let wanted_asset = expected_asset_name();
    let has_asset = val
        .get("assets")
        .and_then(|a| a.as_array())
        .map(|arr| {
            arr.iter().any(|item| {
                item.get("name")
                    .and_then(|n| n.as_str())
                    .map(|n| n == wanted_asset)
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false);

    let latest_clean = tag_name.trim_start_matches(['v', 'V']).to_string();
    let newer = is_newer_version(&latest_clean, &current) && has_asset;
    let release_name = val
        .get("name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(&tag_name)
        .to_string();
    let release_notes = val
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let release_notes_html = render_release_notes_markdown(&release_notes, &release_name, &tag_name);
    let release_url = val
        .get("html_url")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("https://github.com/{}/releases/tag/{}", REPO, tag_name));
    let published_at = val
        .get("published_at")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    Some(UpdateCheckResult {
        ok: true,
        current_version: current,
        latest_version: latest_clean,
        tag_name,
        update_available: newer,
        release_name,
        release_notes,
        release_notes_html,
        release_url,
        published_at,
    })
}

/// Rate-limit-free fallback using GitHub's 302 redirect on `/releases/latest`
fn fetch_latest_release_via_redirect() -> Result<UpdateCheckResult, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let latest_url = format!("https://github.com/{}/releases/latest", REPO);

    let mut cmd = Command::new(find_curl_bin());
    configure_hidden_cmd(&mut cmd);
    cmd.args([
        "-fsSLI",
        "--max-time",
        "8",
        "-o",
        if cfg!(windows) { "NUL" } else { "/dev/null" },
        "-w",
        "%{url_effective}",
        &latest_url,
    ]);

    let out = cmd
        .output()
        .map_err(|e| format!("No se pudo ejecutar curl: {}", e))?;
    if !out.status.success() {
        return Err("No se pudo conectar con GitHub Releases.".to_string());
    }

    let effective = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let tag_name = effective
        .rsplit("/tag/")
        .next()
        .filter(|s| !s.is_empty() && !s.contains('/'))
        .ok_or_else(|| "No se pudo determinar la última versión publicada.".to_string())?
        .to_string();

    let latest_clean = tag_name.trim_start_matches(['v', 'V']).to_string();
    let mut newer = is_newer_version(&latest_clean, &current);
    if newer && !verify_asset_reachable(&tag_name, expected_asset_name()) {
        // Release tag exists, but CI is still uploading binaries
        newer = false;
    }

    Ok(UpdateCheckResult {
        ok: true,
        current_version: current,
        latest_version: latest_clean,
        tag_name: tag_name.clone(),
        update_available: newer,
        release_name: format!("mdv {}", tag_name),
        release_notes: String::new(),
        release_notes_html: String::new(),
        release_url: format!("https://github.com/{}/releases/tag/{}", REPO, tag_name),
        published_at: None,
    })
}

fn render_release_notes_markdown(raw_md: &str, release_name: &str, tag_name: &str) -> String {
    let trimmed = raw_md.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let cleaned = strip_redundant_leading_release_h1(trimmed, release_name, tag_name);
    if cleaned.is_empty() {
        return String::new();
    }
    let base = crate::instabox::FsLocation::Local(std::env::temp_dir());
    crate::markdown::render_markdown_document_at(cleaned, &base).html
}

fn strip_redundant_leading_release_h1<'a>(
    md: &'a str,
    release_name: &str,
    tag_name: &str,
) -> &'a str {
    let Some((first_line, rest)) = md.split_once('\n') else {
        return md;
    };
    let head = first_line.trim();
    if let Some(h1_text) = head.strip_prefix("# ") {
        let h1_clean = h1_text.trim();
        let h1_low = h1_clean.to_ascii_lowercase();
        let rel_low = release_name.trim().to_ascii_lowercase();
        let tag_low = tag_name.trim().to_ascii_lowercase();
        if (!rel_low.is_empty() && h1_low == rel_low)
            || (!tag_low.is_empty() && (h1_low == tag_low || h1_low == format!("mdv {}", tag_low)))
        {
            return rest.trim_start();
        }
    }
    md
}

fn check_latest_release_blocking() -> Result<UpdateCheckResult, String> {
    if let Some(res) = fetch_latest_release_via_api() {
        return Ok(res);
    }
    fetch_latest_release_via_redirect()
}

pub async fn api_update_check_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<CheckUpdateQuery>,
) -> Response {
    let force = q.force == Some(1);
    if !force {
        if let Ok(guard) = state.updater.cached.lock() {
            if let Some(ref entry) = *guard {
                if entry.checked_at.elapsed() < CHECK_CACHE_TTL {
                    return Json(entry.result.clone()).into_response();
                }
            }
        }
    }

    let res = tokio::task::spawn_blocking(check_latest_release_blocking).await;
    match res {
        Ok(Ok(info)) => {
            if let Ok(mut guard) = state.updater.cached.lock() {
                *guard = Some(CachedUpdateCheck {
                    result: info.clone(),
                    checked_at: Instant::now(),
                });
            }
            Json(info).into_response()
        }
        Ok(Err(err)) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({
                "ok": false,
                "currentVersion": env!("CARGO_PKG_VERSION"),
                "error": err,
            })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "ok": false,
                "currentVersion": env!("CARGO_PKG_VERSION"),
                "error": err.to_string(),
            })),
        )
            .into_response(),
    }
}

fn download_file(url: &str, dest: &Path) -> Result<(), String> {
    let mut cmd = Command::new(find_curl_bin());
    configure_hidden_cmd(&mut cmd);
    cmd.args(["-fsSL", "--max-time", "120", "-o"]);
    cmd.arg(dest);
    cmd.arg(url);
    let out = cmd
        .output()
        .map_err(|e| format!("Error al iniciar descarga: {}", e))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("Falló la descarga desde {}", url)
        } else {
            stderr
        });
    }
    Ok(())
}

fn find_tar_bin() -> &'static str {
    #[cfg(windows)]
    {
        if Path::new(r"C:\Windows\System32\tar.exe").is_file() {
            return r"C:\Windows\System32\tar.exe";
        }
        "tar.exe"
    }
    #[cfg(not(windows))]
    {
        "tar"
    }
}

#[cfg(windows)]
enum InstallOutcome {
    InPlace(PathBuf),
    DeferredStaged {
        staged_exe: PathBuf,
        target_exe: PathBuf,
    },
}

#[cfg(not(windows))]
enum InstallOutcome {
    InPlace(PathBuf),
}

#[cfg(windows)]
fn cleanup_unlocked_old_binaries(dir: &Path) {
    let _ = fs::remove_file(dir.join("mdv.exe.old"));
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let s = name.to_string_lossy();
            if s.starts_with("mdv.exe.") && s.ends_with(".old") {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

#[cfg(windows)]
fn update_hkcu_uninstall_version(clean_ver: &str) {
    use std::os::windows::ffi::OsStrExt;
    const HKEY_CURRENT_USER: isize = (0x8000_0001u32 as i32) as isize;
    const KEY_SET_VALUE: u32 = 0x0002;
    const REG_SZ: u32 = 1;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            hkey: isize,
            lp_sub_key: *const u16,
            ul_options: u32,
            sam_desired: u32,
            phk_result: *mut isize,
        ) -> i32;
        fn RegSetValueExW(
            hkey: isize,
            lp_value_name: *const u16,
            reserved: u32,
            dw_type: u32,
            lp_data: *const u8,
            cb_data: u32,
        ) -> i32;
        fn RegCloseKey(hkey: isize) -> i32;
    }

    let subkey: Vec<u16> =
        std::ffi::OsStr::new(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\mdv")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
    let val_name: Vec<u16> = std::ffi::OsStr::new("DisplayVersion")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let val_data: Vec<u16> = std::ffi::OsStr::new(clean_ver)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut hkey: isize = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_SET_VALUE, &mut hkey) == 0 {
            let _ = RegSetValueExW(
                hkey,
                val_name.as_ptr(),
                0,
                REG_SZ,
                val_data.as_ptr() as *const u8,
                (val_data.len() * 2) as u32,
            );
            let _ = RegCloseKey(hkey);
        }
    }
}

#[cfg(windows)]
fn spawn_deferred_staged_binary(
    staged_exe: &Path,
    target_exe: &Path,
    launch_ws_dir: Option<&Path>,
    reopen_target: Option<&str>,
) {
    crate::win_app::allow_foreground_activation(None);
    let mut cmd = Command::new(staged_exe);
    configure_hidden_cmd(&mut cmd);
    cmd.current_dir(std::env::temp_dir())
        .arg("--apply-staged-update")
        .arg(target_exe);
    if let Some(ws) = launch_ws_dir {
        cmd.arg("--workspace").arg(ws);
    }
    cmd.stdout(Stdio::null()).stderr(Stdio::null());
    if let Some(target) = reopen_target.filter(|s| !s.trim().is_empty()) {
        cmd.arg("--").arg(target);
    }
    if let Ok(child) = cmd.spawn() {
        crate::win_app::allow_foreground_activation(Some(child.id()));
    }
}

#[cfg(windows)]
pub fn apply_staged_windows_update(
    target_exe_raw: &str,
    reopen_target: Option<&str>,
    launch_ws_raw: Option<&str>,
) {
    let target_exe = PathBuf::from(target_exe_raw.trim());
    let Ok(staged_self) = std::env::current_exe() else {
        return;
    };
    std::thread::sleep(Duration::from_millis(280));

    let mut copied = false;
    for _ in 0..40 {
        if let Some(parent) = target_exe.parent() {
            cleanup_unlocked_old_binaries(parent);
        }
        if fs::copy(&staged_self, &target_exe).is_ok() {
            copied = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }

    if !copied {
        return;
    }

    if let Some(parent) = target_exe.parent() {
        cleanup_unlocked_old_binaries(parent);
    }
    update_hkcu_uninstall_version(env!("CARGO_PKG_VERSION"));

    if let Some(reopen) = reopen_target.filter(|s| !s.trim().is_empty()) {
        crate::win_app::allow_foreground_activation(None);
        let safe_cwd = launch_ws_raw
            .map(PathBuf::from)
            .filter(|p| p.is_dir() && !p.to_string_lossy().starts_with(r"\\"))
            .or_else(|| dirs::home_dir().filter(|p| p.is_dir()))
            .unwrap_or_else(std::env::temp_dir);
        let mut launch = Command::new(&target_exe);
        configure_hidden_cmd(&mut launch);
        launch.current_dir(safe_cwd);
        if let Some(ws) = launch_ws_raw.filter(|s| !s.trim().is_empty()) {
            launch.arg("--workspace").arg(ws);
        }
        launch
            .arg("--")
            .arg(reopen)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Ok(ch) = launch.spawn() {
            crate::win_app::allow_foreground_activation(Some(ch.id()));
        }
    }
}

#[cfg(windows)]
fn install_release_binary_blocking(tag: &str) -> Result<InstallOutcome, String> {
    let self_exe =
        std::env::current_exe().map_err(|e| format!("No se pudo ubicar mdv.exe: {}", e))?;
    let parent_dir = self_exe
        .parent()
        .ok_or_else(|| "Ruta de mdv.exe inválida".to_string())?;
    let tmp_dir = std::env::temp_dir().join(format!("mdv-self-update-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).map_err(|e| format!("Crear carpeta temporal: {}", e))?;

    let zip_path = tmp_dir.join("mdv-windows-x86_64.zip");
    let extract_dir = tmp_dir.join("extracted");
    fs::create_dir_all(&extract_dir).map_err(|e| e.to_string())?;

    let url = format!(
        "https://github.com/{}/releases/download/{}/mdv-windows-x86_64.zip",
        REPO, tag
    );
    download_file(&url, &zip_path)?;

    let mut tar_cmd = Command::new(find_tar_bin());
    configure_hidden_cmd(&mut tar_cmd);
    tar_cmd
        .current_dir(std::env::temp_dir())
        .arg("-xf")
        .arg(&zip_path)
        .arg("-C")
        .arg(&extract_dir);
    let out = tar_cmd
        .output()
        .map_err(|e| format!("Error al descomprimir actualización: {}", e))?;
    if !out.status.success() {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(format!(
            "No se pudo descomprimir el paquete ZIP: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }

    let staged_exe = extract_dir.join("mdv.exe");
    let meta = fs::metadata(&staged_exe)
        .map_err(|_| "El paquete descargado no contiene mdv.exe".to_string())?;
    if meta.len() < 512_000 {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err("El ejecutable descargado está incompleto o corrupto.".to_string());
    }

    cleanup_unlocked_old_binaries(parent_dir);

    let clean_ver = tag.trim_start_matches(['v', 'V']);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let unique_old = parent_dir.join(format!("mdv.exe.{}.{}.old", std::process::id(), stamp));

    let mut in_place_ok = false;
    if fs::rename(&self_exe, &unique_old).is_ok() {
        if fs::copy(&staged_exe, &self_exe).is_ok() {
            in_place_ok = true;
        } else {
            let _ = fs::rename(&unique_old, &self_exe);
        }
    }

    if !in_place_ok {
        return Ok(InstallOutcome::DeferredStaged {
            staged_exe,
            target_exe: self_exe,
        });
    }

    update_hkcu_uninstall_version(clean_ver);
    let _ = fs::remove_dir_all(&tmp_dir);
    Ok(InstallOutcome::InPlace(self_exe))
}

#[cfg(not(windows))]
fn install_release_binary_blocking(tag: &str) -> Result<InstallOutcome, String> {
    use std::os::unix::fs::PermissionsExt;

    let raw_exe =
        std::env::current_exe().map_err(|e| format!("No se pudo ubicar el binario mdv: {}", e))?;
    // Follow symlinks (e.g. `~/.local/bin/mdv -> /Applications/mdv.app/Contents/MacOS/mdv` on macOS)
    // so updates replace the actual bundle executable instead of overwriting the CLI symlink with an
    // unbundled raw Mach-O binary!
    let self_exe = fs::canonicalize(&raw_exe).unwrap_or(raw_exe);
    let tmp_dir = std::env::temp_dir().join(format!("mdv-self-update-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).map_err(|e| format!("Crear carpeta temporal: {}", e))?;

    let asset_name = expected_asset_name();
    let tar_path = tmp_dir.join(asset_name);
    let url = format!(
        "https://github.com/{}/releases/download/{}/{}",
        REPO, tag, asset_name
    );
    download_file(&url, &tar_path)?;

    let out = Command::new(find_tar_bin())
        .arg("-xzf")
        .arg(&tar_path)
        .arg("-C")
        .arg(&tmp_dir)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("No se pudo extraer tar.gz: {}", e))?;
    if !out.status.success() {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(format!(
            "Error al descomprimir {}: {}",
            asset_name,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }

    let extracted_bin = tmp_dir.join("mdv");
    let meta =
        fs::metadata(&extracted_bin).map_err(|_| "El archivo descargado no contiene mdv".to_string())?;
    if meta.len() < 512_000 {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err("El binario descargado está incompleto.".to_string());
    }
    let _ = fs::set_permissions(&extracted_bin, fs::Permissions::from_mode(0o755));

    // Stage next to target binary so rename(2) is atomic on the same filesystem (avoids ETXTBSY)
    let parent_dir = self_exe
        .parent()
        .ok_or_else(|| "Ruta de binario inválida".to_string())?;
    let staged_target = parent_dir.join(format!(".mdv.update.{}", std::process::id()));
    fs::copy(&extracted_bin, &staged_target).map_err(|e| {
        let _ = fs::remove_dir_all(&tmp_dir);
        format!(
            "No hay permisos de escritura en '{}' para actualizar mdv: {}",
            parent_dir.display(),
            e
        )
    })?;
    let _ = fs::set_permissions(&staged_target, fs::Permissions::from_mode(0o755));
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("/usr/bin/xattr")
            .args(["-cr"])
            .arg(&staged_target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = Command::new("/usr/bin/codesign")
            .args(["--force", "--sign", "-"])
            .arg(&staged_target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    if let Err(e) = fs::rename(&staged_target, &self_exe) {
        let _ = fs::remove_file(&staged_target);
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(format!("No se pudo reemplazar el ejecutable mdv: {}", e));
    }

    #[cfg(target_os = "macos")]
    {
        let clean_ver = tag.trim_start_matches(['v', 'V']);
        if let Some(contents_dir) = parent_dir
            .parent()
            .filter(|d| d.file_name().and_then(|n| n.to_str()) == Some("Contents"))
        {
            let plist_path = contents_dir.join("Info.plist");
            if plist_path.is_file() {
                for key in ["CFBundleShortVersionString", "CFBundleVersion"] {
                    let _ = Command::new("/usr/bin/plutil")
                        .args(["-replace", key, "-string", clean_ver])
                        .arg(&plist_path)
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status();
                }
                let _ = Command::new("/usr/bin/plutil")
                    .args([
                        "-replace",
                        "NSAppleEventsUsageDescription",
                        "-string",
                        "mdv utiliza Apple Events para mostrar y controlar la reproducción actual en Spotify y Apple Music.",
                    ])
                    .arg(&plist_path)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
            if let Some(app_bundle) = contents_dir.parent() {
                let _ = Command::new("/usr/bin/codesign")
                    .args(["--force", "--deep", "--sign", "-"])
                    .arg(app_bundle)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        }
    }

    // If running inside WSL2 and native Windows host mdv.exe is installed on /mnt/c, update it too!
    #[cfg(all(unix, not(target_os = "macos")))]
    if let Some(win_exe) = crate::find_windows_native_mdv_exe() {
        if win_exe.to_string_lossy().starts_with("/mnt/") {
            let win_zip = tmp_dir.join("mdv-win.zip");
            let win_url = format!(
                "https://github.com/{}/releases/download/{}/mdv-windows-x86_64.zip",
                REPO, tag
            );
            if download_file(&win_url, &win_zip).is_ok() {
                let win_extract = tmp_dir.join("win-ext");
                let _ = fs::create_dir_all(&win_extract);
                let py_ok = Command::new("python3")
                    .args([
                        "-c",
                        "import sys, zipfile; zipfile.ZipFile(sys.argv[1]).extract('mdv.exe', sys.argv[2])",
                    ])
                    .arg(&win_zip)
                    .arg(&win_extract)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                let new_win_exe = win_extract.join("mdv.exe");
                if py_ok && new_win_exe.is_file() {
                    let old_win = win_exe.with_extension("exe.old");
                    let _ = fs::remove_file(&old_win);
                    let _ = fs::rename(&win_exe, &old_win);
                    if fs::copy(&new_win_exe, &win_exe).is_err() {
                        let _ = fs::rename(&old_win, &win_exe);
                    } else {
                        let _ = fs::set_permissions(&win_exe, fs::Permissions::from_mode(0o755));
                    }
                }
            }
        }
    }

    let _ = fs::remove_dir_all(&tmp_dir);
    Ok(InstallOutcome::InPlace(self_exe))
}

pub(crate) fn spawn_hot_restart_server(
    new_exe: &Path,
    launch_ws_dir: &Path,
    target_uri_or_path: &str,
    port: u16,
    reopen_window: bool,
) {
    // Spawn `new_exe` directly without `cmd.exe` or `sh` wrappers (eliminates Windows MSVCRT `\"`
    // quote corruption on `cmd.exe /c`, while `main.rs` retries `TcpListener::bind` until the old
    // process releases `port`).
    #[cfg(windows)]
    crate::win_app::allow_foreground_activation(None);

    let safe_cwd = if launch_ws_dir.is_dir() && !launch_ws_dir.to_string_lossy().starts_with(r"\\") {
        launch_ws_dir.to_path_buf()
    } else {
        dirs::home_dir()
            .filter(|p| p.is_dir())
            .unwrap_or_else(std::env::temp_dir)
    };

    let mut cmd = Command::new(new_exe);
    cmd.current_dir(safe_cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    if reopen_window || port == 0 {
        cmd.arg("--workspace")
            .arg(launch_ws_dir)
            .arg("--")
            .arg(target_uri_or_path);
    } else {
        cmd.arg("--workspace")
            .arg(launch_ws_dir)
            .arg("--server-child")
            .arg("--port")
            .arg(port.to_string())
            .arg("--no-open")
            .arg("--")
            .arg(target_uri_or_path);
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }

    if let Ok(_child) = cmd.spawn() {
        #[cfg(windows)]
        crate::win_app::allow_foreground_activation(Some(_child.id()));
    }
}

pub async fn api_update_install_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<InstallUpdatePayload>,
) -> Response {
    {
        let mut installing = match state.updater.installing.lock() {
            Ok(g) => g,
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({ "ok": false, "error": "Estado interno inválido" })),
                )
                    .into_response();
            }
        };
        if *installing {
            return (
                StatusCode::CONFLICT,
                Json(serde_json::json!({ "ok": false, "error": "Ya hay una actualización en curso." })),
            )
                .into_response();
        }
        *installing = true;
    }

    let requested_tag = payload
        .tag_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());

    let target_tag = match requested_tag {
        Some(t) => t,
        None => {
            match tokio::task::spawn_blocking(check_latest_release_blocking).await {
                Ok(Ok(info)) if info.update_available => info.tag_name,
                Ok(Ok(info)) => {
                    if let Ok(mut g) = state.updater.installing.lock() {
                        *g = false;
                    }
                    return Json(serde_json::json!({
                        "ok": true,
                        "alreadyUpToDate": true,
                        "newVersion": info.current_version,
                    }))
                    .into_response();
                }
                Ok(Err(e)) => {
                    if let Ok(mut g) = state.updater.installing.lock() {
                        *g = false;
                    }
                    return (
                        StatusCode::BAD_GATEWAY,
                        Json(serde_json::json!({ "ok": false, "error": e })),
                    )
                        .into_response();
                }
                Err(e) => {
                    if let Ok(mut g) = state.updater.installing.lock() {
                        *g = false;
                    }
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
                    )
                        .into_response();
                }
            }
        }
    };

    // Guard tag syntax to safe release tag characters only
    if !target_tag
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
    {
        if let Ok(mut g) = state.updater.installing.lock() {
            *g = false;
        }
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": "Etiqueta de versión inválida." })),
        )
            .into_response();
    }

    let launch_ws_dir = state.local_launch_dir.clone();
    let target_uri_or_path = state.workspace_loc().to_uri_or_path();
    let tag_for_task = target_tag.clone();
    let install_res =
        tokio::task::spawn_blocking(move || install_release_binary_blocking(&tag_for_task)).await;

    let outcome = match install_res {
        Ok(Ok(o)) => o,
        Ok(Err(e)) => {
            if let Ok(mut g) = state.updater.installing.lock() {
                *g = false;
            }
            return (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({ "ok": false, "error": e })),
            )
                .into_response();
        }
        Err(e) => {
            if let Ok(mut g) = state.updater.installing.lock() {
                *g = false;
            }
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
            )
                .into_response();
        }
    };

    let new_version = target_tag.trim_start_matches(['v', 'V']).to_string();
    let bound_port = state.bound_port.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(windows)]
    let reopen_win =
        state.is_foreground_win || matches!(outcome, InstallOutcome::DeferredStaged { .. });
    #[cfg(not(windows))]
    let reopen_win = state.is_foreground_win;

    let st = Arc::clone(&state);
    tokio::spawn(async move {
        // Give Axum ~180ms to flush the JSON HTTP response to WebView2 before exiting
        tokio::time::sleep(Duration::from_millis(180)).await;
        match outcome {
            InstallOutcome::InPlace(new_exe) => {
                spawn_hot_restart_server(
                    &new_exe,
                    &launch_ws_dir,
                    &target_uri_or_path,
                    bound_port,
                    reopen_win,
                );
            }
            #[cfg(windows)]
            InstallOutcome::DeferredStaged {
                staged_exe,
                target_exe,
            } => {
                spawn_deferred_staged_binary(
                    &staged_exe,
                    &target_exe,
                    Some(&launch_ws_dir),
                    Some(&target_uri_or_path),
                );
            }
        }
        // Kill child bridges & PTYs on a detached thread with a strict 250ms cap so a slow child
        // process (`ch.wait()`) can NEVER block `exit(0)` from releasing the TCP port!
        let st_cleanup = Arc::clone(&st);
        let cleanup_handle = std::thread::spawn(move || {
            st_cleanup.instabox_mgr.shutdown_all();
            st_cleanup.pty_mgr.kill_all();
        });
        let deadline = Instant::now() + Duration::from_millis(250);
        while !cleanup_handle.is_finished() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(15));
        }
        std::process::exit(0);
    });

    Json(serde_json::json!({
        "ok": true,
        "newVersion": new_version,
        "tagName": target_tag,
        "port": bound_port,
        "reopenWindow": reopen_win,
        "restarting": true,
    }))
    .into_response()
}

pub fn run_cli_self_update() -> ! {
    println!("Buscando última versión de mdv en GitHub Releases...");
    let info = match check_latest_release_blocking() {
        Ok(i) => i,
        Err(e) => {
            eprintln!("Error al comprobar actualizaciones: {}", e);
            std::process::exit(1);
        }
    };
    if !info.update_available {
        println!(
            "✓ Ya estás en la última versión (mdv v{}).",
            info.current_version
        );
        std::process::exit(0);
    }
    println!(
        "Descargando e instalando mdv {}...",
        info.tag_name
    );
    match install_release_binary_blocking(&info.tag_name) {
        Ok(InstallOutcome::InPlace(_)) => {
            println!("✓ Actualizado correctamente a mdv v{}.", info.latest_version);
            std::process::exit(0);
        }
        #[cfg(windows)]
        Ok(InstallOutcome::DeferredStaged {
            staged_exe,
            target_exe,
        }) => {
            spawn_deferred_staged_binary(&staged_exe, &target_exe, None, None);
            println!("✓ Aplicando actualización a mdv v{}...", info.latest_version);
            std::process::exit(0);
        }
        Err(e) => {
            eprintln!("Error al actualizar mdv: {}", e);
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_release_notes_markdown_and_strips_duplicate_h1_title() {
        let raw = "# mdv v2.7.4\n\n## Novedades\n\n- **ClickUp**: terminales abiertas siempre arriba.\n- Código inline `claude --resume`.\n";
        let html = render_release_notes_markdown(raw, "mdv v2.7.4", "v2.7.4");
        assert!(!html.contains("<h1"), "duplicate H1 release title should be stripped");
        assert!(html.contains("Novedades"));
        assert!(html.contains("<strong>ClickUp</strong>"));
        assert!(html.contains("<code>claude --resume</code>"));
    }
}
