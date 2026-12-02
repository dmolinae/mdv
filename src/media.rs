use axum::{
    extract::State,
    response::{IntoResponse, Json},
};
use base64::{engine::general_purpose::STANDARD as B64_STD, Engine};
use serde::{Deserialize, Serialize};
use std::{
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{mpsc, Arc, Mutex},
    time::Duration,
};

use crate::AppState;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct MediaNowPlayingResponse {
    pub ok: bool,
    pub supported: bool,
    pub playing: bool,
    pub status: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub source_app: String,
    pub position_sec: f64,
    pub duration_sec: f64,
}

impl MediaNowPlayingResponse {
    pub fn idle(supported: bool) -> Self {
        Self {
            ok: true,
            supported,
            playing: false,
            status: "stopped".to_string(),
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            source_app: String::new(),
            position_sec: 0.0,
            duration_sec: 0.0,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaControlPayload {
    pub action: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawBridgeResponse {
    #[serde(default)]
    ok: bool,
    #[serde(default)]
    supported: bool,
    #[serde(default)]
    has_session: Option<bool>,
    #[serde(default)]
    did_act: Option<bool>,
    #[serde(default)]
    playing: bool,
    #[serde(default)]
    status: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    artist: String,
    #[serde(default)]
    album: String,
    #[serde(default)]
    source_app: String,
    #[serde(default)]
    position_sec: f64,
    #[serde(default)]
    duration_sec: f64,
}

struct PsMediaBridge {
    child: Child,
    stdin: ChildStdin,
    line_rx: mpsc::Receiver<String>,
}

#[derive(Default)]
pub struct MediaManager {
    ps_bridge: Mutex<Option<PsMediaBridge>>,
}

impl Drop for MediaManager {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub fn prettify_source_app(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let low = trimmed.to_ascii_lowercase();
    if low.contains("spotify") {
        return "Spotify".to_string();
    }
    if low.contains("applemusic") || low == "music" || low.contains("itunes") {
        return "Apple Music".to_string();
    }
    if low.contains("msedge") || low == "edge" {
        return "Edge".to_string();
    }
    if low.contains("brave") {
        return "Brave".to_string();
    }
    if low.contains("chrome") || low.contains("chromium") {
        return "Chrome".to_string();
    }
    if low.contains("firefox") || low.contains("308046b0af4a39cb") {
        return "Firefox".to_string();
    }
    if low.contains("zen") {
        return "Zen".to_string();
    }
    if low.contains("vivaldi") {
        return "Vivaldi".to_string();
    }
    if low.contains("opera") {
        return "Opera".to_string();
    }
    if low.contains("arc") {
        return "Arc".to_string();
    }
    if low.contains("tidal") {
        return "Tidal".to_string();
    }
    if low.contains("vlc") {
        return "VLC".to_string();
    }
    if low.contains("foobar") {
        return "foobar2000".to_string();
    }
    if low.contains("aimp") {
        return "AIMP".to_string();
    }
    let base = trimmed
        .rsplit(['\\', '/', '!'])
        .next()
        .unwrap_or(trimmed)
        .trim_end_matches(".exe")
        .trim_end_matches(".EXE");
    base.to_string()
}

const PS_SMTC_BRIDGE_SCRIPT: &str = r#"
$ErrorActionPreference = 'SilentlyContinue'
[Console]::InputEncoding = [System.Text.Encoding]::UTF8
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTaskGen = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
  $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
})[0]
function Await-Op($op, [Type]$t) {
  if ($null -eq $op -or $null -eq $asTaskGen) { return $null }
  $m = $asTaskGen.MakeGenericMethod($t)
  $task = $m.Invoke($null, @($op))
  if ($task.Wait(1400)) { return $task.Result }
  return $null
}
$null = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows.Media.Control, ContentType = WindowsRuntime]
$null = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties, Windows.Media.Control, ContentType = WindowsRuntime]
$mgr = Await-Op ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager])

function Pick-Session($m) {
  if ($null -eq $m) { return $null }
  $all = $m.GetSessions()
  if ($null -ne $all) {
    foreach ($s in $all) {
      $pi = $s.GetPlaybackInfo()
      if ($null -ne $pi -and [int]$pi.PlaybackStatus -eq 4) { return $s }
    }
  }
  $cur = $m.GetCurrentSession()
  if ($null -ne $cur) { return $cur }
  if ($null -ne $all -and $all.Count -gt 0) { return $all[0] }
  return $null
}

