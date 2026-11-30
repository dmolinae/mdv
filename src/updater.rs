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
    #[cfg(not(windows))]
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
        release_url: format!("https://github.com/{}/releases/tag/{}", REPO, tag_name),
        published_at: None,
    })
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

#[cfg(windows)]
enum InstallOutcome {
    InPlace(PathBuf),
    DeferredHelper(PathBuf),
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
fn build_deferred_windows_update_script(
    tmp_dir: &Path,
    staged_exe: &Path,
    target_exe: &Path,
    ws_dir: &Path,
    clean_ver: &str,
    needs_elevation: bool,
) -> Result<PathBuf, String> {
    let parent_dir = target_exe
        .parent()
        .ok_or_else(|| "Ruta de mdv.exe inválida".to_string())?;

    let esc = |s: &str| s.replace('\'', "''");
    let staged_s = esc(&staged_exe.to_string_lossy());
    let target_s = esc(&target_exe.to_string_lossy());
    let appdir_s = esc(&parent_dir.to_string_lossy());
    let ws_s = esc(&ws_dir.to_string_lossy());
    let ver_s = esc(clean_ver);
    let tmp_s = esc(&tmp_dir.to_string_lossy());
    let elev_literal = if needs_elevation { "$true" } else { "$false" };

    let ps_body = format!(
        r#"$ErrorActionPreference = 'SilentlyContinue'
$StagedExe = '{staged_s}'
$TargetExe = '{target_s}'
$AppDir    = '{appdir_s}'
$WsDir     = '{ws_s}'
$CleanVer  = '{ver_s}'
$TmpDir    = '{tmp_s}'
$NeedsElev = {elev_literal}

Start-Sleep -Milliseconds 350

# Cerrar procesos mdv.exe activos (servidor y ventana nativa WebView2) para liberar handles sobre mdv.exe
Get-Process -Name 'mdv' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
& taskkill.exe /F /IM mdv.exe 2>$null | Out-Null

$Copied = $false
if (-not $NeedsElev) {{
    for ($i = 0; $i -lt 35; $i++) {{
        Start-Sleep -Milliseconds 200
        try {{
            Copy-Item -LiteralPath $StagedExe -Destination $TargetExe -Force -ErrorAction Stop
            if (Test-Path -LiteralPath $TargetExe) {{
                $Copied = $true
                break
            }}
        }} catch {{
            Get-Process -Name 'mdv' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
        }}
    }}
}}

if (-not $Copied) {{
    $EscStaged = $StagedExe.Replace("'", "''")
    $EscTarget = $TargetExe.Replace("'", "''")
    $ElevCmd = "Get-Process -Name 'mdv' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 350; Copy-Item -LiteralPath '$EscStaged' -Destination '$EscTarget' -Force"
    $Proc = Start-Process -FilePath 'powershell.exe' -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ArgumentList @('-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-Command', $ElevCmd)
    if ($Proc -and $Proc.ExitCode -eq 0) {{
        $Copied = $true
    }}
}}

Remove-Item -LiteralPath (Join-Path $AppDir 'mdv.exe.old') -Force -ErrorAction SilentlyContinue
Get-ChildItem -LiteralPath $AppDir -Filter 'mdv.exe.*.old' -ErrorAction SilentlyContinue | ForEach-Object {{
    Remove-Item -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue
}}

$UninstReg = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\mdv'
if (Test-Path $UninstReg) {{
    Set-ItemProperty -Path $UninstReg -Name 'DisplayVersion' -Value $CleanVer -ErrorAction SilentlyContinue
}}

if (Test-Path -LiteralPath $TargetExe) {{
    $SafeCwd = if ($WsDir -match '^[A-Za-z]:\\' -and (Test-Path -LiteralPath $WsDir)) {{
        $WsDir
    }} elseif ($env:USERPROFILE -and (Test-Path -LiteralPath $env:USERPROFILE)) {{
        $env:USERPROFILE
    }} else {{
        'C:\'
    }}
    $RawTarget = if ($WsDir) {{ $WsDir }} else {{ $SafeCwd }}
    $CleanTarget = if ($RawTarget.Length -gt 3) {{ $RawTarget.TrimEnd('\') }} else {{ $RawTarget }}
    $QuotedTarget = if ($CleanTarget -match '\s') {{ '"' + $CleanTarget + '"' }} else {{ $CleanTarget }}
    Start-Process -FilePath $TargetExe -ArgumentList @('--', $QuotedTarget) -WorkingDirectory $SafeCwd
}}

Start-Sleep -Milliseconds 600
Remove-Item -LiteralPath $TmpDir -Recurse -Force -ErrorAction SilentlyContinue
"#
    );

    let script_path = tmp_dir.join("apply-update.ps1");
    // Prepend UTF-8 BOM so Windows PowerShell 5.1 parses Unicode / UNC paths accurately
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(ps_body.as_bytes());
    fs::write(&script_path, bytes)
        .map_err(|e| format!("No se pudo crear script de actualización: {}", e))?;
    Ok(script_path)
}

#[cfg(windows)]
fn spawn_deferred_windows_helper(script_path: &Path) {
    crate::win_app::allow_foreground_activation(None);
    let mut ps = Command::new("powershell.exe");
    configure_hidden_cmd(&mut ps);
    ps.current_dir(std::env::temp_dir())
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-File",
        ])
        .arg(script_path)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Ok(child) = ps.spawn() {
        crate::win_app::allow_foreground_activation(Some(child.id()));
    }
}

#[cfg(windows)]
fn install_release_binary_blocking(tag: &str, ws_dir: &Path) -> Result<InstallOutcome, String> {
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

    let ps_cmd = format!(
        "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
        zip_path.to_string_lossy().replace('\'', "''"),
        extract_dir.to_string_lossy().replace('\'', "''"),
    );
    let mut ps = Command::new("powershell.exe");
    configure_hidden_cmd(&mut ps);
    ps.current_dir(std::env::temp_dir()).args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        &ps_cmd,
    ]);
    let out = ps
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

