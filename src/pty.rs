use crate::instabox::{format_instabox_uri, is_valid_box_name, parse_instabox_spec, InstaboxManager};
use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, AtomicU16, AtomicU64, AtomicUsize, Ordering},
    mpsc::SyncSender,
    Arc, Mutex, OnceLock, RwLock, Weak,
};
use std::time::{Duration, Instant, SystemTime};
use tokio::sync::broadcast;

fn monotonic_millis() -> u64 {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    EPOCH.get_or_init(Instant::now).elapsed().as_millis() as u64
}

const MAX_HISTORY_BYTES: usize = 262_144; // 256 KiB scrollback ring buffer per terminal
const MAX_PAUSED_DELTA_BYTES: usize = 524_288; // 512 KiB lossless delta buffer while tab is parked
static LOCAL_API_PORT: AtomicU16 = AtomicU16::new(0);

pub fn set_local_api_port(port: u16) {
    LOCAL_API_PORT.store(port, Ordering::Relaxed);
}
const WSL_DISTRO_CACHE_TTL: Duration = Duration::from_secs(600);
const STANDBY_MAX_AGE: Duration = Duration::from_secs(1800);
const STANDBY_POOL_MAX: usize = 8;
const RETARGET_MARKER_TITLE: &[u8] = b"__mdv_rt__";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WslDistroInfo {
    pub name: String,
    pub is_default: bool,
    pub version: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaudeState {
    None,
    Working,
    Waiting,
}

impl ClaudeState {
    pub fn as_str(self) -> &'static str {
        match self {
            ClaudeState::None => "none",
            ClaudeState::Working => "working",
            ClaudeState::Waiting => "waiting",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OscScanState {
    Normal,
    SawEsc,
    InOsc,
    InOscSawEsc,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VisScanState {
    Normal,
    SawEsc,
    InCsi,
    InOsc,
    InOscSawEsc,
    SkipOne,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LiveTaskMeta {
    pub id: String,
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub status_color: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LivePtySnapshot {
    pub id: String,
    pub cwd: String,
    pub wsl_distro: Option<String>,
    pub claude_state: String,
    #[serde(default)]
    pub claude_active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_meta: Option<LiveTaskMeta>,
}

struct ClaudeTracker {
    state: ClaudeState,
    proc_claude_alive: bool,
    cli_claude_active: bool,
    osc_hint: Option<ClaudeState>,
    shell_cmd_running: bool,
    cmd_started_at: Instant,
    in_alt_screen: bool,
    awaiting_interactive_input: bool,
    saw_prompt_in_chunk: bool,
    saw_any_prompt: bool,
    saw_visible_prompt_end: bool,
    saw_printable_output: bool,
    last_prompt_seen_at: Instant,
    last_raw_chunk_at: Instant,
    pending_osc_cwd: Option<String>,
    dedicated_instabox: bool,
    active_instabox: Option<String>,
    wsl_distro: Option<String>,
    remote_home_hint: String,
    local_hostname: String,
    local_host_ident: Option<String>,
    remote_ident_seen: Option<String>,
    local_osc7_host: Option<String>,
    saw_remote_prompt: bool,
    session_created_at: Instant,
    last_output_at: Instant,
    last_bg_stream_at: Instant,
    last_osc_working_at: Instant,
    last_tui_spinner_at: Instant,
    last_stream_tick_at: Instant,
    stream_ticks_since_idle: u32,
    utf8_lead_b0: u8,
    utf8_lead_b1: u8,
    last_resize_at: Instant,
    last_enter_at: Instant,
    last_ctrl_c_at: Instant,
    last_keystroke_at: Instant,
    first_seen_at: Option<Instant>,
    osc_scan: OscScanState,
    osc_buf: Vec<u8>,
    vis_scan: VisScanState,
    vis_csi_buf: Vec<u8>,
    vis_line_buf: Vec<u8>,
    vis_line_dirty: bool,
}

/// Parses an interactive `instabox ssh <box>` invocation from a submitted shell line.
/// Ignores non-interactive one-shot commands containing `--` (`instabox ssh box -- ls`).
pub fn parse_instabox_ssh_command(raw_line: &str) -> Option<String> {
    let before_comment = raw_line.split('#').next().unwrap_or(raw_line);
    // Support chained shells like `cd foo && instabox ssh debian`
    let last_segment = before_comment
        .rsplit(|c| c == ';' || c == '&' || c == '|')
        .map(str::trim)
        .find(|seg| !seg.is_empty())?;

    let tokens: Vec<&str> = last_segment.split_whitespace().collect();
    if tokens.len() < 3 {
        return None;
    }

    // Reject one-shot non-interactive command execution (`instabox ssh box -- cmd`)
    if tokens.contains(&"--") {
        return None;
    }

    // Match `instabox ssh ...` or `npx [flags] instabox[@ver] ssh ...`
    let mut idx = 0usize;
    while idx < tokens.len() && tokens[idx].contains('=') && !tokens[idx].starts_with('-') {
        idx += 1; // leading KEY=VAL env assignment
    }
    if idx >= tokens.len() {
        return None;
    }

    let bin_base = tokens[idx]
        .trim_matches(|c| c == '"' || c == '\'')
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("");
    let bin_low = bin_base.to_ascii_lowercase();

    let sub_idx = if bin_low == "instabox"
        || bin_low == "instabox.exe"
        || bin_low == "instabox.cmd"
        || bin_low.starts_with("instabox@")
    {
        idx + 1
    } else if bin_low == "node" || bin_low == "node.exe" || bin_low == "bun" || bin_low == "bun.exe" {
        let mut j = idx + 1;
        while j < tokens.len() && tokens[j].starts_with('-') {
            j += 1;
        }
        if j >= tokens.len() {
            return None;
        }
        let script_base = tokens[j]
            .trim_matches(|c| c == '"' || c == '\'')
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if script_base == "instabox" || script_base == "instabox.js" || script_base.starts_with("instabox@") {
            j + 1
        } else {
            return None;
        }
    } else if bin_low == "npx" || bin_low == "npx.cmd" || bin_low == "bunx" {
        let mut j = idx + 1;
        while j < tokens.len() && tokens[j].starts_with('-') {
            j += 1;
        }
        if j >= tokens.len() {
            return None;
        }
        let pkg = tokens[j].to_ascii_lowercase();
        if pkg == "instabox" || pkg.starts_with("instabox@") {
            j + 1
        } else {
            return None;
        }
    } else {
        return None;
    };

    if sub_idx >= tokens.len() || tokens[sub_idx] != "ssh" {
        return None;
    }

    let mut k = sub_idx + 1;
    while k < tokens.len() {
        let tok = tokens[k].trim_matches(|c| c == '"' || c == '\'');
        if tok == "-h" || tok == "--help" {
            return None;
        }
        if tok == "--org" || tok == "-o" {
            k += 2;
            continue;
        }
        if tok.starts_with("--org=") {
            k += 1;
            continue;
        }
        if tok.starts_with('-') {
            k += 1;
            continue;
        }
        if is_valid_box_name(tok) {
            return Some(tok.to_string());
        }
        return None;
    }
    None
}

pub fn detect_local_hostname() -> &'static str {
    static LOCAL_HOST: OnceLock<String> = OnceLock::new();
    LOCAL_HOST.get_or_init(|| {
        for var in ["HOSTNAME", "COMPUTERNAME"] {
            if let Ok(v) = std::env::var(var) {
                let t = v.trim();
                if !t.is_empty() {
                    return t.to_ascii_lowercase();
                }
            }
        }
        if let Ok(raw) = std::fs::read_to_string("/etc/hostname") {
            let t = raw.trim();
            if !t.is_empty() {
                return t.to_ascii_lowercase();
            }
        }
        #[cfg(target_os = "macos")]
        {
            if let Ok(out) = std::process::Command::new("/bin/hostname").arg("-s").output() {
                if out.status.success() {
                    let t = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !t.is_empty() {
                        return t.to_ascii_lowercase();
                    }
                }
            }
        }
        String::new()
    })
}

/// Every Instabox sandbox sets `/etc/hostname` to `instabox-<box_name>` (e.g. `instabox-debian`).
/// Extracting `<box_name>` from the remote prompt's hostname lets `mdv` detect `instabox ssh <box>`
/// automatically even when launched via Up-arrow history, Tab-completion, Zsh autosuggestions, aliases, or reattach.
fn extract_instabox_from_hostname(host: &str, local_hostname: &str) -> Option<String> {
    let h = host.trim();
    if h.is_empty() || (!local_hostname.is_empty() && h.eq_ignore_ascii_case(local_hostname)) {
        return None;
    }
    if h.len() > 9 && h[..9].eq_ignore_ascii_case("instabox-") {
        let box_part = &h[9..];
        if is_valid_box_name(box_part) {
            return Some(box_part.to_string());
        }
    }
    None
}

/// Parses both Bash (`user@host: ~/dir`, `(chroot)user@host: /dir`) and Oh-My-Zsh (`user@host:~/dir`,
/// no space after `:`) OSC 0 / OSC 2 prompt titles into `(user, host, dir)`.
fn parse_osc_prompt_title(title: &str) -> Option<(&str, &str, &str)> {
    let mut s = title.trim();
    if s.starts_with('(') {
        if let Some((inside, rest)) = s[1..].split_once(')') {
            if !inside.contains('@') && !inside.contains('/') {
                s = rest.trim_start();
            }
        }
    }
    let (left, right) = s.split_once(':')?;
    let (user, host) = left.trim().split_once('@')?;
    if user.is_empty() || host.is_empty() {
        return None;
    }
    let valid_ident_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.');
    if !user.chars().all(valid_ident_char) || !host.chars().all(valid_ident_char) {
        return None;
    }
    let dir_part = right.trim();
    if dir_part.is_empty() {
        return None;
    }
    let looks_like_dir = dir_part == "~"
        || dir_part.starts_with("~/")
        || dir_part.starts_with('/')
        || (dir_part.len() >= 3
            && dir_part.as_bytes()[0].is_ascii_alphabetic()
            && dir_part.as_bytes()[1] == b':');
    if !looks_like_dir {
        return None;
    }
    Some((user, host, dir_part))
}

/// Parses visible terminal prompt lines stripped of ANSI sequences — essential on Windows ConPTY
/// where `conhost.exe` overwrites Oh-My-Zsh's `OSC 2;user@instabox-debian:~/dir` with `OSC 1;~/dir`!
/// Handles both Oh-My-Zsh Powerline/agnoster (` user@instabox-debian  ~/code  `) and standard
/// Bash/Zsh prompts (`user@instabox-debian:~/code$ `).
fn parse_visible_prompt_line(raw_line: &str) -> Option<(&str, &str, Option<&str>)> {
    let trimmed = raw_line.trim();
    if trimmed.is_empty() {
        return None;
    }

    let valid_ident_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.');

    // 1. Powerline / Oh-My-Zsh `agnoster` (` user@instabox-debian \u{e0b0} ~/code \u{e0b0} `)
    if trimmed.contains('\u{e0b0}') {
        let mut segs = trimmed.split('\u{e0b0}');
        let first = segs.next()?.trim().trim_start_matches(['➜', '❯', '•', ' ']);
        if let Some((user, host)) = first.split_once('@') {
            if !user.is_empty()
                && !host.is_empty()
                && user.chars().all(valid_ident_char)
                && host.chars().all(valid_ident_char)
            {
                let dir_opt = segs
                    .next()
                    .map(str::trim)
                    .filter(|d| *d == "~" || d.starts_with("~/") || d.starts_with('/'));
                return Some((user, host, dir_opt));
            }
        }
    }

    // 2. Classic `user@host:~/dir$ ` / `root@host:/dir# ` / `user@host:~/dir% `
    let without_sigil = trimmed
        .strip_suffix('$')
        .or_else(|| trimmed.strip_suffix('#'))
        .or_else(|| trimmed.strip_suffix('%'))
        .or_else(|| trimmed.strip_suffix('❯'))?;
    if let Some((u, h, d)) = parse_osc_prompt_title(without_sigil.trim_end()) {
        return Some((u, h, Some(d)));
    }
    None
}

fn expand_remote_osc_dir(dir_part: &str, remote_user: &str, default_box_home: &str) -> Option<String> {
    let d = dir_part.trim();
    if d.is_empty() {
        return None;
    }
    let home = if remote_user == "root" {
        "/root"
    } else if !default_box_home.is_empty() {
        default_box_home
    } else {
        "/data/home"
    };
    if d == "~" {
        Some(home.to_string())
    } else if let Some(rest) = d.strip_prefix("~/") {
        Some(format!("{}/{}", home.trim_end_matches('/'), rest))
    } else if d.starts_with('/') {
        Some(d.to_string())
    } else {
        None
    }
}

fn normalize_cwd_path(raw: &str, preferred_wsl_distro: Option<&str>) -> Option<PathBuf> {
    let trimmed = raw.trim().trim_matches('"');
    if trimmed.is_empty() {
        return None;
    }
    #[cfg(windows)]
    {
        let fwd = trimmed.replace('\\', "/");
        if let Some(rest) = fwd.strip_prefix("/mnt/") {
            let bytes = rest.as_bytes();
            if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b'/' {
                let drive = (bytes[0] as char).to_ascii_uppercase();
                let tail = rest[2..].replace('/', "\\");
                let win_p = if tail.is_empty() {
                    PathBuf::from(format!("{}:\\", drive))
                } else {
                    PathBuf::from(format!("{}:\\{}", drive, tail))
                };
                if win_p.is_dir() {
                    return Some(win_p);
                }
            } else if bytes.len() == 1 && bytes[0].is_ascii_alphabetic() {
                let drive = (bytes[0] as char).to_ascii_uppercase();
                let win_p = PathBuf::from(format!("{}:\\", drive));
                if win_p.is_dir() {
                    return Some(win_p);
                }
            }
        }
        if fwd.starts_with('/') && !fwd.starts_with("//") && !fwd.contains("..") {
            let valid_linux_path = !fwd
                .chars()
                .any(|c| matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*' | '\0'));
            if valid_linux_path {
                let distro_opt = preferred_wsl_distro
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .or_else(cached_default_wsl_distro_name);
                if let Some(distro) = distro_opt {
                    // Build `\\wsl.localhost\<distro>\<path>` purely in memory — NEVER call
                    // `unc.is_dir()` here because hitting Plan 9 (`P9NP.dll` / MUP) + AV UNC
                    // hooks on every shell prompt stalls terminal output & splits!
                    let trimmed_fwd = if fwd.len() > 1 {
                        fwd.trim_end_matches('/')
                    } else {
                        fwd.as_str()
                    };
                    let unc = PathBuf::from(format!(
                        r"\\wsl.localhost\{}{}",
                        distro,
                        trimmed_fwd.replace('/', "\\")
                    ));
                    return Some(unc);
                }
            }
        }
        let win_candidate = if fwd.len() >= 4
            && fwd.as_bytes()[0] == b'/'
            && fwd.as_bytes()[1].is_ascii_alphabetic()
            && fwd.as_bytes()[2] == b':'
        {
            &trimmed[1..]
        } else {
            trimmed
        };
        let p = PathBuf::from(win_candidate);
        if p.is_dir() {
            return Some(p);
        }
        None
    }
    #[cfg(not(windows))]
    {
        let _ = preferred_wsl_distro;
        let p = PathBuf::from(trimmed);
        if p.is_dir() {
            Some(p)
        } else {
            None
        }
    }
}

impl ClaudeTracker {
    fn new(
        dedicated_instabox: Option<String>,
        remote_home_hint: String,
        wsl_distro: Option<String>,
    ) -> Self {
        let past = Instant::now()
            .checked_sub(Duration::from_secs(10))
            .unwrap_or_else(Instant::now);
        Self {
            state: ClaudeState::None,
            proc_claude_alive: false,
            cli_claude_active: false,
            osc_hint: None,
            shell_cmd_running: false,
            cmd_started_at: past,
            in_alt_screen: false,
            awaiting_interactive_input: false,
            saw_prompt_in_chunk: false,
            saw_any_prompt: false,
            saw_visible_prompt_end: false,
            saw_printable_output: false,
            last_prompt_seen_at: past,
            last_raw_chunk_at: past,
            pending_osc_cwd: None,
            dedicated_instabox: dedicated_instabox.is_some(),
            active_instabox: dedicated_instabox,
            wsl_distro,
            remote_home_hint: if remote_home_hint.is_empty() {
                "/data/home".to_string()
            } else {
                remote_home_hint
            },
            local_hostname: detect_local_hostname().to_string(),
            local_host_ident: None,
            remote_ident_seen: None,
            local_osc7_host: None,
            saw_remote_prompt: false,
            session_created_at: Instant::now(),
            last_output_at: past,
            last_bg_stream_at: past,
            last_osc_working_at: past,
            last_tui_spinner_at: past,
            last_stream_tick_at: past,
            stream_ticks_since_idle: 0,
            utf8_lead_b0: 0,
            utf8_lead_b1: 0,
            last_resize_at: past,
            last_enter_at: past,
            last_ctrl_c_at: past,
            last_keystroke_at: past,
            first_seen_at: None,
            osc_scan: OscScanState::Normal,
            osc_buf: Vec::new(),
            vis_scan: VisScanState::Normal,
            vis_csi_buf: Vec::with_capacity(24),
            vis_line_buf: Vec::with_capacity(256),
            vis_line_dirty: false,
        }
    }

    fn reset_for_retarget(&mut self, now: Instant, reset_remote_prompt: bool) {
        self.session_created_at = now;
        self.saw_any_prompt = false;
        self.saw_visible_prompt_end = false;
        self.saw_printable_output = false;
        self.saw_prompt_in_chunk = false;
        self.shell_cmd_running = false;
        self.awaiting_interactive_input = false;
        if reset_remote_prompt {
            self.saw_remote_prompt = false;
        }
        self.osc_scan = OscScanState::Normal;
        self.osc_buf.clear();
        self.vis_scan = VisScanState::Normal;
        self.vis_csi_buf.clear();
        self.vis_line_buf.clear();
        self.vis_line_dirty = false;
    }

    fn is_claude_agent(&self) -> bool {
        self.proc_claude_alive || self.osc_hint.is_some() || self.cli_claude_active
    }

    fn mark_shell_prompt_seen(&mut self, now: Instant) {
        self.shell_cmd_running = false;
        self.awaiting_interactive_input = false;
        self.saw_prompt_in_chunk = true;
        self.saw_any_prompt = true;
        self.last_prompt_seen_at = now;
        self.stream_ticks_since_idle = 0;
        if !self.proc_claude_alive
            && self.osc_hint.is_none()
            && now.duration_since(self.cmd_started_at) >= Duration::from_millis(1800)
        {
            self.cli_claude_active = false;
        }
    }

    fn mark_authoritative_shell_prompt_seen(&mut self, now: Instant) {
        self.mark_shell_prompt_seen(now);
        if !self.proc_claude_alive
            && now.duration_since(self.last_osc_working_at) >= Duration::from_millis(1200)
            && now.duration_since(self.cmd_started_at) >= Duration::from_millis(1800)
        {
            self.osc_hint = None;
            self.cli_claude_active = false;
        }
    }

    fn note_command_submitted(&mut self, raw_cmd: &str, now: Instant) {
        let trimmed = raw_cmd.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            return;
        }
        let first_tok = trimmed.split_whitespace().next().unwrap_or("");
        if matches!(first_tok, "clear" | "cls" | "exit" | "logout" | "reset") {
            return;
        }
        self.shell_cmd_running = true;
        self.awaiting_interactive_input = false;
        self.cmd_started_at = now;
    }

    fn note_resize(&mut self, now: Instant) {
        self.last_resize_at = now;
    }

    fn is_tracking_busy(&self) -> bool {
        self.state != ClaudeState::None
            || self.shell_cmd_running
            || self.is_claude_agent()
    }

    fn enter_instabox(&mut self, box_name: String, remote_home: String) {
        self.active_instabox = Some(box_name);
        self.remote_ident_seen = None;
        self.saw_remote_prompt = false;
        if !remote_home.is_empty() {
            self.remote_home_hint = remote_home;
        }
    }

    fn handle_osc_payload(&mut self, now: Instant) {
        if let Some(rest_133) = self.osc_buf.strip_prefix(b"133;") {
            let is_a = rest_133.starts_with(b"A");
            let is_b = rest_133.starts_with(b"B");
            if is_a || is_b {
                self.mark_authoritative_shell_prompt_seen(now);
                if is_b {
                    self.saw_visible_prompt_end = true;
                }
            }
            return;
        }

        if let Some(raw_cwd) = self.osc_buf.strip_prefix(b"9;9;") {
            let text = String::from_utf8_lossy(raw_cwd).into_owned();
            if !self.dedicated_instabox {
                self.active_instabox = None;
                self.remote_ident_seen = None;
            }
            self.mark_authoritative_shell_prompt_seen(now);
            if let Some(p) = normalize_cwd_path(&text, self.wsl_distro.as_deref()) {
                self.pending_osc_cwd = Some(p.to_string_lossy().to_string());
            }
            return;
        }

        if let Some(raw_uri) = self.osc_buf.strip_prefix(b"7;") {
            let uri = String::from_utf8_lossy(raw_uri).into_owned();
            if let Some(after_scheme) = uri.trim().strip_prefix("file://") {
                if let Some(slash_idx) = after_scheme.find('/') {
                    let host_part = &after_scheme[..slash_idx];
                    let encoded_path = &after_scheme[slash_idx..];
                    let decoded = urlencoding::decode(encoded_path)
                        .map(|c| c.into_owned())
                        .unwrap_or_else(|_| encoded_path.to_string());

                    self.mark_authoritative_shell_prompt_seen(now);

                    if !self.dedicated_instabox && self.active_instabox.is_none() {
                        if let Some(auto_box) =
                            extract_instabox_from_hostname(host_part, &self.local_hostname)
                        {
                            self.enter_instabox(auto_box.clone(), "/data/home".to_string());
                            self.saw_remote_prompt = true;
                            self.pending_osc_cwd = Some(format_instabox_uri(&auto_box, &decoded));
                            return;
                        }
                    }

                    if let Some(ref box_name) = self.active_instabox.clone() {
                        let is_remote_ibx_host =
                            extract_instabox_from_hostname(host_part, &self.local_hostname)
                                .is_some();
                        let returned_local = !self.dedicated_instabox
                            && !is_remote_ibx_host
                            && !host_part.is_empty()
                            && (self.local_osc7_host.as_deref() == Some(host_part)
                                || (!self.local_hostname.is_empty()
                                    && host_part.eq_ignore_ascii_case(&self.local_hostname)));
                        if returned_local {
                            self.active_instabox = None;
                            self.remote_ident_seen = None;
                            self.saw_remote_prompt = false;
                        } else {
                            self.saw_remote_prompt = true;
                            self.pending_osc_cwd = Some(format_instabox_uri(box_name, &decoded));
                            return;
                        }
                    }

                    if !host_part.is_empty() {
                        self.local_osc7_host = Some(host_part.to_string());
                    }
                    if let Some(p) = normalize_cwd_path(&decoded, self.wsl_distro.as_deref()) {
                        self.pending_osc_cwd = Some(p.to_string_lossy().to_string());
                    }
                }
            }
            return;
        }

        let payload = self
            .osc_buf
            .strip_prefix(b"0;")
            .or_else(|| self.osc_buf.strip_prefix(b"2;"))
            .or_else(|| self.osc_buf.strip_prefix(b"1;"));
        let Some(raw_title) = payload else {
            return;
        };
        if raw_title == RETARGET_MARKER_TITLE {
            return;
        }
        let title = String::from_utf8_lossy(raw_title).into_owned();
        match title.trim_start().chars().next() {
            Some(c) if ('\u{2800}'..='\u{28FF}').contains(&c) => {
                // Claude Code animated braille spinner title while actively working
                self.osc_hint = Some(ClaudeState::Working);
                self.last_osc_working_at = now;
            }
            Some('\u{2733}') => {
                // Claude Code '✳' title when idle / waiting for user response or approval.
                // Guard against interleaved subagent / secondary-task titles: if a braille spinner
                // (OSC or visible TUI) was emitted < 1.5s ago while already tracking Claude, do NOT prematurely drop to Waiting!
                self.shell_cmd_running = false;
                if self.osc_hint.is_none()
                    || (now.duration_since(self.last_osc_working_at) >= Duration::from_millis(1500)
                        && now.duration_since(self.last_tui_spinner_at)
                            >= Duration::from_millis(1500))
                {
                    if self.osc_hint != Some(ClaudeState::Waiting) {
                        self.stream_ticks_since_idle = 0;
                    }
                    self.osc_hint = Some(ClaudeState::Waiting);
                }
            }
            Some(_) => {
                // Do NOT blindly clear `osc_hint` on arbitrary subcommand titles (e.g. `npm` or
                // ConPTY `~/dir` tab title while Claude runs a Bash tool!). Only clear `osc_hint`
                // when an actual shell prompt (`parse_osc_prompt_title`) returns!

                // 1. Detect Oh-My-Zsh / Bash `preexec` command title (e.g. `\e]2;instabox ssh debian\a`),
                // catching Up-arrow history, Tab completion, Ctrl+R, and Zsh autosuggestions immediately!
                if !self.dedicated_instabox && self.active_instabox.is_none() {
                    if let Some(cmd_box) = parse_instabox_ssh_command(title.trim()) {
                        let home = self.remote_home_hint.clone();
                        self.pending_osc_cwd = Some(format_instabox_uri(&cmd_box, &home));
                        self.enter_instabox(cmd_box, home);
                        return;
                    }
                }

                // 2. Parse both `user@host: ~/dir` (Bash) and `user@host:~/dir` (Oh-My-Zsh, no space after `:`)
                if let Some((shell_user, host, dir_part)) = parse_osc_prompt_title(&title) {
                    self.mark_authoritative_shell_prompt_seen(now);
                    let ident = format!("{}@{}", shell_user, host);
                    let host_ibx = extract_instabox_from_hostname(host, &self.local_hostname);

                    // Auto-enter Instabox whenever the remote prompt hostname is `instabox-<box>`!
                    if let Some(detected_box) = host_ibx {
                        if !self.dedicated_instabox && self.active_instabox.is_none() {
                            self.enter_instabox(detected_box.clone(), "/data/home".to_string());
                        }
                        let effective_box = self
                            .active_instabox
                            .clone()
                            .unwrap_or(detected_box);
                        self.remote_ident_seen = Some(ident);
                        if let Some(remote_dir) =
                            expand_remote_osc_dir(dir_part, shell_user, &self.remote_home_hint)
                        {
                            self.saw_remote_prompt = true;
                            self.pending_osc_cwd =
                                Some(format_instabox_uri(&effective_box, &remote_dir));
                        }
                        return;
                    }

                    if let Some(ref box_name) = self.active_instabox.clone() {
                        let returned_to_local = !self.dedicated_instabox
                            && ((self.local_host_ident.as_deref() == Some(ident.as_str())
                                && self.remote_ident_seen.as_deref() != Some(ident.as_str()))
                                || (!self.local_hostname.is_empty()
                                    && host.eq_ignore_ascii_case(&self.local_hostname))
                                || (self.saw_remote_prompt
                                    && self
                                        .remote_ident_seen
                                        .as_deref()
                                        .and_then(|ri| ri.split_once('@').map(|(_, rh)| rh))
                                        .map(|rh| !rh.eq_ignore_ascii_case(host))
                                        .unwrap_or(false)));
                        if returned_to_local {
                            self.active_instabox = None;
                            self.remote_ident_seen = None;
                            self.saw_remote_prompt = false;
                        } else {
                            if self.local_host_ident.as_deref() != Some(ident.as_str()) {
                                self.remote_ident_seen = Some(ident);
                            }
                            if let Some(remote_dir) =
                                expand_remote_osc_dir(dir_part, shell_user, &self.remote_home_hint)
                            {
                                self.saw_remote_prompt = true;
                                self.pending_osc_cwd =
                                    Some(format_instabox_uri(box_name, &remote_dir));
                            }
                            return;
                        }
                    }

                    self.local_host_ident = Some(ident);

                    let d = dir_part.trim();
                    if d == "~" || d.starts_with("~/") {
                        #[cfg(windows)]
                        {
                            if !shell_user.is_empty() {
                                let base_home = if shell_user == "root" {
                                    "/root".to_string()
                                } else {
                                    format!("/home/{}", shell_user)
                                };
                                let expanded = if d == "~" {
                                    base_home
                                } else {
                                    format!("{}{}", base_home, &d[1..])
                                };
                                if let Some(p) =
                                    normalize_cwd_path(&expanded, self.wsl_distro.as_deref())
                                {
                                    self.pending_osc_cwd = Some(p.to_string_lossy().to_string());
                                }
                            }
                        }
                        #[cfg(not(windows))]
                        {
                            if let Some(home_p) = dirs::home_dir() {
                                let expanded = if d == "~" {
                                    home_p
                                } else {
                                    home_p.join(&d[2..])
                                };
                                if expanded.is_dir() {
                                    self.pending_osc_cwd =
                                        Some(expanded.to_string_lossy().to_string());
                                }
                            }
                        }
                    } else if d.starts_with('/') || (d.len() >= 3 && d.as_bytes()[1] == b':') {
                        if let Some(p) = normalize_cwd_path(d, self.wsl_distro.as_deref()) {
                            self.pending_osc_cwd = Some(p.to_string_lossy().to_string());
                        }
                    }
                    return;
                }

                // 3. ConPTY tab-title fallback while inside `active_instabox` or local WSL:
                // Windows ConPTY turns Oh-My-Zsh's `\e]1;~/code/mdv\a` into `\e]0;~/code/mdv\a`.
                // When non-truncated (no `..`), use it to keep directory updated on every `cd`!
                let t = title.trim();
                let is_clean_short_dir = !t.contains('@')
                    && !t.contains(':')
                    && !t.contains("..")
                    && !t.contains(' ')
                    && (t == "~" || t.starts_with("~/") || t.starts_with('/'));
                if is_clean_short_dir {
                    if let Some(ref box_name) = self.active_instabox.clone() {
                        let r_user = self
                            .remote_ident_seen
                            .as_deref()
                            .and_then(|i| i.split('@').next())
                            .unwrap_or("user");
                        if let Some(remote_dir) =
                            expand_remote_osc_dir(t, r_user, &self.remote_home_hint)
                        {
                            self.saw_remote_prompt = true;
                            if self.osc_hint.is_none() {
                                self.mark_shell_prompt_seen(now);
                            }
                            self.pending_osc_cwd =
                                Some(format_instabox_uri(box_name, &remote_dir));
                        }
                    } else {
                        if self.osc_hint.is_none() {
                            self.mark_shell_prompt_seen(now);
                        }
                        #[cfg(windows)]
                        if self.wsl_distro.is_some() {
                            if t.starts_with('/') {
                                if let Some(p) = normalize_cwd_path(t, self.wsl_distro.as_deref()) {
                                    self.pending_osc_cwd = Some(p.to_string_lossy().to_string());
                                }
                            } else if let Some(l_user) = self
                                .local_host_ident
                                .as_deref()
                                .and_then(|i| i.split('@').next())
                                .filter(|u| !u.is_empty())
                            {
                                let base_home = if l_user == "root" {
                                    "/root".to_string()
                                } else {
                                    format!("/home/{}", l_user)
                                };
                                let expanded = if t == "~" {
                                    base_home
                                } else {
                                    format!("{}{}", base_home, &t[1..])
                                };
                                if let Some(p) =
                                    normalize_cwd_path(&expanded, self.wsl_distro.as_deref())
                                {
                                    self.pending_osc_cwd = Some(p.to_string_lossy().to_string());
                                }
                            }
                        }
                    }
                }
            }
            None => {}
        }
    }

    fn apply_detected_prompt_host_dir(
        &mut self,
        shell_user: &str,
        host: &str,
        dir_opt: Option<&str>,
    ) {
        let ident = format!("{}@{}", shell_user, host);
        if let Some(detected_box) = extract_instabox_from_hostname(host, &self.local_hostname) {
            if !self.dedicated_instabox && self.active_instabox.is_none() {
                self.enter_instabox(detected_box.clone(), "/data/home".to_string());
            }
            let effective_box = self.active_instabox.clone().unwrap_or(detected_box);
            self.remote_ident_seen = Some(ident);
            self.saw_remote_prompt = true;
            if let Some(d) = dir_opt {
                if let Some(remote_dir) =
                    expand_remote_osc_dir(d, shell_user, &self.remote_home_hint)
                {
                    self.pending_osc_cwd = Some(format_instabox_uri(&effective_box, &remote_dir));
                }
            } else if self.pending_osc_cwd.is_none() {
                self.pending_osc_cwd =
                    Some(format_instabox_uri(&effective_box, &self.remote_home_hint));
            }
            return;
        }

        if let Some(ref box_name) = self.active_instabox.clone() {
            let returned_to_local = !self.dedicated_instabox
                && ((self.local_host_ident.as_deref() == Some(ident.as_str())
                    && self.remote_ident_seen.as_deref() != Some(ident.as_str()))
                    || (!self.local_hostname.is_empty()
                        && host.eq_ignore_ascii_case(&self.local_hostname))
                    || (self.saw_remote_prompt
                        && self
                            .remote_ident_seen
                            .as_deref()
                            .and_then(|ri| ri.split_once('@').map(|(_, rh)| rh))
                            .map(|rh| !rh.eq_ignore_ascii_case(host))
                            .unwrap_or(false)));
            if returned_to_local {
                self.active_instabox = None;
                self.remote_ident_seen = None;
                self.saw_remote_prompt = false;
                if let Some(d) = dir_opt {
                    if d.starts_with('/') {
                        if let Some(p) = normalize_cwd_path(d, self.wsl_distro.as_deref()) {
                            self.pending_osc_cwd = Some(p.to_string_lossy().to_string());
                        }
                    }
                }
            } else if let Some(d) = dir_opt {
                if let Some(remote_dir) =
                    expand_remote_osc_dir(d, shell_user, &self.remote_home_hint)
                {
                    self.saw_remote_prompt = true;
                    self.pending_osc_cwd = Some(format_instabox_uri(box_name, &remote_dir));
                }
                return;
            }
        }

        self.local_host_ident = Some(ident);
        #[cfg(windows)]
        if let Some(d) = dir_opt {
            let dt = d.trim();
            if dt == "~" || dt.starts_with("~/") {
                if !shell_user.is_empty() {
                    let base_home = if shell_user == "root" {
                        "/root".to_string()
                    } else {
                        format!("/home/{}", shell_user)
                    };
                    let expanded = if dt == "~" {
                        base_home
                    } else {
                        format!("{}{}", base_home, &dt[1..])
                    };
                    if let Some(p) = normalize_cwd_path(&expanded, self.wsl_distro.as_deref()) {
                        self.pending_osc_cwd = Some(p.to_string_lossy().to_string());
                    }
                }
            } else if dt.starts_with('/') {
                if let Some(p) = normalize_cwd_path(dt, self.wsl_distro.as_deref()) {
                    self.pending_osc_cwd = Some(p.to_string_lossy().to_string());
                }
            }
        }
    }

    fn inspect_visible_line(&mut self, is_newline: bool, now: Instant) {
        self.vis_line_dirty = false;
        if self.vis_line_buf.is_empty() {
            return;
        }
        let line = String::from_utf8_lossy(&self.vis_line_buf);
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return;
        }

        // 1. Detect SSH disconnect message (`Connection to ... closed.`) or PowerShell prompt (`PS C:\...>`)
        if !self.dedicated_instabox && self.active_instabox.is_some() && self.saw_remote_prompt {
            if is_newline && trimmed.starts_with("Connection to ") && trimmed.ends_with(" closed.") {
                self.active_instabox = None;
                self.remote_ident_seen = None;
                self.saw_remote_prompt = false;
                return;
            }
            if let Some(after_ps) = trimmed.strip_prefix("PS ") {
                if let Some(win_dir) = after_ps.strip_suffix('>') {
                    let wd = win_dir.trim();
                    if wd.len() >= 3 && wd.as_bytes()[0].is_ascii_alphabetic() && wd.as_bytes()[1] == b':' {
                        self.active_instabox = None;
                        self.remote_ident_seen = None;
                        self.saw_remote_prompt = false;
                        if let Some(p) = normalize_cwd_path(wd, self.wsl_distro.as_deref()) {
                            self.pending_osc_cwd = Some(p.to_string_lossy().to_string());
                        }
                        return;
                    }
                }
            }
        }

        // 1b. Detect PowerShell prompt (`PS C:\...>`) even outside Instabox
        if let Some(after_ps) = trimmed.strip_prefix("PS ") {
            if let Some(win_dir) = after_ps.strip_suffix('>') {
                let wd = win_dir.trim();
                if wd.len() >= 3 && wd.as_bytes()[0].is_ascii_alphabetic() && wd.as_bytes()[1] == b':' {
                    let wd_owned = wd.to_string();
                    if !self.dedicated_instabox && self.active_instabox.is_some() && self.saw_remote_prompt {
                        self.active_instabox = None;
                        self.remote_ident_seen = None;
                        self.saw_remote_prompt = false;
                    }
                    self.mark_authoritative_shell_prompt_seen(now);
                    if !is_newline {
                        self.saw_visible_prompt_end = true;
                    }
                    if let Some(p) = normalize_cwd_path(&wd_owned, self.wsl_distro.as_deref()) {
                        self.pending_osc_cwd = Some(p.to_string_lossy().to_string());
                    }
                    return;
                }
            }
        }

        // 2. Detect echoed `instabox ssh <box>` command line right after pressing Enter
        //    (catches Up-arrow history, Tab completion, Ctrl+R, and Zsh autosuggestions even on Windows ConPTY!)
        if is_newline
            && !self.dedicated_instabox
            && self.active_instabox.is_none()
            && now.duration_since(self.last_enter_at) < Duration::from_millis(750)
            && trimmed.contains("instabox")
        {
            let candidate = ["\u{e0b0} ", "❯ ", "$ ", "% ", "# ", "> "]
                .iter()
                .filter_map(|sep| trimmed.rsplit_once(sep).map(|(_, rhs)| rhs.trim()))
                .next()
                .unwrap_or(trimmed);
            if let Some(cmd_box) = parse_instabox_ssh_command(candidate) {
                let home = self.remote_home_hint.clone();
                self.pending_osc_cwd = Some(format_instabox_uri(&cmd_box, &home));
                self.enter_instabox(cmd_box, home);
                return;
            }
        }

        // 3. Detect visible shell prompt (` user@instabox-debian  ~/code  ` or `user@instabox-debian:~/code$ `)
        if !is_newline && trimmed.contains('@') {
            let owned = trimmed.to_string();
            if let Some((u, h, d_opt)) = parse_visible_prompt_line(&owned) {
                self.mark_shell_prompt_seen(now);
                self.saw_visible_prompt_end = true;
                self.apply_detected_prompt_host_dir(u, h, d_opt);
                return;
            }
        } else if is_newline && trimmed.contains('@') {
            let owned = trimmed.to_string();
            if let Some((u, h, d_opt)) = parse_visible_prompt_line(&owned) {
                // Multi-line prompt header (e.g. Starship / Oh-My-Zsh line 1 before `❯` line 2)
                self.mark_shell_prompt_seen(now);
                self.apply_detected_prompt_host_dir(u, h, d_opt);
                return;
            }
        }

        // 4. Detect Starship / Pure / Zsh 2nd-line bare prompt (`❯` or `➜`) at end of chunk
        if !is_newline && (trimmed == "❯" || trimmed == "➜" || trimmed.ends_with(" ❯") || trimmed.ends_with(" ➜")) {
            self.mark_shell_prompt_seen(now);
            self.saw_visible_prompt_end = true;
            return;
        }

        // 4b. Generic resting shell prompt (`~/code $`, `➜  code `, `zsh%`, `sh-3.2#`, `(venv) >`, `main ✗`, `λ`, `»`)
        let has_trailing_space = line.ends_with(' ');
        if !is_newline
            && !self.shell_cmd_running
            && !self.in_alt_screen
            && (self.active_instabox.is_none() || self.saw_remote_prompt)
            && trimmed.len() <= 160
        {
            let low = trimmed.to_ascii_lowercase();
            let looks_question_or_banner = low.ends_with("[y/n]")
                || low.ends_with("[y/n]:")
                || low.ends_with("(y/n)")
                || low.ends_with("(y/n)?")
                || low.ends_with("(yes/no)?")
                || low.contains("password:")
                || low.contains("passphrase")
                || low.ends_with("continue?")
                || low.ends_with("...")
                || low.ends_with('…');
            if !looks_question_or_banner {
                let is_resting_prompt = trimmed.ends_with('$')
                    || trimmed.ends_with('%')
                    || trimmed.ends_with('#')
                    || trimmed.ends_with('❯')
                    || trimmed.ends_with('➜')
                    || trimmed.ends_with('λ')
                    || trimmed.ends_with('»')
                    || trimmed.ends_with('✗')
                    || trimmed.ends_with('\u{e0b0}')
                    || (has_trailing_space
                        && (trimmed.starts_with("➜ ") || trimmed.starts_with("❯ ")))
                    || (trimmed.len() <= 96
                        && trimmed.ends_with('>')
                        && !trimmed.ends_with("->")
                        && !trimmed.ends_with("=>")
                        && !trimmed.starts_with('<'));
                if is_resting_prompt {
                    self.mark_shell_prompt_seen(now);
                    self.saw_visible_prompt_end = true;
                    return;
                }
            }
        }

        // 5. Detect interactive confirmation / password / SSH passphrase prompts (both during
        //    `.bashrc`/`.zshrc` startup like `keychain` / `ssh-add` / `oh-my-zsh` AND running commands)
        if !is_newline {
            let low = trimmed.to_ascii_lowercase();
            if low.ends_with("[y/n]")
                || low.ends_with("[y/n]:")
                || low.ends_with("(y/n)")
                || low.ends_with("(y/n)?")
                || low.ends_with("(yes/no)?")
                || low.ends_with("password:")
                || low.contains("passphrase")
                || low.ends_with("continue?")
            {
                self.awaiting_interactive_input = true;
            }
        }
    }

    fn feed_visible_byte(&mut self, b: u8, now: Instant) {
        match self.vis_scan {
            VisScanState::Normal => {
                if self.in_alt_screen {
                    if b == 0x1b {
                        self.vis_scan = VisScanState::SawEsc;
                    }
                    return;
                }
                match b {
                    0x1b => {
                        self.utf8_lead_b0 = 0;
                        self.utf8_lead_b1 = 0;
                        self.vis_scan = VisScanState::SawEsc;
                    }
                    b'\r' | b'\n' => {
                        self.utf8_lead_b0 = 0;
                        self.utf8_lead_b1 = 0;
                        self.inspect_visible_line(true, now);
                        self.vis_line_buf.clear();
                    }
                    0x08 | 0x7f => {
                        self.utf8_lead_b0 = 0;
                        self.utf8_lead_b1 = 0;
                        self.vis_line_buf.pop();
                        self.vis_line_dirty = !self.vis_line_buf.is_empty();
                    }
                    c if c >= 0x20 => {
                        // O(1) zero-allocation detection of visible non-blank Unicode Braille spinners
                        // (`U+2801..=U+28FF`: `0xE2`, `0xA0..=0xA3`, `0x80..=0xBF`, excluding blank `U+2800`)
                        // rendered in the terminal body by secondary tasks / subagents (`⠋ Running Task...`).
                        if c == 0xE2 {
                            self.utf8_lead_b0 = 0xE2;
                            self.utf8_lead_b1 = 0;
                        } else if self.utf8_lead_b0 == 0xE2 && self.utf8_lead_b1 == 0 {
                            if (0xA0..=0xA3).contains(&c) {
                                self.utf8_lead_b1 = c;
                            } else {
                                self.utf8_lead_b0 = 0;
                            }
                        } else if self.utf8_lead_b0 == 0xE2 && (0xA0..=0xA3).contains(&self.utf8_lead_b1) {
                            if (0x80..=0xBF).contains(&c) && !(self.utf8_lead_b1 == 0xA0 && c == 0x80) {
                                if now.duration_since(self.session_created_at) > Duration::from_millis(950)
                                    && now.duration_since(self.last_resize_at) > Duration::from_millis(380)
                                {
                                    self.last_tui_spinner_at = now;
                                }
                            }
                            self.utf8_lead_b0 = 0;
                            self.utf8_lead_b1 = 0;
                        } else {
                            self.utf8_lead_b0 = 0;
                            self.utf8_lead_b1 = 0;
                        }

                        if c != b' ' {
                            self.saw_printable_output = true;
                        }
                        if self.vis_line_buf.len() < 320 {
                            self.vis_line_buf.push(c);
                            self.vis_line_dirty = true;
                        }
                    }
                    _ => {
                        self.utf8_lead_b0 = 0;
                        self.utf8_lead_b1 = 0;
                    }
                }
            }
            VisScanState::SawEsc => match b {
                b'[' => {
                    self.vis_scan = VisScanState::InCsi;
                    self.vis_csi_buf.clear();
                }
                b']' | b'P' | b'X' | b'^' | b'_' => {
                    self.vis_scan = VisScanState::InOsc;
                }
                b'(' | b')' | b'*' | b'+' | b'#' => {
                    self.vis_scan = VisScanState::SkipOne;
                }
                _ => {
                    self.vis_scan = VisScanState::Normal;
                }
            },
            VisScanState::SkipOne => {
                self.vis_scan = VisScanState::Normal;
            }
            VisScanState::InCsi => {
                if (0x40..=0x7e).contains(&b) {
                    if self.in_alt_screen {
                        if matches!(b, b'h' | b'l')
                            && matches!(self.vis_csi_buf.as_slice(), b"?1049" | b"?1047" | b"?47")
                        {
                            self.in_alt_screen = b == b'h';
                        }
                    } else {
                        // ConPTY uses CSI `<row>;1H` / `H` for line starts and CSI `<n>C` for spaces!
                        match b {
                            b'H' | b'f' => {
                                let col_part = match self.vis_csi_buf.iter().position(|&x| x == b';') {
                                    Some(idx) => self.vis_csi_buf[idx + 1..].trim_ascii(),
                                    None => b"1",
                                };
                                if col_part.is_empty() || col_part == b"1" {
                                    self.inspect_visible_line(true, now);
                                    self.vis_line_buf.clear();
                                } else if !self.vis_line_buf.ends_with(b" ") && self.vis_line_buf.len() < 320 {
                                    self.vis_line_buf.push(b' ');
                                }
                            }
                            b'E' | b'B' => {
                                self.inspect_visible_line(true, now);
                                self.vis_line_buf.clear();
                            }
                            b'C' => {
                                if !self.vis_line_buf.ends_with(b" ") && self.vis_line_buf.len() < 320 {
                                    self.vis_line_buf.push(b' ');
                                }
                            }
                            b'h' | b'l' => {
                                if matches!(self.vis_csi_buf.as_slice(), b"?1049" | b"?1047" | b"?47") {
                                    self.in_alt_screen = b == b'h';
                                    if self.in_alt_screen {
                                        self.vis_line_buf.clear();
                                        self.vis_line_dirty = false;
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    self.vis_csi_buf.clear();
                    self.vis_scan = VisScanState::Normal;
                } else if self.vis_csi_buf.len() < 24 {
                    self.vis_csi_buf.push(b);
                }
            }
            VisScanState::InOsc => {
                if b == 0x07 {
                    self.vis_scan = VisScanState::Normal;
                } else if b == 0x1b {
                    self.vis_scan = VisScanState::InOscSawEsc;
                }
            }
            VisScanState::InOscSawEsc => {
                self.vis_scan = VisScanState::Normal;
            }
        }
    }

    fn ingest_output(&mut self, chunk: &[u8], now: Instant) {
        if chunk.is_empty() {
            return;
        }
        self.last_raw_chunk_at = now;
        let non_echo = chunk.len() > 24
            || now.duration_since(self.last_keystroke_at) > Duration::from_millis(180);
        if non_echo {
            self.last_output_at = now;
        }
        self.saw_prompt_in_chunk = false;

        // Ultra-fast SIMD skip when inside alternate screen (Vim/Neovim/TUI): plain text bytes have zero
        // effect on OSC or ?1049l state, so jump directly between ESC (0x1b) bytes instead of scanning every char!
        let mut idx = 0;
        while idx < chunk.len() {
            if self.in_alt_screen
                && self.osc_scan == OscScanState::Normal
                && self.vis_scan == VisScanState::Normal
            {
                match chunk[idx..].iter().position(|&x| x == 0x1b) {
                    Some(rel) => idx += rel,
                    None => break,
                }
            }
            let b = chunk[idx];
            idx += 1;
            match self.osc_scan {
                OscScanState::Normal => {
                    if b == 0x1b {
                        self.osc_scan = OscScanState::SawEsc;
                    }
                }
                OscScanState::SawEsc => {
                    if b == b']' {
                        self.osc_scan = OscScanState::InOsc;
                        self.osc_buf.clear();
                    } else if b != 0x1b {
                        self.osc_scan = OscScanState::Normal;
                    }
                }
                OscScanState::InOsc => {
                    if b == 0x07 {
                        self.handle_osc_payload(now);
                        self.osc_buf.clear();
                        self.osc_scan = OscScanState::Normal;
                    } else if b == 0x1b {
                        self.osc_scan = OscScanState::InOscSawEsc;
                    } else if self.osc_buf.len() < 512 {
                        self.osc_buf.push(b);
                    } else {
                        self.osc_buf.clear();
                        self.osc_scan = OscScanState::Normal;
                    }
                }
                OscScanState::InOscSawEsc => {
                    if b == b'\\' {
                        self.handle_osc_payload(now);
                    }
                    self.osc_buf.clear();
                    self.osc_scan = OscScanState::Normal;
                }
            }
            self.feed_visible_byte(b, now);
        }
        // Shell prompts sit at the end of a chunk WITHOUT a trailing newline: inspect only when visible chars changed!
        if !self.in_alt_screen
            && self.vis_scan == VisScanState::Normal
            && self.vis_line_dirty
            && !self.vis_line_buf.is_empty()
        {
            self.inspect_visible_line(false, now);
        }

        // Track genuine background/command output streams (ignoring shell boot rc, keystroke echoes, prompt redraws,
        // resize redraws, and interactive Vim/TUI keystroke redraws in alternate screen!)
        let past_shell_boot = now.duration_since(self.session_created_at) > Duration::from_millis(950);
        let not_resize_redraw = now.duration_since(self.last_resize_at) > Duration::from_millis(380);
        let not_just_enter = now.duration_since(self.last_enter_at) > Duration::from_millis(90) || chunk.len() > 96;
        let interactive_alt_redraw =
            self.in_alt_screen && now.duration_since(self.last_keystroke_at) <= Duration::from_millis(380);
        if past_shell_boot
            && non_echo
            && not_resize_redraw
            && not_just_enter
            && !self.saw_prompt_in_chunk
            && !interactive_alt_redraw
        {
            self.last_bg_stream_at = now;
            if now.duration_since(self.last_stream_tick_at) >= Duration::from_millis(140) {
                if now.duration_since(self.last_stream_tick_at) > Duration::from_secs(7) {
                    self.stream_ticks_since_idle = 1;
                } else {
                    self.stream_ticks_since_idle = self.stream_ticks_since_idle.saturating_add(1);
                }
                self.last_stream_tick_at = now;
            }
        }
    }

    fn ingest_input(&mut self, data: &[u8], now: Instant) {
        if data.contains(&0x03) {
            self.last_ctrl_c_at = now;
            self.awaiting_interactive_input = false;
        }
        if data.contains(&b'\r') || data.contains(&b'\n') {
            self.last_enter_at = now;
            self.last_output_at = now;
            self.awaiting_interactive_input = false;
            if self.is_claude_agent() {
                self.osc_hint = Some(ClaudeState::Working);
                self.last_osc_working_at = now;
            }
        } else if !data.is_empty() {
            self.last_keystroke_at = now;
        }
    }

    fn evaluate(&mut self, now: Instant) -> ClaudeState {
        // 1. Explicit AI agent state (`osc_hint` from Claude Code spinner / '✳', CLI invocation, or Linux `/proc` `claude` process)
        if self.is_claude_agent() {
            let first_seen = *self.first_seen_at.get_or_insert(now);
            if (self.osc_hint != Some(ClaudeState::Waiting)
                && now.duration_since(first_seen) < Duration::from_millis(1200))
                || now.duration_since(self.last_enter_at) < Duration::from_millis(1200)
            {
                return ClaudeState::Working;
            }

            // Whenever a visible TUI braille spinner (`⠋ Running Task...`) was rendered within the last 6.5s
            // (e.g. a secondary task / background subagent running while parent window title stays '✳'),
            // hold `Working` solidly with zero oscillation!
            if now.duration_since(self.last_tui_spinner_at) < Duration::from_millis(6500) {
                return ClaudeState::Working;
            }

            if let Some(hint) = self.osc_hint {
                match hint {
                    ClaudeState::Waiting => {
                        // Asymmetric hysteresis: NEVER bounce to `Working` on a single TUI footer redraw!
                        // Only promote to `Working` if sustained multi-tick background output (`>= 3` ticks)
                        // is actively streaming, and hold `Working` for 6.5s across subagent thinking pauses.
                        if self.stream_ticks_since_idle >= 3 {
                            if now.duration_since(self.last_bg_stream_at) < Duration::from_millis(6500) {
                                return ClaudeState::Working;
                            }
                            self.stream_ticks_since_idle = 0;
                        }
                        return ClaudeState::Waiting;
                    }
                    ClaudeState::Working => {
                        // Hold `Working` for up to 45s while Claude's spinner title is active
                        // so silent Bash tool runs (`cargo build`, `pytest`) or LLM thinking don't prematurely flip!
                        if now.duration_since(self.last_output_at) < Duration::from_secs(45) {
                            return ClaudeState::Working;
                        }
                        return ClaudeState::Waiting;
                    }
                    ClaudeState::None => {}
                }
            }

            // Fallback when Linux `/proc` sees `claude` without OSC titles:
            // Hold `Working` for 6.5s across subagent LLM/tool pauses so it never flickers!
            if self.state == ClaudeState::Working {
                if now.duration_since(self.last_output_at) < Duration::from_millis(6500) {
                    return ClaudeState::Working;
                }
                self.stream_ticks_since_idle = 0;
                return ClaudeState::Waiting;
            }
            if self.stream_ticks_since_idle >= 2
                && now.duration_since(self.last_bg_stream_at) < Duration::from_millis(2500)
            {
                return ClaudeState::Working;
            }
            return ClaudeState::Waiting;
        }

        self.first_seen_at = None;

        // Clear stale `shell_cmd_running` if user pressed Ctrl+C and shell stayed silent
        if self.shell_cmd_running
            && self.last_ctrl_c_at > self.cmd_started_at
            && now.duration_since(self.last_ctrl_c_at) > Duration::from_millis(550)
            && now.duration_since(self.last_output_at) > Duration::from_millis(450)
        {
            self.shell_cmd_running = false;
        }

        // 2. Interactive confirmation / password prompt while a command is waiting on stdin
        if self.shell_cmd_running
            && self.awaiting_interactive_input
            && now.duration_since(self.last_output_at) > Duration::from_millis(450)
        {
            return ClaudeState::Waiting;
        }

        // 3. Foreground command running in shell (`cargo build`, `npm run dev`, `pytest`, `git push`, `sleep`, etc.)
        if self.shell_cmd_running {
            // 320ms debounce prevents instant commands (`ls`, `cd`, `pwd`) from flickering
            if now.duration_since(self.cmd_started_at) >= Duration::from_millis(320) {
                if self.in_alt_screen {
                    // Fullscreen TUI (`vim`, `less`, `htop`): only mark Working when actively streaming
                    if now.duration_since(self.last_bg_stream_at) < Duration::from_millis(1000) {
                        return ClaudeState::Working;
                    }
                } else if now.duration_since(self.last_output_at) < Duration::from_secs(90)
                    || now.duration_since(self.cmd_started_at) < Duration::from_secs(90)
                {
                    return ClaudeState::Working;
                }
            }
        }

        // 4. Background job / watcher (`npm run dev &`, `tail -f`, `docker logs -f`) actively streaming output
        if !self.in_alt_screen
            && now.duration_since(self.last_bg_stream_at) < Duration::from_millis(1100)
        {
            return ClaudeState::Working;
        }

        ClaudeState::None
    }
}

#[cfg(target_os = "linux")]
fn is_claude_process_match(pid: u32, comm: &str) -> bool {
    let comm_low = comm.to_ascii_lowercase();
    if comm_low == "claude" || comm_low.starts_with("claude-") {
        return true;
    }

    if let Ok(exe_path) = std::fs::read_link(format!("/proc/{}/exe", pid)) {
        let exe_str = exe_path.to_string_lossy();
        if exe_str.contains("/claude/versions/")
            || exe_path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.eq_ignore_ascii_case("claude"))
                .unwrap_or(false)
        {
            return true;
        }
    }

    if let Ok(cmdline_bytes) = std::fs::read(format!("/proc/{}/cmdline", pid)) {
        let mut args = cmdline_bytes.split(|&b| b == 0).filter(|s| !s.is_empty());
        if let Some(arg0_raw) = args.next() {
            let arg0 = String::from_utf8_lossy(arg0_raw);
            let base0 = arg0.rsplit('/').next().unwrap_or(&arg0);
            if base0.eq_ignore_ascii_case("claude")
                || arg0.contains("/claude/versions/")
                || arg0.contains("@anthropic-ai/claude-code")
            {
                return true;
            }
            if matches!(
                base0,
                "node" | "bun" | "python3" | "python" | "bash" | "sh" | "zsh"
            ) {
                if let Some(arg1_raw) = args.next() {
                    let arg1 = String::from_utf8_lossy(arg1_raw);
                    let base1 = arg1.rsplit('/').next().unwrap_or(&arg1);
                    if base1.eq_ignore_ascii_case("claude")
                        || arg1.contains("@anthropic-ai/claude-code")
                        || arg1.contains("/claude/versions/")
                    {
                        return true;
                    }
                }
            }
        }
    }
    false
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn parse_claude_argv_hint(args: &[String]) -> Option<(Option<String>, bool)> {
    if args.is_empty() {
        return None;
    }
    let mut is_continue = false;
    let mut resume_val: Option<String> = None;
    let mut saw_resume_flag = false;
    let mut i = 1usize;
    while i < args.len() {
        let a = args[i].trim();
        if a == "--" {
            break;
        }
        if a == "--resume" || a == "-r" || a == "--session-id" {
            saw_resume_flag = true;
            if let Some(next) = args.get(i + 1).map(|s| s.trim()) {
                if !next.is_empty() && !next.starts_with('-') {
                    resume_val = Some(next.to_string());
                    i += 2;
                    continue;
                }
            }
        } else if let Some(val) = a
            .strip_prefix("--resume=")
            .or_else(|| a.strip_prefix("-r="))
            .or_else(|| a.strip_prefix("--session-id="))
        {
            saw_resume_flag = true;
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                resume_val = Some(trimmed.to_string());
            }
        } else if a == "--continue" || a == "-c" {
            is_continue = true;
        }
        i += 1;
    }
    if resume_val.is_some() || is_continue || saw_resume_flag {
        Some((resume_val, is_continue))
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn detect_instabox_ssh_proc(pid: u32) -> (Option<String>, bool) {
    let Ok(cmdline_bytes) = std::fs::read(format!("/proc/{}/cmdline", pid)) else {
        return (None, false);
    };
    let args: Vec<String> = cmdline_bytes
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).to_string())
        .collect();
    if args.is_empty() {
        return (None, false);
    }

    let joined = args.join(" ");
    if let Some(b) = parse_instabox_ssh_command(&joined) {
        return (Some(b), true);
    }

    let base0 = args[0].rsplit('/').next().unwrap_or(&args[0]).to_ascii_lowercase();
    let is_ssh_like = base0 == "ssh"
        || base0.starts_with("instabox")
        || args.iter().any(|a| {
            let low = a.to_ascii_lowercase();
            low.contains("instabox")
        });

    // Also recognize `ssh ... [user@]instabox-<box>` (e.g. from `instabox ssh-config` or `exec ssh`)
    if base0 == "ssh" && !args.iter().any(|a| a == "--") {
        for arg in args.iter().skip(1) {
            if arg.starts_with('-') {
                continue;
            }
            let host_part = arg.rsplit('@').next().unwrap_or(arg);
            if let Some(b) = extract_instabox_from_hostname(host_part, detect_local_hostname()) {
                return (Some(b), true);
            }
        }
    }

    (None, is_ssh_like)
}

#[cfg(target_os = "linux")]
type ProcChildInfo = (u32, bool, Option<String>, bool);

#[cfg(target_os = "linux")]
fn build_proc_children_map(
    pid_cache: &mut HashMap<u32, (String, bool, Option<String>, bool)>,
) -> HashMap<u32, Vec<ProcChildInfo>> {
    let mut children_map: HashMap<u32, Vec<ProcChildInfo>> = HashMap::new();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return children_map;
    };

    let mut live_pids = std::collections::HashSet::with_capacity(pid_cache.len().max(128));

    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        let Ok(pid) = name_str.parse::<u32>() else {
            continue;
        };

        let Ok(stat_raw) = std::fs::read_to_string(entry.path().join("stat")) else {
            continue;
        };
        let Some(open_paren) = stat_raw.find('(') else {
            continue;
        };
        let Some(close_paren) = stat_raw.rfind(')') else {
            continue;
        };
        if close_paren <= open_paren {
            continue;
        }
        let comm_slice = &stat_raw[open_paren + 1..close_paren];
        let after = stat_raw[close_paren + 1..].trim_start();
        let mut fields = after.split_whitespace();
        let _state = fields.next();
        let Some(ppid_str) = fields.next() else {
            continue;
        };
        let Ok(ppid) = ppid_str.parse::<u32>() else {
            continue;
        };

        live_pids.insert(pid);
        let (is_claude, ibx_box, is_remote_client) = match pid_cache.get(&pid) {
            Some((cached_comm, cached_match, cached_ibx, cached_rem)) if cached_comm == comm_slice => {
                (*cached_match, cached_ibx.clone(), *cached_rem)
            }
            _ => {
                let matched = is_claude_process_match(pid, comm_slice);
                let (ibx, rem_cmd) = detect_instabox_ssh_proc(pid);
                let rem = rem_cmd || comm_slice.eq_ignore_ascii_case("ssh") || comm_slice.to_ascii_lowercase().starts_with("instabox");
                pid_cache.insert(pid, (comm_slice.to_string(), matched, ibx.clone(), rem));
                (matched, ibx, rem)
            }
        };

        children_map
            .entry(ppid)
            .or_default()
            .push((pid, is_claude, ibx_box, is_remote_client));
    }

    pid_cache.retain(|pid, _| live_pids.contains(pid));
    children_map
}

#[cfg(target_os = "linux")]
fn scan_children_tree(
    root_pid: u32,
    children_map: &HashMap<u32, Vec<ProcChildInfo>>,
) -> (bool, Option<String>, bool) {
    let mut has_claude = false;
    let mut found_ibx = None;
    let mut has_any_child = false;
    let mut queue = VecDeque::new();
    queue.push_back(root_pid);
    while let Some(cur) = queue.pop_front() {
        if let Some(kids) = children_map.get(&cur) {
            if !kids.is_empty() {
                has_any_child = true;
            }
            for (kpid, is_claude, ibx_opt, _is_rem) in kids {
                if *is_claude {
                    has_claude = true;
                }
                if found_ibx.is_none() && ibx_opt.is_some() {
                    found_ibx = ibx_opt.clone();
                }
                queue.push_back(*kpid);
            }
        }
    }
    // Check root_pid itself too (when spawned directly as `instabox ssh <box>`)
    if found_ibx.is_none() {
        let (root_ibx, root_rem) = detect_instabox_ssh_proc(root_pid);
        if root_rem {
            has_any_child = true;
        }
        found_ibx = root_ibx;
    }
    (has_claude, found_ibx, has_any_child)
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum PtyClientMsg {
    #[serde(rename = "input")]
    Input { data: String },
    #[serde(rename = "resize")]
    Resize { cols: u16, rows: u16 },
    #[serde(rename = "pause")]
    Pause { paused: bool },
    #[serde(rename = "sync_cwd")]
    SyncCwd { cwd: String },
    #[serde(rename = "set_task_meta", rename_all = "camelCase")]
    SetTaskMeta { task_meta: Option<LiveTaskMeta> },
    #[serde(rename = "ping")]
    Ping,
    #[serde(rename = "sync")]
    Sync,
}

#[derive(Clone, Default)]
pub struct TaskPtyEnv {
    pub id: Option<String>,
    pub code: Option<String>,
    pub name: Option<String>,
    pub url: Option<String>,
    pub status: Option<String>,
    pub status_color: Option<String>,
    pub instabox: Option<String>,
    pub remote_cwd: Option<String>,
    pub wsl_distro: Option<String>,
}

impl TaskPtyEnv {
    pub fn to_live_task_meta(&self) -> Option<LiveTaskMeta> {
        let id = self.id.as_deref().map(str::trim).filter(|s| !s.is_empty())?;
        let code = self
            .code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("#{}", id));
        let name = self
            .name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| code.clone());
        Some(LiveTaskMeta {
            id: id.to_string(),
            code,
            name,
            url: self.url.as_deref().map(str::trim).unwrap_or_default().to_string(),
            status: self.status.as_deref().map(str::trim).unwrap_or_default().to_string(),
            status_color: self
                .status_color
                .as_deref()
                .map(str::trim)
                .unwrap_or_default()
                .to_string(),
        })
    }
}

fn parse_claude_shell_command(raw_line: &str) -> Option<(Option<String>, bool)> {
    let trimmed = raw_line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let segments: Vec<&str> = trimmed
        .split([';', '\n'])
        .flat_map(|s| s.split("&&"))
        .flat_map(|s| s.split("||"))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    for seg in segments.into_iter().rev() {
        let mut tokens: Vec<String> = Vec::new();
        let bytes = seg.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i >= bytes.len() {
                break;
            }
            if bytes[i] == b'"' {
                i += 1;
                let mut cur = String::new();
                while i < bytes.len() && bytes[i] != b'"' {
                    if bytes[i] == b'\\' && i + 1 < bytes.len() {
                        i += 1;
                    }
                    if let Some(ch) = seg[i..].chars().next() {
                        cur.push(ch);
                        i += ch.len_utf8();
                    } else {
                        break;
                    }
                }
                if i < bytes.len() && bytes[i] == b'"' {
                    i += 1;
                }
                tokens.push(cur);
            } else if bytes[i] == b'\'' {
                i += 1;
                let start = i;
                while i < bytes.len() && bytes[i] != b'\'' {
                    i += 1;
                }
                tokens.push(seg[start..i].to_string());
                if i < bytes.len() && bytes[i] == b'\'' {
                    i += 1;
                }
            } else {
                let start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                tokens.push(seg[start..i].to_string());
            }
        }
        if tokens.is_empty() {
            continue;
        }
        let mut idx = 0usize;
        while idx < tokens.len() {
            let t = tokens[idx].as_str();
            let is_env_assign = t
                .split_once('=')
                .map(|(k, _)| {
                    !k.is_empty()
                        && k.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                        && !k.as_bytes()[0].is_ascii_digit()
                })
                .unwrap_or(false);
            if matches!(t, "env" | "command" | "exec") || is_env_assign {
                idx += 1;
            } else {
                break;
            }
        }
        if idx < tokens.len()
            && matches!(
                tokens[idx].to_ascii_lowercase().as_str(),
                "npx" | "bunx" | "pnpx"
            )
        {
            idx += 1;
            while idx < tokens.len() && tokens[idx].starts_with('-') {
                idx += 1;
            }
        }
        if idx >= tokens.len() {
            continue;
        }
        let bin = tokens[idx]
            .replace('\\', "/")
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let is_claude_bin = bin == "claude"
            || bin == "claude.exe"
            || bin == "claude.cmd"
            || tokens[idx]
                .to_ascii_lowercase()
                .contains("@anthropic-ai/claude-code");
        if !is_claude_bin {
            continue;
        }
        let tail = &tokens[idx..];
        for arg in tail.iter().skip(1) {
            if matches!(
                arg.as_str(),
                "-v" | "--version" | "-h" | "--help" | "-p" | "--print" | "mcp" | "config"
                    | "update" | "doctor" | "install" | "plugin" | "auth"
            ) {
                return None;
            }
        }
        if let Some((resume_opt, is_cont)) = parse_claude_argv_hint(tail) {
            return Some((resume_opt, is_cont));
        }
        return Some((None, false));
    }
    None
}

#[derive(Clone)]
enum PtyEvent {
    Output(Vec<u8>),
    ClaudeState(ClaudeState, bool),
    CwdChanged(String),
    ShellReady,
    Exited,
}

pub struct PtySession {
    id: RwLock<String>,
    is_standby: AtomicBool,
    was_standby: AtomicBool,
    shell_ready: AtomicBool,
    retarget_suppress_output: AtomicBool,
    retarget_started_ms: AtomicU64,
    retarget_scan_buf: Mutex<Vec<u8>>,
    pending_retarget_cmd: Mutex<Option<String>>,
    mgr_weak: Weak<PtyManager>,
    ibx_weak: Weak<InstaboxManager>,
    shell_pid: Option<u32>,
    wsl_distro: Option<String>,
    input_tx: SyncSender<Vec<u8>>,
    master: Mutex<Box<dyn MasterPty + Send>>,
    child: Mutex<Box<dyn Child + Send + Sync>>,
    history: Mutex<VecDeque<u8>>,
    claude_tracker: Mutex<ClaudeTracker>,
    last_claude_cli_hint: Mutex<Option<(Option<String>, bool)>>,
    input_line_buf: Mutex<Vec<u8>>,
    pending_remote_cd: Mutex<Option<String>>,
    in_instabox_fast: AtomicBool,
    claude_alive_fast: AtomicBool,
    busy_fast: AtomicBool,
    in_alt_screen_fast: AtomicBool,
    osc_in_progress: AtomicBool,
    last_input_ms: AtomicU64,
    current_cwd: Mutex<String>,
    task_meta: Mutex<Option<LiveTaskMeta>>,
    last_dims: Mutex<(u16, u16)>,
    output_tx: broadcast::Sender<PtyEvent>,
    exited: AtomicBool,
}

impl PtySession {
    pub fn session_id(&self) -> String {
        self.id
            .read()
            .map(|g| g.clone())
            .unwrap_or_else(|e| e.into_inner().clone())
    }

    pub fn wsl_distro(&self) -> Option<String> {
        self.wsl_distro.clone()
    }

    pub fn task_meta(&self) -> Option<LiveTaskMeta> {
        self.task_meta.lock().ok().and_then(|g| g.clone())
    }

    pub fn set_task_meta(&self, next: Option<LiveTaskMeta>) {
        let sanitized = next.filter(|m| !m.id.trim().is_empty()).map(|mut m| {
            m.id = m.id.trim().to_string();
            m.code = m.code.trim().to_string();
            if m.code.is_empty() {
                m.code = format!("#{}", m.id);
            }
            m.name = m.name.trim().to_string();
            if m.name.is_empty() {
                m.name = m.code.clone();
            }
            m
        });
        if let Ok(mut guard) = self.task_meta.lock() {
            *guard = sanitized;
        }
    }

    pub fn merge_task_env(&self, env: &TaskPtyEnv) {
        if let Some(incoming) = env.to_live_task_meta() {
            if let Ok(mut guard) = self.task_meta.lock() {
                if let Some(ref prev) = *guard {
                    if prev.id == incoming.id {
                        *guard = Some(LiveTaskMeta {
                            id: incoming.id,
                            code: if incoming.code.is_empty() { prev.code.clone() } else { incoming.code },
                            name: if incoming.name.is_empty() { prev.name.clone() } else { incoming.name },
                            url: if incoming.url.is_empty() { prev.url.clone() } else { incoming.url },
                            status: if incoming.status.is_empty() { prev.status.clone() } else { incoming.status },
                            status_color: if incoming.status_color.is_empty() {
                                prev.status_color.clone()
                            } else {
                                incoming.status_color
                            },
                        });
                        return;
                    }
                }
                *guard = Some(incoming);
            }
        }
    }

    pub fn is_shell_ready(&self) -> bool {
        self.shell_ready.load(Ordering::Acquire)
    }

    fn has_pending_retarget(&self) -> bool {
        self.pending_retarget_cmd
            .lock()
            .map(|g| g.is_some())
            .unwrap_or(false)
    }

    fn find_retarget_marker_end(buf: &[u8]) -> Option<usize> {
        for prefix in [b"\x1b]0;__mdv_rt__".as_slice(), b"\x1b]2;__mdv_rt__".as_slice(), b"\x1b]1;__mdv_rt__".as_slice()] {
            let mut search_from = 0usize;
            while search_from + prefix.len() < buf.len() {
                let Some(rel) = buf[search_from..]
                    .windows(prefix.len())
                    .position(|w| w == prefix)
                else {
                    break;
                };
                let after = search_from + rel + prefix.len();
                if after < buf.len() && buf[after] == 0x07 {
                    return Some(after + 1);
                }
                if after + 1 < buf.len() && buf[after] == 0x1b && buf[after + 1] == b'\\' {
                    return Some(after + 2);
                }
                search_from = search_from + rel + 1;
            }
        }
        None
    }

    fn activate_retarget_now(&self, cmd: &str, reset_remote_prompt: bool) {
        self.retarget_started_ms
            .store(monotonic_millis(), Ordering::Release);
        if let Ok(mut sb) = self.retarget_scan_buf.lock() {
            sb.clear();
        }
        self.retarget_suppress_output.store(true, Ordering::SeqCst);
        self.shell_ready.store(false, Ordering::SeqCst);
        if let Ok(mut hist) = self.history.lock() {
            hist.clear();
        }
        if let Ok(mut tr) = self.claude_tracker.lock() {
            tr.reset_for_retarget(Instant::now(), reset_remote_prompt);
        }
        if let Ok(mut hint) = self.last_claude_cli_hint.lock() {
            *hint = None;
        }
        self.write_input(cmd.as_bytes());
    }

    fn begin_retarget(&self, cmd: String, next_cwd_display: String) {
        let was_ready = self.shell_ready.swap(false, Ordering::SeqCst);
        if !next_cwd_display.trim().is_empty() {
            if let Ok(mut guard) = self.current_cwd.lock() {
                *guard = next_cwd_display.trim().to_string();
            }
        }
        if was_ready {
            if let Ok(mut pend) = self.pending_retarget_cmd.lock() {
                *pend = None;
            }
            self.activate_retarget_now(&cmd, false);
        } else {
            self.retarget_started_ms
                .store(monotonic_millis(), Ordering::Release);
            if let Ok(mut hist) = self.history.lock() {
                hist.clear();
            }
            if let Ok(mut pend) = self.pending_retarget_cmd.lock() {
                *pend = Some(cmd);
            }
        }
    }

    pub fn evaluate_shell_ready(&self, has_child_proc: Option<bool>) -> bool {
        if self.shell_ready.load(Ordering::Acquire) {
            return true;
        }
        if self.exited.load(Ordering::Relaxed) {
            return false;
        }

        let elapsed_retarget_ms =
            monotonic_millis().saturating_sub(self.retarget_started_ms.load(Ordering::Acquire));
        if self
            .pending_retarget_cmd
            .lock()
            .map(|g| g.is_some())
            .unwrap_or(false)
        {
            // Never inject a deferred retarget command on a blind timer while `.bashrc`/`.zshrc`
            // (e.g. `keychain` lock or `ssh-add` passphrase prompt) is still running!
            return false;
        }

        if self.retarget_suppress_output.load(Ordering::Acquire) {
            if elapsed_retarget_ms <= 2500 {
                return false;
            }
            self.retarget_suppress_output.store(false, Ordering::Release);
            if let Ok(mut sb) = self.retarget_scan_buf.lock() {
                sb.clear();
            }
        }

        if self
            .pending_remote_cd
            .lock()
            .map(|g| g.is_some())
            .unwrap_or(false)
        {
            return false;
        }

        let is_standby = self.is_standby.load(Ordering::Relaxed);
        let ready = if let Ok(tr) = self.claude_tracker.lock() {
            let now = Instant::now();
            let age = now.duration_since(tr.session_created_at);
            if tr.awaiting_interactive_input {
                // `.bashrc`/`.zshrc` is waiting on user input (`Enter passphrase for ...:`, `[Y/n]`, etc.):
                // NEVER declare `shell_ready` or flush queued commands into the passphrase prompt!
                false
            } else if tr.dedicated_instabox {
                (tr.saw_remote_prompt
                    && (tr.saw_visible_prompt_end
                        || (now.duration_since(tr.last_prompt_seen_at)
                            >= Duration::from_millis(85)
                            && now.duration_since(tr.last_raw_chunk_at)
                                >= Duration::from_millis(85))))
                    || (tr.saw_printable_output
                        && age >= Duration::from_millis(2500)
                        && now.duration_since(tr.last_raw_chunk_at) >= Duration::from_millis(900))
                    || age >= Duration::from_secs(12)
            } else if has_child_proc == Some(true)
                && !tr.saw_visible_prompt_end
                && (is_standby || age < Duration::from_secs(12))
            {
                false
            } else {
                let quiet_dur = now.duration_since(tr.last_raw_chunk_at);
                let prompt_ready = tr.saw_visible_prompt_end
                    || (tr.saw_any_prompt
                        && tr.saw_printable_output
                        && now.duration_since(tr.last_prompt_seen_at) >= Duration::from_millis(140)
                        && quiet_dur >= Duration::from_millis(140))
                    || (tr.saw_any_prompt
                        && age >= Duration::from_millis(650)
                        && now.duration_since(tr.last_prompt_seen_at) >= Duration::from_millis(450)
                        && quiet_dur >= Duration::from_millis(450));
                if is_standby {
                    // Background standby shells MUST have emitted an authoritative shell prompt
                    // before they can ever be marked `is_shell_ready()` or claimed for retargeting!
                    prompt_ready
                } else {
                    prompt_ready
                        || (has_child_proc != Some(true)
                            && age >= Duration::from_secs(12)
                            && quiet_dur >= Duration::from_millis(2500))
                }
            }
        } else {
            false
        };

        if ready && !self.shell_ready.swap(true, Ordering::AcqRel) {
            let _ = self.output_tx.send(PtyEvent::ShellReady);
        }
        ready
    }

    fn write_input(&self, data: &[u8]) {
        if data.is_empty() || self.exited.load(Ordering::Relaxed) {
            return;
        }
        self.last_input_ms.store(monotonic_millis(), Ordering::Relaxed);
        for chunk in data.chunks(16_384) {
            if self.input_tx.try_send(chunk.to_vec()).is_err() {
                break;
            }
        }
    }

    fn write_input_owned(&self, data: Vec<u8>) {
        if data.is_empty() || self.exited.load(Ordering::Relaxed) {
            return;
        }
        self.last_input_ms.store(monotonic_millis(), Ordering::Relaxed);
        if data.len() <= 16_384 {
            let _ = self.input_tx.try_send(data);
        } else {
            for chunk in data.chunks(16_384) {
                if self.input_tx.try_send(chunk.to_vec()).is_err() {
                    break;
                }
            }
        }
    }

    fn check_child_alive(&self) -> bool {
        if self.exited.load(Ordering::Relaxed) {
            return false;
        }
        if let Ok(mut ch) = self.child.lock() {
            match ch.try_wait() {
                Ok(None) => true,
                Ok(Some(_)) | Err(_) => {
                    self.exited.store(true, Ordering::SeqCst);
                    let _ = self.output_tx.send(PtyEvent::Exited);
                    false
                }
            }
        } else {
            !self.exited.load(Ordering::Relaxed)
        }
    }

    fn current_claude_state(&self) -> (ClaudeState, bool) {
        self.claude_tracker
            .lock()
            .map(|t| (t.state, t.is_claude_agent()))
            .unwrap_or((ClaudeState::None, false))
    }

    fn current_cwd_string(&self) -> String {
        self.current_cwd
            .lock()
            .map(|p| p.clone())
            .unwrap_or_default()
    }

    fn update_cwd_str(&self, next_cwd: String) {
        let trimmed = next_cwd.trim();
        if trimmed.is_empty() {
            return;
        }
        let changed_str = if let Ok(mut guard) = self.current_cwd.lock() {
            if guard.as_str() == trimmed {
                None
            } else {
                *guard = trimmed.to_string();
                Some(trimmed.to_string())
            }
        } else {
            None
        };
        if let Some(s) = changed_str {
            let _ = self.output_tx.send(PtyEvent::CwdChanged(s.clone()));
            if !self.is_standby.load(Ordering::Relaxed) && parse_instabox_spec(&s).is_none() {
                if let (Some(mgr), Some(ibx)) = (self.mgr_weak.upgrade(), self.ibx_weak.upgrade()) {
                    let (cols, rows) = self.last_dims.lock().map(|g| *g).unwrap_or((90, 26));
                    mgr.schedule_prewarm(
                        PathBuf::from(&s),
                        self.wsl_distro.clone(),
                        cols,
                        rows,
                        ibx,
                        Duration::from_millis(240),
                    );
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    fn refresh_cwd_from_proc(&self) {
        if self.in_instabox_fast.load(Ordering::Relaxed) {
            return;
        }
        let Some(pid) = self.shell_pid else {
            return;
        };
        if let Ok(target) = std::fs::read_link(format!("/proc/{}/cwd", pid)) {
            let s = target.to_string_lossy();
            if !s.ends_with(" (deleted)") {
                self.update_cwd_str(s.to_string());
            }
        }
    }

    fn on_output_chunk(&self, chunk: &[u8]) {
        // Zero-lock fast path for plain-text output inside alternate screen (Vim/Neovim/TUI)
        // when no ESC sequence is present and no Claude agent is active!
        if self.in_alt_screen_fast.load(Ordering::Relaxed)
            && !self.claude_alive_fast.load(Ordering::Relaxed)
            && !self.osc_in_progress.load(Ordering::Relaxed)
            && !self.busy_fast.load(Ordering::Relaxed)
            && !chunk.contains(&0x1b)
        {
            return;
        }

        // Fast path for giant plain-ASCII dumps (>4 KiB with no ESC or `@`): mark output stream active
        // without scanning every byte for OSC sequences when neither Claude nor Instabox is active!
        if chunk.len() > 4096
            && !self.claude_alive_fast.load(Ordering::Relaxed)
            && !self.osc_in_progress.load(Ordering::Relaxed)
            && !self.in_instabox_fast.load(Ordering::Relaxed)
            && !chunk.contains(&0x1b)
            && !chunk.contains(&b'@')
        {
            let mut changed = None;
            if let Ok(mut tr) = self.claude_tracker.lock() {
                let now = Instant::now();
                tr.last_output_at = now;
                if now.duration_since(tr.last_resize_at) > Duration::from_millis(380)
                    && !tr.in_alt_screen
                {
                    tr.last_bg_stream_at = now;
                }
                let next = tr.evaluate(now);
                let agent_active = tr.is_claude_agent();
                if next != tr.state {
                    tr.state = next;
                    changed = Some((next, agent_active));
                }
                self.busy_fast
                    .store(tr.is_tracking_busy(), Ordering::Relaxed);
            }
            if let Some((next, agent_active)) = changed {
                let _ = self.output_tx.send(PtyEvent::ClaudeState(next, agent_active));
            }
            return;
        }
        let mut changed = None;
        let mut clear_cli_hint = false;
        let mut osc_cwd = None;
        let mut exited_ibx_via_osc = false;
        let mut ready_for_remote_cd = false;
        let mut ready_for_local_retarget = false;
        let mut entered_alt_screen = false;
        if let Ok(mut tr) = self.claude_tracker.lock() {
            let was_ibx = tr.active_instabox.is_some();
            let was_alt = tr.in_alt_screen;
            let was_agent = tr.is_claude_agent();
            let now = Instant::now();
            let last_ms = self.last_input_ms.load(Ordering::Relaxed);
            if last_ms > 0 {
                let age_ms = monotonic_millis().saturating_sub(last_ms);
                if age_ms < 5_000 {
                    let approx_in = now.checked_sub(Duration::from_millis(age_ms)).unwrap_or(now);
                    if approx_in > tr.last_keystroke_at {
                        tr.last_keystroke_at = approx_in;
                    }
                }
            }
            tr.ingest_output(chunk, now);
            let now_ibx = tr.active_instabox.is_some();
            let now_alt = tr.in_alt_screen;
            if !was_alt && now_alt {
                entered_alt_screen = true;
            }
            if was_ibx && !now_ibx {
                exited_ibx_via_osc = true;
            }
            self.in_alt_screen_fast
                .store(now_alt, Ordering::Relaxed);
            self.osc_in_progress
                .store(tr.osc_scan != OscScanState::Normal, Ordering::Relaxed);
            self.in_instabox_fast
                .store(now_ibx, Ordering::Relaxed);
            osc_cwd = tr.pending_osc_cwd.take();
            if tr.saw_remote_prompt {
                ready_for_remote_cd = true;
            }
            if tr.saw_visible_prompt_end || tr.saw_any_prompt {
                ready_for_local_retarget = true;
            }
            let _ = self.shell_pid;
            let now_agent = tr.is_claude_agent();
            self.claude_alive_fast
                .store(now_agent, Ordering::Relaxed);
            if was_agent && !now_agent {
                clear_cli_hint = true;
            }
            let next = tr.evaluate(now);
            if next != tr.state || was_agent != now_agent {
                tr.state = next;
                changed = Some((next, now_agent));
            }
            self.busy_fast
                .store(tr.is_tracking_busy(), Ordering::Relaxed);
        }
        if clear_cli_hint {
            if let Ok(mut hint) = self.last_claude_cli_hint.lock() {
                *hint = None;
            }
        }
        if entered_alt_screen {
            if let Ok(mut buf) = self.input_line_buf.lock() {
                buf.clear();
            }
        }
        if ready_for_local_retarget {
            let deferred_cmd = self
                .pending_retarget_cmd
                .lock()
                .ok()
                .and_then(|mut g| g.take());
            if let Some(cmd) = deferred_cmd {
                self.activate_retarget_now(&cmd, false);
                return;
            }
        }
        if ready_for_remote_cd {
            let target_opt = self
                .pending_remote_cd
                .lock()
                .ok()
                .and_then(|mut g| g.take());
            if let Some(target_dir) = target_opt {
                let cmd_str = format!(
                    " cd -- {} 2>/dev/null; printf '\\033[2J\\033[3J\\033[H\\033]0;__mdv_rt__\\007'\r",
                    crate::instabox::shell_single_quote(&target_dir)
                );
                self.activate_retarget_now(&cmd_str, true);
                return;
            }
        }
        if let Some(cwd_val) = osc_cwd {
            self.update_cwd_str(cwd_val);
        } else if exited_ibx_via_osc {
            #[cfg(target_os = "linux")]
            self.refresh_cwd_from_proc();
        }
        if let Some((next, agent_active)) = changed {
            let _ = self.output_tx.send(PtyEvent::ClaudeState(next, agent_active));
        }
    }

    fn on_user_input(&self, data: &[u8], instabox_mgr: &InstaboxManager) {
        let in_alt = self.in_alt_screen_fast.load(Ordering::Relaxed);
        if in_alt
            && !self.claude_alive_fast.load(Ordering::Relaxed)
            && !self.busy_fast.load(Ordering::Relaxed)
            && !data.contains(&0x03)
        {
            return;
        }
        let mut submitted_ibx: Option<String> = None;
        let mut submitted_cmd_line: Option<String> = None;
        if !in_alt {
            if let Ok(mut buf) = self.input_line_buf.lock() {
                let mut in_esc = false;
                for &b in data {
                    if in_esc {
                        if b.is_ascii_alphabetic() || b == b'~' {
                            in_esc = false;
                        }
                        continue;
                    }
                    match b {
                        0x1b => {
                            in_esc = true;
                        }
                        b'\r' | b'\n' => {
                            if !buf.is_empty() {
                                let line = String::from_utf8_lossy(&buf).into_owned();
                                if let Some(box_name) = parse_instabox_ssh_command(&line) {
                                    submitted_ibx = Some(box_name);
                                } else {
                                    submitted_cmd_line = Some(line);
                                }
                                buf.clear();
                            }
                        }
                        0x03 | 0x15 => {
                            buf.clear();
                        }
                        0x08 | 0x7f => {
                            buf.pop();
                        }
                        c if c >= 0x20 && buf.len() < 1024 => {
                            buf.push(c);
                        }
                        _ => {}
                    }
                }
            }
        }

        let has_enter = data.contains(&b'\r') || data.contains(&b'\n');
        let has_ctrl_c = data.contains(&0x03);
        // Fast path: if idle at prompt and user didn't press Enter or Ctrl+C,
        // avoid locking claude_tracker on normal typing keystrokes (e.g. Vim, bash, zsh)!
        if !has_enter
            && !has_ctrl_c
            && submitted_ibx.is_none()
            && !self.busy_fast.load(Ordering::Relaxed)
            && !self.claude_alive_fast.load(Ordering::Relaxed)
        {
            return;
        }
        let parsed_claude_cmd = submitted_cmd_line
            .as_deref()
            .and_then(parse_claude_shell_command);
        if let Some(ref cli_hint) = parsed_claude_cmd {
            if let Ok(mut g) = self.last_claude_cli_hint.lock() {
                *g = Some(cli_hint.clone());
            }
        }
        let mut changed = None;
        let mut immediate_cwd = None;
        if let Ok(mut tr) = self.claude_tracker.lock() {
            let was_agent = tr.is_claude_agent();
            let now = Instant::now();
            if let Some(box_name) = submitted_ibx {
                let home = instabox_mgr.known_home_for_box(&box_name);
                immediate_cwd = Some(format_instabox_uri(&box_name, &home));
                tr.enter_instabox(box_name, home);
                self.in_instabox_fast.store(true, Ordering::Relaxed);
            } else if let Some(ref cmd_line) = submitted_cmd_line {
                if parsed_claude_cmd.is_some() {
                    tr.cli_claude_active = true;
                }
                tr.note_command_submitted(cmd_line, now);
            }
            tr.ingest_input(data, now);
            let now_agent = tr.is_claude_agent();
            self.claude_alive_fast.store(now_agent, Ordering::Relaxed);
            let next = tr.evaluate(now);
            if next != tr.state || was_agent != now_agent {
                tr.state = next;
                changed = Some((next, now_agent));
            }
            self.busy_fast
                .store(tr.is_tracking_busy(), Ordering::Relaxed);
        }
        if let Some(cwd_val) = immediate_cwd {
            self.update_cwd_str(cwd_val);
        }
        if let Some((next, agent_active)) = changed {
            let _ = self.output_tx.send(PtyEvent::ClaudeState(next, agent_active));
        }
    }

    #[cfg(target_os = "linux")]
    fn refresh_with_proc_map(
        &self,
        proc_map: Option<&HashMap<u32, Vec<ProcChildInfo>>>,
        instabox_mgr: &InstaboxManager,
    ) {
        let scan_res = proc_map.map(|m| {
            self.shell_pid
                .map(|pid| scan_children_tree(pid, m))
                .unwrap_or((false, None, false))
        });
        if !self.is_shell_ready() {
            self.evaluate_shell_ready(scan_res.as_ref().map(|(_, _, has_child)| *has_child));
        }
        if scan_res.is_none()
            && !self.busy_fast.load(Ordering::Relaxed)
            && !self.claude_alive_fast.load(Ordering::Relaxed)
            && !self.in_instabox_fast.load(Ordering::Relaxed)
        {
            return;
        }
        let mut changed = None;
        let mut clear_cli_hint = false;
        let mut entered_cwd = None;
        let mut exited_ibx = false;
        if let Ok(mut tr) = self.claude_tracker.lock() {
            let was_agent = tr.is_claude_agent();
            let now = Instant::now();
            if let Some((local_claude, proc_ibx, has_any_child)) = scan_res {
                if !tr.dedicated_instabox {
                    match (&tr.active_instabox, proc_ibx) {
                        (None, Some(b)) => {
                            let home = instabox_mgr.known_home_for_box(&b);
                            entered_cwd = Some(format_instabox_uri(&b, &home));
                            tr.enter_instabox(b, home);
                        }
                        // Only treat Instabox SSH as exited via /proc when NO `ssh` or `instabox`
                        // child process remains alive under `shell_pid` (because `instabox ssh` often `exec`s `ssh`!).
                        (Some(_), None) if !has_any_child => {
                            tr.active_instabox = None;
                            tr.remote_ident_seen = None;
                            tr.saw_remote_prompt = false;
                            exited_ibx = true;
                        }
                        _ => {}
                    }
                    self.in_instabox_fast
                        .store(tr.active_instabox.is_some(), Ordering::Relaxed);
                }
                // On local Linux shells (outside SSH/WSL bridge), `/proc` gives exact ground truth
                // on whether ANY child process (`cargo`, `npm`, `sleep`, `python`, etc.) is running!
                if tr.active_instabox.is_none() && self.wsl_distro.is_none() {
                    let past_boot = now.duration_since(tr.session_created_at) > Duration::from_millis(950);
                    if past_boot && has_any_child && !tr.shell_cmd_running && !tr.in_alt_screen {
                        tr.shell_cmd_running = true;
                        tr.cmd_started_at = now
                            .checked_sub(Duration::from_millis(400))
                            .unwrap_or(now);
                    } else if !has_any_child
                        && tr.shell_cmd_running
                        && now.duration_since(tr.cmd_started_at) > Duration::from_millis(250)
                    {
                        tr.shell_cmd_running = false;
                        tr.awaiting_interactive_input = false;
                    }
                }
                tr.proc_claude_alive = local_claude;
                if !local_claude && tr.active_instabox.is_none() && self.wsl_distro.is_none() {
                    let since_submit = now.duration_since(tr.cmd_started_at);
                    let starting_grace = tr.cli_claude_active
                        && (since_submit < Duration::from_millis(1800)
                            || (has_any_child && since_submit < Duration::from_secs(8)));
                    if !starting_grace {
                        tr.osc_hint = None;
                        tr.cli_claude_active = false;
                    }
                }
            }
            let now_agent = tr.is_claude_agent();
            self.claude_alive_fast.store(now_agent, Ordering::Relaxed);
            if was_agent && !now_agent {
                clear_cli_hint = true;
            }
            let next = tr.evaluate(now);
            if next != tr.state || was_agent != now_agent {
                tr.state = next;
                changed = Some((next, now_agent));
            }
            self.busy_fast
                .store(tr.is_tracking_busy(), Ordering::Relaxed);
        }
        if clear_cli_hint {
            if let Ok(mut hint) = self.last_claude_cli_hint.lock() {
                *hint = None;
            }
        }
        if let Some(cwd_val) = entered_cwd {
            self.update_cwd_str(cwd_val);
        } else if exited_ibx {
            self.refresh_cwd_from_proc();
        }
        if let Some((next, agent_active)) = changed {
            let _ = self.output_tx.send(PtyEvent::ClaudeState(next, agent_active));
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn refresh_non_linux(&self) {
        if !self.is_shell_ready() {
            self.evaluate_shell_ready(None);
        }
        if !self.busy_fast.load(Ordering::Relaxed)
            && !self.claude_alive_fast.load(Ordering::Relaxed)
        {
            return;
        }
        let mut changed = None;
        let mut clear_cli_hint = false;
        if let Ok(mut tr) = self.claude_tracker.lock() {
            let _ = self.shell_pid;
            let was_agent = tr.is_claude_agent();
            let next = tr.evaluate(Instant::now());
            let now_agent = tr.is_claude_agent();
            self.claude_alive_fast
                .store(now_agent, Ordering::Relaxed);
            if was_agent && !now_agent {
                clear_cli_hint = true;
            }
            if next != tr.state || was_agent != now_agent {
                tr.state = next;
                changed = Some((next, now_agent));
            }
            self.busy_fast
                .store(tr.is_tracking_busy(), Ordering::Relaxed);
        }
        if clear_cli_hint {
            if let Ok(mut hint) = self.last_claude_cli_hint.lock() {
                *hint = None;
            }
        }
        if let Some((next, agent_active)) = changed {
            let _ = self.output_tx.send(PtyEvent::ClaudeState(next, agent_active));
        }
    }

    fn nudge_sigwinch(&self) {
        if let Ok(mut tr) = self.claude_tracker.lock() {
            tr.note_resize(Instant::now());
        }
        let (cols, rows) = self
            .last_dims
            .lock()
            .map(|g| *g)
            .unwrap_or((90, 26));
        if let Ok(m) = self.master.lock() {
            let safe_rows = rows.max(2);
            let safe_cols = cols.max(4);
            let _ = m.resize(PtySize {
                rows: safe_rows,
                cols: safe_cols.saturating_add(1),
                pixel_width: 0,
                pixel_height: 0,
            });
            let _ = m.resize(PtySize {
                rows: safe_rows,
                cols: safe_cols,
                pixel_width: 0,
                pixel_height: 0,
            });
        }
    }
}

struct StandbyEntry {
    session: Arc<PtySession>,
    spawn_cwd: PathBuf,
    spawn_wsl: Option<String>,
    spawn_cwd_key: String,
    distro_key: String,
    created_at: Instant,
    created_wall: SystemTime,
}

impl StandbyEntry {
    fn is_healthy(&self, now_wall: SystemTime) -> bool {
        if self.session.exited.load(Ordering::Relaxed) {
            return false;
        }
        if self.created_at.elapsed() >= STANDBY_MAX_AGE {
            return false;
        }
        let wall_ok = now_wall
            .duration_since(self.created_wall)
            .map(|d| d < STANDBY_MAX_AGE)
            .unwrap_or(false);
        if !wall_ok {
            return false;
        }
        self.session.check_child_alive()
    }
}

fn safe_fallback_cwd() -> PathBuf {
    dirs::home_dir()
        .filter(|p| p.is_dir())
        .or_else(|| std::env::current_dir().ok().filter(|p| p.is_dir()))
        .unwrap_or_else(|| {
            if cfg!(windows) {
                PathBuf::from(r"C:\")
            } else {
                PathBuf::from("/")
            }
        })
}

fn normalize_standby_cwd_key(raw: &str) -> String {
    let mut s = raw.trim().replace('\\', "/");
    if let Some(rest) = s.strip_prefix("//?/") {
        if let Some(unc) = rest.strip_prefix("UNC/").or_else(|| rest.strip_prefix("unc/")) {
            s = format!("//{}", unc);
        } else {
            s = rest.to_string();
        }
    }
    if s.len() > 1 && !(s.len() == 3 && s.as_bytes()[1] == b':' && s.as_bytes()[2] == b'/') {
        s = s.trim_end_matches('/').to_string();
    }
    #[cfg(target_os = "macos")]
    {
        for prefix in ["/private/var", "/private/tmp", "/private/etc"] {
            if s == prefix || s.starts_with(&format!("{}/", prefix)) {
                s = s["/private".len()..].to_string();
                break;
            }
        }
    }
    if cfg!(windows)
        || s.starts_with("/mnt/")
        || s.starts_with("//wsl")
        || (s.len() >= 2 && s.as_bytes()[1] == b':')
    {
        s = s.to_ascii_lowercase();
    }
    s
}

fn standby_equiv_wsl_mount_key(norm_key: &str) -> Option<String> {
    let bytes = norm_key.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        let drive = (bytes[0] as char).to_ascii_lowercase();
        let tail = norm_key[2..].trim_matches('/');
        return if tail.is_empty() {
            Some(format!("mnt:{}", drive))
        } else {
            Some(format!("mnt:{}/{}", drive, tail))
        };
    }
    if let Some(after_mnt) = norm_key.strip_prefix("/mnt/") {
        let ab = after_mnt.as_bytes();
        if !ab.is_empty() && ab[0].is_ascii_alphabetic() && (ab.len() == 1 || ab[1] == b'/') {
            return Some(format!("mnt:{}", after_mnt.trim_end_matches('/')));
        }
    }
    let unc_rest = norm_key
        .strip_prefix("//wsl.localhost/")
        .or_else(|| norm_key.strip_prefix("//wsl$/"));
    if let Some(rest) = unc_rest {
        if let Some((_, sub)) = rest.split_once('/') {
            if let Some(after_mnt) = sub.strip_prefix("mnt/") {
                let ab = after_mnt.as_bytes();
                if !ab.is_empty() && ab[0].is_ascii_alphabetic() && (ab.len() == 1 || ab[1] == b'/')
                {
                    return Some(format!("mnt:{}", after_mnt.trim_end_matches('/')));
                }
            }
        }
    }
    None
}

fn standby_cwd_keys_match(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    if let (Some(ka), Some(kb)) = (standby_equiv_wsl_mount_key(a), standby_equiv_wsl_mount_key(b)) {
        return ka == kb;
    }
    false
}

fn predict_standby_distro_key(cwd: &Path, requested_wsl: Option<&str>) -> String {
    #[cfg(windows)]
    {
        let wsl_exe = Path::new(r"C:\Windows\System32\wsl.exe");
        if wsl_exe.is_file() {
            let distros = cached_wsl_distros_for_spawn();
            let unc_parsed = parse_wsl_unc_path(cwd);
            let chosen = resolve_target_wsl_distro(
                requested_wsl,
                unc_parsed.as_ref().map(|(d, _)| d.as_str()),
                &distros,
            )
            .or_else(|| {
                requested_wsl
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && !is_internal_wsl_distro(s))
                    .map(str::to_string)
            })
            .or_else(cached_default_wsl_distro_name);
            return chosen.unwrap_or_default().to_ascii_lowercase();
        }
        String::new()
    }
    #[cfg(target_os = "linux")]
    {
        let _ = cwd;
        let host_distro = current_host_wsl_distro();
        if let Some(req) = requested_wsl.map(str::trim).filter(|s| !s.is_empty()) {
            let differs = host_distro
                .as_deref()
                .map(|hd| !hd.eq_ignore_ascii_case(req))
                .unwrap_or(true);
            if differs
                && (Path::new("/mnt/c/Windows/System32/wsl.exe").is_file()
                    || Path::new("/mnt/c/WINDOWS/system32/wsl.exe").is_file())
            {
                return req.to_ascii_lowercase();
            }
        }
        host_distro.unwrap_or_default().to_ascii_lowercase()
    }
    #[cfg(all(unix, not(target_os = "linux")))]
    {
        let _ = (cwd, requested_wsl);
        String::new()
    }
}

#[derive(Default)]
pub struct PtyManager {
    sessions: Mutex<HashMap<String, Arc<PtySession>>>,
    standby_pool: Mutex<Vec<StandbyEntry>>,
    prewarm_inflight: Mutex<std::collections::HashSet<(String, String)>>,
    primary_target: Mutex<Option<(PathBuf, Option<String>)>>,
    standby_seq: AtomicUsize,
    monitor_started: AtomicBool,
}

impl PtyManager {
    pub fn set_primary_prewarm_target(&self, cwd: PathBuf, wsl_distro: Option<String>) {
        let cwd_str = cwd.to_string_lossy();
        if cwd_str.is_empty() || parse_instabox_spec(&cwd_str).is_some() {
            return;
        }
        let norm_wsl = wsl_distro
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        if let Ok(mut guard) = self.primary_target.lock() {
            *guard = Some((cwd, norm_wsl));
        }
    }

    fn primary_target_snapshot(&self) -> Option<(PathBuf, Option<String>)> {
        self.primary_target.lock().ok().and_then(|g| g.clone())
    }

    fn is_primary_pool_entry(&self, entry_cwd_key: &str, entry_distro_key: &str) -> bool {
        let Some((ref prim_cwd, ref prim_wsl)) = self.primary_target_snapshot() else {
            return false;
        };
        let prim_cwd_key = normalize_standby_cwd_key(&prim_cwd.to_string_lossy());
        let prim_distro_key = predict_standby_distro_key(prim_cwd, prim_wsl.as_deref());
        entry_distro_key == prim_distro_key && standby_cwd_keys_match(entry_cwd_key, &prim_cwd_key)
    }

    pub fn active_count(&self) -> usize {
        self.sessions
            .lock()
            .map(|m| m.values().filter(|s| !s.exited.load(Ordering::Relaxed)).count())
            .unwrap_or(0)
    }

    pub fn active_cwds(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Ok(map) = self.sessions.lock() {
            for sess in map.values() {
                if !sess.exited.load(Ordering::Relaxed) {
                    let c = sess.current_cwd_string();
                    if !c.is_empty() && !out.contains(&c) {
                        out.push(c);
                    }
                }
            }
        }
        out
    }

    pub fn live_sessions_snapshot(&self) -> Vec<LivePtySnapshot> {
        let mut out = Vec::new();
        if let Ok(map) = self.sessions.lock() {
            for sess in map.values() {
                if !sess.exited.load(Ordering::Relaxed) {
                    let (st, claude_active) = sess.current_claude_state();
                    out.push(LivePtySnapshot {
                        id: sess.session_id(),
                        cwd: sess.current_cwd_string(),
                        wsl_distro: sess.wsl_distro(),
                        claude_state: st.as_str().to_string(),
                        claude_active,
                        task_meta: sess.task_meta(),
                    });
                }
            }
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    /// Inspects any live `claude` child process under `session_id`'s shell on Linux/WSL
    /// or the submitted CLI invocation on Windows/macOS/Linux to extract
    /// `--resume <arg>` / `-r <arg>` / `--session-id <arg>` or `--continue` / `-c`.
    pub fn detect_claude_cli_hint(&self, session_id: &str) -> Option<(Option<String>, bool)> {
        let sess = self
            .sessions
            .lock()
            .ok()
            .and_then(|m| m.get(session_id).cloned())?;
        #[cfg(target_os = "linux")]
        if let Some(root_pid) = sess.shell_pid {
            let mut pid_cache = HashMap::with_capacity(128);
            let children_map = build_proc_children_map(&mut pid_cache);
            let mut queue = VecDeque::new();
            queue.push_back(root_pid);
            let mut claude_pids = Vec::new();
            while let Some(cur) = queue.pop_front() {
                if let Some(kids) = children_map.get(&cur) {
                    for (kpid, is_claude, _, _) in kids {
                        if *is_claude {
                            claude_pids.push(*kpid);
                        }
                        queue.push_back(*kpid);
                    }
                }
            }
            for cpid in claude_pids.into_iter().rev() {
                let Ok(raw) = std::fs::read(format!("/proc/{}/cmdline", cpid)) else {
                    continue;
                };
                let args: Vec<String> = raw
                    .split(|&b| b == 0)
                    .filter(|s| !s.is_empty())
                    .map(|s| String::from_utf8_lossy(s).to_string())
                    .collect();
                if let Some(hint) = parse_claude_argv_hint(&args) {
                    return Some(hint);
                }
            }
        }
        if let Ok(guard) = sess.last_claude_cli_hint.lock() {
            if let Some((ref q, is_cont)) = *guard {
                if q.is_some() || is_cont {
                    return Some((q.clone(), is_cont));
                }
            }
        }
        None
    }

    pub fn kill_session(&self, session_id: &str) -> bool {
        let removed = self
            .sessions
            .lock()
            .ok()
            .and_then(|mut map| map.remove(session_id));
        if let Some(sess) = removed {
            sess.exited.store(true, Ordering::SeqCst);
            let _ = std::thread::spawn(move || {
                if let Ok(mut ch) = sess.child.lock() {
                    let _ = ch.kill();
                    let _ = ch.wait();
                }
            });
            return true;
        }
        false
    }

    pub fn kill_all(&self) {
        let mut all: Vec<Arc<PtySession>> = self
            .sessions
            .lock()
            .map(|mut map| map.drain().map(|(_, v)| v).collect())
            .unwrap_or_default();
        if let Ok(mut pool) = self.standby_pool.lock() {
            for entry in pool.drain(..) {
                all.push(entry.session);
            }
        }
        for sess in all {
            sess.exited.store(true, Ordering::SeqCst);
            if let Ok(mut ch) = sess.child.lock() {
                let _ = ch.kill();
                let _ = ch.wait();
            }
        }
    }

    fn purge_stale_standby(&self, force_all: bool) {
        let now_wall = SystemTime::now();
        let mut evicted: Vec<Arc<PtySession>> = Vec::new();
        if let Ok(mut pool) = self.standby_pool.lock() {
            if force_all {
                for entry in pool.drain(..) {
                    evicted.push(entry.session);
                }
            } else {
                let mut i = 0;
                while i < pool.len() {
                    if pool[i].is_healthy(now_wall) {
                        if !pool[i].session.is_shell_ready() {
                            pool[i].session.evaluate_shell_ready(None);
                        }
                        i += 1;
                    } else {
                        evicted.push(pool.remove(i).session);
                    }
                }
            }
        }
        if !evicted.is_empty() {
            let _ = std::thread::spawn(move || {
                for old in evicted {
                    old.exited.store(true, Ordering::SeqCst);
                    if let Ok(mut ch) = old.child.lock() {
                        let _ = ch.kill();
                        let _ = ch.wait();
                    }
                }
            });
        }
    }

    fn ensure_monitor_thread(self: &Arc<Self>, instabox_mgr: &Arc<InstaboxManager>) {
        if self.monitor_started.swap(true, Ordering::SeqCst) {
            return;
        }
        let mgr_weak = Arc::downgrade(self);
        let ibx_mgr_mon = Arc::clone(instabox_mgr);
        let _ = std::thread::Builder::new()
            .name("mdv-pty-mon".into())
            .spawn(move || {
                let mut tick: u32 = 0;
                let mut last_wall = SystemTime::now();
                let mut any_booting = true;
                #[cfg(target_os = "linux")]
                let mut pid_cache: HashMap<u32, (String, bool, Option<String>, bool)> =
                    HashMap::with_capacity(256);
                loop {
                    let sleep_ms = if any_booting { 100 } else { 450 };
                    std::thread::sleep(Duration::from_millis(sleep_ms));
                    let Some(mgr) = mgr_weak.upgrade() else {
                        break;
                    };

                    let now_wall = SystemTime::now();
                    let woke_from_suspend = now_wall
                        .duration_since(last_wall)
                        .map(|d| d > Duration::from_secs(8))
                        .unwrap_or(true);
                    last_wall = now_wall;

                    if woke_from_suspend {
                        // PC resumed from sleep/hibernation: discard all pre-sleep standby shells
                        mgr.purge_stale_standby(true);
                    } else if tick % 10 == 0 {
                        mgr.purge_stale_standby(false);
                    }

                    // Promote any warm standby shells whose quiet window elapsed so `get_or_create`
                    // sees `is_shell_ready() == true` immediately instead of deferring Tier-2 retarget!
                    let mut standby_booting = false;
                    let standby_sessions: Vec<Arc<PtySession>> = mgr
                        .standby_pool
                        .lock()
                        .map(|p| {
                            p.iter()
                                .filter(|e| {
                                    !e.session.exited.load(Ordering::Relaxed)
                                        && !e.session.is_shell_ready()
                                })
                                .map(|e| Arc::clone(&e.session))
                                .collect()
                        })
                        .unwrap_or_default();
                    for ss in standby_sessions {
                        if !ss.evaluate_shell_ready(None) {
                            standby_booting = true;
                        }
                    }

                    // Keep primary workspace standby shell warm even after OS suspend/resume or >30m idle!
                    if woke_from_suspend || tick % 10 == 0 {
                        if let Some((prim_cwd, prim_wsl)) = mgr.primary_target_snapshot() {
                            let pool_empty = mgr
                                .standby_pool
                                .lock()
                                .map(|p| p.is_empty())
                                .unwrap_or(false);
                            if pool_empty {
                                mgr.schedule_prewarm(
                                    prim_cwd,
                                    prim_wsl,
                                    90,
                                    26,
                                    Arc::clone(&ibx_mgr_mon),
                                    Duration::from_millis(40),
                                );
                            }
                        }
                    }

                    let active_sessions: Vec<Arc<PtySession>> = mgr
                        .sessions
                        .lock()
                        .map(|m| m.values().cloned().collect())
                        .unwrap_or_default();
                    if active_sessions.is_empty() {
                        any_booting = standby_booting;
                        tick = tick.wrapping_add(1);
                        continue;
                    }

                    if woke_from_suspend || tick % 10 == 0 {
                        let mut dead_ids: Vec<(String, Arc<PtySession>)> = Vec::new();
                        for sess in &active_sessions {
                            if !sess.check_child_alive() {
                                dead_ids.push((sess.session_id(), Arc::clone(sess)));
                            } else if woke_from_suspend {
                                // Nudge SIGWINCH after OS wake so Claude / TUI apps repaint cleanly
                                sess.nudge_sigwinch();
                            }
                        }
                        if !dead_ids.is_empty() {
                            if let Ok(mut map) = mgr.sessions.lock() {
                                for (did, dsess) in dead_ids {
                                    if map.get(&did).map(|s| Arc::ptr_eq(s, &dsess)).unwrap_or(false) {
                                        map.remove(&did);
                                    }
                                }
                            }
                        }
                    }

                    let mut active_booting = false;
                    #[cfg(target_os = "linux")]
                    {
                        let proc_map = if tick % 3 == 0 {
                            Some(build_proc_children_map(&mut pid_cache))
                        } else {
                            None
                        };
                        for sess in &active_sessions {
                            if !sess.exited.load(Ordering::Relaxed) {
                                sess.refresh_with_proc_map(proc_map.as_ref(), &ibx_mgr_mon);
                                sess.refresh_cwd_from_proc();
                                if !sess.is_shell_ready() {
                                    active_booting = true;
                                }
                            }
                        }
                        tick = tick.wrapping_add(1);
                    }
                    #[cfg(not(target_os = "linux"))]
                    {
                        tick = tick.wrapping_add(1);
                        let _ = (&ibx_mgr_mon, tick);
                        for sess in &active_sessions {
                            if !sess.exited.load(Ordering::Relaxed) {
                                sess.refresh_non_linux();
                                if !sess.is_shell_ready() {
                                    active_booting = true;
                                }
                            }
                        }
                    }
                    any_booting = standby_booting || active_booting;
                }
            });
    }

    fn spawn_raw_session(
        self: &Arc<Self>,
        initial_id: &str,
        is_standby: bool,
        cwd: PathBuf,
        cols: u16,
        rows: u16,
        task_env: TaskPtyEnv,
        instabox_mgr: &Arc<InstaboxManager>,
    ) -> Option<Arc<PtySession>> {
        let pty_system = native_pty_system();
        let size = PtySize {
            rows: rows.max(4),
            cols: cols.max(10),
            pixel_width: 0,
            pixel_height: 0,
        };

        let dedicated_box = task_env
            .instabox
            .as_deref()
            .map(str::trim)
            .filter(|b| is_valid_box_name(b))
            .map(str::to_string);

        let pair = match pty_system.openpty(size) {
            Ok(p) => p,
            Err(e) => {
                crate::error_log::log_error(
                    "PTY_OPENPTY_FAILED",
                    "pty",
                    &format!("openpty failed for session {}: {}", initial_id, e),
                    Some(serde_json::json!({
                        "sessionId": initial_id,
                        "isStandby": is_standby,
                        "cols": size.cols,
                        "rows": size.rows,
                        "cwd": cwd.to_string_lossy(),
                    })),
                );
                return None;
            }
        };
        let (cmd, mut active_wsl_distro) = if let Some(ref bname) = dedicated_box {
            match instabox_mgr.build_pty_ssh_command(bname) {
                Some(ibx_cmd) => (ibx_cmd, None),
                None => build_shell_command(&cwd, &task_env),
            }
        } else {
            build_shell_command(&cwd, &task_env)
        };

        let mut used_fallback_cwd = false;
        let mut effective_cwd = cwd.clone();
        let mut effective_dedicated_box = dedicated_box.clone();
        let mut child = match pair.slave.spawn_command(cmd) {
            Ok(c) => c,
            Err(e1) => {
                crate::error_log::log_warn(
                    "PTY_SPAWN_PRIMARY_RETRY",
                    "pty",
                    &format!("Primary PTY spawn failed for {}, retrying fallback shell: {}", initial_id, e1),
                    Some(serde_json::json!({
                        "sessionId": initial_id,
                        "isStandby": is_standby,
                        "cwd": cwd.to_string_lossy(),
                        "wslDistro": active_wsl_distro,
                        "instabox": dedicated_box,
                    })),
                );
                // Never fail onto a black screen if CWD, SSH binary, or custom WSL distro failed:
                // retry cleanly with guaranteed-valid fallback Home directory & default shell!
                let fb_cwd = safe_fallback_cwd();
                let fb_env = TaskPtyEnv {
                    wsl_distro: None,
                    instabox: None,
                    remote_cwd: None,
                    ..task_env.clone()
                };
                let (fb_cmd, fb_distro) = build_shell_command(&fb_cwd, &fb_env);
                let c = match pair.slave.spawn_command(fb_cmd) {
                    Ok(child_ok) => child_ok,
                    Err(e2) => {
                        crate::error_log::log_error(
                            "PTY_SPAWN_FAILED",
                            "pty",
                            &format!("Fallback PTY spawn also failed for {}: {}", initial_id, e2),
                            Some(serde_json::json!({
                                "sessionId": initial_id,
                                "fallbackCwd": fb_cwd.to_string_lossy(),
                                "primaryError": e1.to_string(),
                            })),
                        );
                        return None;
                    }
                };
                active_wsl_distro = fb_distro;
                effective_cwd = fb_cwd;
                effective_dedicated_box = None;
                used_fallback_cwd = true;
                c
            }
        };
        let shell_pid = child.process_id();
        // Drop slave handle in parent so EOF triggers cleanly when shell exits
        drop(pair.slave);

        let mut reader = match pair.master.try_clone_reader() {
            Ok(r) => r,
            Err(_) => {
                let _ = child.kill();
                return None;
            }
        };
        let mut writer = match pair.master.take_writer() {
            Ok(w) => w,
            Err(_) => {
                let _ = child.kill();
                return None;
            }
        };

        let (input_tx, input_rx) = std::sync::mpsc::sync_channel::<Vec<u8>>(1024);
        let _ = std::thread::Builder::new()
            .name(format!("mdv-pty-in-{}", initial_id))
            .spawn(move || {
                while let Ok(bytes) = input_rx.recv() {
                    if writer.write_all(&bytes).is_err() {
                        break;
                    }
                    let _ = writer.flush();
                }
            });

        let remote_home = effective_dedicated_box
            .as_deref()
            .map(|b| instabox_mgr.known_home_for_box(b))
            .unwrap_or_else(|| "/data/home".to_string());

        let (initial_cwd_str, pending_cd) = if let Some(ref bname) = effective_dedicated_box {
            let r_cwd = task_env
                .remote_cwd
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty());
            match r_cwd {
                Some(rc) if rc != "~" && rc != remote_home => (
                    format_instabox_uri(bname, rc),
                    Some(rc.to_string()),
                ),
                Some(rc) => (format_instabox_uri(bname, rc), None),
                None => (format_instabox_uri(bname, &remote_home), None),
            }
        } else {
            (effective_cwd.to_string_lossy().to_string(), None)
        };

        let is_ded_ibx = effective_dedicated_box.is_some();
        let _ = used_fallback_cwd;
        let initial_task_meta = if is_standby {
            None
        } else {
            task_env.to_live_task_meta()
        };
        let (output_tx, _) = broadcast::channel::<PtyEvent>(512);
        let session = Arc::new(PtySession {
            id: RwLock::new(initial_id.to_string()),
            is_standby: AtomicBool::new(is_standby),
            was_standby: AtomicBool::new(is_standby),
            shell_ready: AtomicBool::new(false),
            retarget_suppress_output: AtomicBool::new(false),
            retarget_started_ms: AtomicU64::new(0),
            retarget_scan_buf: Mutex::new(Vec::new()),
            pending_retarget_cmd: Mutex::new(None),
            mgr_weak: Arc::downgrade(self),
            ibx_weak: Arc::downgrade(instabox_mgr),
            shell_pid,
            wsl_distro: active_wsl_distro.clone(),
            input_tx,
            master: Mutex::new(pair.master),
            child: Mutex::new(child),
            history: Mutex::new(VecDeque::with_capacity(16384)),
            claude_tracker: Mutex::new(ClaudeTracker::new(
                effective_dedicated_box,
                remote_home,
                active_wsl_distro,
            )),
            last_claude_cli_hint: Mutex::new(None),
            input_line_buf: Mutex::new(Vec::with_capacity(128)),
            pending_remote_cd: Mutex::new(pending_cd),
            in_instabox_fast: AtomicBool::new(is_ded_ibx),
            claude_alive_fast: AtomicBool::new(false),
            busy_fast: AtomicBool::new(false),
            in_alt_screen_fast: AtomicBool::new(false),
            osc_in_progress: AtomicBool::new(false),
            last_input_ms: AtomicU64::new(0),
            current_cwd: Mutex::new(initial_cwd_str),
            task_meta: Mutex::new(initial_task_meta),
            last_dims: Mutex::new((size.cols, size.rows)),
            output_tx,
            exited: AtomicBool::new(false),
        });

        let sess_reader = Arc::clone(&session);
        let mgr_weak = Arc::downgrade(self);
        let _ = std::thread::Builder::new()
            .name(format!("mdv-pty-{}", initial_id))
            .spawn(move || {
                let spawned_at = Instant::now();
                let mut buf = [0u8; 32768];
                loop {
                    match reader.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            let raw_slice = &buf[..n];

                            // Case A: Standby shell claimed before initial `.zshrc` prompt finished.
                            // Feed output only into `on_output_chunk` until initial prompt triggers `activate_retarget_now`!
                            if sess_reader.has_pending_retarget() {
                                sess_reader.on_output_chunk(raw_slice);
                                sess_reader.evaluate_shell_ready(None);
                                continue;
                            }

                            // Case B: Invisible retarget in progress (`cd ...; printf '...__mdv_rt__'`).
                            // Suppress echoed `cd` and pre-retarget prompt until `__mdv_rt__` marker arrives!
                            let post_marker_tail: Option<Vec<u8>> =
                                if sess_reader.retarget_suppress_output.load(Ordering::Acquire) {
                                    let elapsed_ms = monotonic_millis().saturating_sub(
                                        sess_reader.retarget_started_ms.load(Ordering::Acquire),
                                    );
                                    if elapsed_ms > 2500 {
                                        sess_reader
                                            .retarget_suppress_output
                                            .store(false, Ordering::Release);
                                        if let Ok(mut sb) = sess_reader.retarget_scan_buf.lock() {
                                            sb.clear();
                                        }
                                        Some(raw_slice.to_vec())
                                    } else if let Ok(mut sb) = sess_reader.retarget_scan_buf.lock()
                                    {
                                        if sb.len() + raw_slice.len() > 32_768 {
                                            let keep_from = sb.len().saturating_sub(256);
                                            sb.drain(..keep_from);
                                        }
                                        sb.extend_from_slice(raw_slice);
                                        if let Some(end_idx) =
                                            PtySession::find_retarget_marker_end(&sb)
                                        {
                                            let rem = sb[end_idx..].to_vec();
                                            sb.clear();
                                            sess_reader
                                                .retarget_suppress_output
                                                .store(false, Ordering::Release);
                                            Some(rem)
                                        } else {
                                            None
                                        }
                                    } else {
                                        Some(raw_slice.to_vec())
                                    }
                                } else {
                                    None
                                };

                            let slice: &[u8] = match post_marker_tail {
                                Some(ref rem) if rem.is_empty() => continue,
                                Some(ref rem) => rem.as_slice(),
                                None if sess_reader
                                    .retarget_suppress_output
                                    .load(Ordering::Acquire) =>
                                {
                                    continue;
                                }
                                None => raw_slice,
                            };

                            let was_alt = sess_reader.in_alt_screen_fast.load(Ordering::Relaxed);
                            sess_reader.on_output_chunk(slice);
                            // If `on_output_chunk` just initiated `pending_remote_cd` or `pending_retarget_cmd`
                            // retargeting (`retarget_suppress_output == true`), don't emit the pre-cd prompt!
                            if sess_reader.retarget_suppress_output.load(Ordering::Acquire) {
                                continue;
                            }
                            let now_alt = sess_reader.in_alt_screen_fast.load(Ordering::Relaxed);
                            // Preserve shell scrollback & skip history mutex/VecDeque churn while scrolling in Vim/TUIs!
                            if !was_alt || !now_alt {
                                if let Ok(mut hist) = sess_reader.history.lock() {
                                    let needed_drop =
                                        (hist.len() + slice.len()).saturating_sub(MAX_HISTORY_BYTES);
                                    if needed_drop > 0 {
                                        let drop_n = needed_drop.min(hist.len());
                                        hist.drain(..drop_n);
                                    }
                                    hist.extend(slice.iter().copied());
                                }
                            }
                            let _ = sess_reader.output_tx.send(PtyEvent::Output(slice.to_vec()));
                            if !sess_reader.is_shell_ready() {
                                sess_reader.evaluate_shell_ready(None);
                            }
                        }
                        Err(_) => break,
                    }
                }
                sess_reader.exited.store(true, Ordering::SeqCst);
                if let Some(mgr) = mgr_weak.upgrade() {
                    let cur_id = sess_reader.session_id();
                    if let Ok(mut map) = mgr.sessions.lock() {
                        if map
                            .get(&cur_id)
                            .map(|s| Arc::ptr_eq(s, &sess_reader))
                            .unwrap_or(false)
                        {
                            map.remove(&cur_id);
                        }
                    }
                    if let Ok(mut pool) = mgr.standby_pool.lock() {
                        pool.retain(|e| !Arc::ptr_eq(&e.session, &sess_reader));
                    }
                }
                if let Ok(mut ch) = sess_reader.child.lock() {
                    if let Ok(status) = ch.wait() {
                        let age_ms = spawned_at.elapsed().as_millis() as u64;
                        if !status.success() && (!sess_reader.is_shell_ready() || age_ms < 2500) {
                            let status_desc = status.to_string();
                            crate::error_log::log_warn(
                                "PTY_DIED_ON_LAUNCH",
                                "pty",
                                &format!(
                                    "PTY session {} exited prematurely after {}ms ({})",
                                    sess_reader.session_id(),
                                    age_ms,
                                    status_desc
                                ),
                                Some(serde_json::json!({
                                    "sessionId": sess_reader.session_id(),
                                    "exitCode": status.exit_code(),
                                    "exitStatus": status_desc,
                                    "ageMs": age_ms,
                                    "shellReady": sess_reader.is_shell_ready(),
                                    "cwd": sess_reader.current_cwd_string(),
                                    "wslDistro": sess_reader.wsl_distro(),
                                })),
                            );
                        }
                    }
                }
                let _ = sess_reader.output_tx.send(PtyEvent::Exited);
            });

        Some(session)
    }

    /// Pre-spawns a background standby shell (`conhost.exe` + `wsl.exe -d <distro>` + `.zshrc`/`.bashrc`)
    /// so the user's next terminal split connects in < 5ms with the prompt already rendered!
    pub fn schedule_prewarm(
        self: &Arc<Self>,
        cwd: PathBuf,
        wsl_distro: Option<String>,
        cols: u16,
        rows: u16,
        instabox_mgr: Arc<InstaboxManager>,
        delay: Duration,
    ) {
        let cwd_str = cwd.to_string_lossy();
        if cwd_str.is_empty() || parse_instabox_spec(&cwd_str).is_some() {
            return;
        }
        #[cfg(unix)]
        let cwd = if cwd.is_dir() || wsl_distro.as_deref().map(str::trim).filter(|s| !s.is_empty()).is_some() {
            cwd
        } else {
            safe_fallback_cwd()
        };
        let cwd_str = cwd.to_string_lossy().into_owned();
        let cwd_key = normalize_standby_cwd_key(&cwd_str);
        let distro_key = predict_standby_distro_key(&cwd, wsl_distro.as_deref());
        // Keep 1 warm standby shell per target (avoiding 2 simultaneous startup shells fighting
        // over `~/.keychain/*-lock` or `.zcompdump` locks on cold app launch!).
        let desired_depth = 1usize;

        if let Ok(mut pool) = self.standby_pool.lock() {
            pool.retain(|e| !e.session.exited.load(Ordering::Relaxed));
            let matching_count = pool
                .iter()
                .filter(|e| {
                    e.distro_key == distro_key
                        && (standby_cwd_keys_match(&e.spawn_cwd_key, &cwd_key)
                            || standby_cwd_keys_match(
                                &normalize_standby_cwd_key(&e.session.current_cwd_string()),
                                &cwd_key,
                            ))
                })
                .count();
            if matching_count >= desired_depth {
                return;
            }
        }

        let inflight_key = (cwd_key.clone(), distro_key.clone());
        if let Ok(mut inf) = self.prewarm_inflight.lock() {
            if !inf.insert(inflight_key.clone()) {
                return;
            }
        }

        let mgr = Arc::clone(self);
        let _ = std::thread::Builder::new()
            .name("mdv-pty-prewarm".into())
            .spawn(move || {
                if !delay.is_zero() {
                    std::thread::sleep(delay);
                }
                // Re-check after delay in case another prewarm or split already satisfied it
                let existing_count = mgr
                    .standby_pool
                    .lock()
                    .map(|pool| {
                        pool.iter()
                            .filter(|e| {
                                !e.session.exited.load(Ordering::Relaxed)
                                    && e.distro_key == distro_key
                                    && (standby_cwd_keys_match(&e.spawn_cwd_key, &cwd_key)
                                        || standby_cwd_keys_match(
                                            &normalize_standby_cwd_key(
                                                &e.session.current_cwd_string(),
                                            ),
                                            &cwd_key,
                                        ))
                            })
                            .count()
                    })
                    .unwrap_or(desired_depth);

                if existing_count < desired_depth {
                    let seq = mgr.standby_seq.fetch_add(1, Ordering::Relaxed) + 1;
                    let temp_id = format!("__standby_{}", seq);
                    let env = TaskPtyEnv {
                        wsl_distro: wsl_distro.clone(),
                        ..Default::default()
                    };
                    let warm_cols = cols.clamp(60, 110);
                    let warm_rows = rows.clamp(20, 40);
                    if let Some(sess) = mgr.spawn_raw_session(
                        &temp_id,
                        true,
                        cwd.clone(),
                        warm_cols,
                        warm_rows,
                        env,
                        &instabox_mgr,
                    ) {
                        let actual_distro = sess
                            .wsl_distro()
                            .unwrap_or_default()
                            .to_ascii_lowercase();
                        let entry_distro_key = if actual_distro.is_empty() {
                            distro_key.clone()
                        } else {
                            actual_distro
                        };
                        let now_wall = SystemTime::now();
                        let mut evicted: Vec<Arc<PtySession>> = Vec::new();
                        if let Ok(mut pool) = mgr.standby_pool.lock() {
                            let mut i = 0;
                            while i < pool.len() {
                                if pool[i].is_healthy(now_wall) {
                                    i += 1;
                                } else {
                                    evicted.push(pool.remove(i).session);
                                }
                            }
                            while pool.len() >= STANDBY_POOL_MAX {
                                // Evict oldest non-primary entry first so `cd` navigation never evicts workspace_dir!
                                let victim_idx = pool
                                    .iter()
                                    .position(|e| {
                                        !mgr.is_primary_pool_entry(&e.spawn_cwd_key, &e.distro_key)
                                    })
                                    .unwrap_or(0);
                                let oldest = pool.remove(victim_idx);
                                evicted.push(oldest.session);
                            }
                            pool.push(StandbyEntry {
                                session: sess,
                                spawn_cwd: cwd.clone(),
                                spawn_wsl: wsl_distro.clone(),
                                spawn_cwd_key: cwd_key.clone(),
                                distro_key: entry_distro_key,
                                created_at: Instant::now(),
                                created_wall: now_wall,
                            });
                        }
                        mgr.ensure_monitor_thread(&instabox_mgr);
                        for old in evicted {
                            old.exited.store(true, Ordering::SeqCst);
                            if let Ok(mut ch) = old.child.lock() {
                                let _ = ch.kill();
                                let _ = ch.wait();
                            }
                        }
                    }
                }

                if let Ok(mut inf) = mgr.prewarm_inflight.lock() {
                    inf.remove(&inflight_key);
                }
                // If primary workspace pool has 1 slot filled, top up the 2nd standby slot right after!
                if desired_depth > 1 && existing_count == 0 {
                    mgr.schedule_prewarm(
                        cwd,
                        wsl_distro,
                        cols,
                        rows,
                        instabox_mgr,
                        Duration::from_millis(80),
                    );
                }
            });
    }

    fn get_or_create(
        self: &Arc<Self>,
        session_id: &str,
        cwd: PathBuf,
        cols: u16,
        rows: u16,
        task_env: TaskPtyEnv,
        instabox_mgr: &Arc<InstaboxManager>,
    ) -> Option<(Arc<PtySession>, bool, bool)> {
        let dedicated_box = task_env
            .instabox
            .as_deref()
            .map(str::trim)
            .filter(|b| is_valid_box_name(b))
            .map(str::to_string);
        let eligible_for_standby = dedicated_box.is_none();

        let existing_live = if let Ok(mut map) = self.sessions.lock() {
            if let Some(existing) = map.get(session_id) {
                let cand = Arc::clone(existing);
                if cand.check_child_alive() {
                    Some(cand)
                } else {
                    map.remove(session_id);
                    None
                }
            } else {
                None
            }
        } else {
            None
        };
        if let Some(cloned) = existing_live {
            cloned.merge_task_env(&task_env);
            if eligible_for_standby {
                self.schedule_prewarm(
                    cwd,
                    task_env.wsl_distro,
                    cols,
                    rows,
                    Arc::clone(instabox_mgr),
                    Duration::from_millis(80),
                );
            }
            return Some((cloned, true, true));
        }

        if eligible_for_standby {
            #[cfg(unix)]
            let effective_req_cwd = if cwd.is_dir()
                || task_env
                    .wsl_distro
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .is_some()
            {
                cwd.clone()
            } else {
                safe_fallback_cwd()
            };
            #[cfg(not(unix))]
            let effective_req_cwd = cwd.clone();

            let req_cwd_key = normalize_standby_cwd_key(&effective_req_cwd.to_string_lossy());
            let req_distro_key =
                predict_standby_distro_key(&effective_req_cwd, task_env.wsl_distro.as_deref());
            let now_wall = SystemTime::now();
            let mut claimed: Option<(StandbyEntry, bool)> = None;
            let mut evicted: Vec<Arc<PtySession>> = Vec::new();
            if let Ok(mut pool) = self.standby_pool.lock() {
                let mut i = 0;
                while i < pool.len() {
                    if pool[i].is_healthy(now_wall) {
                        if !pool[i].session.is_shell_ready() {
                            pool[i].session.evaluate_shell_ready(None);
                        }
                        i += 1;
                    } else {
                        evicted.push(pool.remove(i).session);
                    }
                }
                // Tier 1: Exact CWD + Distro match (zero stdin injection: `needs_retarget = false`!)
                let tier1_pos = pool
                    .iter()
                    .position(|e| {
                        e.session.is_shell_ready()
                            && e.distro_key == req_distro_key
                            && (standby_cwd_keys_match(&e.spawn_cwd_key, &req_cwd_key)
                                || standby_cwd_keys_match(
                                    &normalize_standby_cwd_key(&e.session.current_cwd_string()),
                                    &req_cwd_key,
                                ))
                    })
                    .or_else(|| {
                        pool.iter().position(|e| {
                            e.distro_key == req_distro_key
                                && (standby_cwd_keys_match(&e.spawn_cwd_key, &req_cwd_key)
                                    || standby_cwd_keys_match(
                                        &normalize_standby_cwd_key(&e.session.current_cwd_string()),
                                        &req_cwd_key,
                                    ))
                        })
                    });

                if let Some(pos) = tier1_pos {
                    claimed = Some((pool.remove(pos), false));
                } else {
                    // Tier 2: Any warm shell in the exact same distro_key -> retarget CWD invisibly!
                    // STRICT INVARIANT: ONLY claim a standby shell that is ALREADY `is_shell_ready() == true`!
                    // Never inject `export ...; cd ...; printf ...__mdv_rt__` into a shell whose `.bashrc`/`.zshrc`
                    // is still booting (e.g. waiting on `keychain` lock or prompting `Enter passphrase` for SSH)!
                    let tier2_pos = pool
                        .iter()
                        .position(|e| {
                            e.distro_key == req_distro_key
                                && e.session.is_shell_ready()
                                && !self.is_primary_pool_entry(&e.spawn_cwd_key, &e.distro_key)
                        })
                        .or_else(|| {
                            pool.iter().position(|e| {
                                e.distro_key == req_distro_key && e.session.is_shell_ready()
                            })
                        });
                    if let Some(pos) = tier2_pos {
                        claimed = Some((pool.remove(pos), true));
                    }
                }
            }
            if !evicted.is_empty() {
                let _ = std::thread::spawn(move || {
                    for old in evicted {
                        old.exited.store(true, Ordering::SeqCst);
                        if let Ok(mut ch) = old.child.lock() {
                            let _ = ch.kill();
                            let _ = ch.wait();
                        }
                    }
                });
            }

            if let Some((entry, needs_retarget)) = claimed {
                let sess = entry.session;
                if let Ok(mut id_guard) = sess.id.write() {
                    *id_guard = session_id.to_string();
                }
                sess.is_standby.store(false, Ordering::SeqCst);
                sess.was_standby.store(true, Ordering::Release);
                sess.merge_task_env(&task_env);
                if needs_retarget {
                    let (retarget_cmd, display_cwd) = build_retarget_shell_command(
                        &effective_req_cwd,
                        sess.wsl_distro().as_deref(),
                        &task_env,
                    );
                    sess.begin_retarget(retarget_cmd, display_cwd);
                }
                if let Ok(mut map) = self.sessions.lock() {
                    map.insert(session_id.to_string(), Arc::clone(&sess));
                }
                self.ensure_monitor_thread(instabox_mgr);
                if needs_retarget {
                    // Immediately replenish the consumed standby origin (e.g. primary workspace_dir)
                    // AND prewarm the newly opened directory!
                    self.schedule_prewarm(
                        entry.spawn_cwd,
                        entry.spawn_wsl,
                        cols,
                        rows,
                        Arc::clone(instabox_mgr),
                        Duration::ZERO,
                    );
                    self.schedule_prewarm(
                        effective_req_cwd,
                        task_env.wsl_distro,
                        cols,
                        rows,
                        Arc::clone(instabox_mgr),
                        Duration::from_millis(40),
                    );
                    return Some((sess, false, false));
                } else {
                    self.schedule_prewarm(
                        effective_req_cwd,
                        task_env.wsl_distro,
                        cols,
                        rows,
                        Arc::clone(instabox_mgr),
                        Duration::ZERO,
                    );
                    return Some((sess, false, true));
                }
            }
        }

        let session = self.spawn_raw_session(
            session_id,
            false,
            cwd.clone(),
            cols,
            rows,
            task_env.clone(),
            instabox_mgr,
        )?;

        if let Ok(mut map) = self.sessions.lock() {
            map.insert(session_id.to_string(), Arc::clone(&session));
        }
        self.ensure_monitor_thread(instabox_mgr);

        if eligible_for_standby {
            self.schedule_prewarm(
                cwd,
                task_env.wsl_distro,
                cols,
                rows,
                Arc::clone(instabox_mgr),
                Duration::from_millis(350),
            );
        }

        Some((session, false, false))
    }
}

fn format_posix_retarget_command(target_dir: &str, task_env: &TaskPtyEnv) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(6);
    for (k, v_opt) in [
        ("CLICKUP_TASK_ID", task_env.id.as_deref()),
        ("CLICKUP_TASK_CODE", task_env.code.as_deref()),
        ("CLICKUP_TASK_NAME", task_env.name.as_deref()),
        ("CLICKUP_TASK_URL", task_env.url.as_deref()),
    ] {
        if let Some(v) = v_opt.map(str::trim).filter(|s| !s.is_empty()) {
            parts.push(format!(
                "export {}={}",
                k,
                crate::instabox::shell_single_quote(v)
            ));
        }
    }
    let cd_cmd = if target_dir == "~" {
        "cd ~ 2>/dev/null".to_string()
    } else if let Some(rel) = target_dir.strip_prefix("~/") {
        format!(
            "cd ~/{} 2>/dev/null",
            crate::instabox::shell_single_quote(rel)
        )
    } else {
        format!(
            "cd -- {} 2>/dev/null",
            crate::instabox::shell_single_quote(target_dir)
        )
    };
    parts.push(cd_cmd);
    parts.push("printf '\\033[2J\\033[3J\\033[H\\033]0;__mdv_rt__\\007'".to_string());
    // Leading space prevents recording in Bash (HISTCONTROL=ignoreboth/ignorespace),
    // Zsh (HIST_IGNORE_SPACE), and Fish history!
    format!(" {}\r", parts.join("; "))
}

fn format_powershell_retarget_command(target_dir: &str, task_env: &TaskPtyEnv) -> String {
    let ps_quote = |s: &str| format!("'{}'", s.replace('\'', "''"));
    let mut parts: Vec<String> = Vec::with_capacity(6);
    for (k, v_opt) in [
        ("CLICKUP_TASK_ID", task_env.id.as_deref()),
        ("CLICKUP_TASK_CODE", task_env.code.as_deref()),
        ("CLICKUP_TASK_NAME", task_env.name.as_deref()),
        ("CLICKUP_TASK_URL", task_env.url.as_deref()),
    ] {
        if let Some(v) = v_opt.map(str::trim).filter(|s| !s.is_empty()) {
            parts.push(format!("$env:{}={}", k, ps_quote(v)));
        }
    }
    parts.push(format!(
        "Set-Location -LiteralPath {} -ErrorAction SilentlyContinue",
        ps_quote(target_dir)
    ));
    parts.push(
        "[Console]::Write(\"$([char]27)[2J$([char]27)[3J$([char]27)[H$([char]27)]0;__mdv_rt__$([char]7)\")"
            .to_string(),
    );
    format!(" {}\r", parts.join("; "))
}

fn build_retarget_shell_command(
    cwd: &Path,
    active_wsl_distro: Option<&str>,
    task_env: &TaskPtyEnv,
) -> (String, String) {
    #[cfg(unix)]
    {
        let _ = format_powershell_retarget_command;
        let host_distro = current_host_wsl_distro();
        let is_cross_wsl = active_wsl_distro
            .map(|req| {
                host_distro
                    .as_deref()
                    .map(|hd| !hd.eq_ignore_ascii_case(req))
                    .unwrap_or(true)
            })
            .unwrap_or(false);
        let cwd_str = cwd.to_string_lossy().into_owned();
        let target_dir = if is_cross_wsl {
            if cwd_str.starts_with("/mnt/") && cwd.is_dir() {
                cwd_str.clone()
            } else {
                "~".to_string()
            }
        } else if cwd.is_dir() {
            cwd_str.clone()
        } else {
            safe_fallback_cwd().to_string_lossy().into_owned()
        };
        let display_cwd = if target_dir == "~" {
            cwd_str
        } else {
            target_dir.clone()
        };
        (format_posix_retarget_command(&target_dir, task_env), display_cwd)
    }

    #[cfg(windows)]
    {
        if let Some(distro_name) = active_wsl_distro.filter(|s| !s.trim().is_empty()) {
            let cwd_str = cwd.to_string_lossy().into_owned();
            let target_linux_dir = if let Some((unc_distro, linux_path)) = parse_wsl_unc_path(cwd) {
                if distro_name.eq_ignore_ascii_case(&unc_distro) || linux_path.starts_with("/mnt/")
                {
                    linux_path
                } else {
                    "~".to_string()
                }
            } else {
                let cleaned = cwd_str.strip_prefix(r"\\?\").unwrap_or(&cwd_str).trim();
                let bytes = cleaned.as_bytes();
                if cleaned == "~" || cleaned.starts_with("~/") || cleaned.starts_with('/') {
                    cleaned.to_string()
                } else if bytes.len() >= 2
                    && bytes[1] == b':'
                    && bytes[0].is_ascii_alphabetic()
                {
                    let win_dir = if cleaned.len() > 3 {
                        cleaned.trim_end_matches('\\')
                    } else {
                        cleaned
                    };
                    if Path::new(win_dir).is_dir() {
                        let drive = (bytes[0] as char).to_ascii_lowercase();
                        let rest = win_dir[2..].replace('\\', "/");
                        let tail = rest.trim_matches('/');
                        if tail.is_empty() {
                            format!("/mnt/{}", drive)
                        } else {
                            format!("/mnt/{}/{}", drive, tail)
                        }
                    } else {
                        "~".to_string()
                    }
                } else {
                    "~".to_string()
                }
            };
            return (
                format_posix_retarget_command(&target_linux_dir, task_env),
                cwd_str,
            );
        }

        let target_win = if cwd.is_dir() && !cwd.to_string_lossy().starts_with(r"\\") {
            cwd.to_string_lossy().into_owned()
        } else {
            safe_fallback_cwd().to_string_lossy().into_owned()
        };
        let cmd = format_powershell_retarget_command(&target_win, task_env);
        (cmd, target_win)
    }
}

fn apply_task_env(cmd: &mut CommandBuilder, task_env: &TaskPtyEnv) {
    let mut wsl_keys = Vec::new();
    let api_port = LOCAL_API_PORT.load(Ordering::Relaxed);
    if api_port != 0 {
        cmd.env("MDV_API_URL", format!("http://127.0.0.1:{}", api_port));
        wsl_keys.push("MDV_API_URL");
    }
    if let Some(ref v) = task_env.id {
        if !v.is_empty() {
            cmd.env("CLICKUP_TASK_ID", v);
            wsl_keys.push("CLICKUP_TASK_ID");
        }
    }
    if let Some(ref v) = task_env.code {
        if !v.is_empty() {
            cmd.env("CLICKUP_TASK_CODE", v);
            wsl_keys.push("CLICKUP_TASK_CODE");
        }
    }
    if let Some(ref v) = task_env.name {
        if !v.is_empty() {
            cmd.env("CLICKUP_TASK_NAME", v);
            wsl_keys.push("CLICKUP_TASK_NAME");
        }
    }
    if let Some(ref v) = task_env.url {
        if !v.is_empty() {
            cmd.env("CLICKUP_TASK_URL", v);
            wsl_keys.push("CLICKUP_TASK_URL");
        }
    }
    #[cfg(windows)]
    if !wsl_keys.is_empty() {
        let joined = wsl_keys.join(":");
        let merged = match std::env::var("WSLENV") {
            Ok(existing) if !existing.is_empty() => format!("{}:{}", existing, joined),
            _ => joined,
        };
        cmd.env("WSLENV", merged);
    }
    #[cfg(not(windows))]
    let _ = wsl_keys;
}

#[cfg(windows)]
fn query_hkcu_reg_string(subkey_str: &str, value_str: &str) -> Option<String> {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    const HKEY_CURRENT_USER: isize = (0x8000_0001u32 as i32) as isize;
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

    let subkey: Vec<u16> = std::ffi::OsStr::new(subkey_str)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let val_name: Vec<u16> = std::ffi::OsStr::new(value_str)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut hkey: isize = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return None;
        }
        let mut data_len: u32 = 0;
        if RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut data_len,
        ) != 0
            || data_len < 4
        {
            let _ = RegCloseKey(hkey);
            return None;
        }
        let mut buf: Vec<u16> = vec![0u16; (data_len as usize + 1) / 2];
        let status = RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut u8,
            &mut data_len,
        );
        let _ = RegCloseKey(hkey);
        if status != 0 {
            return None;
        }
        let u16_len = (data_len as usize / 2).min(buf.len());
        let slice = &buf[..u16_len];
        let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
        let s = std::ffi::OsString::from_wide(&slice[..end])
            .to_string_lossy()
            .trim()
            .to_string();
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    }
}

#[cfg(windows)]
fn query_hkcu_reg_dword(subkey_str: &str, value_str: &str) -> Option<u32> {
    use std::os::windows::ffi::OsStrExt;
    const HKEY_CURRENT_USER: isize = (0x8000_0001u32 as i32) as isize;
    const KEY_READ: u32 = 0x20019;
    const REG_DWORD: u32 = 4;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            hkey: isize,
            lp_sub_key: *const u16,
            ul_options: u32,
            sam_desired: u32,
            phk_result: *mut isize,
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

    let subkey: Vec<u16> = std::ffi::OsStr::new(subkey_str)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let val_name: Vec<u16> = std::ffi::OsStr::new(value_str)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut hkey: isize = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return None;
        }
        let mut reg_type: u32 = 0;
        let mut val: u32 = 0;
        let mut data_len: u32 = std::mem::size_of::<u32>() as u32;
        let status = RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            std::ptr::null(),
            &mut reg_type,
            (&mut val as *mut u32) as *mut u8,
            &mut data_len,
        );
        let _ = RegCloseKey(hkey);
        if status == 0 && reg_type == REG_DWORD && data_len == 4 {
            Some(val)
        } else {
            None
        }
    }
}

pub fn is_internal_wsl_distro(name: &str) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return true;
    }
    let low = trimmed.to_ascii_lowercase();
    low == "docker-desktop"
        || low == "docker-desktop-data"
        || low.starts_with("docker-desktop-")
        || low == "rancher-desktop-data"
        || low == "podman-machine-default-root"
}