while ($true) {
  $line = [Console]::In.ReadLine()
  if ($null -eq $line) { break }
  $cmd = $line.Trim()
  if ($cmd -eq 'quit') { break }
  if ($null -eq $mgr) {
    $mgr = Await-Op ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager])
  }
  $sess = Pick-Session $mgr
  $didAct = $false
  if ($null -ne $sess) {
    if ($cmd -eq 'play_pause') { $didAct = [bool](Await-Op ($sess.TryTogglePlayPauseAsync()) ([bool])) }
    elseif ($cmd -eq 'next') { $didAct = [bool](Await-Op ($sess.TrySkipNextAsync()) ([bool])) }
    elseif ($cmd -eq 'prev') { $didAct = [bool](Await-Op ($sess.TrySkipPreviousAsync()) ([bool])) }
    if ($cmd -ne 'status') {
      Start-Sleep -Milliseconds 140
      $sess = Pick-Session $mgr
    }
  }
  if ($null -eq $sess) {
    $empty = @{ ok = $true; supported = $true; hasSession = $false; didAct = $didAct; playing = $false; status = 'stopped'; title = ''; artist = ''; album = ''; sourceApp = ''; positionSec = 0; durationSec = 0 }
    [Console]::Out.WriteLine(($empty | ConvertTo-Json -Compress))
    [Console]::Out.Flush()
    continue
  }
  $pb = $sess.GetPlaybackInfo()
  $stCode = if ($null -ne $pb) { [int]$pb.PlaybackStatus } else { 0 }
  $stStr = if ($stCode -eq 4) { 'playing' } elseif ($stCode -eq 5) { 'paused' } else { 'stopped' }
  $props = Await-Op ($sess.TryGetMediaPropertiesAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties])
  $tl = $sess.GetTimelineProperties()
  $pos = 0.0
  $dur = 0.0
  if ($null -ne $tl) {
    $pos = [double]$tl.Position.TotalSeconds
    $dur = [double]$tl.EndTime.TotalSeconds
    if ($stCode -eq 4 -and $tl.LastUpdatedTime.Year -gt 2000) {
      $pos = $pos + ([DateTimeOffset]::UtcNow - $tl.LastUpdatedTime).TotalSeconds
    }
    if ($dur -gt 0 -and $pos -gt $dur) { $pos = $dur }
    if ($pos -lt 0) { $pos = 0 }
  }
  $res = @{
    ok = $true
    supported = $true
    hasSession = $true
    didAct = $didAct
    playing = ($stCode -eq 4)
    status = $stStr
    title = if ($null -ne $props -and $null -ne $props.Title) { [string]$props.Title } else { '' }
    artist = if ($null -ne $props -and $null -ne $props.Artist) { [string]$props.Artist } else { '' }
    album = if ($null -ne $props -and $null -ne $props.AlbumTitle) { [string]$props.AlbumTitle } else { '' }
    sourceApp = [string]$sess.SourceAppUserModelId
    positionSec = [math]::Round($pos, 1)
    durationSec = [math]::Round($dur, 1)
  }
  [Console]::Out.WriteLine(($res | ConvertTo-Json -Compress))
  [Console]::Out.Flush()
}
"#;

fn encode_powershell_utf16le_base64(script: &str) -> String {
    let mut bytes = Vec::with_capacity(script.len() * 2);
    for unit in script.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    B64_STD.encode(bytes)
}

fn locate_windows_powershell_51() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let p = Path::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe");
        if p.is_file() {
            return Some(p.to_path_buf());
        }
        Some(PathBuf::from("powershell.exe"))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        for cand in [
            "/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe",
            "/mnt/c/WINDOWS/system32/WindowsPowerShell/v1.0/powershell.exe",
        ] {
            let p = Path::new(cand);
            if p.is_file() {
                return Some(p.to_path_buf());
            }
        }
        None
    }
    #[cfg(target_os = "macos")]
    {
        None
    }
}