    // Try direct rename first; if WebView2 / another mdv.exe / Defender blocks DELETE share (os error 5),
    // seamlessly fall back to an out-of-process PowerShell swapper that closes mdv.exe, copies the new binary,
    // and relaunches the app window automatically!
    let mut in_place_ok = false;
    if fs::rename(&self_exe, &unique_old).is_ok() {
        if fs::copy(&staged_exe, &self_exe).is_ok() {
            in_place_ok = true;
        } else {
            let _ = fs::rename(&unique_old, &self_exe);
        }
    }

    if !in_place_ok {
        let probe_path = parent_dir.join(format!(".mdv-write-probe-{}", std::process::id()));
        let needs_elevation = match fs::write(&probe_path, b"ok") {
            Ok(_) => {
                let _ = fs::remove_file(&probe_path);
                false
            }
            Err(_) => true,
        };
        let script_path = build_deferred_windows_update_script(
            &tmp_dir,
            &staged_exe,
            &self_exe,
            ws_dir,
            clean_ver,
            needs_elevation,
        )?;
        return Ok(InstallOutcome::DeferredHelper(script_path));
    }

    // Update Uninstall DisplayVersion in HKCU if installed via mdv-setup
    let clean_ver_esc = clean_ver.replace('\'', "''");
    let mut reg_ps = Command::new("powershell.exe");
    configure_hidden_cmd(&mut reg_ps);
    reg_ps.current_dir(std::env::temp_dir()).args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        &format!(
            "if (Test-Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\mdv') {{ Set-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\mdv' -Name 'DisplayVersion' -Value '{}' }}",
            clean_ver_esc
        ),
    ]);
    let _ = reg_ps.status();

    let _ = fs::remove_dir_all(&tmp_dir);
    Ok(InstallOutcome::InPlace(self_exe))
}

#[cfg(not(windows))]
fn install_release_binary_blocking(tag: &str, _ws_dir: &Path) -> Result<InstallOutcome, String> {
    use std::os::unix::fs::PermissionsExt;

    let self_exe =
        std::env::current_exe().map_err(|e| format!("No se pudo ubicar el binario mdv: {}", e))?;
    let tmp_dir = std::env::temp_dir().join(format!("mdv-self-update-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).map_err(|e| format!("Crear carpeta temporal: {}", e))?;

    let tar_path = tmp_dir.join("mdv-linux-x86_64.tar.gz");
    let url = format!(
        "https://github.com/{}/releases/download/{}/mdv-linux-x86_64.tar.gz",
        REPO, tag
    );
    download_file(&url, &tar_path)?;

    let out = Command::new("tar")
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
            "Error al descomprimir mdv-linux-x86_64.tar.gz: {}",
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
    if let Err(e) = fs::rename(&staged_target, &self_exe) {
        let _ = fs::remove_file(&staged_target);
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(format!("No se pudo reemplazar el ejecutable mdv: {}", e));
    }

    // If running inside WSL2 and native Windows host mdv.exe is installed on /mnt/c, update it too!
    #[cfg(unix)]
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
        cmd.arg("--").arg(target_uri_or_path);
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
    let ws_for_task = launch_ws_dir.clone();
    let install_res =
        tokio::task::spawn_blocking(move || install_release_binary_blocking(&tag_for_task, &ws_for_task)).await;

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
    let reopen_win = state.is_foreground_win || matches!(outcome, InstallOutcome::DeferredHelper(_));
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
            InstallOutcome::DeferredHelper(script_path) => {
                spawn_deferred_windows_helper(&script_path);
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