fn sort_and_dedup_wsl_distros(list: &mut Vec<WslDistroInfo>) {
    list.sort_by(|a, b| {
        b.is_default
            .cmp(&a.is_default)
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });
    let mut seen = std::collections::HashSet::new();
    list.retain(|d| seen.insert(d.name.to_ascii_lowercase()));
}

pub fn decode_wsl_output(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    let looks_utf16le = bytes.starts_with(&[0xFF, 0xFE])
        || (bytes.len() >= 4
            && bytes
                .iter()
                .skip(1)
                .step_by(2)
                .take(16)
                .filter(|&&b| b == 0)
                .count()
                >= 2);
    let raw = if looks_utf16le {
        let start = if bytes.starts_with(&[0xFF, 0xFE]) { 2 } else { 0 };
        let units: Vec<u16> = bytes[start..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    };
    raw.replace(['\u{feff}', '\0'], "")
}

pub fn parse_wsl_list_verbose(raw: &str) -> Vec<WslDistroInfo> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (is_default, rest) = match trimmed.strip_prefix('*') {
            Some(r) => (true, r.trim_start()),
            None => (false, trimmed),
        };
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        if tokens.len() < 3 {
            continue;
        }
        let Ok(version) = tokens[tokens.len() - 1].parse::<u32>() else {
            continue;
        };
        if version != 1 && version != 2 {
            continue;
        }
        let name = tokens[..tokens.len() - 2].join(" ");
        if is_internal_wsl_distro(&name) {
            continue;
        }
        out.push(WslDistroInfo {
            name,
            is_default,
            version,
        });
    }
    sort_and_dedup_wsl_distros(&mut out);
    out
}