#[cfg(windows)]
fn send_win32_media_key_fallback(action: &str) {
    const VK_MEDIA_NEXT_TRACK: u8 = 0xB0;
    const VK_MEDIA_PREV_TRACK: u8 = 0xB1;
    const VK_MEDIA_PLAY_PAUSE: u8 = 0xB3;
    const KEYEVENTF_EXTENDEDKEY: u32 = 0x0001;
    const KEYEVENTF_KEYUP: u32 = 0x0002;

    #[link(name = "user32")]
    extern "system" {
        fn keybd_event(bVk: u8, bScan: u8, dwFlags: u32, dwExtraInfo: usize);
    }

    let vk = match action {
        "play_pause" => VK_MEDIA_PLAY_PAUSE,
        "next" => VK_MEDIA_NEXT_TRACK,
        "prev" => VK_MEDIA_PREV_TRACK,
        _ => return,
    };
    unsafe {
        keybd_event(vk, 0, KEYEVENTF_EXTENDEDKEY, 0);
        keybd_event(vk, 0, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP, 0);
    }
}

impl MediaManager {
    pub fn shutdown(&self) {
        if let Ok(mut guard) = self.ps_bridge.lock() {
            if let Some(mut bridge) = guard.take() {
                let _ = writeln!(bridge.stdin, "quit");
                let _ = bridge.stdin.flush();
                let _ = bridge.child.kill();
                let _ = bridge.child.wait();
            }
        }
    }

    fn spawn_ps_bridge(ps_exe: &Path) -> Option<PsMediaBridge> {
        let encoded = encode_powershell_utf16le_base64(PS_SMTC_BRIDGE_SCRIPT);
        let mut cmd = Command::new(ps_exe);
        cmd.args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &encoded,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd.spawn().ok()?;
        let stdin = child.stdin.take()?;
        let stdout = child.stdout.take()?;
        let (tx, rx) = mpsc::sync_channel::<String>(8);

        let _ = std::thread::Builder::new()
            .name("mdv-smtc-rd".into())
            .spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.lines().map_while(Result::ok) {
                    let trimmed = line.trim();
                    if trimmed.starts_with('{') && tx.send(trimmed.to_string()).is_err() {
                        break;
                    }
                }
            });

        Some(PsMediaBridge {
            child,
            stdin,
            line_rx: rx,
        })
    }

    fn query_ps_bridge(&self, ps_exe: &Path, command: &str) -> Option<RawBridgeResponse> {
        let mut guard = self.ps_bridge.lock().ok()?;
        if guard.is_none() {
            *guard = Self::spawn_ps_bridge(ps_exe);
        }

        let mut resp_line: Option<String> = None;
        if let Some(ref mut bridge) = *guard {
            if writeln!(bridge.stdin, "{}", command).is_ok() && bridge.stdin.flush().is_ok() {
                if let Ok(line) = bridge.line_rx.recv_timeout(Duration::from_millis(2200)) {
                    resp_line = Some(line);
                }
            }
        }

        if resp_line.is_none() {
            if let Some(mut dead) = guard.take() {
                let _ = dead.child.kill();
                let _ = dead.child.wait();
            }
            // Retry once with a fresh bridge in case the PowerShell worker exited
            *guard = Self::spawn_ps_bridge(ps_exe);
            if let Some(ref mut bridge) = *guard {
                if writeln!(bridge.stdin, "{}", command).is_ok() && bridge.stdin.flush().is_ok() {
                    resp_line = bridge.line_rx.recv_timeout(Duration::from_millis(2200)).ok();
                }
            }
        }

        let line = resp_line?;
        serde_json::from_str::<RawBridgeResponse>(&line).ok()
    }

    pub fn execute(&self, action: &str) -> MediaNowPlayingResponse {
        let clean_action = match action {
            "play_pause" | "next" | "prev" => action,
            _ => "status",
        };

        if let Some(ps_exe) = locate_windows_powershell_51() {
            if let Some(raw) = self.query_ps_bridge(&ps_exe, clean_action) {
                #[cfg(windows)]
                if clean_action != "status"
                    && !raw.did_act.unwrap_or(false)
                    && !raw.has_session.unwrap_or(false)
                {
                    send_win32_media_key_fallback(clean_action);
                }
                let _ = (raw.ok, raw.has_session, raw.did_act);
                return MediaNowPlayingResponse {
                    ok: true,
                    supported: raw.supported || true,
                    playing: raw.playing,
                    status: if raw.status.is_empty() {
                        "stopped".to_string()
                    } else {
                        raw.status
                    },
                    title: raw.title.trim().to_string(),
                    artist: raw.artist.trim().to_string(),
                    album: raw.album.trim().to_string(),
                    source_app: prettify_source_app(&raw.source_app),
                    position_sec: raw.position_sec.max(0.0),
                    duration_sec: raw.duration_sec.max(0.0),
                };
            }
            #[cfg(windows)]
            if clean_action != "status" {
                send_win32_media_key_fallback(clean_action);
                return MediaNowPlayingResponse::idle(true);
            }
        }

        #[cfg(target_os = "macos")]
        {
            return execute_macos_media(clean_action);
        }

        #[cfg(all(unix, not(target_os = "macos")))]
        {
            return execute_linux_mpris(clean_action);
        }

        #[cfg(windows)]
        {
            MediaNowPlayingResponse::idle(true)
        }
    }
}

