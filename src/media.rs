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
    pub has_session: bool,
    pub did_act: bool,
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
            has_session: false,
            did_act: false,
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

#[cfg(target_os = "macos")]
#[derive(Default)]
struct MacFallbackState {
    playing: bool,
    last_hw_running: Option<bool>,
    last_manual_action_at: Option<std::time::Instant>,
}

#[derive(Default)]
pub struct MediaManager {
    ps_bridge: Mutex<Option<PsMediaBridge>>,
    #[cfg(target_os = "macos")]
    mac_fallback: Mutex<MacFallbackState>,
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
    if low.contains("safari") {
        return "Safari".to_string();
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
    if low.contains("iina") {
        return "IINA".to_string();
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

#[cfg(any(target_os = "macos", test))]
pub fn parse_localized_f64(raw: &str) -> f64 {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("missing value") {
        return 0.0;
    }
    if let Ok(v) = trimmed.parse::<f64>() {
        return if v.is_finite() { v } else { 0.0 };
    }
    let normalized = trimmed.replace(',', ".");
    normalized
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
}

#[cfg(any(target_os = "macos", test))]
#[derive(Clone, Debug, PartialEq)]
pub struct MacAppMediaSnapshot {
    pub playing: bool,
    pub status: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub source_app: String,
    pub position_sec: f64,
    pub duration_sec: f64,
}

#[cfg(any(target_os = "macos", test))]
pub fn parse_macos_applescript_output(
    raw_stdout: &str,
    source_app: &str,
    is_spotify: bool,
    action: &str,
) -> Option<MacAppMediaSnapshot> {
    let clean = raw_stdout.trim_end_matches(&['\r', '\n'][..]);
    if clean.is_empty() || clean == "NOT_RUNNING" {
        return None;
    }
    let mut lines = clean.split('\n');
    let raw_state = lines.next()?.trim().to_ascii_lowercase();
    let pos_raw = lines.next().unwrap_or("0");
    let dur_raw = lines.next().unwrap_or("0");
    let title = lines.next().unwrap_or("").trim().to_string();
    let artist = lines.next().unwrap_or("").trim().to_string();
    let album = lines.next().unwrap_or("").trim().to_string();

    let mut status = if raw_state == "playing" || raw_state.contains("kpsp") && raw_stdout.lines().next().unwrap_or("").contains("kPSP") {
        "playing".to_string()
    } else if raw_state == "paused" || raw_state.contains("kpsp") {
        "paused".to_string()
    } else {
        "stopped".to_string()
    };

    // Guard against Spotify / Apple Music network-stream buffering lag right after explicit play/pause
    if action == "play" && (status == "paused" || !title.is_empty()) {
        status = "playing".to_string();
    } else if action == "pause" && status == "playing" {
        status = "paused".to_string();
    }

    let playing = status == "playing";
    let mut dur_sec = parse_localized_f64(dur_raw).max(0.0);
    if is_spotify && dur_sec > 1000.0 {
        dur_sec /= 1000.0;
    }
    let mut pos_sec = parse_localized_f64(pos_raw).max(0.0);
    if dur_sec > 0.0 && pos_sec > dur_sec {
        pos_sec = dur_sec;
    }

    Some(MacAppMediaSnapshot {
        playing,
        status,
        title,
        artist,
        album,
        source_app: source_app.to_string(),
        position_sec: (pos_sec * 10.0).round() / 10.0,
        duration_sec: (dur_sec * 10.0).round() / 10.0,
    })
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
    if ($cmd -eq 'play') { $didAct = [bool](Await-Op ($sess.TryPlayAsync()) ([bool])) }
    elseif ($cmd -eq 'pause') { $didAct = [bool](Await-Op ($sess.TryPauseAsync()) ([bool])) }
    elseif ($cmd -eq 'play_pause') { $didAct = [bool](Await-Op ($sess.TryTogglePlayPauseAsync()) ([bool])) }
    elseif ($cmd -eq 'next') { $didAct = [bool](Await-Op ($sess.TrySkipNextAsync()) ([bool])) }
    elseif ($cmd -eq 'prev') { $didAct = [bool](Await-Op ($sess.TrySkipPreviousAsync()) ([bool])) }
    if ($cmd -ne 'status') {
      Start-Sleep -Milliseconds 150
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
  if ($cmd -eq 'play' -and $didAct) { $stCode = 4 }
  elseif ($cmd -eq 'pause' -and $didAct) { $stCode = 5 }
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
fn send_win32_media_key_fallback(action: &str) -> bool {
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
        "play" | "pause" | "play_pause" => VK_MEDIA_PLAY_PAUSE,
        "next" => VK_MEDIA_NEXT_TRACK,
        "prev" => VK_MEDIA_PREV_TRACK,
        _ => return false,
    };
    unsafe {
        keybd_event(vk, 0, KEYEVENTF_EXTENDEDKEY, 0);
        keybd_event(vk, 0, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP, 0);
    }
    true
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
            "play" | "pause" | "play_pause" | "next" | "prev" => action,
            _ => "status",
        };

        if let Some(ps_exe) = locate_windows_powershell_51() {
            if let Some(raw) = self.query_ps_bridge(&ps_exe, clean_action) {
                let has_session = raw.has_session.unwrap_or(!raw.title.is_empty());
                #[allow(unused_mut)]
                let mut did_act = raw.did_act.unwrap_or(false);
                #[cfg(windows)]
                if clean_action != "status" && !did_act && !has_session {
                    did_act = send_win32_media_key_fallback(clean_action);
                }
                let _ = raw.ok;
                return MediaNowPlayingResponse {
                    ok: true,
                    supported: raw.supported || true,
                    has_session,
                    did_act,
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
                let did_act = send_win32_media_key_fallback(clean_action);
                let mut resp = MediaNowPlayingResponse::idle(true);
                resp.did_act = did_act;
                return resp;
            }
        }

        #[cfg(target_os = "macos")]
        {
            return self.execute_macos_media(clean_action);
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

    #[cfg(target_os = "macos")]
    fn execute_macos_media(&self, action: &str) -> MediaNowPlayingResponse {
        let spotify_running = is_macos_process_running("Spotify");
        let music_running = is_macos_process_running("Music");

        let mut chosen: Option<MacAppMediaSnapshot> = None;
        let mut did_act = false;

        if spotify_running && !music_running {
            if let Some(snap) = query_or_control_macos_app("Spotify", "Spotify", true, action) {
                if snap.status != "stopped" || !snap.title.is_empty() {
                    did_act = action != "status";
                    chosen = Some(snap);
                }
            }
        } else if music_running && !spotify_running {
            if let Some(snap) = query_or_control_macos_app("Music", "Apple Music", false, action) {
                if snap.status != "stopped" || !snap.title.is_empty() {
                    did_act = action != "status";
                    chosen = Some(snap);
                }
            }
        } else if spotify_running && music_running {
            let sp = query_or_control_macos_app("Spotify", "Spotify", true, "status");
            let mu = query_or_control_macos_app("Music", "Apple Music", false, "status");

            let target: Option<(&str, &str, bool, MacAppMediaSnapshot)> =
                if let Some(s) = sp.as_ref().filter(|s| s.playing) {
                    Some(("Spotify", "Spotify", true, s.clone()))
                } else if let Some(m) = mu.as_ref().filter(|m| m.playing) {
                    Some(("Music", "Apple Music", false, m.clone()))
                } else if let Some(s) = sp
                    .as_ref()
                    .filter(|s| s.status == "paused" || !s.title.is_empty())
                {
                    Some(("Spotify", "Spotify", true, s.clone()))
                } else if let Some(m) = mu
                    .as_ref()
                    .filter(|m| m.status == "paused" || !m.title.is_empty())
                {
                    Some(("Music", "Apple Music", false, m.clone()))
                } else {
                    None
                };

            if let Some((app_id, label, is_sp, initial_snap)) = target {
                if action == "status" {
                    chosen = Some(initial_snap);
                } else if let Some(updated) =
                    query_or_control_macos_app(app_id, label, is_sp, action)
                {
                    did_act = true;
                    chosen = Some(updated);
                }
            }
        }

        if let Some(snap) = chosen {
            if let Ok(mut fb) = self.mac_fallback.lock() {
                fb.playing = snap.playing;
                fb.last_hw_running = Some(snap.playing);
                fb.last_manual_action_at = None;
            }
            return MediaNowPlayingResponse {
                ok: true,
                supported: true,
                has_session: true,
                did_act,
                playing: snap.playing,
                status: snap.status,
                title: snap.title,
                artist: snap.artist,
                album: snap.album,
                source_app: snap.source_app,
                position_sec: snap.position_sec,
                duration_sec: snap.duration_sec,
            };
        }

        // System-wide Now Playing fallback (MediaRemote + CoreAudio):
        // Controls browsers (YouTube, Spotify Web, SoundCloud in Chrome/Safari/Arc/Brave/Firefox),
        // VLC, IINA, Tidal, or Spotify/Music when AppleEvents TCC permission is unavailable.
        let mut fallback_playing = false;
        if action != "status" {
            did_act = macos_native::send_media_remote_command(action);
            if let Ok(mut fb) = self.mac_fallback.lock() {
                match action {
                    "play" => fb.playing = true,
                    "pause" => fb.playing = false,
                    "play_pause" => fb.playing = !fb.playing,
                    "next" | "prev" => {
                        if !fb.playing {
                            fb.playing = macos_native::is_audio_output_running();
                        }
                    }
                    _ => {}
                }
                fb.last_manual_action_at = Some(std::time::Instant::now());
                fallback_playing = fb.playing;
            }
        } else {
            let hw_running = macos_native::is_audio_output_running();
            if let Ok(mut fb) = self.mac_fallback.lock() {
                let in_grace = fb
                    .last_manual_action_at
                    .map(|t| t.elapsed() < Duration::from_millis(2800))
                    .unwrap_or(false);
                if !in_grace {
                    if fb.last_manual_action_at.take().is_some() {
                        // Settle after manual action: if user pressed Play and 2.8s later
                        // no audio stream is active anywhere on the Mac, reset to paused;
                        // otherwise record hardware baseline without clobbering manual Pause.
                        if fb.playing && !hw_running {
                            fb.playing = false;
                        }
                        fb.last_hw_running = Some(hw_running);
                    } else if fb.last_hw_running != Some(hw_running) {
                        fb.last_hw_running = Some(hw_running);
                        fb.playing = hw_running;
                    }
                }
                fallback_playing = fb.playing;
            }
        }

        let fallback_source = if spotify_running {
            "Spotify".to_string()
        } else if music_running {
            "Apple Music".to_string()
        } else {
            String::new()
        };
        let fallback_title = if !fallback_source.is_empty() {
            fallback_source.clone()
        } else if fallback_playing {
            "Audio del sistema".to_string()
        } else {
            String::new()
        };

        MediaNowPlayingResponse {
            ok: true,
            supported: true,
            has_session: false,
            did_act,
            playing: fallback_playing,
            status: if fallback_playing {
                "playing".to_string()
            } else if !fallback_title.is_empty() {
                "paused".to_string()
            } else {
                "stopped".to_string()
            },
            title: fallback_title,
            artist: String::new(),
            album: String::new(),
            source_app: fallback_source,
            position_sec: 0.0,
            duration_sec: 0.0,
        }
    }
}

#[cfg(target_os = "macos")]
fn is_macos_process_running(exact_name: &str) -> bool {
    Command::new("/usr/bin/pgrep")
        .args(["-x", exact_name])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(target_os = "macos")]
fn query_or_control_macos_app(
    app_name: &str,
    display_source: &str,
    is_spotify: bool,
    action: &str,
) -> Option<MacAppMediaSnapshot> {
    let script = format!(
        r#"if not (application "{app}" is running) then return "NOT_RUNNING"
tell application "{app}"
  set act to "{act}"
  if act is "play" then
    play
  else if act is "pause" then
    pause
  else if act is "play_pause" then
    if player state is playing then
      pause
    else
      play
    end if
  else if act is "next" then
    next track
  else if act is "prev" then
    previous track
  end if

  if act is "play" then
    repeat 6 times
      if player state is playing then exit repeat
      delay 0.07
    end repeat
  else if act is "pause" then
    repeat 6 times
      if player state is not playing then exit repeat
      delay 0.07
    end repeat
  else if act is not "status" then
    delay 0.16
  end if

  set st to "stopped"
  set pSt to player state
  if pSt is playing then
    set st to "playing"
  else if pSt is paused then
    set st to "paused"
  end if

  set tName to ""
  set tArtist to ""
  set tAlbum to ""
  set tDur to 0
  set pPos to 0
  if st is not "stopped" then
    try
      set tName to (name of current track) as text
    end try
    try
      set tArtist to (artist of current track) as text
    end try
    try
      set tAlbum to (album of current track) as text
    end try
    try
      set tDur to (duration of current track) as real
    end try
    try
      set pPos to (player position) as real
    end try
  end if

  return st & linefeed & (pPos as text) & linefeed & (tDur as text) & linefeed & tName & linefeed & tArtist & linefeed & tAlbum
end tell"#,
        app = app_name,
        act = action
    );

    let out = Command::new("/usr/bin/osascript")
        .args(["-e", &script])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let txt = String::from_utf8_lossy(&out.stdout);
    parse_macos_applescript_output(&txt, display_source, is_spotify, action)
}

#[cfg(target_os = "macos")]
mod macos_native {
    use std::ffi::{c_char, c_int, c_void};
    use std::sync::OnceLock;

    const RTLD_LAZY: c_int = 0x1;

    const MR_CMD_PLAY: u32 = 0;
    const MR_CMD_PAUSE: u32 = 1;
    const MR_CMD_TOGGLE_PLAY_PAUSE: u32 = 2;
    const MR_CMD_NEXT_TRACK: u32 = 4;
    const MR_CMD_PREVIOUS_TRACK: u32 = 5;

    const K_AUDIO_OBJECT_SYSTEM_OBJECT: u32 = 1;
    const K_AUDIO_DEVICE_UNKNOWN: u32 = 0;
    const K_AUDIO_HARDWARE_PROPERTY_DEFAULT_OUTPUT_DEVICE: u32 = u32::from_be_bytes(*b"dOut");
    const K_AUDIO_DEVICE_PROPERTY_DEVICE_IS_RUNNING_SOMEWHERE: u32 = u32::from_be_bytes(*b"gone");
    const K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL: u32 = u32::from_be_bytes(*b"glob");
    const K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN: u32 = 0;

    #[repr(C)]
    struct AudioObjectPropertyAddress {
        selector: u32,
        scope: u32,
        element: u32,
    }

    extern "C" {
        fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    }

    type MrSendCommandFn = unsafe extern "C" fn(command: u32, user_info: *const c_void) -> u8;
    type AudioObjectGetPropertyDataFn = unsafe extern "C" fn(
        object_id: u32,
        address: *const AudioObjectPropertyAddress,
        qualifier_data_size: u32,
        qualifier_data: *const c_void,
        data_size: *mut u32,
        out_data: *mut c_void,
    ) -> i32;

    fn mr_send_command_fn() -> Option<MrSendCommandFn> {
        static FN_PTR: OnceLock<usize> = OnceLock::new();
        let addr = *FN_PTR.get_or_init(|| unsafe {
            let path = b"/System/Library/PrivateFrameworks/MediaRemote.framework/MediaRemote\0";
            let handle = dlopen(path.as_ptr() as *const c_char, RTLD_LAZY);
            if handle.is_null() {
                return 0;
            }
            let sym = b"MRMediaRemoteSendCommand\0";
            dlsym(handle, sym.as_ptr() as *const c_char) as usize
        });
        if addr == 0 {
            None
        } else {
            Some(unsafe { std::mem::transmute::<usize, MrSendCommandFn>(addr) })
        }
    }

    fn audio_get_property_fn() -> Option<AudioObjectGetPropertyDataFn> {
        static FN_PTR: OnceLock<usize> = OnceLock::new();
        let addr = *FN_PTR.get_or_init(|| unsafe {
            let path = b"/System/Library/Frameworks/CoreAudio.framework/CoreAudio\0";
            let handle = dlopen(path.as_ptr() as *const c_char, RTLD_LAZY);
            if handle.is_null() {
                return 0;
            }
            let sym = b"AudioObjectGetPropertyData\0";
            dlsym(handle, sym.as_ptr() as *const c_char) as usize
        });
        if addr == 0 {
            None
        } else {
            Some(unsafe { std::mem::transmute::<usize, AudioObjectGetPropertyDataFn>(addr) })
        }
    }

    pub fn send_media_remote_command(action: &str) -> bool {
        let Some(send_fn) = mr_send_command_fn() else {
            return false;
        };
        let primary_cmd = match action {
            "play" => MR_CMD_PLAY,
            "pause" => MR_CMD_PAUSE,
            "play_pause" => MR_CMD_TOGGLE_PLAY_PAUSE,
            "next" => MR_CMD_NEXT_TRACK,
            "prev" => MR_CMD_PREVIOUS_TRACK,
            _ => return false,
        };
        unsafe {
            if send_fn(primary_cmd, std::ptr::null()) != 0 {
                return true;
            }
            if primary_cmd == MR_CMD_PLAY || primary_cmd == MR_CMD_PAUSE {
                return send_fn(MR_CMD_TOGGLE_PLAY_PAUSE, std::ptr::null()) != 0;
            }
            false
        }
    }

    pub fn is_audio_output_running() -> bool {
        let Some(get_prop) = audio_get_property_fn() else {
            return false;
        };
        unsafe {
            let mut device_id: u32 = K_AUDIO_DEVICE_UNKNOWN;
            let mut size = std::mem::size_of::<u32>() as u32;
            let dev_addr = AudioObjectPropertyAddress {
                selector: K_AUDIO_HARDWARE_PROPERTY_DEFAULT_OUTPUT_DEVICE,
                scope: K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL,
                element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
            };
            let st = get_prop(
                K_AUDIO_OBJECT_SYSTEM_OBJECT,
                &dev_addr,
                0,
                std::ptr::null(),
                &mut size,
                &mut device_id as *mut u32 as *mut c_void,
            );
            if st != 0 || device_id == K_AUDIO_DEVICE_UNKNOWN {
                return false;
            }

            let mut running: u32 = 0;
            size = std::mem::size_of::<u32>() as u32;
            let run_addr = AudioObjectPropertyAddress {
                selector: K_AUDIO_DEVICE_PROPERTY_DEVICE_IS_RUNNING_SOMEWHERE,
                scope: K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL,
                element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
            };
            let run_st = get_prop(
                device_id,
                &run_addr,
                0,
                std::ptr::null(),
                &mut size,
                &mut running as *mut u32 as *mut c_void,
            );
            run_st == 0 && running != 0
        }
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn execute_linux_mpris(action: &str) -> MediaNowPlayingResponse {
    let mut did_act = false;
    if action != "status" {
        let pctl_cmd = match action {
            "play" => Some("play"),
            "pause" => Some("pause"),
            "play_pause" => Some("play-pause"),
            "next" => Some("next"),
            "prev" => Some("previous"),
            _ => None,
        };
        if let Some(sub) = pctl_cmd {
            did_act = Command::new("playerctl")
                .arg(sub)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            std::thread::sleep(Duration::from_millis(140));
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
        let mut idle = MediaNowPlayingResponse::idle(true);
        idle.did_act = did_act;
        return idle;
    }

    let line = String::from_utf8_lossy(&out.stdout);
    let cols: Vec<&str> = line.trim_end_matches(&['\r', '\n'][..]).split('\t').collect();
    if cols.len() < 3 {
        let mut idle = MediaNowPlayingResponse::idle(true);
        idle.did_act = did_act;
        return idle;
    }

    let raw_status = cols.first().copied().unwrap_or("").trim().to_ascii_lowercase();
    let playing = if action == "play" && did_act {
        true
    } else if action == "pause" && did_act {
        false
    } else {
        raw_status == "playing"
    };
    let status = if playing {
        "playing".to_string()
    } else if raw_status == "paused" || (action == "pause" && did_act) {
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
        has_session: true,
        did_act,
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

    #[test]
    fn parses_macos_applescript_output_with_comma_decimals_and_buffering_guard() {
        // Spanish/European locale decimal commas + Spotify ms duration + buffering lag after explicit "play"
        let raw_sp = "paused\n42,75\n215400\nDe Música Ligera\nSoda Stereo\nCanción Animal\n";
        let snap = parse_macos_applescript_output(raw_sp, "Spotify", true, "play").unwrap();
        assert!(snap.playing);
        assert_eq!(snap.status, "playing");
        assert_eq!(snap.title, "De Música Ligera");
        assert_eq!(snap.artist, "Soda Stereo");
        assert_eq!(snap.album, "Canción Animal");
        assert_eq!(snap.position_sec, 42.8);
        assert_eq!(snap.duration_sec, 215.4);

        // Apple Music raw kPSP / seconds duration + explicit "pause" guard
        let raw_mu = "kPSP\n18.2\n198.6\nLet It Happen\nTame Impala\nCurrents";
        let paused_snap =
            parse_macos_applescript_output(raw_mu, "Apple Music", false, "pause").unwrap();
        assert!(!paused_snap.playing);
        assert_eq!(paused_snap.status, "paused");
        assert_eq!(paused_snap.duration_sec, 198.6);

        let playing_snap =
            parse_macos_applescript_output(raw_mu, "Apple Music", false, "status").unwrap();
        assert!(playing_snap.playing);
        assert_eq!(playing_snap.status, "playing");

        assert!(parse_macos_applescript_output("NOT_RUNNING\n", "Spotify", true, "status").is_none());
    }
}