#[cfg(any(unix, test))]
fn parse_reg_dword_token(raw: &str) -> Option<u32> {
    let t = raw.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16).ok()
    } else {
        t.parse::<u32>().ok()
    }
}

#[cfg(any(unix, test))]
pub fn parse_lxss_reg_query(raw: &str) -> Vec<WslDistroInfo> {
    #[derive(Default)]
    struct RawSubkey {
        guid: String,
        name: Option<String>,
        version: Option<u32>,
        state: Option<u32>,
    }

    let mut default_guid: Option<String> = None;
    let mut subkeys: Vec<RawSubkey> = Vec::new();
    let mut current_subkey_idx: Option<usize> = None;
    let mut in_root_lxss = false;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let low = trimmed.to_ascii_lowercase();
        if low.starts_with(r"hkey_current_user\software\microsoft\windows\currentversion\lxss") {
            let suffix = &trimmed
                [r"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Lxss".len()..];
            let sub = suffix.trim_matches('\\');
            if sub.is_empty() {
                in_root_lxss = true;
                current_subkey_idx = None;
            } else if !sub.contains('\\') {
                in_root_lxss = false;
                subkeys.push(RawSubkey {
                    guid: sub.to_string(),
                    ..Default::default()
                });
                current_subkey_idx = Some(subkeys.len() - 1);
            } else {
                in_root_lxss = false;
                current_subkey_idx = None;
            }
            continue;
        }

        if in_root_lxss {
            if let Some(idx) = trimmed.find("REG_SZ") {
                let key_name = trimmed[..idx].trim();
                let val = trimmed[idx + "REG_SZ".len()..].trim();
                if key_name.eq_ignore_ascii_case("DefaultDistribution") && !val.is_empty() {
                    default_guid = Some(val.to_string());
                }
            }
        } else if let Some(sk_idx) = current_subkey_idx {
            if let Some(idx) = trimmed.find("REG_SZ") {
                let key_name = trimmed[..idx].trim();
                let val = trimmed[idx + "REG_SZ".len()..].trim();
                if key_name.eq_ignore_ascii_case("DistributionName") && !val.is_empty() {
                    subkeys[sk_idx].name = Some(val.to_string());
                }
            } else if let Some(idx) = trimmed.find("REG_DWORD") {
                let key_name = trimmed[..idx].trim();
                let val = trimmed[idx + "REG_DWORD".len()..].trim();
                if key_name.eq_ignore_ascii_case("Version") {
                    subkeys[sk_idx].version = parse_reg_dword_token(val);
                } else if key_name.eq_ignore_ascii_case("State") {
                    subkeys[sk_idx].state = parse_reg_dword_token(val);
                }
            }
        }
    }

    let mut out = Vec::new();
    for sk in subkeys {
        if let Some(st) = sk.state {
            if st != 1 {
                continue;
            }
        }
        let Some(name) = sk.name else {
            continue;
        };
        if is_internal_wsl_distro(&name) {
            continue;
        }
        let is_default = default_guid
            .as_deref()
            .map(|dg| dg.eq_ignore_ascii_case(&sk.guid))
            .unwrap_or(false);
        out.push(WslDistroInfo {
            name,
            is_default,
            version: sk.version.unwrap_or(2),
        });
    }
    sort_and_dedup_wsl_distros(&mut out);
    out
}