#[cfg(target_os = "macos")]
fn execute_macos_media(action: &str) -> MediaNowPlayingResponse {
    let jxa = format!(
        r#"
const se = Application('System Events');
const act = '{act}';
function readPlayer(procName, appName, isSpotify) {{
  try {{
    if (se.processes.whose({{ name: procName }}).length === 0) return null;
    const app = Application(appName);
    const st = String(app.playerState());
    if (st !== 'playing' && st !== 'paused') {{
      return {{ status: 'stopped', playing: false, title: '', artist: '', album: '', sourceApp: appName === 'Music' ? 'Apple Music' : 'Spotify', positionSec: 0, durationSec: 0, appRef: app, procName: procName, appName: appName, isSpotify: isSpotify }};
    }}
    const tr = app.currentTrack;
    const pos = Number(app.playerPosition() || 0);
    let dur = Number(tr.duration() || 0);
    if (isSpotify && dur > 1000) dur = dur / 1000.0;
    return {{
      status: st,
      playing: st === 'playing',
      title: String(tr.name() || ''),
      artist: String(tr.artist() || ''),
      album: String(tr.album() || ''),
      sourceApp: appName === 'Music' ? 'Apple Music' : 'Spotify',
      positionSec: Math.max(0, Math.round(pos * 10) / 10),
      durationSec: Math.max(0, Math.round(dur * 10) / 10),
      appRef: app,
      procName: procName,
      appName: appName,
      isSpotify: isSpotify
    }};
  }} catch (e) {{
    return null;
  }}
}}
let sp = readPlayer('Spotify', 'Spotify', true);
let mu = readPlayer('Music', 'Music', false);
let chosen = (sp && sp.status === 'playing') ? sp : (mu && mu.status === 'playing') ? mu : (sp && sp.status === 'paused') ? sp : (mu && mu.status === 'paused') ? mu : (sp || mu);
if (act !== 'status' && chosen && chosen.appRef) {{
  try {{
    if (act === 'play_pause') chosen.appRef.playpause();
    else if (act === 'next') chosen.appRef.nextTrack();
    else if (act === 'prev') chosen.appRef.previousTrack();
    delay(0.14);
    chosen = readPlayer(chosen.procName, chosen.appName, Boolean(chosen.isSpotify)) || chosen;
  }} catch (e) {{}}
}}
if (!chosen) {{
  JSON.stringify({{ ok: true, supported: true, playing: false, status: 'stopped', title: '', artist: '', album: '', sourceApp: '', positionSec: 0, durationSec: 0 }});
}} else {{
  JSON.stringify({{
    ok: true,
    supported: true,
    playing: Boolean(chosen.playing),
    status: chosen.status || 'stopped',
    title: chosen.title || '',
    artist: chosen.artist || '',
    album: chosen.album || '',
    sourceApp: chosen.sourceApp || '',
    positionSec: chosen.positionSec || 0,
    durationSec: chosen.durationSec || 0
  }});
}}
"#,
        act = action
    );

    if let Ok(out) = Command::new("/usr/bin/osascript")
        .args(["-l", "JavaScript", "-e", &jxa])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    {
        if out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout);
            if let Ok(raw) = serde_json::from_str::<RawBridgeResponse>(txt.trim()) {
                return MediaNowPlayingResponse {
                    ok: true,
                    supported: true,
                    playing: raw.playing,
                    status: if raw.status.is_empty() {
                        "stopped".to_string()
                    } else {
                        raw.status
                    },
                    title: raw.title.trim().to_string(),
                    artist: raw.artist.trim().to_string(),
                    album: raw.album.trim().to_string(),
                    source_app: prettify_source_app(&raw.source_app),
                    position_sec: raw.position_sec.max(0.0),
                    duration_sec: raw.duration_sec.max(0.0),
                };
            }
        }
    }

    MediaNowPlayingResponse::idle(true)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn execute_linux_mpris(action: &str) -> MediaNowPlayingResponse {
    if action != "status" {
        let pctl_cmd = match action {
            "play_pause" => Some("play-pause"),
            "next" => Some("next"),
            "prev" => Some("previous"),
            _ => None,
        };
        if let Some(sub) = pctl_cmd {
            let _ = Command::new("playerctl")
                .arg(sub)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            std::thread::sleep(Duration::from_millis(120));
        }
    }

    let Ok(out) = Command::new("playerctl")
        .args([
            "metadata",
            "--format",
            "{{status}}\t{{playerName}}\t{{xesam:title}}\t{{xesam:artist}}\t{{xesam:album}}\t{{position}}\t{{mpris:length}}",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return MediaNowPlayingResponse::idle(false);
    };

    if !out.status.success() {
        return MediaNowPlayingResponse::idle(true);
    }

    let line = String::from_utf8_lossy(&out.stdout);
    let cols: Vec<&str> = line.trim_end_matches(&['\r', '\n'][..]).split('\t').collect();
    if cols.len() < 3 {
        return MediaNowPlayingResponse::idle(true);
    }

    let raw_status = cols.first().copied().unwrap_or("").trim().to_ascii_lowercase();
    let playing = raw_status == "playing";
    let status = if playing {
        "playing".to_string()
    } else if raw_status == "paused" {
        "paused".to_string()
    } else {
        "stopped".to_string()
    };
    let player_name = cols.get(1).copied().unwrap_or("");
    let title = cols.get(2).copied().unwrap_or("").trim().to_string();
    let artist = cols.get(3).copied().unwrap_or("").trim().to_string();
    let album = cols.get(4).copied().unwrap_or("").trim().to_string();
    let pos_us: f64 = cols.get(5).and_then(|s| s.trim().parse().ok()).unwrap_or(0.0);
    let dur_us: f64 = cols.get(6).and_then(|s| s.trim().parse().ok()).unwrap_or(0.0);

    MediaNowPlayingResponse {
        ok: true,
        supported: true,
        playing,
        status,
        title,
        artist,
        album,
        source_app: prettify_source_app(player_name),
        position_sec: (pos_us / 1_000_000.0).max(0.0),
        duration_sec: (dur_us / 1_000_000.0).max(0.0),
    }
}

pub async fn api_media_now_playing_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let media_mgr = Arc::clone(&state.media_mgr);
    let res = tokio::task::spawn_blocking(move || media_mgr.execute("status"))
        .await
        .unwrap_or_else(|_| MediaNowPlayingResponse::idle(false));
    Json(res)
}

pub async fn api_media_control_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<MediaControlPayload>,
) -> impl IntoResponse {
    let media_mgr = Arc::clone(&state.media_mgr);
    let action = payload.action;
    let res = tokio::task::spawn_blocking(move || media_mgr.execute(&action))
        .await
        .unwrap_or_else(|_| MediaNowPlayingResponse::idle(false));
    Json(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prettifies_common_media_source_apps_and_encodes_utf16le() {
        assert_eq!(prettify_source_app("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), "Spotify");
        assert_eq!(prettify_source_app("Spotify.exe"), "Spotify");
        assert_eq!(prettify_source_app("chrome.exe"), "Chrome");
        assert_eq!(prettify_source_app("msedge.exe"), "Edge");
        assert_eq!(prettify_source_app("308046B0AF4A39CB"), "Firefox");
        assert_eq!(prettify_source_app("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App"), "Apple Music");

        let enc = encode_powershell_utf16le_base64("ok");
        assert_eq!(enc, "bwBrAA==");
    }
}