#[cfg(windows)]
fn enumerate_windows_lxss_distros() -> Vec<WslDistroInfo> {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    const HKEY_CURRENT_USER: isize = (0x8000_0001u32 as i32) as isize;
    const KEY_READ: u32 = 0x20019;
    const LXSS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Lxss";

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
        fn RegCloseKey(hkey: isize) -> i32;
    }

    let default_guid = query_hkcu_reg_string(LXSS_KEY, "DefaultDistribution");
    let wsub: Vec<u16> = std::ffi::OsStr::new(LXSS_KEY)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut subkey_guids = Vec::new();
    unsafe {
        let mut hkey: isize = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, wsub.as_ptr(), 0, KEY_READ, &mut hkey) == 0 {
            let mut idx: u32 = 0;
            loop {
                let mut name_buf = [0u16; 128];
                let mut name_len = name_buf.len() as u32;
                let mut ft: u64 = 0;
                let status = RegEnumKeyExW(
                    hkey,
                    idx,
                    name_buf.as_mut_ptr(),
                    &mut name_len,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    &mut ft,
                );
                if status != 0 {
                    break;
                }
                let guid = std::ffi::OsString::from_wide(&name_buf[..name_len as usize])
                    .to_string_lossy()
                    .to_string();
                if !guid.is_empty() {
                    subkey_guids.push(guid);
                }
                idx += 1;
                if idx > 256 {
                    break;
                }
            }
            let _ = RegCloseKey(hkey);
        }
    }

    let mut out = Vec::new();
    for guid in subkey_guids {
        let child_key = format!(r"{}\{}", LXSS_KEY, guid);
        if let Some(state) = query_hkcu_reg_dword(&child_key, "State") {
            if state != 1 {
                continue;
            }
        }
        let Some(name) = query_hkcu_reg_string(&child_key, "DistributionName") else {
            continue;
        };
        if is_internal_wsl_distro(&name) {
            continue;
        }
        let version = query_hkcu_reg_dword(&child_key, "Version").unwrap_or(2);
        let is_default = default_guid
            .as_deref()
            .map(|dg| dg.eq_ignore_ascii_case(&guid))
            .unwrap_or(false);
        out.push(WslDistroInfo {
            name,
            is_default,
            version,
        });
    }
    sort_and_dedup_wsl_distros(&mut out);

    if out.is_empty() {
        let wsl_exe = Path::new(r"C:\Windows\System32\wsl.exe");
        if wsl_exe.is_file() {
            use std::os::windows::process::CommandExt;
            use std::process::{Command, Stdio};
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            if let Ok(res) = Command::new(wsl_exe)
                .args(["-l", "-v"])
                .env("WSL_UTF8", "1")
                .creation_flags(CREATE_NO_WINDOW)
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output()
            {
                if res.status.success() {
                    let decoded = decode_wsl_output(&res.stdout);
                    out = parse_wsl_list_verbose(&decoded);
                }
            }
        }
    }
    out
}

#[cfg(unix)]
fn enumerate_wsl_bridge_distros() -> Vec<WslDistroInfo> {
    use std::process::{Command, Stdio};

    for reg_cand in [
        "/mnt/c/Windows/System32/reg.exe",
        "/mnt/c/WINDOWS/system32/reg.exe",
    ] {
        let p = Path::new(reg_cand);
        if p.is_file() {
            let mut cmd = Command::new(p);
            cmd.args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Lxss",
                "/s",
            ])
            .stdin(Stdio::null())
            .stderr(Stdio::null());
            if Path::new("/mnt/c").is_dir() {
                cmd.current_dir("/mnt/c");
            }
            if let Ok(out) = cmd.output() {
                if out.status.success() {
                    let text = String::from_utf8_lossy(&out.stdout);
                    let parsed = parse_lxss_reg_query(&text);
                    if !parsed.is_empty() {
                        return parsed;
                    }
                }
            }
            break;
        }
    }

    for wsl_cand in [
        "/mnt/c/Windows/System32/wsl.exe",
        "/mnt/c/WINDOWS/system32/wsl.exe",
    ] {
        let p = Path::new(wsl_cand);
        if p.is_file() {
            let mut cmd = Command::new(p);
            cmd.args(["-l", "-v"])
                .env("WSL_UTF8", "1")
                .stdin(Stdio::null())
                .stderr(Stdio::null());
            if Path::new("/mnt/c").is_dir() {
                cmd.current_dir("/mnt/c");
            }
            if let Ok(out) = cmd.output() {
                if out.status.success() {
                    let decoded = decode_wsl_output(&out.stdout);
                    let parsed = parse_wsl_list_verbose(&decoded);
                    if !parsed.is_empty() {
                        return parsed;
                    }
                }
            }
            break;
        }
    }

    Vec::new()
}

fn wsl_distro_cache_cell() -> &'static Mutex<Option<(Instant, Vec<WslDistroInfo>)>> {
    static CACHE: OnceLock<Mutex<Option<(Instant, Vec<WslDistroInfo>)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

pub fn discover_wsl_distros(force_refresh: bool) -> Vec<WslDistroInfo> {
    let cache_mutex = wsl_distro_cache_cell();

    if !force_refresh {
        if let Ok(guard) = cache_mutex.lock() {
            if let Some((ts, ref cached)) = *guard {
                if ts.elapsed() < WSL_DISTRO_CACHE_TTL {
                    return cached.clone();
                }
            }
        }
    }

    #[cfg(windows)]
    let fresh = enumerate_windows_lxss_distros();
    #[cfg(unix)]
    let fresh = enumerate_wsl_bridge_distros();

    if let Ok(mut guard) = cache_mutex.lock() {
        *guard = Some((Instant::now(), fresh.clone()));
    }
    fresh
}

/// Fast-path lookup for terminal creation (`build_shell_command`): once the distro list has been
/// discovered at startup, reuse it from memory with zero TTL expiry so opening a split or new
/// terminal NEVER blocks on `reg.exe`, `wsl.exe -l -v`, or Registry enumeration.
#[cfg(any(windows, target_os = "linux"))]
fn cached_wsl_distros_for_spawn() -> Vec<WslDistroInfo> {
    if let Ok(guard) = wsl_distro_cache_cell().lock() {
        if let Some((_, ref cached)) = *guard {
            return cached.clone();
        }
    }
    discover_wsl_distros(false)
}

pub fn current_host_wsl_distro() -> Option<String> {
    std::env::var("WSL_DISTRO_NAME")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn resolve_effective_wsl_distro(
    requested: Option<&str>,
    configured: &str,
    distros: &[WslDistroInfo],
) -> Option<String> {
    for cand_opt in [requested, Some(configured)] {
        if let Some(cand) = cand_opt.map(str::trim).filter(|s| !s.is_empty()) {
            if let Some(found) = distros.iter().find(|d| d.name.eq_ignore_ascii_case(cand)) {
                return Some(found.name.clone());
            }
        }
    }
    distros
        .iter()
        .find(|d| d.is_default)
        .or_else(|| distros.first())
        .map(|d| d.name.clone())
}

#[cfg(any(windows, test))]
pub fn resolve_target_wsl_distro(
    requested: Option<&str>,
    unc_distro: Option<&str>,
    distros: &[WslDistroInfo],
) -> Option<String> {
    if let Some(req) = requested.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(found) = distros.iter().find(|d| d.name.eq_ignore_ascii_case(req)) {
            return Some(found.name.clone());
        }
    }
    if let Some(unc) = unc_distro.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(found) = distros.iter().find(|d| d.name.eq_ignore_ascii_case(unc)) {
            return Some(found.name.clone());
        }
    }
    distros
        .iter()
        .find(|d| d.is_default)
        .or_else(|| distros.first())
        .map(|d| d.name.clone())
}

#[cfg(windows)]
fn default_wsl_distro_name() -> Option<String> {
    let guid = query_hkcu_reg_string(
        r"Software\Microsoft\Windows\CurrentVersion\Lxss",
        "DefaultDistribution",
    )?;
    query_hkcu_reg_string(
        &format!(r"Software\Microsoft\Windows\CurrentVersion\Lxss\{}", guid),
        "DistributionName",
    )
}

#[cfg(windows)]
fn cached_default_wsl_distro_name() -> Option<String> {
    if let Ok(guard) = wsl_distro_cache_cell().lock() {
        if let Some((_, ref cached)) = *guard {
            if let Some(def) = cached.iter().find(|d| d.is_default).or_else(|| cached.first()) {
                return Some(def.name.clone());
            }
        }
    }
    static DEFAULT_CACHE: OnceLock<Option<String>> = OnceLock::new();
    DEFAULT_CACHE.get_or_init(default_wsl_distro_name).clone()
}

pub(crate) fn parse_wsl_unc_path(path: &Path) -> Option<(String, String)> {
    let raw = path.to_string_lossy();
    let norm = raw.trim().replace('/', "\\");
    let stripped = norm
        .strip_prefix(r"\\?\UNC\")
        .map(|s| format!(r"\\{}", s))
        .or_else(|| norm.strip_prefix(r"UNC\").map(|s| format!(r"\\{}", s)))
        .unwrap_or_else(|| {
            norm.strip_prefix(r"\\?\")
                .map(|s| s.to_string())
                .unwrap_or(norm)
        });

    let lower = stripped.to_ascii_lowercase();
    let after_prefix = if lower.starts_with(r"\\wsl.localhost\") {
        &stripped[r"\\wsl.localhost\".len()..]
    } else if lower.starts_with(r"\\wsl$\") {
        &stripped[r"\\wsl$\".len()..]
    } else {
        return None;
    };

    let trimmed = after_prefix.trim_matches('\\');
    if trimmed.is_empty() {
        return None;
    }
    match trimmed.split_once('\\') {
        Some((distro, rest)) if !distro.is_empty() => {
            let linux_path = if rest.is_empty() {
                "/".to_string()
            } else {
                format!("/{}", rest.replace('\\', "/"))
            };
            Some((distro.to_string(), linux_path))
        }
        Some(_) => None,
        None => Some((trimmed.to_string(), "/".to_string())),
    }
}

#[cfg(target_os = "macos")]
fn macos_login_env_cell() -> &'static RwLock<Option<Vec<(String, String)>>> {
    static MAC_LOGIN_ENV: OnceLock<RwLock<Option<Vec<(String, String)>>>> = OnceLock::new();
    MAC_LOGIN_ENV.get_or_init(|| RwLock::new(None))
}

#[cfg(target_os = "macos")]
fn macos_merged_fallback_path(base_path: &str) -> String {
    let mut extra_dirs = vec![
        "/opt/homebrew/bin".to_string(),
        "/opt/homebrew/sbin".to_string(),
        "/usr/local/bin".to_string(),
    ];
    if let Some(h) = dirs::home_dir() {
        extra_dirs.push(h.join(".local/bin").to_string_lossy().to_string());
        extra_dirs.push(h.join(".cargo/bin").to_string_lossy().to_string());
    }
    let mut merged: Vec<String> = Vec::new();
    for p in base_path
        .split(':')
        .map(str::to_string)
        .chain(extra_dirs.into_iter())
    {
        if !p.is_empty() && !merged.contains(&p) {
            merged.push(p);
        }
    }
    merged.join(":")
}

#[cfg(target_os = "macos")]
fn macos_cached_fallback_path() -> &'static str {
    static FALLBACK_PATH: OnceLock<String> = OnceLock::new();
    FALLBACK_PATH.get_or_init(|| {
        let cur_path =
            std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin:/usr/sbin:/sbin".to_string());
        let mut extra_dirs = vec![
            "/opt/homebrew/bin".to_string(),
            "/opt/homebrew/sbin".to_string(),
            "/usr/local/bin".to_string(),
        ];
        if let Some(h) = dirs::home_dir() {
            extra_dirs.push(h.join(".local/bin").to_string_lossy().to_string());
            extra_dirs.push(h.join(".cargo/bin").to_string_lossy().to_string());
        }
        let mut merged: Vec<String> = Vec::new();
        for p in extra_dirs
            .into_iter()
            .chain(cur_path.split(':').map(str::to_string))
        {
            if !p.is_empty() && !merged.contains(&p) {
                merged.push(p);
            }
        }
        merged.join(":")
    })
}

/// Captures the user's macOS login-shell environment (`/etc/zprofile`, `~/.zprofile`, `brew shellenv`,
/// `path_helper`, etc.) ONCE in the background at startup so subsequent terminal spawns can launch
/// fast non-login `zsh -i` instead of re-running login profiles on every single split!
pub fn prewarm_macos_login_env() {
    #[cfg(target_os = "macos")]
    {
        static STARTED: AtomicBool = AtomicBool::new(false);
        if STARTED.swap(true, Ordering::SeqCst) {
            return;
        }
        let _ = std::thread::Builder::new()
            .name("mdv-mac-env".into())
            .spawn(|| {
                use std::process::{Command, Stdio};
                let shell = std::env::var("SHELL")
                    .ok()
                    .filter(|s| Path::new(s).exists())
                    .unwrap_or_else(|| "/bin/zsh".to_string());
                let Ok(mut child) = Command::new(&shell)
                    .args(["-lc", "env -0"])
                    .env("SHELL_SESSIONS_DISABLE", "1")
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn()
                else {
                    return;
                };
                let deadline = Instant::now() + Duration::from_millis(2500);
                let mut exited = false;
                while Instant::now() < deadline {
                    match child.try_wait() {
                        Ok(Some(st)) => {
                            exited = st.success();
                            break;
                        }
                        Ok(None) => std::thread::sleep(Duration::from_millis(25)),
                        Err(_) => break,
                    }
                }
                if !exited {
                    let _ = child.kill();
                    let _ = child.wait();
                    return;
                }
                let Ok(out) = child.wait_with_output() else {
                    return;
                };
                let mut pairs: Vec<(String, String)> = Vec::new();
                let mut saw_path = false;
                for entry in out.stdout.split(|&b| b == 0) {
                    if entry.is_empty() {
                        continue;
                    }
                    let Some(eq) = entry.iter().position(|&b| b == b'=') else {
                        continue;
                    };
                    let key = String::from_utf8_lossy(&entry[..eq]).into_owned();
                    let val = String::from_utf8_lossy(&entry[eq + 1..]).into_owned();
                    if key.is_empty()
                        || matches!(
                            key.as_str(),
                            "PWD"
                                | "OLDPWD"
                                | "SHLVL"
                                | "_"
                                | "TERM"
                                | "COLORTERM"
                                | "LINES"
                                | "COLUMNS"
                                | "TTY"
                                | "TERM_SESSION_ID"
                        )
                    {
                        continue;
                    }
                    if key == "PATH" {
                        saw_path = true;
                        pairs.push((key, macos_merged_fallback_path(&val)));
                    } else {
                        pairs.push((key, val));
                    }
                }
                if !saw_path {
                    pairs.push(("PATH".to_string(), macos_cached_fallback_path().to_string()));
                }
                if !pairs.is_empty() {
                    if let Ok(mut guard) = macos_login_env_cell().write() {
                        *guard = Some(pairs);
                    }
                }
            });
    }
}

fn build_shell_command(cwd: &Path, task_env: &TaskPtyEnv) -> (CommandBuilder, Option<String>) {
    #[cfg(unix)]
    {
        let host_distro = current_host_wsl_distro();
        #[cfg(target_os = "linux")]
        if let Some(req) = task_env
            .wsl_distro
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let differs_from_host = host_distro
                .as_deref()
                .map(|hd| !hd.eq_ignore_ascii_case(req))
                .unwrap_or(true);
            if differs_from_host {
                static WSL_BRIDGE_EXE: OnceLock<Option<PathBuf>> = OnceLock::new();
                let wsl_bridge = WSL_BRIDGE_EXE.get_or_init(|| {
                    for wsl_cand in [
                        "/mnt/c/Windows/System32/wsl.exe",
                        "/mnt/c/WINDOWS/system32/wsl.exe",
                    ] {
                        let p = Path::new(wsl_cand);
                        if p.is_file() {
                            return Some(p.to_path_buf());
                        }
                    }
                    None
                });
                if let Some(ref wsl_p) = wsl_bridge {
                    let distros = cached_wsl_distros_for_spawn();
                    let target_name = distros
                        .iter()
                        .find(|d| d.name.eq_ignore_ascii_case(req))
                        .map(|d| d.name.clone())
                        .or_else(|| {
                            (!is_internal_wsl_distro(req)).then(|| req.to_string())
                        });
                    if let Some(distro_name) = target_name {
                        static HAS_MNT_C: OnceLock<bool> = OnceLock::new();
                        let mut cmd = CommandBuilder::new(wsl_p);
                        if *HAS_MNT_C.get_or_init(|| Path::new("/mnt/c").is_dir()) {
                            cmd.cwd("/mnt/c");
                        }
                        cmd.arg("-d");
                        cmd.arg(&distro_name);
                        let cwd_str = cwd.to_string_lossy();
                        if cwd_str.starts_with("/mnt/") && cwd.is_dir() {
                            cmd.arg("--cd");
                            cmd.arg(cwd_str.as_ref());
                        } else {
                            cmd.arg("--cd");
                            cmd.arg("~");
                        }
                        cmd.env("TERM", "xterm-256color");
                        cmd.env("COLORTERM", "truecolor");
                        apply_task_env(&mut cmd, task_env);
                        return (cmd, Some(distro_name));
                    }
                }
            }
        }

        static UNIX_SHELL_BIN: OnceLock<String> = OnceLock::new();
        let shell_bin = UNIX_SHELL_BIN.get_or_init(|| {
            let fallback = if cfg!(target_os = "macos") {
                "/bin/zsh"
            } else {
                "/bin/bash"
            };
            let shell = std::env::var("SHELL").unwrap_or_else(|_| fallback.to_string());
            if Path::new(&shell).exists() {
                shell
            } else {
                fallback.to_string()
            }
        });
        let mut cmd = CommandBuilder::new(shell_bin);
        #[cfg(target_os = "macos")]
        {
            // Disable Apple Terminal's slow `/etc/zshrc` session save/restore file I/O on every zsh open/exit.
            cmd.env("SHELL_SESSIONS_DISABLE", "1");
            // Once the background login-env snapshot has captured `/etc/zprofile` + `~/.zprofile` (`brew shellenv`,
            // `path_helper`, pyenv/nvm/rbenv), spawn fast non-login `-i` instead of re-running login profiles every time!
            let cached_env = macos_login_env_cell()
                .read()
                .ok()
                .and_then(|g| g.clone());
            if let Some(env_pairs) = cached_env {
                cmd.arg("-i");
                for (k, v) in env_pairs {
                    cmd.env(k, v);
                }
            } else {
                prewarm_macos_login_env();
                cmd.arg("-il");
                cmd.env("PATH", macos_cached_fallback_path());
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            cmd.arg("-i");
        }
        if cwd.is_dir() {
            cmd.cwd(cwd);
        } else {
            cmd.cwd(safe_fallback_cwd());
        }
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        apply_task_env(&mut cmd, task_env);
        (cmd, host_distro)
    }

    #[cfg(windows)]
    {
        static SAFE_WIN_CWD: OnceLock<PathBuf> = OnceLock::new();
        static HAS_WSL_EXE: OnceLock<bool> = OnceLock::new();

        let safe_win_cwd = SAFE_WIN_CWD.get_or_init(|| {
            dirs::home_dir()
                .filter(|p| p.is_dir())
                .unwrap_or_else(|| PathBuf::from(r"C:\"))
        });

        let wsl_exe = Path::new(r"C:\Windows\System32\wsl.exe");
        let has_wsl = *HAS_WSL_EXE.get_or_init(|| wsl_exe.is_file());
        let distros = if has_wsl {
            cached_wsl_distros_for_spawn()
        } else {
            Vec::new()
        };
        if has_wsl && (!distros.is_empty() || cached_default_wsl_distro_name().is_some()) {
            let mut cmd = CommandBuilder::new(wsl_exe);
            // Always give ConPTY CreateProcessW a local Win32 drive directory (never UNC)
            cmd.cwd(safe_win_cwd);

            let unc_parsed = parse_wsl_unc_path(cwd);
            let chosen_distro = resolve_target_wsl_distro(
                task_env.wsl_distro.as_deref(),
                unc_parsed.as_ref().map(|(d, _)| d.as_str()),
                &distros,
            )
            .or_else(|| {
                task_env
                    .wsl_distro
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && !is_internal_wsl_distro(s))
                    .map(str::to_string)
            })
            .or_else(cached_default_wsl_distro_name);

            if let Some(ref d_name) = chosen_distro {
                cmd.arg("-d");
                cmd.arg(d_name);
            }

            if let Some((unc_distro, linux_path)) = unc_parsed {
                let same_distro = chosen_distro
                    .as_deref()
                    .map(|d| d.eq_ignore_ascii_case(&unc_distro))
                    .unwrap_or(true);
                if same_distro || linux_path.starts_with("/mnt/") {
                    cmd.arg("--cd");
                    cmd.arg(&linux_path);
                } else {
                    // CWD belongs to another WSL distro's private rootfs: start cleanly at `~`
                    cmd.arg("--cd");
                    cmd.arg("~");
                }
            } else {
                let cwd_str = cwd.to_string_lossy();
                let cleaned = cwd_str.strip_prefix(r"\\?\").unwrap_or(&cwd_str).trim();
                if cleaned.starts_with(r"\\") || cleaned.is_empty() {
                    // Network UNC share or empty path: wsl.exe --cd rejects UNC with Wsl/E_INVALIDARG
                    cmd.arg("--cd");
                    cmd.arg("~");
                } else if cleaned.starts_with('/') || cleaned == "~" || cleaned.starts_with("~/") {
                    cmd.arg("--cd");
                    cmd.arg(cleaned);
                } else {
                    // Normal Win32 drive path (e.g. C:\Users\daniel\code); strip non-root trailing '\'
                    // and verify it still exists on disk so `wsl.exe --cd` never aborts with code 1!
                    let win_dir = if cleaned.len() > 3 {
                        cleaned.trim_end_matches('\\')
                    } else {
                        cleaned
                    };
                    if Path::new(win_dir).is_dir() {
                        cmd.arg("--cd");
                        cmd.arg(win_dir);
                    } else {
                        cmd.arg("--cd");
                        cmd.arg("~");
                    }
                }
            }

            cmd.env("TERM", "xterm-256color");
            cmd.env("COLORTERM", "truecolor");
            apply_task_env(&mut cmd, task_env);
            return (cmd, chosen_distro);
        }
        let pwsh = Path::new(r"C:\Program Files\PowerShell\7\pwsh.exe");
        let shell = if pwsh.exists() {
            pwsh.to_string_lossy().to_string()
        } else {
            "powershell.exe".to_string()
        };
        let mut cmd = CommandBuilder::new(shell);
        cmd.args([
            "-NoLogo",
            "-NoExit",
            "-Command",
            "$__mdv_p = $function:prompt; function global:prompt { \"$([char]27)]9;9;$($executionContext.SessionState.Path.CurrentFileSystemLocation.ProviderPath)$([char]7)\" + (& $__mdv_p) }",
        ]);
        if cwd.is_dir() && !cwd.to_string_lossy().starts_with(r"\\") {
            cmd.cwd(cwd);
        } else {
            cmd.cwd(safe_win_cwd);
        }
        apply_task_env(&mut cmd, task_env);
        (cmd, None)
    }
}

fn build_cwd_ws_json(msg_type: &str, cwd_val: &str) -> serde_json::Value {
    let (ibx, rpath) = match parse_instabox_spec(cwd_val) {
        Some((b, p)) => (Some(b), Some(p)),
        None => (None, None),
    };
    serde_json::json!({
        "type": msg_type,
        "cwd": cwd_val,
        "instabox": ibx,
        "remotePath": rpath,
    })
}

fn is_csi_terminal_query(params: &[u8], intermediates: &[u8], final_byte: u8) -> bool {
    match final_byte {
        // DA1 (`\x1b[c`, `\x1b[0c`), DA2 (`\x1b[>c`, `\x1b[>0c`), DA3 (`\x1b[=c`, `\x1b[=0c`)
        b'c' if intermediates.is_empty() => matches!(
            params,
            b"" | b"0" | b">" | b">0" | b"=" | b"=0"
        ),
        // DSR / CPR (`\x1b[5n`, `\x1b[6n`, `\x1b[?6n`, `\x1b[?15n`, etc.)
        b'n' if intermediates.is_empty() => true,
        // DECRQM (`\x1b[<mode>$p`, `\x1b[?<mode>$p`)
        b'p' if intermediates == b"$" => true,
        // XTVERSION (`\x1b[>q`, `\x1b[>0q`) — preserves DECSCUSR (`\x1b[2 q` where intermediates == b" ")
        b'q' if intermediates.is_empty() => matches!(params, b">" | b">0"),
        // Kitty keyboard query (`\x1b[?u`) — preserves SCORC (`\x1b[u`)
        b'u' if intermediates.is_empty() => params == b"?",
        // XTWINOPS size/state report queries (`\x1b[14t`, `\x1b[16t`, `\x1b[18t`, `19t`, `20t`, `21t`)
        b't' if intermediates.is_empty() => {
            let first = params.split(|&b| b == b';').next().unwrap_or(b"");
            matches!(first, b"14" | b"16" | b"18" | b"19" | b"20" | b"21")
        }
        // DECREQTPARM (`\x1b[x`, `\x1b[0x`, `\x1b[1x`)
        b'x' if intermediates.is_empty() => matches!(params, b"" | b"0" | b"1"),
        // DEC Mode 2026 Synchronized Output fences (`\x1b[?2026h`, `\x1b[?2026l`):
        // stripping these from buffered historical replay prevents an unclosed `?2026h`
        // in a mid-frame ring-buffer snapshot from freezing xterm's RenderService for 1000ms!
        b'h' | b'l' if intermediates.is_empty() => params == b"?2026",
        _ => false,
    }
}

fn is_osc_terminal_query(payload: &[u8]) -> bool {
    let Some(semi) = payload.iter().position(|&b| b == b';') else {
        return false;
    };
    let code_bytes = &payload[..semi];
    let rest = &payload[semi + 1..];
    let last_field = rest.rsplit(|&b| b == b';').next().unwrap_or(b"");
    if last_field != b"?" {
        return false;
    }
    matches!(
        code_bytes,
        b"4" | b"5"
            | b"10"
            | b"11"
            | b"12"
            | b"13"
            | b"14"
            | b"15"
            | b"16"
            | b"17"
            | b"18"
            | b"19"
            | b"52"
    )
}

/// Strips historical terminal capability/status query sequences (such as ConPTY's startup `\x1b[c` DA1,
/// `\x1b[6n` CPR, `\x1b]10;?\x07` OSC color queries, and DCS `$q`/`+q`) before replaying `history` to `xterm.js`.
/// Without stripping, replaying a stale `\x1b[c` from a pre-warmed standby shell causes `xterm.js` to send
/// `\x1b[?1;2c` into the already-idle shell prompt, printing `1;2c` on split!
fn strip_terminal_queries_for_replay(raw: &[u8]) -> Vec<u8> {
    let len = raw.len();
    let mut out = Vec::with_capacity(len);
    let mut i = 0;

    while i < len {
        let b = raw[i];
        if b == 0x05 {
            i += 1;
            continue;
        }
        if b != 0x1b {
            out.push(b);
            i += 1;
            continue;
        }
        if i + 1 >= len {
            out.push(0x1b);
            break;
        }

        match raw[i + 1] {
            b'[' => {
                let p_start = i + 2;
                let mut p_end = p_start;
                while p_end < len && (0x30..=0x3f).contains(&raw[p_end]) {
                    p_end += 1;
                }
                let mut im_end = p_end;
                while im_end < len && (0x20..=0x2f).contains(&raw[im_end]) {
                    im_end += 1;
                }
                if im_end < len && (0x40..=0x7e).contains(&raw[im_end]) {
                    let final_byte = raw[im_end];
                    let seq_end = im_end + 1;
                    if !is_csi_terminal_query(&raw[p_start..p_end], &raw[p_end..im_end], final_byte)
                    {
                        out.extend_from_slice(&raw[i..seq_end]);
                    }
                    i = seq_end;
                } else {
                    out.push(0x1b);
                    i += 1;
                }
            }
            b']' => {
                let payload_start = i + 2;
                let mut j = payload_start;
                let mut term_end = None;
                while j < len {
                    if raw[j] == 0x07 {
                        term_end = Some((j, j + 1));
                        break;
                    }
                    if raw[j] == 0x1b && j + 1 < len && raw[j + 1] == b'\\' {
                        term_end = Some((j, j + 2));
                        break;
                    }
                    j += 1;
                }
                if let Some((payload_end, seq_end)) = term_end {
                    let osc_payload = &raw[payload_start..payload_end];
                    let is_retarget_marker = matches!(
                        osc_payload,
                        b"0;__mdv_rt__" | b"1;__mdv_rt__" | b"2;__mdv_rt__"
                    );
                    if !is_retarget_marker && !is_osc_terminal_query(osc_payload) {
                        out.extend_from_slice(&raw[i..seq_end]);
                    }
                    i = seq_end;
                } else {
                    out.push(0x1b);
                    i += 1;
                }
            }
            b'P' => {
                let payload_start = i + 2;
                let mut j = payload_start;
                let mut term_end = None;
                while j < len {
                    if raw[j] == 0x07 {
                        term_end = Some((j, j + 1));
                        break;
                    }
                    if raw[j] == 0x1b && j + 1 < len && raw[j + 1] == b'\\' {
                        term_end = Some((j, j + 2));
                        break;
                    }
                    j += 1;
                }
                if let Some((payload_end, seq_end)) = term_end {
                    let payload = &raw[payload_start..payload_end];
                    let is_dcs_query = payload.starts_with(b"$q") || payload.starts_with(b"+q");
                    if !is_dcs_query {
                        out.extend_from_slice(&raw[i..seq_end]);
                    }
                    i = seq_end;
                } else {
                    out.push(0x1b);
                    i += 1;
                }
            }
            _ => {
                out.push(0x1b);
                i += 1;
            }
        }
    }

    out
}

fn collect_sanitized_history(hist: &VecDeque<u8>) -> Vec<u8> {
    if hist.is_empty() {
        return Vec::new();
    }
    let raw: Vec<u8> = hist.iter().copied().collect();
    strip_terminal_queries_for_replay(&raw)
}

pub async fn handle_pty_ws(
    socket: WebSocket,
    pty_mgr: Arc<PtyManager>,
    instabox_mgr: Arc<InstaboxManager>,
    session_id: String,
    cwd: PathBuf,
    cols: u16,
    rows: u16,
    initial_paused: bool,
    task_env: TaskPtyEnv,
) {
    let sid_spawn = session_id.clone();
    let mgr_spawn = Arc::clone(&pty_mgr);
    let ibx_spawn = Arc::clone(&instabox_mgr);
    let (mut ws_sender, mut ws_receiver) = socket.split();

    let err_cwd_str = cwd.to_string_lossy().to_string();
    let err_wsl = task_env.wsl_distro.clone();
    let err_ibx = task_env.instabox.clone();
    let Some((session, is_reattach, send_history)) = tokio::task::spawn_blocking(move || {
        mgr_spawn.get_or_create(&sid_spawn, cwd, cols, rows, task_env, &ibx_spawn)
    })
    .await
    .ok()
    .flatten() else {
        crate::error_log::log_error(
            "PTY_WS_INIT_FAILED",
            "pty",
            &format!("Failed to initialize PTY session for WebSocket {}", session_id),
            Some(serde_json::json!({
                "sessionId": session_id,
                "cwd": err_cwd_str,
                "wslDistro": err_wsl,
                "instabox": err_ibx,
            })),
        );
        let fallback_ready = serde_json::json!({
            "type": "ready",
            "sessionId": session_id,
            "reattached": false,
            "prewarmed": false,
            "hasReplay": false,
            "claudeState": "none",
            "claudeActive": false,
            "cwd": "",
        })
        .to_string();
        let _ = ws_sender.send(Message::Text(fallback_ready)).await;
        let _ = ws_sender
            .send(Message::Binary(
                b"\r\n\x1b[1;31m[mdv] No se pudo iniciar el proceso de terminal (PTY).\x1b[0m\r\n".to_vec(),
            ))
            .await;
        let _ = ws_sender.close().await;
        return;
    };

    let safe_init_cols = cols.max(4);
    let safe_init_rows = rows.max(2);
    let dims_changed_on_attach = if let Ok(mut d) = session.last_dims.lock() {
        let prev = *d;
        *d = (safe_init_cols, safe_init_rows);
        prev != (safe_init_cols, safe_init_rows)
    } else {
        false
    };

    let is_prewarmed =
        (send_history && !is_reattach) || session.was_standby.load(Ordering::Acquire);

    // Snapshot buffered history (with stale terminal queries stripped) and subscribe atomically.
    // Also capture early prompt bytes emitted on fast cold spawns before the WS attached!
    let (history_snapshot, mut out_rx, initial_shell_ready) = {
        let guard = session.history.lock().unwrap();
        let suppressing = session.retarget_suppress_output.load(Ordering::Acquire)
            || session.has_pending_retarget();
        let snap: Vec<u8> =
            if !initial_paused && !suppressing && (send_history || !guard.is_empty()) {
                collect_sanitized_history(&guard)
            } else {
                Vec::new()
            };
        let rx = session.output_tx.subscribe();
        let ready_now = session.is_shell_ready() || session.evaluate_shell_ready(None);
        (snap, rx, ready_now)
    };

    let will_send_replay = !initial_paused && !history_snapshot.is_empty();
    let (initial_claude_state, initial_claude_active) = session.current_claude_state();
    let initial_cwd = session.current_cwd_string();
    let (init_ibx, init_rpath) = match parse_instabox_spec(&initial_cwd) {
        Some((b, p)) => (Some(b), Some(p)),
        None => (None, None),
    };
    let ready_msg = serde_json::json!({
        "type": "ready",
        "sessionId": session.session_id(),
        "reattached": is_reattach,
        "prewarmed": is_prewarmed,
        "shellReady": initial_shell_ready,
        "hasReplay": will_send_replay,
        "claudeState": initial_claude_state.as_str(),
        "claudeActive": initial_claude_active,
        "cwd": initial_cwd,
        "instabox": init_ibx,
        "remotePath": init_rpath,
        "wslDistro": session.wsl_distro(),
        "taskMeta": session.task_meta(),
    })
    .to_string();

    if ws_sender.send(Message::Text(ready_msg)).await.is_err() {
        return;
    }

    if will_send_replay {
        if ws_sender.send(Message::Binary(history_snapshot)).await.is_err() {
            return;
        }
    }

    if (send_history || is_prewarmed) && !initial_paused && dims_changed_on_attach {
        if let Ok(mut tr) = session.claude_tracker.lock() {
            tr.note_resize(Instant::now());
        }
        if let Ok(m) = session.master.lock() {
            let _ = m.resize(PtySize {
                rows: safe_init_rows,
                cols: safe_init_cols,
                pixel_width: 0,
                pixel_height: 0,
            });
        }
    } else if send_history
        && !initial_paused
        && is_reattach
        && session.in_alt_screen_fast.load(Ordering::Relaxed)
    {
        session.nudge_sigwinch();
    }

    let (pause_tx, mut pause_rx) = tokio::sync::watch::channel::<bool>(initial_paused);
    let (ctrl_tx, mut ctrl_rx) = tokio::sync::mpsc::unbounded_channel::<&'static str>();
    let sess_for_send = Arc::clone(&session);

    let send_task = tokio::spawn(async move {
        let mut is_paused = *pause_rx.borrow();
        let mut needs_initial_replay = initial_paused;
        let mut paused_delta: VecDeque<u8> = VecDeque::new();
        let mut paused_overflowed = false;
        let mut pending_claude_state: Option<(ClaudeState, bool)> = None;
        let mut pending_cwd: Option<String> = None;
        let mut sent_shell_ready = initial_shell_ready;
        let mut ping_interval = tokio::time::interval(Duration::from_secs(20));
        ping_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        // Consume initial immediate tick
        ping_interval.tick().await;

        loop {
            if let Some((st, claude_active)) = pending_claude_state.take() {
                let payload = serde_json::json!({
                    "type": "claude_state",
                    "state": st.as_str(),
                    "claudeActive": claude_active,
                })
                .to_string();
                if ws_sender.send(Message::Text(payload)).await.is_err() {
                    break;
                }
            }
            if let Some(cwd_val) = pending_cwd.take() {
                let payload = build_cwd_ws_json("cwd", &cwd_val).to_string();
                if ws_sender.send(Message::Text(payload)).await.is_err() {
                    break;
                }
            }

            tokio::select! {
                biased;

                ctrl_cmd = ctrl_rx.recv() => {
                    match ctrl_cmd {
                        Some("pong") => {
                            if ws_sender.send(Message::Text(r#"{"type":"pong"}"#.to_string())).await.is_err() {
                                break;
                            }
                        }
                        Some("sync") => {
                            if !is_paused {
                                let (snap, fresh_rx) = {
                                    let guard = sess_for_send.history.lock().unwrap();
                                    let s = collect_sanitized_history(&guard);
                                    let rx = sess_for_send.output_tx.subscribe();
                                    (s, rx)
                                };
                                out_rx = fresh_rx;
                                let sync_msg = serde_json::json!({
                                    "type": "sync_reset",
                                    "hasReplay": !snap.is_empty(),
                                })
                                .to_string();
                                if ws_sender.send(Message::Text(sync_msg)).await.is_err() {
                                    break;
                                }
                                if !snap.is_empty() && ws_sender.send(Message::Binary(snap)).await.is_err() {
                                    break;
                                }
                                if sess_for_send.in_alt_screen_fast.load(Ordering::Relaxed) {
                                    sess_for_send.nudge_sigwinch();
                                }
                            }
                        }
                        _ => break,
                    }
                }

                changed = pause_rx.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    let next_paused = *pause_rx.borrow_and_update();
                    if is_paused && !next_paused {
                        if needs_initial_replay || paused_overflowed {
                            // First-ever visit to a tab booted with `?paused=1`, or >512 KiB overflowed while parked:
                            // replay sanitized ring-buffer snapshot cleanly.
                            needs_initial_replay = false;
                            paused_overflowed = false;
                            paused_delta.clear();
                            let (snap, fresh_rx) = {
                                let guard = sess_for_send.history.lock().unwrap();
                                let s = collect_sanitized_history(&guard);
                                let rx = sess_for_send.output_tx.subscribe();
                                (s, rx)
                            };
                            out_rx = fresh_rx;
                            let sync_msg = serde_json::json!({
                                "type": "sync_reset",
                                "hasReplay": !snap.is_empty(),
                            })
                            .to_string();
                            if ws_sender.send(Message::Text(sync_msg)).await.is_err() {
                                break;
                            }
                            if !snap.is_empty() && ws_sender.send(Message::Binary(snap)).await.is_err() {
                                break;
                            }
                            if sess_for_send.in_alt_screen_fast.load(Ordering::Relaxed) {
                                sess_for_send.nudge_sigwinch();
                            }
                        } else if !paused_delta.is_empty() {
                            // Lossless incremental catch-up: feed ONLY the exact missed bytes into xterm
                            // without `term.reset()` so scrollback, Claude TUI lines, and Vim alt-screen stay 100% intact!
                            let delta: Vec<u8> = paused_delta.drain(..).collect();
                            for chunk in delta.chunks(65_536) {
                                if ws_sender.send(Message::Binary(chunk.to_vec())).await.is_err() {
                                    return;
                                }
                            }
                        }
                        if !sent_shell_ready && sess_for_send.is_shell_ready() {
                            sent_shell_ready = true;
                            if ws_sender
                                .send(Message::Text(r#"{"type":"shell_ready"}"#.to_string()))
                                .await
                                .is_err()
                            {
                                break;
                            }
                        }
                        pending_claude_state = Some(sess_for_send.current_claude_state());
                        pending_cwd = Some(sess_for_send.current_cwd_string());
                    }
                    is_paused = next_paused;
                }

                ev = out_rx.recv() => {
                    match ev {
                        Ok(PtyEvent::Output(first_bytes)) => {
                            if is_paused {
                                if !needs_initial_replay && !paused_overflowed {
                                    if paused_delta.len() + first_bytes.len() <= MAX_PAUSED_DELTA_BYTES {
                                        paused_delta.extend(first_bytes);
                                    } else {
                                        paused_delta.clear();
                                        paused_overflowed = true;
                                    }
                                }
                                continue;
                            }
                            // Zero-delay coalescing: drain any already-queued Output chunks up to 64 KiB
                            // into a single WebSocket binary frame (0ms added latency on single-key echo!).
                            let mut batch = first_bytes;
                            let mut saw_exit = false;
                            let mut saw_shell_ready = false;
                            while batch.len() < 65_536 {
                                match out_rx.try_recv() {
                                    Ok(PtyEvent::Output(more)) => {
                                        batch.extend_from_slice(&more);
                                    }
                                    Ok(PtyEvent::ClaudeState(st, claude_active)) => {
                                        pending_claude_state = Some((st, claude_active));
                                    }
                                    Ok(PtyEvent::CwdChanged(cwd_val)) => {
                                        pending_cwd = Some(cwd_val);
                                    }
                                    Ok(PtyEvent::ShellReady) => {
                                        saw_shell_ready = true;
                                    }
                                    Ok(PtyEvent::Exited) => {
                                        saw_exit = true;
                                        break;
                                    }
                                    Err(broadcast::error::TryRecvError::Lagged(_)) => continue,
                                    Err(broadcast::error::TryRecvError::Empty)
                                    | Err(broadcast::error::TryRecvError::Closed) => break,
                                }
                            }
                            if ws_sender.send(Message::Binary(batch)).await.is_err() {
                                break;
                            }
                            if saw_shell_ready && !sent_shell_ready {
                                sent_shell_ready = true;
                                if ws_sender
                                    .send(Message::Text(r#"{"type":"shell_ready"}"#.to_string()))
                                    .await
                                    .is_err()
                                {
                                    break;
                                }
                            }
                            if saw_exit {
                                let _ = ws_sender
                                    .send(Message::Text(r#"{"type":"exit","code":0}"#.to_string()))
                                    .await;
                                let _ = ws_sender.close().await;
                                break;
                            }
                        }
                        Ok(PtyEvent::ClaudeState(st, claude_active)) => {
                            let payload = serde_json::json!({
                                "type": "claude_state",
                                "state": st.as_str(),
                                "claudeActive": claude_active,
                            })
                            .to_string();
                            if ws_sender.send(Message::Text(payload)).await.is_err() {
                                break;
                            }
                        }
                        Ok(PtyEvent::CwdChanged(cwd_val)) => {
                            let payload = build_cwd_ws_json("cwd", &cwd_val).to_string();
                            if ws_sender.send(Message::Text(payload)).await.is_err() {
                                break;
                            }
                        }
                        Ok(PtyEvent::ShellReady) => {
                            if !sent_shell_ready {
                                sent_shell_ready = true;
                                if ws_sender
                                    .send(Message::Text(r#"{"type":"shell_ready"}"#.to_string()))
                                    .await
                                    .is_err()
                                {
                                    break;
                                }
                            }
                        }
                        Ok(PtyEvent::Exited) => {
                            let _ = ws_sender
                                .send(Message::Text(r#"{"type":"exit","code":0}"#.to_string()))
                                .await;
                            let _ = ws_sender.close().await;
                            break;
                        }
                        Err(broadcast::error::RecvError::Lagged(_)) => {
                            if is_paused {
                                paused_delta.clear();
                                paused_overflowed = true;
                            }
                            if !sent_shell_ready && sess_for_send.is_shell_ready() {
                                sent_shell_ready = true;
                                if ws_sender
                                    .send(Message::Text(r#"{"type":"shell_ready"}"#.to_string()))
                                    .await
                                    .is_err()
                                {
                                    break;
                                }
                            }
                            if !is_paused {
                                // Recover cleanly from extreme output burst (>16 MiB) by syncing latest ring buffer
                                let snap: Vec<u8> = sess_for_send
                                    .history
                                    .lock()
                                    .map(|g| collect_sanitized_history(&g))
                                    .unwrap_or_default();
                                let sync_msg = serde_json::json!({
                                    "type": "sync_reset",
                                    "hasReplay": !snap.is_empty(),
                                })
                                .to_string();
                                if ws_sender.send(Message::Text(sync_msg)).await.is_err() {
                                    break;
                                }
                                if !snap.is_empty()
                                    && ws_sender.send(Message::Binary(snap)).await.is_err()
                                {
                                    break;
                                }
                                if sess_for_send.in_alt_screen_fast.load(Ordering::Relaxed) {
                                    sess_for_send.nudge_sigwinch();
                                }
                            }
                        }
                        Err(broadcast::error::RecvError::Closed) => break,
                    }
                }

                _ = tokio::time::sleep(Duration::from_millis(90)), if !sent_shell_ready => {
                    if sess_for_send.is_shell_ready() || sess_for_send.evaluate_shell_ready(None) {
                        sent_shell_ready = true;
                        if ws_sender
                            .send(Message::Text(r#"{"type":"shell_ready"}"#.to_string()))
                            .await
                            .is_err()
                        {
                            break;
                        }
                    }
                }

                _ = ping_interval.tick() => {
                    if ws_sender.send(Message::Ping(Vec::new())).await.is_err() {
                        break;
                    }
                }
            }
        }
    });

    while let Some(Ok(msg)) = ws_receiver.next().await {
        match msg {
            Message::Binary(bin) => {
                if bin.len() <= 16_384
                    && session.in_alt_screen_fast.load(Ordering::Relaxed)
                    && !session.claude_alive_fast.load(Ordering::Relaxed)
                    && !session.busy_fast.load(Ordering::Relaxed)
                    && !bin.contains(&0x03)
                {
                    session.write_input_owned(bin);
                } else {
                    session.on_user_input(&bin, &instabox_mgr);
                    session.write_input_owned(bin);
                }
            }
            Message::Text(txt) => {
                if let Ok(parsed) = serde_json::from_str::<PtyClientMsg>(&txt) {
                    match parsed {
                        PtyClientMsg::Input { data } => {
                            let bytes = data.as_bytes();
                            session.write_input(bytes);
                            session.on_user_input(bytes, &instabox_mgr);
                        }
                        PtyClientMsg::Resize { cols, rows } => {
                            let safe_rows = rows.max(2);
                            let safe_cols = cols.max(4);
                            let changed = if let Ok(mut d) = session.last_dims.lock() {
                                if *d == (safe_cols, safe_rows) {
                                    false
                                } else {
                                    *d = (safe_cols, safe_rows);
                                    true
                                }
                            } else {
                                true
                            };
                            if changed {
                                if let Ok(mut tr) = session.claude_tracker.lock() {
                                    tr.note_resize(Instant::now());
                                }
                                if let Ok(m) = session.master.lock() {
                                    let _ = m.resize(PtySize {
                                        rows: safe_rows,
                                        cols: safe_cols,
                                        pixel_width: 0,
                                        pixel_height: 0,
                                    });
                                }
                            }
                        }
                        PtyClientMsg::Pause { paused } => {
                            let _ = pause_tx.send(paused);
                        }
                        PtyClientMsg::SyncCwd { cwd: synced_cwd } => {
                            if let Some((box_name, rpath)) = parse_instabox_spec(&synced_cwd) {
                                if let Ok(mut tr) = session.claude_tracker.lock() {
                                    if !tr.dedicated_instabox && tr.active_instabox.is_none() {
                                        let home = instabox_mgr.known_home_for_box(&box_name);
                                        tr.enter_instabox(box_name.clone(), home);
                                    }
                                    tr.saw_remote_prompt = true;
                                    session
                                        .in_instabox_fast
                                        .store(tr.active_instabox.is_some(), Ordering::Relaxed);
                                }
                                session.update_cwd_str(format_instabox_uri(&box_name, &rpath));
                            }
                        }
                        PtyClientMsg::SetTaskMeta { task_meta } => {
                            session.set_task_meta(task_meta);
                        }
                        PtyClientMsg::Ping => {
                            let _ = ctrl_tx.send("pong");
                        }
                        PtyClientMsg::Sync => {
                            let _ = ctrl_tx.send("sync");
                        }
                    }
                }
            }
            Message::Ping(_) | Message::Pong(_) => {}
            Message::Close(_) => break,
        }
    }

    // Disconnect WebSocket ONLY; keep the underlying PTY process alive in PtyManager!
    send_task.abort();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_instabox_ssh_command_variations() {
        assert_eq!(
            parse_instabox_ssh_command("instabox ssh debian"),
            Some("debian".to_string())
        );
        assert_eq!(
            parse_instabox_ssh_command("npx instabox@latest ssh --org myteam work-1"),
            Some("work-1".to_string())
        );
        assert_eq!(
            parse_instabox_ssh_command("node /home/user/.local/bin/instabox ssh m_abc123"),
            Some("m_abc123".to_string())
        );
        assert_eq!(
            parse_instabox_ssh_command("cd ~/code && instabox ssh debian"),
            Some("debian".to_string())
        );
        // One-shot command after `--` must NOT be treated as an interactive SSH session
        assert_eq!(
            parse_instabox_ssh_command("instabox ssh debian -- ls -la"),
            None
        );
    }

    #[test]
    fn tracks_remote_instabox_osc_cwd_and_exit_back_to_local() {
        let now = Instant::now();
        let mut tr = ClaudeTracker::new(None, "/data/home".to_string(), None);
        tr.local_hostname = "daniel-laptop".to_string();

        // 1. Local WSL prompt records local_host_ident ("daniel@daniel-laptop")
        tr.ingest_output(b"\x1b]0;daniel@daniel-laptop: ~/projects\x07", now);
        assert_eq!(tr.local_host_ident.as_deref(), Some("daniel@daniel-laptop"));
        let _ = tr.pending_osc_cwd.take();

        // 2. User runs `instabox ssh debian` via Up-arrow history / Tab completion (NO enter_instabox call!)
        //    and remote Oh-My-Zsh inside `debian` emits `\e]2;user@instabox-debian:~/code/corvex\a` (NO space after `:`)!
        tr.ingest_output(b"\x1b]2;user@instabox-debian:~/code/corvex\x07", now);
        assert_eq!(tr.active_instabox.as_deref(), Some("debian"));
        assert_eq!(
            tr.pending_osc_cwd.take().as_deref(),
            Some("instabox://debian/data/home/code/corvex")
        );
        assert!(tr.saw_remote_prompt);

        // 3. `sudo -i` inside `debian` (`root@instabox-debian:~`) stays inside `debian`
        tr.ingest_output(b"\x1b]0;root@instabox-debian: ~\x07", now);
        assert_eq!(tr.active_instabox.as_deref(), Some("debian"));
        assert_eq!(
            tr.pending_osc_cwd.take().as_deref(),
            Some("instabox://debian/root")
        );

        // 4. User exits SSH back to local prompt `daniel@daniel-laptop:~/projects`
        tr.ingest_output(b"\x1b]2;daniel@daniel-laptop:~/projects\x07", now);
        assert_eq!(tr.active_instabox, None);
    }

    #[test]
    fn detects_preexec_osc_title_for_custom_hostname_box() {
        let now = Instant::now();
        let mut tr = ClaudeTracker::new(None, "/data/home".to_string(), None);
        tr.local_hostname = "my-pc".to_string();

        // Local Oh-My-Zsh `preexec` emits `\e]2;instabox ssh workbox\a`
        tr.ingest_output(b"\x1b]2;instabox ssh workbox\x07", now);
        assert_eq!(tr.active_instabox.as_deref(), Some("workbox"));
        assert_eq!(
            tr.pending_osc_cwd.take().as_deref(),
            Some("instabox://workbox/data/home")
        );
    }

    #[test]
    fn detects_windows_conpty_clobbered_agnoster_prompt_and_short_osc_cd() {
        let now = Instant::now();
        let mut tr = ClaudeTracker::new(None, "/data/home".to_string(), None);
        tr.local_hostname = "DESKTOP-WIN11".to_string();

        // Simulate exact Windows ConPTY output when Oh-My-Zsh `agnoster` runs inside `instabox ssh debian`:
        // ConPTY overwrote `\e]2;user@instabox-debian:~/code\a` with `\e]1;~/code\a` -> `\e]0;~/code\a`,
        // followed by visible prompt `\e[10;1H\e[39m user@instabox-debian \e[44m ~/code  `!
        let conpty_chunk =
            "\x1b]0;~/code\x07\x1b[10;1H\x1b[39m\x1b[40m user@instabox-debian \x1b[44m\x1b[30m\u{e0b0}\x1b[30m ~/code \x1b[49m\x1b[34m\u{e0b0}\x1b[39m ";
        tr.ingest_output(conpty_chunk.as_bytes(), now);
        assert_eq!(tr.active_instabox.as_deref(), Some("debian"));
        assert_eq!(
            tr.pending_osc_cwd.take().as_deref(),
            Some("instabox://debian/data/home/code")
        );

        // User runs `cd mdv`: ConPTY emits `\e]0;~/code/mdv\a`
        tr.ingest_output(b"\x1b]0;~/code/mdv\x07", now);
        assert_eq!(
            tr.pending_osc_cwd.take().as_deref(),
            Some("instabox://debian/data/home/code/mdv")
        );

        // User exits SSH back to PowerShell `PS C:\Users\daniel\code>`
        tr.ingest_output(b"\r\nConnection to ssh.instabox.sh closed.\r\n", now);
        assert_eq!(tr.active_instabox, None);
    }

    #[test]
    fn parses_lxss_registry_and_wsl_verbose_distros() {
        let reg_sample = r#"
HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Lxss
    DefaultDistribution    REG_SZ    {b2222222-2222-2222-2222-222222222222}

HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Lxss\{a1111111-1111-1111-1111-111111111111}
    State    REG_DWORD    0x1
    DistributionName    REG_SZ    Ubuntu-22.04
    Version    REG_DWORD    0x2

HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Lxss\{b2222222-2222-2222-2222-222222222222}
    State    REG_DWORD    0x1
    DistributionName    REG_SZ    Ubuntu-24.04
    Version    REG_DWORD    0x2

HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Lxss\{c3333333-3333-3333-3333-333333333333}
    State    REG_DWORD    0x1
    DistributionName    REG_SZ    docker-desktop-data
    Version    REG_DWORD    0x2
"#;
        let distros = parse_lxss_reg_query(reg_sample);
        assert_eq!(
            distros,
            vec![
                WslDistroInfo {
                    name: "Ubuntu-24.04".to_string(),
                    is_default: true,
                    version: 2,
                },
                WslDistroInfo {
                    name: "Ubuntu-22.04".to_string(),
                    is_default: false,
                    version: 2,
                },
            ]
        );

        // User chooses Ubuntu-22.04 even though Ubuntu-24.04 is Windows default
        assert_eq!(
            resolve_effective_wsl_distro(None, "ubuntu-22.04", &distros).as_deref(),
            Some("Ubuntu-22.04")
        );
        assert_eq!(
            resolve_effective_wsl_distro(None, "", &distros).as_deref(),
            Some("Ubuntu-24.04")
        );
        // Uninstalled configured distro falls back cleanly to installed default
        assert_eq!(
            resolve_effective_wsl_distro(None, "Debian-Old", &distros).as_deref(),
            Some("Ubuntu-24.04")
        );

        assert_eq!(
            resolve_target_wsl_distro(Some("Ubuntu-22.04"), Some("Ubuntu-24.04"), &distros)
                .as_deref(),
            Some("Ubuntu-22.04")
        );
        assert_eq!(
            resolve_target_wsl_distro(None, Some("Ubuntu-22.04"), &distros).as_deref(),
            Some("Ubuntu-22.04")
        );

        // Also test UTF-16LE `wsl.exe -l -v` output (localized Spanish header)
        let wsl_text = "  NOMBRE                   ESTADO          VERSIÓN\r\n* Ubuntu-24.04             Running         2\r\n  Ubuntu-22.04             Stopped         2\r\n  docker-desktop           Stopped         2\r\n";
        let mut utf16_bytes = vec![0xFFu8, 0xFEu8];
        for u in wsl_text.encode_utf16() {
            utf16_bytes.extend_from_slice(&u.to_le_bytes());
        }
        let decoded = decode_wsl_output(&utf16_bytes);
        let parsed_verbose = parse_wsl_list_verbose(&decoded);
        assert_eq!(parsed_verbose, distros);
    }

    #[test]
    fn tracks_background_shell_commands_and_claude_subcommands() {
        let t0 = Instant::now();
        let mut tr = ClaudeTracker::new(None, "/data/home".to_string(), Some("Ubuntu-22.04".to_string()));
        tr.local_hostname = "DESKTOP-WIN".to_string();

        // 1. Initial prompt -> idle
        tr.ingest_output(b"\x1b]0;daniel@DESKTOP-WIN: ~/code\x07daniel@DESKTOP-WIN:~/code$ ", t0);
        assert_eq!(tr.evaluate(t0), ClaudeState::None);

        // 2. Submit long-running command (`cargo build --release`) -> silent after 450ms still Working!
        let t1 = t0 + Duration::from_millis(500);
        tr.note_command_submitted("cargo build --release", t1);
        tr.ingest_input(b"\r", t1);
        assert_eq!(tr.evaluate(t1 + Duration::from_millis(100)), ClaudeState::None); // <320ms debounce
        assert_eq!(tr.evaluate(t1 + Duration::from_millis(450)), ClaudeState::Working);
        // Still working after 8 seconds of silent linking!
        assert_eq!(tr.evaluate(t1 + Duration::from_secs(8)), ClaudeState::Working);

        // 3. Command finishes and shell prompt returns -> immediately back to None!
        let t2 = t1 + Duration::from_secs(9);
        tr.ingest_output(b"\r\nFinished release\r\n\x1b]0;daniel@DESKTOP-WIN: ~/code\x07daniel@DESKTOP-WIN:~/code$ ", t2);
        assert_eq!(tr.evaluate(t2), ClaudeState::None);

        // 4. Claude Code spinner active -> subcommand emits ConPTY tab title `\x1b]0;~/code\x07` -> stays Working!
        let t3 = t2 + Duration::from_secs(1);
        tr.ingest_output("\x1b]0;\u{280b} Claude working\x07".as_bytes(), t3);
        assert_eq!(tr.evaluate(t3 + Duration::from_secs(2)), ClaudeState::Working);
        tr.ingest_output(b"\x1b]0;~/code\x07Running tests...\r\n", t3 + Duration::from_secs(4));
        assert_eq!(tr.evaluate(t3 + Duration::from_secs(10)), ClaudeState::Working);

        // 5. Claude finishes turn -> '✳' -> Waiting; then exits back to prompt -> None!
        let t4 = t3 + Duration::from_secs(12);
        tr.ingest_output("\x1b]0;\u{2733} Claude Code\x07".as_bytes(), t4);
        assert_eq!(tr.evaluate(t4 + Duration::from_secs(1)), ClaudeState::Waiting);
        tr.ingest_output(b"\x1b]0;daniel@DESKTOP-WIN: ~/code\x07daniel@DESKTOP-WIN:~/code$ ", t4 + Duration::from_secs(2));
        assert_eq!(tr.evaluate(t4 + Duration::from_secs(2)), ClaudeState::None);

        // 6. Interactive `[y/N]` prompt while command is running -> Waiting!
        let t5 = t4 + Duration::from_secs(3);
        tr.note_command_submitted("sudo apt upgrade", t5);
        tr.ingest_input(b"\r", t5);
        tr.ingest_output(b"Do you want to continue? [Y/n] ", t5 + Duration::from_millis(200));
        assert_eq!(tr.evaluate(t5 + Duration::from_millis(900)), ClaudeState::Waiting);
    }

    #[test]
    fn no_flicker_when_agent_runs_secondary_task_or_subagent() {
        let t0 = Instant::now();
        let mut tr = ClaudeTracker::new(None, "/data/home".to_string(), Some("Ubuntu-22.04".to_string()));
        // Ensure past the 950ms shell boot window
        let base = t0 + Duration::from_secs(2);

        // 1. Agent finishes outer header with '✳' (`Waiting`), followed 40ms later by 1 footer redraw:
        //    must NOT falsely bounce from Waiting -> Working!
        tr.ingest_output("\x1b]0;\u{2733} Claude Code\x07".as_bytes(), base);
        assert_eq!(tr.evaluate(base + Duration::from_millis(1300)), ClaudeState::Waiting);
        tr.ingest_output(
            b"\x1b[20;1H  ? for shortcuts                                  0 tokens",
            base + Duration::from_millis(1350),
        );
        assert_eq!(tr.evaluate(base + Duration::from_millis(1400)), ClaudeState::Waiting);

        // 2. Now a secondary task / background subagent runs in the body (`⠋ Task(Explore repo)...`)
        //    even while the outer window title remains '✳'!
        let t_sub = base + Duration::from_secs(3);
        tr.ingest_output(
            "\r\n\u{280b} Running Task(Explore codebase) · 2s · 1.4k tokens".as_bytes(),
            t_sub,
        );
        // Must stay solidly `Working` at monitor ticks (+450ms, +900ms, +2500ms, +5000ms) with ZERO Waiting flickers!
        assert_eq!(tr.evaluate(t_sub + Duration::from_millis(50)), ClaudeState::Working);
        assert_eq!(tr.evaluate(t_sub + Duration::from_millis(450)), ClaudeState::Working);
        assert_eq!(tr.evaluate(t_sub + Duration::from_millis(900)), ClaudeState::Working);
        assert_eq!(tr.evaluate(t_sub + Duration::from_millis(2500)), ClaudeState::Working);
        assert_eq!(tr.evaluate(t_sub + Duration::from_millis(5000)), ClaudeState::Working);

        // Interleaved parent '✳' title while subagent spinner was just active < 1.5s ago must NOT flip to Waiting!
        let t_sub2 = t_sub + Duration::from_secs(5);
        tr.ingest_output("\r\u{2819} Running Task(Explore codebase) · 7s".as_bytes(), t_sub2);
        tr.ingest_output("\x1b]0;\u{2733} Claude Code\x07".as_bytes(), t_sub2 + Duration::from_millis(400));
        assert_eq!(tr.evaluate(t_sub2 + Duration::from_millis(850)), ClaudeState::Working);
        assert_eq!(tr.evaluate(t_sub2 + Duration::from_millis(3500)), ClaudeState::Working);

        // 3. Secondary task finishes completely and stays silent > 6.5s -> settles cleanly into Waiting!
        assert_eq!(tr.evaluate(t_sub2 + Duration::from_secs(8)), ClaudeState::Waiting);
    }

    #[test]
    fn standby_pty_pool_prewarms_and_claims_instantly() {
        let (reload_tx, _) = broadcast::channel::<String>(8);
        let ibx_mgr = Arc::new(InstaboxManager::new(reload_tx));
        let pty_mgr = Arc::new(PtyManager::default());
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

        // 1. Cold spawn of first terminal triggers background pre-warm
        let (_, reattached_1, send_hist_1) = pty_mgr
            .get_or_create("term-test-1", cwd.clone(), 90, 26, TaskPtyEnv::default(), &ibx_mgr)
            .expect("first terminal should spawn");
        assert!(!reattached_1);
        assert!(!send_hist_1);

        // Wait briefly for the background standby shell to pre-spawn
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            let has_warm = pty_mgr
                .standby_pool
                .lock()
                .map(|p| !p.is_empty())
                .unwrap_or(false);
            if has_warm {
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
        }

        // 2. Second terminal (split) claims the pre-warmed standby shell in < 5ms!
        let split_start = Instant::now();
        let (sess_2, reattached_2, send_hist_2) = pty_mgr
            .get_or_create("term-test-2", cwd.clone(), 90, 26, TaskPtyEnv::default(), &ibx_mgr)
            .expect("split terminal should claim standby");
        let split_elapsed = split_start.elapsed();

        assert!(!reattached_2);
        assert!(send_hist_2, "claimed standby session must send pre-buffered prompt history");
        assert_eq!(sess_2.session_id(), "term-test-2");
        assert!(
            split_elapsed < Duration::from_millis(25),
            "expected instant standby claim (<25ms), got {:?}",
            split_elapsed
        );

        // Wait for background replenishment so a ClickUp task terminal can also claim instantly!
        let deadline_task = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline_task {
            if pty_mgr
                .standby_pool
                .lock()
                .map(|p| !p.is_empty())
                .unwrap_or(false)
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
        }

        let task_start = Instant::now();
        let (sess_task, reattached_task, send_hist_task) = pty_mgr
            .get_or_create(
                "term-task-1",
                cwd,
                90,
                26,
                TaskPtyEnv {
                    id: Some("868test".into()),
                    code: Some("DEV-101".into()),
                    name: Some("Optimize task terminal".into()),
                    url: Some("https://app.clickup.com/t/868test".into()),
                    ..Default::default()
                },
                &ibx_mgr,
            )
            .expect("ClickUp task terminal should claim standby");
        let task_elapsed = task_start.elapsed();

        assert!(!reattached_task);
        assert!(send_hist_task, "ClickUp task terminal must claim pre-warmed standby session");
        assert_eq!(sess_task.session_id(), "term-task-1");
        assert!(
            task_elapsed < Duration::from_millis(25),
            "expected instant ClickUp task terminal claim (<25ms), got {:?}",
            task_elapsed
        );

        assert!(standby_cwd_keys_match(
            &normalize_standby_cwd_key(r"C:\Users\Daniel\code"),
            &normalize_standby_cwd_key(r"\\wsl.localhost\Ubuntu-22.04\mnt\c\Users\Daniel\code")
        ));

        pty_mgr.kill_all();
    }

    #[test]
    fn strips_da1_cpr_osc_and_dcs_queries_from_replay_history() {
        let mut raw = Vec::new();
        // ConPTY / WSL startup queries that would trigger `1;2c` etc. if replayed to xterm.js:
        raw.extend_from_slice(b"\x1b[c\x1b[0c\x1b[>0c\x1b[=c\x1b[5n\x1b[6n\x1b[?6n\x1b[?2026$p\x1b[>0q\x1b[?u\x1b[18t\x05");
        raw.extend_from_slice(b"\x1b]10;?\x07\x1b]11;?\x1b\\\x1b]4;0;?\x07\x1bP$qm\x1b\\\x1bP+q544e\x1b\\");
        // Legitimate sequences (titles, CWDs, modes, cursor shape, 24-bit SGR, UTF-8 prompt) that MUST remain intact:
        let expected = b"\x1b[?2004h\x1b[2 q\x1b]0;What?\x07\x1b]9;9;\"\\\\wsl.localhost\\Ubuntu-22.04\\home\\dev\"\x07\x1b]7;file://ubuntu/home/dev\x1b\\\x1b[38;2;16;185;129m\xe2\x9e\x9c  ~/code\x1b[0m$ ";
        raw.extend_from_slice(expected);

        let cleaned = strip_terminal_queries_for_replay(&raw);
        assert_eq!(cleaned, expected);
    }

    #[test]
    fn spawns_fallback_shell_when_cwd_does_not_exist_and_evicts_slept_standby() {
        let pty_mgr = Arc::new(PtyManager::default());
        let (reload_tx, _) = broadcast::channel(4);
        let ibx_mgr = Arc::new(InstaboxManager::new(reload_tx));
        let deleted_cwd = PathBuf::from("/tmp/__mdv_nonexistent_deleted_worktree_dir_998877__");
        assert!(!deleted_cwd.exists());

        // 1. Deleted/invalid CWD must fall back cleanly to a live shell instead of returning None!
        let (sess_fb, reattached_fb, _) = pty_mgr
            .get_or_create(
                "term-deleted-cwd",
                deleted_cwd,
                90,
                26,
                TaskPtyEnv {
                    id: Some("task-del".into()),
                    code: Some("DEV-404".into()),
                    ..Default::default()
                },
                &ibx_mgr,
            )
            .expect("deleted CWD should still spawn a live fallback shell");
        assert!(!reattached_fb);
        assert!(sess_fb.check_child_alive());

        // 2. Simulate OS suspend/sleep where monotonic Instant is fresh, but wall-clock jumped >10m:
        let valid_cwd = safe_fallback_cwd();
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            if pty_mgr
                .standby_pool
                .lock()
                .map(|p| !p.is_empty())
                .unwrap_or(false)
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
        }

        if let Ok(mut pool) = pty_mgr.standby_pool.lock() {
            for entry in pool.iter_mut() {
                entry.created_wall = SystemTime::now() - (STANDBY_MAX_AGE + Duration::from_secs(60));
            }
        }

        // Next `get_or_create` must evict the stale post-sleep standby entry (`send_history == false`)!
        let (sess_post_sleep, reattached_ps, send_hist_ps) = pty_mgr
            .get_or_create(
                "term-post-sleep",
                valid_cwd,
                90,
                26,
                TaskPtyEnv::default(),
                &ibx_mgr,
            )
            .expect("post-sleep terminal must spawn fresh live shell");
        assert!(!reattached_ps);
        assert!(
            !send_hist_ps,
            "stale post-sleep standby shell must be evicted rather than claimed"
        );
        assert!(sess_post_sleep.check_child_alive());

        pty_mgr.kill_all();
    }

    #[test]
    fn alt_screen_vim_scrolling_stays_idle_and_exits_cleanly() {
        let mut tr = ClaudeTracker::new(None, "/home/dev".into(), None);
        let t0 = Instant::now();
        tr.session_created_at = t0 - Duration::from_secs(10);

        // User launches `vim src/main.rs`
        tr.note_command_submitted("vim src/main.rs", t0);
        tr.ingest_input(b"\r", t0);
        tr.ingest_output(b"\x1b[?1049h\x1b[1;1Hfn main() {}\x1b[2;1H~", t0 + Duration::from_millis(20));
        assert!(tr.in_alt_screen);

        // User scrolls `j` repeatedly 2 seconds later: interactive redraws must NOT flip state to Working!
        let tj = t0 + Duration::from_secs(2);
        tr.ingest_input(b"j", tj);
        let big_vim_frame = format!(
            "\x1b[1;1H{}\x1b[24;1H-- NORMAL --",
            "\x1b[38;2;122;162;247mlet x = 42;\x1b[0m\r\n".repeat(30)
        );
        tr.ingest_output(big_vim_frame.as_bytes(), tj + Duration::from_millis(8));
        assert!(tr.in_alt_screen);
        assert_eq!(tr.evaluate(tj + Duration::from_millis(10)), ClaudeState::None);

        // User quits Vim (`:q\r`), exiting alternate screen (`?1049l`) back to shell prompt
        let tq = tj + Duration::from_secs(1);
        tr.ingest_output(b"\x1b[?1049l\r\ndev@box:~/code$ ", tq);
        assert!(!tr.in_alt_screen);
        assert_eq!(tr.evaluate(tq + Duration::from_millis(10)), ClaudeState::None);
    }

    #[test]
    fn conpty_clear_and_precmd_osc_wait_for_visible_prompt_before_shell_ready() {
        let t0 = Instant::now();
        let mut tr = ClaudeTracker::new(
            None,
            "/data/home".to_string(),
            Some("Ubuntu-22.04".to_string()),
        );
        tr.local_hostname = "WIN11-PC".to_string();

        // 1. Windows ConPTY startup screen clear + exe window title must NOT count as printable output or prompt!
        tr.ingest_output(
            b"\x1b[2J\x1b[m\x1b[H\x1b]0;C:\\Windows\\System32\\wsl.exe\x07\x1b[?25h",
            t0,
        );
        assert!(!tr.saw_printable_output);
        assert!(!tr.saw_any_prompt);
        assert!(!tr.saw_visible_prompt_end);

        // 2. Oh-My-Zsh `precmd` emits `OSC 2;user@host:~/code` BEFORE `agnoster`/`p10k` finishes rendering prompt:
        let t1 = t0 + Duration::from_millis(200);
        tr.ingest_output(b"\x1b]2;daniel@WIN11-PC:~/code\x07", t1);
        assert!(tr.saw_any_prompt);
        assert!(!tr.saw_printable_output);
        assert!(!tr.saw_visible_prompt_end);

        // Even if `git status` inside `PROMPT` runs silently for 150ms after `precmd` OSC,
        // `saw_printable_output` is still false so we do NOT prematurely treat the shell as ready!
        let quiet_150 = (t1 + Duration::from_millis(150)).duration_since(tr.last_raw_chunk_at);
        assert!(quiet_150 >= Duration::from_millis(140));
        assert!(!tr.saw_printable_output && !tr.saw_visible_prompt_end);

        // 3. Visible resting prompt arrives (`➜  code `) -> `saw_visible_prompt_end` becomes true immediately!
        let t2 = t1 + Duration::from_millis(185);
        tr.ingest_output("\x1b[32m\u{279c}\x1b[0m  code ".as_bytes(), t2);
        assert!(tr.saw_printable_output);
        assert!(tr.saw_visible_prompt_end);

        // 4. Retarget marker `__mdv_rt__` resets readiness cleanly and strips from replay history:
        tr.reset_for_retarget(t2 + Duration::from_millis(10), false);
        assert!(!tr.saw_any_prompt);
        assert!(!tr.saw_visible_prompt_end);
        assert!(!tr.saw_printable_output);

        let cleaned = strip_terminal_queries_for_replay(b"\x1b]0;__mdv_rt__\x07prompt$ ");
        assert_eq!(cleaned, b"prompt$ ");

        let ps_cmd = format_powershell_retarget_command(
            r"C:\Users\O'Neil\code",
            &TaskPtyEnv {
                code: Some("DEV-99".into()),
                ..Default::default()
            },
        );
        assert!(ps_cmd.starts_with(" $env:CLICKUP_TASK_CODE='DEV-99'; Set-Location -LiteralPath 'C:\\Users\\O''Neil\\code'"));
        assert!(ps_cmd.contains("__mdv_rt__"));
    }

    #[test]
    fn standby_tier2_retargets_novel_cwd_invisibly_and_signals_shell_ready() {
        let (reload_tx, _) = broadcast::channel::<String>(8);
        let ibx_mgr = Arc::new(InstaboxManager::new(reload_tx));
        let pty_mgr = Arc::new(PtyManager::default());

        let base_tmp = std::env::temp_dir().join(format!("__mdv_rt_test_{}__", std::process::id()));
        let dir_a = base_tmp.join("workspace_root");
        let dir_b = base_tmp.join("worktree_dev_42");
        let _ = std::fs::create_dir_all(&dir_a);
        let _ = std::fs::create_dir_all(&dir_b);

        pty_mgr.set_primary_prewarm_target(dir_a.clone(), None);
        pty_mgr.schedule_prewarm(
            dir_a.clone(),
            None,
            90,
            26,
            Arc::clone(&ibx_mgr),
            Duration::ZERO,
        );

        // Wait until at least 1 standby shell in `dir_a` reaches `is_shell_ready()`
        let deadline = Instant::now() + Duration::from_secs(4);
        while Instant::now() < deadline {
            let ready = pty_mgr
                .standby_pool
                .lock()
                .map(|p| p.iter().any(|e| e.session.is_shell_ready()))
                .unwrap_or(false);
            if ready {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }

        // Claim for a brand-new worktree directory `dir_b` that was NEVER pre-warmed!
        let claim_start = Instant::now();
        let (sess_wt, reattached, send_hist) = pty_mgr
            .get_or_create(
                "term-wt-42",
                dir_b.clone(),
                90,
                26,
                TaskPtyEnv {
                    id: Some("task42".into()),
                    code: Some("DEV-42".into()),
                    ..Default::default()
                },
                &ibx_mgr,
            )
            .expect("worktree terminal should claim standby via Tier-2 retarget");
        let claim_elapsed = claim_start.elapsed();

        assert!(!reattached);
        assert!(!send_hist, "Tier-2 retarget suppresses stale dir_a history");
        assert!(sess_wt.was_standby.load(Ordering::Acquire));
        assert!(
            claim_elapsed < Duration::from_millis(25),
            "Tier-2 standby claim should be instantaneous (<25ms), got {:?}",
            claim_elapsed
        );

        // Wait for retarget `cd` + `__mdv_rt__` marker + new prompt -> `is_shell_ready()`
        let ready_deadline = Instant::now() + Duration::from_secs(4);
        while Instant::now() < ready_deadline && !sess_wt.is_shell_ready() {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(
            sess_wt.is_shell_ready(),
            "retargeted shell must become shell_ready after landing in dir_b"
        );

        // Verify the echoed `cd` / `__mdv_rt__` command was completely suppressed from history
        let hist_bytes: Vec<u8> = sess_wt
            .history
            .lock()
            .map(|h| h.iter().copied().collect())
            .unwrap_or_default();
        let hist_text = String::from_utf8_lossy(&hist_bytes);
        assert!(
            !hist_text.contains("__mdv_rt__") && !hist_text.contains("CLICKUP_TASK_CODE"),
            "internal retarget command leaked into visible terminal history: {:?}",
            hist_text
        );

        // Verify shell actually landed in `dir_b` and received `CLICKUP_TASK_CODE`
        sess_wt.write_input(b" printf 'CWD=%s|CODE=%s\\n' \"$PWD\" \"$CLICKUP_TASK_CODE\"\r");
        let verify_deadline = Instant::now() + Duration::from_secs(3);
        let expected_needle = format!("CWD={}|CODE=DEV-42", dir_b.to_string_lossy());
        let mut verified = false;
        while Instant::now() < verify_deadline {
            let cur_hist: Vec<u8> = sess_wt
                .history
                .lock()
                .map(|h| h.iter().copied().collect())
                .unwrap_or_default();
            if String::from_utf8_lossy(&cur_hist).contains(&expected_needle) {
                verified = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(verified, "shell should be in {:?} with CLICKUP_TASK_CODE=DEV-42", dir_b);

        pty_mgr.kill_all();
        let _ = std::fs::remove_dir_all(&base_tmp);
    }

    #[test]
    fn primary_workspace_standby_survives_many_transient_cd_prewarms() {
        let (reload_tx, _) = broadcast::channel::<String>(8);
        let ibx_mgr = Arc::new(InstaboxManager::new(reload_tx));
        let pty_mgr = Arc::new(PtyManager::default());

        let base_tmp = std::env::temp_dir().join(format!("__mdv_prim_test_{}__", std::process::id()));
        let primary_dir = base_tmp.join("primary_ws");
        let _ = std::fs::create_dir_all(&primary_dir);

        pty_mgr.set_primary_prewarm_target(primary_dir.clone(), None);
        pty_mgr.schedule_prewarm(
            primary_dir.clone(),
            None,
            90,
            26,
            Arc::clone(&ibx_mgr),
            Duration::ZERO,
        );

        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            if pty_mgr
                .standby_pool
                .lock()
                .map(|p| !p.is_empty())
                .unwrap_or(false)
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }

        // Prewarm 10 transient directories (exceeding STANDBY_POOL_MAX = 8):
        for idx in 0..10 {
            let sub = base_tmp.join(format!("sub_{}", idx));
            let _ = std::fs::create_dir_all(&sub);
            pty_mgr.schedule_prewarm(
                sub,
                None,
                90,
                26,
                Arc::clone(&ibx_mgr),
                Duration::ZERO,
            );
            std::thread::sleep(Duration::from_millis(30));
        }

        let settle = Instant::now() + Duration::from_millis(600);
        while Instant::now() < settle {
            if pty_mgr
                .prewarm_inflight
                .lock()
                .map(|s| s.is_empty())
                .unwrap_or(true)
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
        }

        // Primary workspace directory must STILL hit Tier-1 (`send_history == true`) without having been evicted!
        let (_, reattached, send_hist) = pty_mgr
            .get_or_create(
                "term-primary-clickup",
                primary_dir.clone(),
                90,
                26,
                TaskPtyEnv::default(),
                &ibx_mgr,
            )
            .expect("primary workspace terminal should claim Tier-1 standby");
        assert!(!reattached);
        assert!(
            send_hist,
            "primary workspace_dir standby shell must be protected from eviction by transient cd prewarms"
        );

        pty_mgr.kill_all();
        let _ = std::fs::remove_dir_all(&base_tmp);
    }

    #[test]
    fn strips_synchronized_output_fences_from_replay_without_touching_alt_screen_or_paste() {
        let raw = b"\x1b[?1049h\x1b[?2004h\x1b[?2026hHello Claude\x1b[?25h";
        let cleaned = strip_terminal_queries_for_replay(raw);
        assert_eq!(cleaned, b"\x1b[?1049h\x1b[?2004hHello Claude\x1b[?25h");

        let closed = b"\x1b[?2026hFrame\x1b[?2026l";
        assert_eq!(strip_terminal_queries_for_replay(closed), b"Frame");
    }

    #[test]
    fn parses_claude_shell_commands_and_resets_agent_state_on_authoritative_prompt() {
        assert_eq!(
            parse_claude_shell_command("claude"),
            Some((None, false))
        );
        assert_eq!(
            parse_claude_shell_command(r#"claude "Contexto tarea DEV-101""#),
            Some((None, false))
        );
        assert_eq!(
            parse_claude_shell_command(r#"cd -- '/home/dev/repo' && claude --resume "af25739e-8572""#),
            Some((Some("af25739e-8572".to_string()), false))
        );
        assert_eq!(
            parse_claude_shell_command("FOO=1 npx -y @anthropic-ai/claude-code -c"),
            Some((None, true))
        );
        assert_eq!(parse_claude_shell_command("claude --version"), None);
        assert_eq!(parse_claude_shell_command(r#"claude -p "quick print""#), None);
        assert_eq!(parse_claude_shell_command("claude mcp list"), None);
        assert_eq!(parse_claude_shell_command("npm run dev"), None);

        let t0 = Instant::now();
        let mut tr = ClaudeTracker::new(None, "/Users/dev".into(), None);

        // 1. Generic `npm run dev` marks Working for UI pill, but `is_claude_agent()` MUST stay false!
        tr.note_command_submitted("npm run dev", t0);
        tr.ingest_input(b"\r", t0);
        assert_eq!(tr.evaluate(t0 + Duration::from_millis(500)), ClaudeState::Working);
        assert!(!tr.is_claude_agent());
        // macOS Zsh OSC 7 prompt returns -> idle
        tr.ingest_output(b"\x1b]7;file://MacBook-Pro.local/Users/dev/project\x07% ", t0 + Duration::from_secs(1));
        assert_eq!(tr.evaluate(t0 + Duration::from_secs(1)), ClaudeState::None);

        // 2. Claude Code starts on macOS / Windows WSL (`proc_claude_alive == false`)
        let t1 = t0 + Duration::from_secs(2);
        tr.cli_claude_active = true;
        tr.ingest_output("\x1b]0;\u{2733} Claude Code\x07".as_bytes(), t1);
        assert!(tr.is_claude_agent());
        assert_eq!(tr.evaluate(t1 + Duration::from_secs(2)), ClaudeState::Waiting);

        // Claude TUI renders `> ` prompt or code block ending in `$`: MUST NOT clear `is_claude_agent()`!
        tr.ingest_output(b"\r\n> ", t1 + Duration::from_secs(3));
        assert!(tr.is_claude_agent());
        assert_eq!(tr.evaluate(t1 + Duration::from_secs(3)), ClaudeState::Waiting);

        // 3. User exits Claude (`/exit`), macOS Zsh emits OSC 7 (or OSC 133;A / user@host:dir):
        //    MUST cleanly reset `is_claude_agent()` to false and `ClaudeState` to `None`!
        let t2 = t1 + Duration::from_secs(5);
        tr.ingest_output(b"\x1b]7;file://MacBook-Pro.local/Users/dev/project\x07", t2);
        assert!(!tr.is_claude_agent());
        assert_eq!(tr.evaluate(t2), ClaudeState::None);
    }

    #[test]
    fn keychain_passphrase_startup_never_leaks_retarget_or_premature_shell_ready() {
        // Part 1: `.bashrc` running `keychain` -> `Waiting 5 seconds for lock...` -> `Enter passphrase for ...:`
        let t0 = Instant::now();
        let mut tr = ClaudeTracker::new(None, "/home/daniel".into(), Some("Ubuntu".into()));
        tr.ingest_output(
            b"\r\n * keychain 2.8.5 ~ http://www.funtoo.org\r\n * Waiting 5 seconds for lock...\r\n",
            t0,
        );
        assert!(tr.saw_printable_output);
        assert!(!tr.saw_any_prompt);
        assert!(!tr.saw_visible_prompt_end);

        // Next `keychain` / `ssh-add` prompts for passphrase while `shell_cmd_running == false`
        let t1 = t0 + Duration::from_secs(5);
        tr.ingest_output(
            b" * Found existing ssh-agent: 1718\r\n\r\nEnter passphrase for /home/daniel/.ssh/id_rsa: ",
            t1,
        );
        assert!(
            tr.awaiting_interactive_input,
            "startup `Enter passphrase` prompt must mark `awaiting_interactive_input`"
        );
        assert!(!tr.saw_visible_prompt_end);

        // User submits passphrase -> real prompt appears -> `awaiting_interactive_input` clears and prompt is ready!
        let t2 = t1 + Duration::from_secs(4);
        tr.ingest_input(b"my-passphrase\r", t2);
        assert!(!tr.awaiting_interactive_input);
        tr.ingest_output(b"\r\ndaniel@wsl:~/Fintree$ ", t2 + Duration::from_millis(40));
        assert!(tr.saw_visible_prompt_end);
        assert!(!tr.awaiting_interactive_input);

        // Part 2: An unready standby shell in `standby_pool` (simulating `.bashrc` still blocked in `keychain`)
        // MUST NOT be claimed via Tier-2 retarget when opening a ClickUp task worktree terminal!
        let (reload_tx, _) = broadcast::channel::<String>(8);
        let ibx_mgr = Arc::new(InstaboxManager::new(reload_tx));
        let pty_mgr = Arc::new(PtyManager::default());

        let base_tmp = std::env::temp_dir().join(format!("__mdv_kc_test_{}__", std::process::id()));
        let dir_a = base_tmp.join("Fintree");
        let dir_wt = base_tmp.join("worktree_DEV_4444");
        let _ = std::fs::create_dir_all(&dir_a);
        let _ = std::fs::create_dir_all(&dir_wt);

        // Insert a standby shell whose `shell_ready` is explicitly `false` (still inside `.bashrc` / `keychain`)
        let unready_standby = pty_mgr
            .spawn_raw_session(
                "__standby_kc",
                true,
                dir_a.clone(),
                90,
                26,
                TaskPtyEnv::default(),
                &ibx_mgr,
            )
            .expect("spawn standby");
        unready_standby.shell_ready.store(false, Ordering::SeqCst);
        if let Ok(mut tr_sb) = unready_standby.claude_tracker.lock() {
            tr_sb.awaiting_interactive_input = true;
        }
        if let Ok(mut pool) = pty_mgr.standby_pool.lock() {
            pool.push(StandbyEntry {
                session: Arc::clone(&unready_standby),
                spawn_cwd: dir_a.clone(),
                spawn_wsl: None,
                spawn_cwd_key: normalize_standby_cwd_key(&dir_a.to_string_lossy()),
                distro_key: predict_standby_distro_key(&dir_a, None),
                created_at: Instant::now(),
                created_wall: SystemTime::now(),
            });
        }

        // Open ClickUp task terminal `DEV-4444` in `dir_wt`: must spawn directly via OS `cwd` + `env`,
        // NEVER claiming the unready standby shell and NEVER injecting `export ... __mdv_rt__`!
        let (sess_task, reattached, _) = pty_mgr
            .get_or_create(
                "term-dev-4444",
                dir_wt.clone(),
                90,
                26,
                TaskPtyEnv {
                    id: Some("86e30erzx".into()),
                    code: Some("DEV-4444".into()),
                    name: Some("Multiple agrupacion BancoCategoria MFO".into()),
                    url: Some("https://app.clickup.com/t/86e30erzx".into()),
                    ..Default::default()
                },
                &ibx_mgr,
            )
            .expect("task terminal should spawn directly");
        assert!(!reattached);
        assert!(
            !sess_task.was_standby.load(Ordering::Acquire),
            "must NOT claim an unready standby shell blocked on keychain/passphrase"
        );
        assert!(!sess_task.has_pending_retarget());

        let ready_deadline = Instant::now() + Duration::from_secs(4);
        while Instant::now() < ready_deadline && !sess_task.is_shell_ready() {
            std::thread::sleep(Duration::from_millis(20));
        }

        // Verify `PWD` and `CLICKUP_TASK_CODE` were set natively via OS spawn without any `__mdv_rt__` injection!
        sess_task.write_input(b" printf 'CWD=%s|CODE=%s\\n' \"$PWD\" \"$CLICKUP_TASK_CODE\"\r");
        let verify_deadline = Instant::now() + Duration::from_secs(3);
        let expected = format!("CWD={}|CODE=DEV-4444", dir_wt.to_string_lossy());
        let mut found = false;
        while Instant::now() < verify_deadline {
            let hist: Vec<u8> = sess_task
                .history
                .lock()
                .map(|h| h.iter().copied().collect())
                .unwrap_or_default();
            let txt = String::from_utf8_lossy(&hist);
            assert!(
                !txt.contains("__mdv_rt__") && !txt.contains("export CLICKUP_TASK_ID="),
                "retarget command must never appear in cold-spawned task terminal: {:?}",
                txt
            );
            if txt.contains(&expected) {
                found = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(found, "task terminal must start in {:?} with CLICKUP_TASK_CODE=DEV-4444", dir_wt);

        pty_mgr.kill_all();
        let _ = std::fs::remove_dir_all(&base_tmp);
    }
}
