#![cfg_attr(windows, windows_subsystem = "windows")]

mod assets;
mod browsers;
mod claude_sessions;
mod clickup;
mod error_log;
mod github;
mod google;
mod instabox;
mod markdown;
mod media;
mod mini_webview;
mod pty;
mod updater;
#[cfg(target_os = "macos")]
mod mac_app;
#[cfg(windows)]
mod win_app;
mod workspace;

use axum::{
    body::Body,
    extract::{
        ws::WebSocketUpgrade,
        Path as AxumPath, Query, State,
    },
    http::{header, HeaderValue, StatusCode},
    response::{
        sse::{Event as SseEvent, KeepAlive, Sse},
        Html, IntoResponse, Json, Response,
    },
    routing::{get, post},
    Router,
};
use clap::Parser as ClapParser;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::{
    collections::{HashMap, HashSet},
    convert::Infallible,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicU16, AtomicUsize, Ordering},
        Arc, Mutex, RwLock,
    },
    time::Duration,
};
use tokio::sync::broadcast;
use tokio_stream::{wrappers::BroadcastStream, StreamExt as _};

#[derive(ClapParser, Debug, Clone)]
#[command(
    name = "mdv",
    version,
    about = "Visor moderno de Markdown en Rust con Zona de Terminales WSL, Splits infinitos, Carousel, Mermaid y Vim"
)]
struct Cli {
    /// Carpeta o archivo Markdown principal
    target: Option<String>,

    /// Segundo archivo opcional para abrir directamente en Split View
    second_target: Option<String>,

    /// Segundo archivo explícito para Split View
    #[arg(short = 's', long = "split")]
    split: Option<String>,

    /// Abrir el segundo archivo en Split horizontal (arriba/abajo)
    #[arg(long = "hz")]
    horizontal: bool,

    /// Tema inicial: tokyo, github-dark, catppuccin, light
    #[arg(short = 't', long = "theme")]
    theme: Option<String>,

    /// Abrir como pestaña normal del navegador (en vez de ventana --app)
    #[arg(short = 'b', long = "browser")]
    browser: bool,

    /// Abrir en ventana flotante sin maximizar
    #[arg(long = "windowed")]
    windowed: bool,

    /// No abrir ventana automáticamente (solo imprimir URL)
    #[arg(long = "no-open")]
    no_open: bool,

    /// Mantener el servidor en primer plano en la terminal
    #[arg(long = "fg")]
    foreground: bool,

    /// No apagar automáticamente el servidor al cerrar la ventana
    #[arg(long = "keep-alive")]
    keep_alive: bool,

    /// Puerto local (0 asigna uno libre automáticamente)
    #[arg(short = 'p', long = "port", default_value_t = 0)]
    port: u16,

    /// Actualizar mdv descargando el último binario desde GitHub Releases
    #[arg(long = "update")]
    update: bool,

    /// Detener el servidor en segundo plano y cerrar las terminales abiertas
    #[arg(long = "stop")]
    stop: bool,

    /// Abrir una ventana limpia e independiente sin restaurar ni sobrescribir las pestañas guardadas
    #[arg(long = "clean", visible_alias = "no-restore")]
    clean: bool,

    /// Abrir el directorio indicado (o el worktree actual) en una nueva pestaña de la ventana mdv activa
    #[arg(short = 'T', long = "new-tab", visible_alias = "tab")]
    new_tab: bool,

    #[arg(long = "open-dir", hide = true)]
    open_dir: Option<String>,

    #[arg(long = "server-child", hide = true)]
    server_child: bool,

    #[arg(long = "dir-mode", hide = true)]
    dir_mode: bool,

    #[arg(long = "workspace", hide = true)]
    workspace: Option<String>,

    #[arg(long = "stdin-file", hide = true)]
    stdin_file: Option<String>,

    /// Conectar ventana nativa directamente a un servidor mdv existente (usado desde WSL2)
    #[arg(long = "app-url", hide = true)]
    app_url: Option<String>,

    #[arg(long = "apply-staged-update", hide = true)]
    apply_staged_update: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecentHomeEntry {
    pub uri: String,
    pub label: String,
    #[serde(default)]
    pub is_remote: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub box_name: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub(crate) struct UserConfig {
    #[serde(default = "default_true")]
    pub maximized: bool,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub wide: bool,
    #[serde(default = "default_zoom")]
    pub zoom: u32,
    #[serde(default = "default_ui_scale")]
    pub ui_scale: u32,
    #[serde(default = "default_font_pt")]
    pub font_pt: f32,
    #[serde(default = "default_term_font")]
    pub term_font: String,
    #[serde(default)]
    pub music_widget: bool,
    #[serde(default)]
    pub mini_browser: bool,
    #[serde(default)]
    pub wsl_distro: String,
    #[serde(default)]
    pub last_home: String,
    /// El usuario eligió "No volver a preguntar" en el diálogo que sugiere ~/Fintree como Home.
    #[serde(default)]
    pub home_suggestion_dismissed: bool,
    #[serde(default)]
    pub clickup: clickup::ClickUpConfig,
    #[serde(default)]
    pub google: google::GoogleConfig,
    #[serde(default)]
    pub github: github::GitHubConfig,
    #[serde(default)]
    pub recent_homes: Vec<RecentHomeEntry>,
}

fn default_true() -> bool {
    true
}
fn default_theme() -> String {
    "tokyo".to_string()
}
fn default_zoom() -> u32 {
    100
}
fn default_ui_scale() -> u32 {
    100
}
fn default_font_pt() -> f32 {
    11.0
}
fn default_term_font() -> String {
    "iosevka".to_string()
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            maximized: true,
            theme: default_theme(),
            wide: false,
            zoom: 100,
            ui_scale: default_ui_scale(),
            font_pt: default_font_pt(),
            term_font: default_term_font(),
            music_widget: false,
            mini_browser: false,
            wsl_distro: String::new(),
            last_home: String::new(),
            home_suggestion_dismissed: false,
            clickup: clickup::ClickUpConfig::default(),
            google: google::GoogleConfig::default(),
            github: github::GitHubConfig::default(),
            recent_homes: Vec::new(),
        }
    }
}

static CONFIG_IO_LOCK: Mutex<Option<UserConfig>> = Mutex::new(None);

fn config_file_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("mdv")
        .join("config.json")
}

fn write_user_config_disk(cfg: &UserConfig) {
    let p = config_file_path();
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(txt) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(&p, txt + "\n");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o600));
        }
    }
}

pub(crate) fn load_user_config() -> UserConfig {
    let mut guard = match CONFIG_IO_LOCK.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    if let Some(ref cached) = *guard {
        return cached.clone();
    }
    let p = config_file_path();
    let loaded = fs::read_to_string(p)
        .ok()
        .and_then(|raw| serde_json::from_str::<UserConfig>(&raw).ok())
        .unwrap_or_default();
    *guard = Some(loaded.clone());
    loaded
}

pub(crate) fn update_user_config<F: FnOnce(&mut UserConfig)>(f: F) -> UserConfig {
    let mut guard = match CONFIG_IO_LOCK.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    let mut cfg = guard.clone().unwrap_or_else(|| {
        let p = config_file_path();
        fs::read_to_string(&p)
            .ok()
            .and_then(|raw| serde_json::from_str::<UserConfig>(&raw).ok())
            .unwrap_or_default()
    });
    f(&mut cfg);
    write_user_config_disk(&cfg);
    *guard = Some(cfg.clone());
    cfg
}

fn save_user_config(patch: serde_json::Value) -> UserConfig {
    let mut guard = match CONFIG_IO_LOCK.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    let existing = guard.clone().unwrap_or_else(|| {
        let p = config_file_path();
        fs::read_to_string(&p)
            .ok()
            .and_then(|raw| serde_json::from_str::<UserConfig>(&raw).ok())
            .unwrap_or_default()
    });
    let mut current = serde_json::to_value(&existing).unwrap_or_else(|_| serde_json::json!({}));
    if let (Some(cur_map), Some(patch_map)) = (current.as_object_mut(), patch.as_object()) {
        for (k, v) in patch_map {
            if k != "clickup"
                && k != "google"
                && k != "github"
                && k != "recent_homes"
                && k != "last_home"
            {
                cur_map.insert(k.clone(), v.clone());
            }
        }
    }
    let mut next: UserConfig = serde_json::from_value(current).unwrap_or(existing.clone());
    next.clickup = existing.clickup;
    next.google = existing.google;
    next.github = existing.github;
    next.recent_homes = existing.recent_homes;
    next.last_home = existing.last_home;
    write_user_config_disk(&next);
    *guard = Some(next.clone());
    next
}

fn record_recent_home(loc: &instabox::FsLocation) -> Vec<RecentHomeEntry> {
    let uri = loc.to_uri_or_path();
    let entry = RecentHomeEntry {
        uri: uri.clone(),
        label: loc.workspace_display_name(),
        is_remote: loc.is_instabox(),
        box_name: loc.box_name().map(str::to_string),
    };
    let cfg = update_user_config(|c| {
        c.recent_homes
            .retain(|item| !item.uri.eq_ignore_ascii_case(&uri));
        c.recent_homes.insert(0, entry);
        if c.recent_homes.len() > 12 {
            c.recent_homes.truncate(12);
        }
    });
    cfg.recent_homes
}

fn compute_file_sha1(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let mut hasher = Sha1::new();
    hasher.update(&bytes);
    Some(format!("{:x}", hasher.finalize()))
}

static WORKSPACE_IO_LOCK: Mutex<()> = Mutex::new(());
static ANON_PTY_SEQ: AtomicUsize = AtomicUsize::new(1);

fn normalize_workspace_key_str(raw: &str) -> String {
    #[cfg(windows)]
    {
        let norm = raw.trim().replace('/', "\\");
        let stripped = if norm.len() > 3 {
            norm.trim_end_matches('\\')
        } else {
            norm.as_str()
        };
        stripped.to_ascii_lowercase()
    }
    #[cfg(not(windows))]
    {
        let norm = raw.trim();
        if norm.len() > 1 {
            norm.trim_end_matches('/').to_string()
        } else {
            norm.to_string()
        }
    }
}

fn compute_workspace_key(workspace_dir: &Path) -> String {
    let norm = normalize_workspace_key_str(&workspace_dir.to_string_lossy());
    let mut hasher = Sha1::new();
    hasher.update(norm.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn legacy_compute_workspace_key(workspace_dir: &Path) -> String {
    let mut hasher = Sha1::new();
    hasher.update(workspace_dir.to_string_lossy().as_bytes());
    format!("{:x}", hasher.finalize())
}

fn primary_workspace_state_file_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("mdv")
        .join("workspaces")
        .join("primary.json")
}

fn is_valid_workspace_state_json(val: &serde_json::Value) -> bool {
    val.as_object()
        .map(|o| {
            o.contains_key("tabs")
                || o.contains_key("termTree")
                || o.contains_key("hiddenTerms")
        })
        .unwrap_or(false)
}

fn load_workspace_state_in_dir(ws_root: &Path, fallback_workspace_dir: &Path) -> Option<serde_json::Value> {
    let primary_p = ws_root.join("primary.json");
    if let Ok(raw) = fs::read_to_string(&primary_p) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
            if is_valid_workspace_state_json(&val) {
                return Some(val);
            }
        }
    }

    // Automatic one-time migration from legacy per-directory workspace files:
    // pick the most recently modified valid `.json` in `<config_dir>/mdv/workspaces/`.
    let mut best: Option<(std::time::SystemTime, serde_json::Value)> = None;
    if let Ok(entries) = fs::read_dir(ws_root) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&p) else {
                continue;
            };
            let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
                continue;
            };
            if !is_valid_workspace_state_json(&val) {
                continue;
            }
            let mtime = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            if best.as_ref().map(|(t, _)| mtime >= *t).unwrap_or(true) {
                best = Some((mtime, val));
            }
        }
    }
    if let Some((_, val)) = best {
        return Some(val);
    }

    for cand in [
        ws_root.join(format!("{}.json", compute_workspace_key(fallback_workspace_dir))),
        ws_root.join(format!("{}.json", legacy_compute_workspace_key(fallback_workspace_dir))),
    ] {
        if let Ok(raw) = fs::read_to_string(&cand) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                return Some(val);
            }
        }
    }
    None
}

fn load_workspace_state(workspace_dir: &Path) -> Option<serde_json::Value> {
    let _guard = WORKSPACE_IO_LOCK.lock().ok();
    let ws_root = primary_workspace_state_file_path()
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    load_workspace_state_in_dir(&ws_root, workspace_dir)
}

fn overlay_live_pty_on_pane_obj(
    obj: &mut serde_json::Map<String, serde_json::Value>,
    live_map: &HashMap<&str, &pty::LivePtySnapshot>,
) {
    let Some(id_str) = obj.get("id").and_then(|v| v.as_str()) else {
        return;
    };
    let Some(snap) = live_map.get(id_str) else {
        return;
    };
    let is_markdown = obj
        .get("kind")
        .and_then(|v| v.as_str())
        .map(|k| k == "markdown")
        .unwrap_or(false);
    if is_markdown {
        return;
    }
    let is_dedicated_ibx = obj
        .get("dedicatedInstabox")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !snap.cwd.is_empty() {
        if let Some((box_name, rpath)) = instabox::parse_instabox_spec(&snap.cwd) {
            if is_dedicated_ibx {
                obj.insert("instabox".to_string(), serde_json::Value::String(box_name));
                obj.insert("remoteCwd".to_string(), serde_json::Value::String(rpath));
            }
        } else {
            obj.insert("cwd".to_string(), serde_json::Value::String(snap.cwd.clone()));
            obj.insert("explicitCwd".to_string(), serde_json::Value::Bool(true));
        }
    }
    if let Some(ref d) = snap.wsl_distro {
        if !d.is_empty() && !is_dedicated_ibx {
            obj.insert("wslDistro".to_string(), serde_json::Value::String(d.clone()));
        }
    }
    if snap.claude_active && !is_dedicated_ibx {
        obj.insert("claudeActive".to_string(), serde_json::Value::Bool(true));
    }
    let missing_task_meta = obj
        .get("taskMeta")
        .map(|v| v.is_null())
        .unwrap_or(true);
    if missing_task_meta {
        if let Some(ref tm) = snap.task_meta {
            if let Ok(tm_val) = serde_json::to_value(tm) {
                obj.insert("taskMeta".to_string(), tm_val);
            }
        }
    }
}

fn overlay_live_ptys_on_tree_node(
    node: &mut serde_json::Value,
    live_map: &HashMap<&str, &pty::LivePtySnapshot>,
) {
    let Some(obj) = node.as_object_mut() else {
        return;
    };
    match obj.get("type").and_then(|v| v.as_str()) {
        Some("pane") => {
            overlay_live_pty_on_pane_obj(obj, live_map);
        }
        Some("split") => {
            if let Some(first) = obj.get_mut("first") {
                overlay_live_ptys_on_tree_node(first, live_map);
            }
            if let Some(second) = obj.get_mut("second") {
                overlay_live_ptys_on_tree_node(second, live_map);
            }
        }
        _ => {}
    }
}

fn overlay_live_ptys_onto_workspace_state(
    mut state_val: Option<serde_json::Value>,
    live_ptys: &[pty::LivePtySnapshot],
) -> Option<serde_json::Value> {
    if live_ptys.is_empty() {
        return state_val;
    }
    let live_map: HashMap<&str, &pty::LivePtySnapshot> =
        live_ptys.iter().map(|s| (s.id.as_str(), s)).collect();
    if let Some(ref mut root) = state_val {
        if let Some(root_obj) = root.as_object_mut() {
            if let Some(tree) = root_obj.get_mut("termTree") {
                overlay_live_ptys_on_tree_node(tree, &live_map);
            }
            if let Some(tabs_arr) = root_obj.get_mut("tabs").and_then(|v| v.as_array_mut()) {
                for tab_item in tabs_arr {
                    if let Some(tab_tree) = tab_item
                        .as_object_mut()
                        .and_then(|o| o.get_mut("termTree"))
                    {
                        overlay_live_ptys_on_tree_node(tab_tree, &live_map);
                    }
                }
            }
            if let Some(hidden_arr) = root_obj.get_mut("hiddenTerms").and_then(|v| v.as_array_mut()) {
                for item in hidden_arr {
                    if let Some(item_obj) = item.as_object_mut() {
                        overlay_live_pty_on_pane_obj(item_obj, &live_map);
                    }
                }
            }
        }
    }
    state_val
}

fn save_workspace_state(_workspace_dir: &Path, val: &serde_json::Value) {
    let _guard = WORKSPACE_IO_LOCK.lock().ok();
    let p = primary_workspace_state_file_path();
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(txt) = serde_json::to_string_pretty(val) {
        let _ = fs::write(&p, txt + "\n");
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct DaemonRecord {
    port: u16,
    pid: u32,
    workspace: String,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
struct OpenTabApiPayload {
    #[serde(default)]
    cwd: Option<String>,
    #[serde(default)]
    wsl_distro: Option<String>,
    #[serde(default)]
    file: Option<String>,
    #[serde(default)]
    split: Option<String>,
    #[serde(default)]
    horizontal: bool,
}

fn primary_daemon_info_file_path() -> PathBuf {
    dirs::cache_dir()
        .or_else(dirs::config_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("mdv")
        .join("daemons")
        .join("primary.json")
}

fn daemon_info_file_path(workspace_dir: &Path) -> PathBuf {
    let key = compute_workspace_key(workspace_dir);
    dirs::cache_dir()
        .or_else(dirs::config_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("mdv")
        .join("daemons")
        .join(format!("{}.json", key))
}

fn write_daemon_info(workspace_dir: &Path, port: u16) {
    let p = primary_daemon_info_file_path();
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let rec = DaemonRecord {
        port,
        pid: std::process::id(),
        workspace: workspace_dir.to_string_lossy().to_string(),
    };
    if let Ok(txt) = serde_json::to_string_pretty(&rec) {
        let _ = fs::write(&p, txt + "\n");
    }
}

fn remove_daemon_info(workspace_dir: &Path) {
    let _ = fs::remove_file(primary_daemon_info_file_path());
    let _ = fs::remove_file(daemon_info_file_path(workspace_dir));
}

fn current_build_signature() -> String {
    let mut hasher = Sha1::new();
    hasher.update(env!("CARGO_PKG_VERSION").as_bytes());
    hasher.update(assets::APP_JS);
    hasher.update(assets::STYLES_CSS);
    format!("{:x}", hasher.finalize())
}

fn parse_local_port_from_api_url(url: &str) -> Option<u16> {
    let stripped = url
        .trim()
        .strip_prefix("http://")
        .or_else(|| url.trim().strip_prefix("https://"))?;
    let host_port = stripped.split(['/', '?']).next()?;
    let (host, port_str) = host_port.split_once(':')?;
    if host == "127.0.0.1" || host.eq_ignore_ascii_case("localhost") {
        port_str.parse::<u16>().ok().filter(|&p| p > 0)
    } else {
        None
    }
}

fn probe_daemon_port(
    port: u16,
    record_file: Option<&Path>,
    allow_upgrade_restart: bool,
) -> Option<(u16, u64)> {
    use std::io::Write;
    use std::net::{SocketAddr, TcpStream};

    if port == 0 {
        if let Some(p) = record_file {
            let _ = fs::remove_file(p);
        }
        return None;
    }

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = match TcpStream::connect_timeout(&addr, Duration::from_millis(350)) {
        Ok(s) => s,
        Err(_) => {
            if let Some(p) = record_file {
                let _ = fs::remove_file(p);
            }
            return None;
        }
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(450)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
    let req = format!(
        "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
        port
    );
    if stream.write_all(req.as_bytes()).is_err() {
        return None;
    }
    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    let body = resp.split("\r\n\r\n").nth(1).unwrap_or("");
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(body) {
        let is_clean = val
            .get("cleanMode")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if val.get("ok").and_then(|v| v.as_bool()) == Some(true) && !is_clean {
            let remote_sig = val.get("buildSig").and_then(|v| v.as_str()).unwrap_or("");
            let remote_ver = val.get("version").and_then(|v| v.as_str()).unwrap_or("");
            let active_ptys = val.get("activePtys").and_then(|v| v.as_u64()).unwrap_or(0);
            let active_clients = val.get("activeClients").and_then(|v| v.as_u64()).unwrap_or(0);
            let local_sig = current_build_signature();
            let version_changed = remote_ver != env!("CARGO_PKG_VERSION");
            if allow_upgrade_restart
                && remote_sig != local_sig
                && (version_changed || active_ptys == 0 || active_clients == 0)
            {
                if let Ok(mut stop_s) = TcpStream::connect_timeout(&addr, Duration::from_millis(180)) {
                    let stop_req = format!(
                        "POST /api/daemon-stop HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        port
                    );
                    let _ = stop_s.write_all(stop_req.as_bytes());
                }
                std::thread::sleep(Duration::from_millis(80));
                if let Some(p) = record_file {
                    let _ = fs::remove_file(p);
                }
                return None;
            }
            return Some((port, active_clients));
        }
    }
    None
}

fn probe_existing_daemon_ex(fallback_workspace_dir: &Path, check_env_url: bool) -> Option<(u16, u64)> {
    if check_env_url {
        if let Ok(api_url) = std::env::var("MDV_API_URL") {
            if let Some(env_port) = parse_local_port_from_api_url(&api_url) {
                if let Some(hit) = probe_daemon_port(env_port, None, false) {
                    return Some(hit);
                }
            }
        }
    }

    let mut candidate_files = vec![
        primary_daemon_info_file_path(),
        daemon_info_file_path(fallback_workspace_dir),
    ];

    #[cfg(target_os = "linux")]
    {
        // Also discover Windows `mdv.exe` primary daemon when `mdv --new-tab` is run inside WSL2!
        let users_dir = Path::new("/mnt/c/Users");
        if users_dir.is_dir() {
            if let Ok(entries) = fs::read_dir(users_dir) {
                for entry in entries.flatten() {
                    let u_path = entry.path();
                    for rel in [
                        "AppData/Local/mdv/daemons/primary.json",
                        "AppData/Roaming/mdv/daemons/primary.json",
                    ] {
                        let cand = u_path.join(rel);
                        if cand.is_file() {
                            candidate_files.push(cand);
                        }
                    }
                }
            }
        }
    }

    for p in candidate_files {
        let Ok(raw) = fs::read_to_string(&p) else {
            continue;
        };
        let Ok(rec) = serde_json::from_str::<DaemonRecord>(&raw) else {
            continue;
        };
        let is_local_record = p == primary_daemon_info_file_path();
        if let Some(hit) = probe_daemon_port(rec.port, is_local_record.then_some(p.as_path()), is_local_record) {
            return Some(hit);
        }
    }
    None
}

fn send_open_tab_to_daemon(port: u16, payload: &OpenTabApiPayload) -> Option<bool> {
    use std::io::Write;
    use std::net::{SocketAddr, TcpStream};

    let body_bytes = serde_json::to_vec(payload).ok()?;
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(350)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(450)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
    let req = format!(
        "POST /api/tabs/open HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        port,
        body_bytes.len()
    );
    stream.write_all(req.as_bytes()).ok()?;
    stream.write_all(&body_bytes).ok()?;
    let _ = stream.flush();
    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    let body = resp.split("\r\n\r\n").nth(1).unwrap_or("");
    let val: serde_json::Value = serde_json::from_str(body).ok()?;
    if val.get("ok").and_then(|v| v.as_bool()) == Some(true) {
        Some(
            val.get("deliveredToActiveWindow")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
        )
    } else {
        None
    }
}

fn stop_existing_daemon(workspace_dir: &Path) -> bool {
    use std::io::Write;
    use std::net::{SocketAddr, TcpStream};

    if let Some((port, _)) = probe_existing_daemon_ex(workspace_dir, true) {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        if let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(200)) {
            let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
            let req = format!(
                "POST /api/daemon-stop HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                port
            );
            let _ = stream.write_all(req.as_bytes());
            let _ = stream.flush();
        }
        remove_daemon_info(workspace_dir);
        return true;
    }
    remove_daemon_info(workspace_dir);
    false
}

pub(crate) struct AppState {
    initial_file: RwLock<Option<instabox::FsLocation>>,
    split_file: Option<instabox::FsLocation>,
    split_direction: String,
    local_launch_dir: PathBuf,
    /// true si se abrió con una carpeta/archivo/--workspace/stdin explícitos (no se sugiere Home).
    explicit_launch: bool,
    clean_mode: bool,
    startup_open_dir: Option<String>,
    startup_new_tab: bool,
    pending_open_tabs: Mutex<Vec<OpenTabApiPayload>>,
    workspace_loc: RwLock<instabox::FsLocation>,
    pub(crate) bound_port: AtomicU16,
    pub(crate) is_foreground_win: bool,
    dir_mode: bool,
    default_theme: String,
    keep_alive: bool,
    stdin_file: Option<PathBuf>,
    watched_files: Mutex<HashMap<PathBuf, String>>,
    pub(crate) reload_tx: broadcast::Sender<String>,
    active_clients: AtomicUsize,
    had_client: AtomicBool,
    pub(crate) clickup: clickup::ClickUpRuntime,
    pub(crate) google: google::GoogleRuntime,
    pub(crate) claude_sessions: claude_sessions::ClaudeSessionsRuntime,
    pub(crate) github: github::GitHubRuntime,
    pub(crate) updater: updater::UpdaterRuntime,
    pub(crate) browsers: browsers::BrowserRuntime,
    pub(crate) media_mgr: Arc<media::MediaManager>,
    pub(crate) pty_mgr: Arc<pty::PtyManager>,
    pub(crate) instabox_mgr: Arc<instabox::InstaboxManager>,
}

impl AppState {
    pub(crate) fn workspace_loc(&self) -> instabox::FsLocation {
        self.workspace_loc
            .read()
            .map(|g| g.clone())
            .unwrap_or_else(|e| e.into_inner().clone())
    }

    pub(crate) fn workspace_dir(&self) -> PathBuf {
        match self.workspace_loc() {
            instabox::FsLocation::Local(p) => p,
            instabox::FsLocation::Instabox { .. } => self.local_launch_dir.clone(),
        }
    }

    pub(crate) fn initial_file(&self) -> Option<instabox::FsLocation> {
        self.initial_file
            .read()
            .map(|g| g.clone())
            .unwrap_or_else(|e| e.into_inner().clone())
    }
}

#[derive(Deserialize, Default, Clone)]
struct DocQuery {
    file: Option<String>,
    split: Option<String>,
    hz: Option<u8>,
    dir: Option<u8>,
    native_win: Option<u8>,
    max: Option<u8>,
    refresh_tree: Option<u8>,
}

#[derive(Deserialize, Default)]
struct TreeQuery {
    dir: Option<String>,
    active: Option<String>,
    refresh: Option<u8>,
}

#[derive(Deserialize, Default)]
struct TreeSearchQuery {
    q: Option<String>,
    active: Option<String>,
}

#[derive(Deserialize, Default)]
struct InstaboxBoxesQuery {
    refresh: Option<u8>,
}

#[derive(Deserialize, Default)]
struct WslDistrosQuery {
    refresh: Option<u8>,
}

#[derive(Deserialize)]
struct InstaboxShortcutsQuery {
    #[serde(rename = "box")]
    box_name: String,
}

#[derive(Deserialize)]
struct LocalFileQuery {
    path: String,
}

#[derive(Deserialize)]
struct PtyQuery {
    session_id: Option<String>,
    cwd: Option<String>,
    instabox: Option<String>,
    remote_cwd: Option<String>,
    wsl_distro: Option<String>,
    cols: Option<u16>,
    rows: Option<u16>,
    paused: Option<u8>,
    task_id: Option<String>,
    task_code: Option<String>,
    task_name: Option<String>,
    task_url: Option<String>,
    task_status: Option<String>,
    task_status_color: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KillPtyPayload {
    session_id: String,
}

#[derive(Deserialize, Default)]
struct TaskWorktreesQuery {
    codes: Option<String>,
    cwd: Option<String>,
    refresh: Option<u8>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EnsureTaskWorktreePayload {
    code: String,
    repo: String,
    repo_path: Option<String>,
    cwd: Option<String>,
    wsl_distro: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ApiDocResponse {
    file_path: String,
    file_name: String,
    rel_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    total_files: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tree_html: Option<String>,
    html: String,
    toc: Vec<markdown::TocItem>,
    title: Option<String>,
}

#[derive(Deserialize)]
struct SetWorkspaceHomePayload {
    path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SetWorkspaceHomeResponse {
    ok: bool,
    workspace_dir: String,
    workspace_name: String,
    is_remote: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    box_name: Option<String>,
    file_path: String,
    file_name: String,
    rel_path: String,
    total_files: usize,
    tree_html: String,
    html: String,
    toc: Vec<markdown::TocItem>,
    title: Option<String>,
    recent_homes: Vec<RecentHomeEntry>,
}

#[derive(Deserialize)]
struct OpenExternalPayload {
    url: String,
}

fn build_empty_markdown_html(workspace_name: &str) -> String {
    format!(
        r#"<div class="mdv-empty-md">
  <div class="mdv-empty-md-icon">📄</div>
  <h3>Sin archivos Markdown en <code>{ws}</code></h3>
  <p>Crea cualquier archivo <code>.md</code> en este proyecto y aparecerá automáticamente aquí con Live-Reload.</p>
</div>"#,
        ws = workspace::escape_html_attr(workspace_name)
    )
}

fn build_html_shell(
    state: &AppState,
    ws_loc: &instabox::FsLocation,
    file_loc: Option<&instabox::FsLocation>,
    root_listing: &workspace::DirectoryListing,
    rendered: &markdown::RenderedDocument,
    query_overrides: Option<&DocQuery>,
) -> String {
    let user_cfg = load_user_config();
    let workspace_name = ws_loc.workspace_display_name();
    let ws_full_str = ws_loc.to_uri_or_path();
    let is_remote_home = ws_loc.is_instabox();
    let remote_badge_hidden = if is_remote_home { "" } else { " hidden" };

    let rel_display = match file_loc {
        Some(fp) => {
            let rel = ws_loc.normalize_rel_path(fp);
            if rel.is_empty() {
                fp.leaf_name()
            } else {
                rel
            }
        }
        None => "Sin .md".to_string(),
    };

    let show_sidebar = root_listing.total_entries() > 0;
    let mut body_classes = vec!["hide-toc"];
    if !show_sidebar {
        body_classes.push("hide-files");
    }
    let body_cls_str = body_classes.join(" ");
    let active_btn_cls = if show_sidebar { " is-active" } else { "" };

    let file_str = file_loc
        .map(|p| p.to_uri_or_path())
        .unwrap_or_default();
    let tree_html = root_listing.html.clone();
    let toc_html: String = rendered
        .toc
        .iter()
        .map(|item| {
            format!(
                r##"<li class="mdv-toc-item mdv-toc-level-{lvl}" data-toc-id="{id}"><a href="#{id}">{txt}</a></li>"##,
                lvl = item.level,
                id = workspace::escape_html_attr(&item.id),
                txt = workspace::escape_html_attr(&item.text)
            )
        })
        .collect();

    let page_title = rendered
        .title
        .clone()
        .or_else(|| file_loc.map(|p| p.leaf_name()))
        .unwrap_or_else(|| workspace_name.clone());

    let initial_body_html = if file_loc.is_some() {
        rendered.html.clone()
    } else {
        build_empty_markdown_html(&workspace_name)
    };

    let effective_split_file = query_overrides
        .and_then(|q| q.split.as_deref())
        .and_then(instabox::FsLocation::parse)
        .or_else(|| state.split_file.clone());
    let effective_split_dir = match query_overrides.and_then(|q| q.hz) {
        Some(1) => "horizontal",
        Some(0) => "vertical",
        _ => state.split_direction.as_str(),
    };
    let effective_dir_mode = match query_overrides.and_then(|q| q.dir) {
        Some(1) => true,
        Some(0) => false,
        _ => {
            if query_overrides.and_then(|q| q.file.as_deref()).is_some() {
                false
            } else {
                state.dir_mode
            }
        }
    };

    let wsl_distros = pty::discover_wsl_distros(false);
    let effective_wsl_distro =
        pty::resolve_effective_wsl_distro(None, &user_cfg.wsl_distro, &wsl_distros);
    let wsl_available = !wsl_distros.is_empty();
    let wsl_wrap_hidden = if wsl_available { "" } else { " hidden" };
    let wsl_btn_label = effective_wsl_distro
        .clone()
        .unwrap_or_else(|| "WSL".to_string());
    let wsl_options_html: String = wsl_distros
        .iter()
        .map(|d| {
            let sel = effective_wsl_distro
                .as_deref()
                .map(|eff| eff.eq_ignore_ascii_case(&d.name))
                .unwrap_or(false);
            let sel_attr = if sel { " selected" } else { "" };
            format!(
                r#"<option value="{val}"{sel}>{txt}</option>"#,
                val = workspace::escape_html_attr(&d.name),
                sel = sel_attr,
                txt = workspace::escape_html_attr(&d.name),
            )
        })
        .collect();

    let live_ptys = state.pty_mgr.live_sessions_snapshot();
    let enriched_saved_ws = if state.clean_mode {
        None
    } else {
        overlay_live_ptys_onto_workspace_state(
            load_workspace_state(&state.local_launch_dir),
            &live_ptys,
        )
    };
    let drained_open_tabs: Vec<OpenTabApiPayload> = state
        .pending_open_tabs
        .lock()
        .map(|mut g| g.drain(..).collect())
        .unwrap_or_default();

    let cu = &user_cfg.clickup;
    let g_cfg = &user_cfg.google;
    let g_creds = google::resolve_oauth_client_credentials(g_cfg);
    let home_suggestion = suggest_default_home(&user_cfg, &ws_loc, state.explicit_launch);
    let init_json = serde_json::json!({
        "appVersion": env!("CARGO_PKG_VERSION"),
        "platform": std::env::consts::OS,
        "currentFile": file_str,
        "initialToc": rendered.toc,
        "initialRelPath": if file_loc.is_some() { rel_display.clone() } else { String::new() },
        "splitFile": effective_split_file.as_ref().map(|p| p.to_uri_or_path()),
        "splitDirection": effective_split_dir,
        "workspaceDir": ws_full_str,
        "workspaceName": workspace_name,
        "isRemoteHome": is_remote_home,
        "homeBoxName": ws_loc.box_name(),
        "localHostname": pty::detect_local_hostname(),
        "localLaunchDir": state.local_launch_dir.to_string_lossy(),
        "recentHomes": user_cfg.recent_homes,
        "homeSuggestion": home_suggestion.as_ref().map(|p| p.to_string_lossy().to_string()),
        "homeSuggestionLabel": home_suggestion
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| format!("~/{}", n.to_string_lossy())),
        "dirMode": effective_dir_mode,
        "defaultTheme": state.default_theme,
        "defaultZoom": user_cfg.zoom,
        "defaultUiScale": user_cfg.ui_scale,
        "defaultFontPt": user_cfg.font_pt,
        "defaultTermFont": user_cfg.term_font,
        "defaultMusicWidget": user_cfg.music_widget,
        "defaultMiniBrowser": user_cfg.mini_browser,
        "maximized": user_cfg.maximized,
        "cleanMode": state.clean_mode,
        "startupOpenDir": state.startup_open_dir,
        "startupNewTab": state.startup_new_tab,
        "pendingOpenTabs": drained_open_tabs,
        "savedWorkspaceState": enriched_saved_ws,
        "livePtySessions": live_ptys,
        "wsl": {
            "available": wsl_available,
            "distros": wsl_distros,
            "selectedDistro": user_cfg.wsl_distro,
            "effectiveDistro": effective_wsl_distro,
            "currentHostDistro": pty::current_host_wsl_distro(),
        },
        "clickup": {
            "connected": cu.effective_token().is_some(),
            "hasSavedToken": cu.api_token.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false),
            "selectedTeamId": cu.selected_team_id,
        },
        "google": {
            "connected": g_cfg.is_connected(),
            "hasClientCredentials": g_creds.is_some(),
            "canModifyMail": g_cfg.can_modify_mail(),
            "credentialsSource": g_creds.map(|c| c.source),
            "email": g_cfg.user_email,
            "name": g_cfg.user_name,
        },
        "github": {
            "connected": github::has_instant_github_token_hint(&user_cfg.github),
            "hasSavedToken": user_cfg.github.has_saved_token(),
        }
    });

    let is_native_win_ssr = query_overrides
        .and_then(|q| q.native_win)
        .map(|v| v == 1)
        .unwrap_or(false);
    let html_win_cls = if is_native_win_ssr {
        r#" class="is-native-win""#
    } else {
        ""
    };
    let html_win_max = if is_native_win_ssr {
        let is_max = query_overrides
            .and_then(|q| q.max)
            .map(|v| v == 1)
            .unwrap_or(user_cfg.maximized);
        if is_max {
            r#" data-win-maximized="true""#
        } else {
            r#" data-win-maximized="false""#
        }
    } else {
        ""
    };

    let clamped_ui_scale = user_cfg.ui_scale.clamp(80, 140);
    let ui_scale_css = format!("{:.2}", (clamped_ui_scale as f32) / 100.0);

    format!(
        r#"<!DOCTYPE html>
<html lang="es" data-theme="{theme}" style="--ui-scale:{ui_scale_css}"{html_win_cls}{html_win_max}>
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>{title} — mdv</title>
  <link rel="icon" type="image/png" sizes="256x256" href="/assets/icon-256.png" />
  <link rel="icon" type="image/png" sizes="128x128" href="/assets/icon-128.png" />
  <link rel="icon" type="image/png" sizes="64x64" href="/assets/icon-64.png" />
  <link rel="icon" type="image/png" sizes="32x32" href="/assets/icon-32.png" />
  <link rel="icon" type="image/x-icon" href="/favicon.ico" />
  <link rel="manifest" href="/manifest.webmanifest" />
  <link rel="stylesheet" href="/vendor/overlayscrollbars/overlayscrollbars.min.css" />
  <link rel="stylesheet" href="/vendor/xterm/xterm.css" />
  <link rel="stylesheet" href="/vendor/katex/katex.min.css" />
  <link rel="stylesheet" href="/assets/styles.css?v=2.46.8" />
</head>
<body class="{body_cls_str}">
  <div class="mdv-win-resize-ring" aria-hidden="true">
    <div class="mdv-win-edge is-n" data-win-resize="N"></div>
    <div class="mdv-win-edge is-s" data-win-resize="S"></div>
    <div class="mdv-win-edge is-e" data-win-resize="E"></div>
    <div class="mdv-win-edge is-w" data-win-resize="W"></div>
    <div class="mdv-win-edge is-nw" data-win-resize="NW"></div>
    <div class="mdv-win-edge is-ne" data-win-resize="NE"></div>
    <div class="mdv-win-edge is-sw" data-win-resize="SW"></div>
    <div class="mdv-win-edge is-se" data-win-resize="SE"></div>
  </div>

  <header id="mdv-topbar" class="mdv-topbar">
    <div class="mdv-topbar-left">
      <div class="mdv-app-brand" title="mdv — Markdown &amp; WSL Workspace">{logo_svg}</div>
      <div id="mdv-home-wrap" class="mdv-home-wrap">
        <div class="mdv-file-badge">
          <span id="mdv-live-dot" class="mdv-live-dot" title="Servidor conectado"></span>
          <button type="button" id="mdv-home-btn" class="mdv-home-trigger" aria-haspopup="true" aria-expanded="false" title="Cambiar Home Local / Instabox">
            <span id="mdv-home-cloud-icon" class="mdv-home-cloud-icon"{remote_badge_hidden}>☁</span>
            <strong class="mdv-workspace-crumb-main" title="{ws_full}">{ws_name}</strong>
            <span class="mdv-home-caret">▾</span>
          </button>
          <span class="mdv-crumb-sep">/</span>
          <span id="mdv-filename" class="mdv-filename-sub">{rel_display}</span>
          <span id="mdv-reload-pill" class="mdv-reload-pill" hidden>Actualizado</span>
        </div>
        <div id="mdv-home-popover" class="mdv-home-popover" hidden></div>
      </div>

      <div class="mdv-btn-pill-group mdv-term-pill-group" role="group" aria-label="Pestañas y Splits de Terminales">
        <div id="mdv-term-tabbar" class="mdv-term-tabbar is-zone-active" data-tab-count="1" role="tablist" aria-label="Pestañas de espacio de trabajo">
          <div id="mdv-term-tabs" class="mdv-term-tabs">
            <div class="mdv-term-tab is-active" role="tab" aria-selected="true" tabindex="0">
              <span class="mdv-term-glyph">&gt;_</span>
              <span class="mdv-term-tab-title">Terminales</span>
            </div>
          </div>
          <button type="button" id="mdv-term-tab-add" class="mdv-tool-btn mdv-term-tab-add" title="Nueva pestaña (Ctrl+Shift+T / ⌘N)" aria-label="Nueva pestaña">+</button>
        </div>
        <div id="mdv-term-wsl-wrap" class="mdv-term-wsl-wrap"{wsl_wrap_hidden}>
          <button type="button" id="mdv-term-wsl-btn" class="mdv-tool-btn mdv-term-btn mdv-term-wsl-btn" aria-haspopup="true" aria-expanded="false" title="Seleccionar instancia de WSL para la terminal">
            <svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="1.75" y="2.5" width="12.5" height="11" rx="2"/><path d="m4.75 6.25 2.25 1.75-2.25 1.75M8.5 9.75h2.75"/></svg>
            <span id="mdv-term-wsl-label" hidden>{wsl_btn_label}</span>
            <span class="mdv-home-caret">▾</span>
          </button>
          <div id="mdv-term-wsl-popover" class="mdv-wsl-popover" hidden></div>
        </div>
        <div id="mdv-term-ibx-wrap" class="mdv-term-ibx-wrap">
          <button type="button" id="mdv-term-instabox-btn" class="mdv-tool-btn mdv-term-btn mdv-term-ibx-btn" aria-haspopup="true" aria-expanded="false" title="Abrir terminal remota en Instabox">
            <svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M4.2 12.5h7.9a2.9 2.9 0 0 0 .4-5.77A4.2 4.2 0 0 0 4.3 5.6a3.3 3.3 0 0 0-.1 6.9Z"/></svg>
            <span>+▾</span>
          </button>
          <div id="mdv-term-ibx-popover" class="mdv-ibx-popover" hidden></div>
        </div>
        <div id="mdv-term-more-wrap" class="mdv-term-more-wrap">
          <button type="button" id="mdv-term-more-btn" class="mdv-tool-btn mdv-term-btn mdv-term-more-btn" aria-haspopup="true" aria-expanded="false" aria-label="Duplicar o dividir terminal" title="Duplicar o dividir terminal">
            <svg viewBox="0 0 16 16" width="14" height="14" fill="currentColor" aria-hidden="true"><circle cx="3.25" cy="8" r="1.3"/><circle cx="8" cy="8" r="1.3"/><circle cx="12.75" cy="8" r="1.3"/></svg>
          </button>
          <div id="mdv-term-more-popover" class="mdv-term-more-popover" hidden>
            <div class="mdv-pop-head">
              <span>Acciones de terminal</span>
            </div>
            <div class="mdv-pop-list">
              <button type="button" id="mdv-term-new-tab-menu-btn" class="mdv-pop-item" title="Abrir nueva pestaña de terminales (Ctrl+Shift+T / ⌘N)">
                <span class="mdv-term-glyph">+▢</span>
                <span class="mdv-pop-item-main"><strong>Nueva pestaña</strong></span>
                <kbd class="mdv-kbd" id="mdv-term-new-tab-kbd">Ctrl+Shift+T</kbd>
              </button>
              <button type="button" id="mdv-term-vertical" class="mdv-pop-item" title="Dividir Terminal a la derecha (Ctrl+Alt+R o Alt+Shift+R)">
                <span class="mdv-term-glyph">+|</span>
                <span class="mdv-pop-item-main"><strong>Dividir a la derecha</strong></span>
                <kbd class="mdv-kbd">Ctrl+Alt+R</kbd>
              </button>
              <button type="button" id="mdv-term-horizontal" class="mdv-pop-item" title="Dividir Terminal abajo (Ctrl+Alt+D o Alt+Shift+D)">
                <span class="mdv-term-glyph">+—</span>
                <span class="mdv-pop-item-main"><strong>Dividir abajo</strong></span>
                <kbd class="mdv-kbd">Ctrl+Alt+D</kbd>
              </button>
              <button type="button" id="mdv-term-zoom-menu-btn" class="mdv-pop-item" title="Maximizar o restaurar terminal actual (Ctrl+Shift+X)">
                <span class="mdv-term-glyph">⤢</span>
                <span class="mdv-pop-item-main"><strong id="mdv-term-zoom-menu-label">Maximizar terminal</strong></span>
                <kbd class="mdv-kbd">Ctrl+Shift+X</kbd>
              </button>
            </div>
          </div>
        </div>
      </div>
      <button type="button" id="mdv-bg-activity-btn" class="mdv-bg-activity-btn" hidden title="Actividad en consolas en segundo plano — clic para ir a la consola"></button>
    </div>

    <div class="mdv-topbar-right">
      <div id="mdv-settings-wrap" class="mdv-settings-wrap">
        <button type="button" id="mdv-settings-btn" class="mdv-tool-btn mdv-settings-trigger" aria-haspopup="true" aria-expanded="false" aria-label="Preferencias y ayuda" title="Preferencias y ayuda">
          <svg viewBox="0 0 16 16" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="8" r="2.3"/><path d="M13.4 9.2a1.1 1.1 0 0 0 .22 1.21l.04.04a1.34 1.34 0 1 1-1.9 1.9l-.04-.04a1.1 1.1 0 0 0-1.21-.22 1.1 1.1 0 0 0-.67 1.01v.12a1.34 1.34 0 0 1-2.68 0v-.06a1.1 1.1 0 0 0-.72-1.01 1.1 1.1 0 0 0-1.21.22l-.04.04a1.34 1.34 0 1 1-1.9-1.9l.04-.04a1.1 1.1 0 0 0 .22-1.21 1.1 1.1 0 0 0-1.01-.67H2.5a1.34 1.34 0 0 1 0-2.68h.06a1.1 1.1 0 0 0 1.01-.72 1.1 1.1 0 0 0-.22-1.21l-.04-.04a1.34 1.34 0 1 1 1.9-1.9l.04.04a1.1 1.1 0 0 0 1.21.22h.05a1.1 1.1 0 0 0 .67-1.01V2.5a1.34 1.34 0 0 1 2.68 0v.06a1.1 1.1 0 0 0 .67 1.01 1.1 1.1 0 0 0 1.21-.22l.04-.04a1.34 1.34 0 1 1 1.9 1.9l-.04.04a1.1 1.1 0 0 0-.22 1.21v.05a1.1 1.1 0 0 0 1.01.67h.12a1.34 1.34 0 0 1 0 2.68h-.06a1.1 1.1 0 0 0-1.01.67Z"/></svg>
          <span id="mdv-settings-update-dot" class="mdv-settings-update-dot" hidden></span>
        </button>

        <div id="mdv-settings-popover" class="mdv-settings-popover" hidden>
          <div id="mdv-wsl-settings-row" class="mdv-settings-row"{wsl_wrap_hidden}>
            <span class="mdv-settings-label">WSL</span>
            <select id="mdv-wsl-select" class="mdv-theme-select" aria-label="Instancia de WSL" title="Instancia de WSL predeterminada para terminales">{wsl_options_html}</select>
          </div>

          <div class="mdv-settings-row">
            <span class="mdv-settings-label">Texto UI</span>
            <select id="mdv-ui-scale-select" class="mdv-theme-select" aria-label="Tamaño de texto de la interfaz" title="Escala del tamaño de texto de la interfaz">
              <option value="80">80%</option>
              <option value="85">85%</option>
              <option value="90">90%</option>
              <option value="95">95%</option>
              <option value="100" selected>100%</option>
              <option value="105">105%</option>
              <option value="110">110%</option>
              <option value="115">115%</option>
              <option value="125">125%</option>
              <option value="135">135%</option>
            </select>
          </div>

          <div class="mdv-settings-row">
            <span class="mdv-settings-label">Tamaño</span>
            <select id="mdv-font-pt-select" class="mdv-theme-select" aria-label="Tamaño de letra de terminal y Markdown (pt)" title="Tamaño de letra de terminal y Markdown en pt (- / + / 0)">
              <option value="6">6 pt</option>
              <option value="6.5">6.5 pt</option>
              <option value="7">7 pt</option>
              <option value="7.5">7.5 pt</option>
              <option value="8">8 pt</option>
              <option value="8.5">8.5 pt</option>
              <option value="9">9 pt</option>
              <option value="9.5">9.5 pt</option>
              <option value="10">10 pt</option>
              <option value="10.5">10.5 pt</option>
              <option value="11" selected>11 pt</option>
              <option value="11.5">11.5 pt</option>
              <option value="12">12 pt</option>
              <option value="13">13 pt</option>
              <option value="14">14 pt</option>
              <option value="15">15 pt</option>
              <option value="16">16 pt</option>
              <option value="18">18 pt</option>
              <option value="20">20 pt</option>
            </select>
          </div>

          <div class="mdv-settings-row">
            <span class="mdv-settings-label">Fuente</span>
            <select id="mdv-term-font-select" class="mdv-theme-select" aria-label="Fuente de la terminal" title="Cambiar fuente de las terminales">
              <option value="iosevka">Iosevka Term</option>
              <option value="jetbrains">JetBrains Mono</option>
              <option value="cascadia">Cascadia Code</option>
              <option value="fira">Fira Code</option>
              <option value="meslo">MesloLGS NF</option>
              <option value="hack">Hack</option>
              <option value="0xproto">0xProto</option>
              <option value="geist">Geist Mono</option>
              <option value="commit">Commit Mono</option>
              <option value="victor">Victor Mono</option>
              <option value="ubuntu">Ubuntu Mono</option>
              <option value="source-code">Source Code Pro</option>
              <option value="ibm-plex">IBM Plex Mono</option>
              <option value="consolas">Consolas</option>
              <option value="monospace">Sistema Mono</option>
            </select>
          </div>

          <div class="mdv-settings-row">
            <span class="mdv-settings-label">Tema</span>
            <select id="mdv-theme-select" class="mdv-theme-select" aria-label="Tema visual" title="Cambiar tema (c)">
              <option value="tokyo">Tokyo Night</option>
              <option value="github-dark">GitHub Dark</option>
              <option value="catppuccin">Catppuccin</option>
              <option value="light">Claro (Paper)</option>
            </select>
          </div>

          <div class="mdv-settings-divider"></div>

          <button type="button" id="mdv-toggle-music-widget" class="mdv-settings-action-btn" role="switch" aria-checked="false" title="Mostrar u ocultar controles de la música actual abajo a la derecha">
            <span>Controles de música</span>
            <span id="mdv-music-toggle-pill" class="mdv-settings-switch-pill">Off</span>
          </button>

          <button type="button" id="mdv-toggle-mini-browser" class="mdv-settings-action-btn" role="switch" aria-checked="false" title="Mostrar u ocultar mini navegador flotante abajo a la derecha">
            <span>Mini navegador</span>
            <span id="mdv-mini-browser-pill" class="mdv-settings-switch-pill">Off</span>
          </button>

          <button type="button" id="mdv-check-updates" class="mdv-settings-action-btn" title="Buscar actualizaciones en GitHub Releases">
            <span id="mdv-check-updates-label">Buscar actualizaciones</span>
            <span id="mdv-app-version-pill" class="mdv-kbd">v{app_ver}</span>
          </button>

          <button type="button" id="mdv-open-error-logs" class="mdv-settings-action-btn" title="Ver registro de errores y diagnósticos de mdv">
            <span>Registro de errores</span>
            <span id="mdv-error-logs-pill" class="mdv-kbd">Logs</span>
          </button>

          <button type="button" id="mdv-open-help" class="mdv-settings-action-btn" title="Atajos de teclado (?)">
            <span>Atajos y ayuda</span>
            <kbd class="mdv-kbd">?</kbd>
          </button>
        </div>
      </div>

      <div class="mdv-btn-pill-group" role="group" aria-label="Panel lateral">
        <button type="button" class="mdv-tool-btn" id="mdv-md-open-btn" title="Abrir un archivo Markdown junto a la terminal (Alt+M)">
          <span>Markdown</span>
        </button>
        <button type="button" class="mdv-tool-btn is-active" data-top-tab="clickup" title="Abrir tab Clickup (Alt+1)">
          <span>Clickup</span>
        </button>
        <button type="button" class="mdv-tool-btn" data-top-tab="calendar" title="Abrir tab Google Calendar (Alt+2)">
          <span>Calendar</span>
        </button>
        <button type="button" class="mdv-tool-btn" data-top-tab="mail" title="Abrir tab Gmail (Alt+3)">
          <span>Mail</span>
        </button>
        <button type="button" class="mdv-tool-btn" data-top-tab="github" title="Abrir tab GitHub (Alt+4)">
          <span>GitHub</span>
        </button>
        <button type="button" id="mdv-toggle-side-zone" class="mdv-tool-btn is-active" title="Mostrar/ocultar panel lateral (Alt+B)">
          <svg viewBox="0 0 16 16" width="13" height="13" fill="currentColor"><path d="M1.75 1h12.5c.966 0 1.75.784 1.75 1.75v10.5A1.75 1.75 0 0 1 14.25 15H1.75A1.75 1.75 0 0 1 0 13.25V2.75C0 1.784.784 1 1.75 1ZM1.5 2.75v10.5c0 .138.112.25.25.25H9.5v-11H1.75a.25.25 0 0 0-.25.25Zm9.5 10.75h3.25a.25.25 0 0 0 .25-.25V2.75a.25.25 0 0 0-.25-.25H11Z"/></svg>
        </button>
      </div>

      <div id="mdv-win-controls" class="mdv-win-controls" aria-label="Controles de ventana">
        <button type="button" id="mdv-win-min" class="mdv-win-btn" title="Minimizar" aria-label="Minimizar">
          <svg width="10" height="10" viewBox="0 0 10 10" fill="none"><path d="M1 5h8" stroke="currentColor" stroke-width="1.2"/></svg>
        </button>
        <button type="button" id="mdv-win-max" class="mdv-win-btn" title="Maximizar / Restaurar" aria-label="Maximizar">
          <svg class="mdv-icon-max" width="10" height="10" viewBox="0 0 10 10" fill="none"><rect x="1.2" y="1.2" width="7.6" height="7.6" rx="0.8" stroke="currentColor" stroke-width="1.2"/></svg>
          <svg class="mdv-icon-restore" width="10" height="10" viewBox="0 0 10 10" fill="none"><path d="M3 2.8V1.4h5.6V7H7.2" stroke="currentColor" stroke-width="1.1"/><rect x="1.2" y="3" width="5.8" height="5.8" rx="0.8" stroke="currentColor" stroke-width="1.2"/></svg>
        </button>
        <button type="button" id="mdv-win-close" class="mdv-win-btn mdv-win-btn-close" title="Cerrar (Alt+F4)" aria-label="Cerrar">
          <svg width="10" height="10" viewBox="0 0 10 10" fill="none"><path d="M1.5 1.5l7 7M8.5 1.5l-7 7" stroke="currentColor" stroke-width="1.25"/></svg>
        </button>
      </div>
    </div>
  </header>

  <div class="mdv-workspace">
    <main id="mdv-term-zone" class="mdv-term-zone" data-term-count="1" data-total-terms="1" aria-label="Vista Principal de Terminales">
      <div id="mdv-term-empty" class="mdv-term-empty" hidden>
        <div class="mdv-term-empty-box">
          <div class="mdv-term-glyph" style="font-size:1.35rem">&gt;_</div>
          <p id="mdv-term-empty-msg">Terminales en segundo plano</p>
          <button type="button" id="mdv-term-new-default" class="mdv-pane-btn">+ Abrir nueva terminal</button>
        </div>
      </div>
    </main>

    <div id="mdv-zone-resizer" class="mdv-zone-resizer" title="Arrastra para redimensionar · Doble clic restablecer"></div>

    <section id="mdv-side-zone" class="mdv-side-zone" data-active-tab="clickup" aria-label="Panel lateral con pestañas">
      <div class="mdv-side-tabbar">
        <div class="mdv-side-tabs" role="tablist">
          <button type="button" class="mdv-side-tab is-active" role="tab" aria-selected="true" data-side-tab="clickup">
            <svg viewBox="0 0 16 16" width="13" height="13" fill="currentColor"><path d="M8 1.5 2.5 6.3l1.8 2.05L8 5.1l3.7 3.25 1.8-2.05L8 1.5Zm-4.3 8.15-1.6 2.1C3.75 13.3 5.75 14.2 8 14.2s4.25-.9 5.9-2.45l-1.6-2.1C11.1 10.8 9.65 11.5 8 11.5s-3.1-.7-4.3-1.85Z"/></svg>
            <span>Clickup</span>
            <span id="mdv-cu-count-chip" class="mdv-count-chip" hidden>0</span>
          </button>
          <button type="button" class="mdv-side-tab" role="tab" aria-selected="false" data-side-tab="calendar">
            <svg viewBox="0 0 16 16" width="13" height="13" fill="currentColor"><path d="M4.75 0a.75.75 0 0 1 .75.75V2h5V.75a.75.75 0 0 1 1.5 0V2h1.25c.966 0 1.75.784 1.75 1.75v10.5A1.75 1.75 0 0 1 13.25 16H2.75A1.75 1.75 0 0 1 1 14.25V3.75C1 2.784 1.784 2 2.75 2H4V.75A.75.75 0 0 1 4.75 0ZM2.5 7.5v6.75c0 .138.112.25.25.25h10.5a.25.25 0 0 0 .25-.25V7.5Zm10.75-4H2.75a.25.25 0 0 0-.25.25V6h11V3.75a.25.25 0 0 0-.25-.25Z"/></svg>
            <span>Calendar</span>
            <span id="mdv-gcal-count-chip" class="mdv-count-chip" hidden>0</span>
          </button>
          <button type="button" class="mdv-side-tab" role="tab" aria-selected="false" data-side-tab="mail">
            <svg viewBox="0 0 16 16" width="13" height="13" fill="currentColor"><path d="M1.75 2h12.5c.966 0 1.75.784 1.75 1.75v8.5A1.75 1.75 0 0 1 14.25 14H1.75A1.75 1.75 0 0 1 0 12.25v-8.5C0 2.784.784 2 1.75 2ZM1.5 5.19v7.06c0 .138.112.25.25.25h12.5a.25.25 0 0 0 .25-.25V5.19L8.39 9.39a.75.75 0 0 1-.78 0L1.5 5.19Zm13-1.44a.25.25 0 0 0-.25-.25H1.75a.25.25 0 0 0-.25.25v.16L8 7.82l6.5-3.91v-.16Z"/></svg>
            <span>Mail</span>
            <span id="mdv-gmail-count-chip" class="mdv-count-chip" hidden>0</span>
          </button>
          <button type="button" class="mdv-side-tab" role="tab" aria-selected="false" data-side-tab="github">
            <svg viewBox="0 0 16 16" width="13" height="13" fill="currentColor"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0 0 16 8c0-4.42-3.58-8-8-8Z"/></svg>
            <span>GitHub</span>
            <span id="mdv-gh-count-chip" class="mdv-count-chip" hidden>0</span>
          </button>
        </div>

        <div id="mdv-md-toolbar" class="mdv-side-toolbar" data-overlayscrollbars-initialize hidden style="display:none">
          <div class="mdv-side-toolbar-inner">
            <button type="button" id="mdv-toggle-files" class="mdv-pane-btn{active_btn_cls}" title="Mostrar/ocultar árbol de archivos .md (e)">
              <span>Archivos</span>
              <span id="mdv-total-files" class="mdv-count-chip">{total_files}</span>
            </button>
            <button type="button" id="mdv-md-refresh" class="mdv-pane-btn" title="Actualizar listado de archivos Markdown (r)">↻ Actualizar</button>
            <button type="button" id="mdv-split-vertical" class="mdv-pane-btn" title="Dividir MD a la derecha">MD |</button>
            <button type="button" id="mdv-split-horizontal" class="mdv-pane-btn" title="Dividir MD abajo">MD —</button>
            <button type="button" id="mdv-open-search" class="mdv-pane-btn" title="Buscar en documento (/)">/</button>
            <button type="button" id="mdv-toggle-wide" class="mdv-pane-btn" title="Alternar ancho de lectura (w)">Ancho</button>
            <button type="button" id="mdv-toggle-toc" class="mdv-pane-btn" title="Mostrar/ocultar Índice (t)">Índice</button>
          </div>
        </div>

        <div id="mdv-cu-toolbar" class="mdv-side-toolbar" data-overlayscrollbars-initialize hidden>
          <div class="mdv-side-toolbar-inner">
            <button type="button" id="mdv-cu-refresh" class="mdv-pane-btn" title="Actualizar listado de tareas">↻ Actualizar</button>
            <button type="button" id="mdv-cu-settings-btn" class="mdv-pane-btn" title="Configurar Personal API Token de ClickUp">⚙ Token</button>
          </div>
        </div>

        <div id="mdv-gcal-toolbar" class="mdv-side-toolbar" data-overlayscrollbars-initialize hidden>
          <div class="mdv-side-toolbar-inner">
            <button type="button" id="mdv-gcal-refresh" class="mdv-pane-btn" title="Actualizar eventos de Google Calendar (r)">↻ Actualizar</button>
            <button type="button" id="mdv-gcal-settings-btn" class="mdv-pane-btn" title="Cuenta y conexión de Google">⚙ Cuenta</button>
          </div>
        </div>

        <div id="mdv-gmail-toolbar" class="mdv-side-toolbar" data-overlayscrollbars-initialize hidden>
          <div class="mdv-side-toolbar-inner">
            <button type="button" id="mdv-gmail-refresh" class="mdv-pane-btn" title="Actualizar correos de Gmail (r)">↻ Actualizar</button>
            <button type="button" id="mdv-gmail-settings-btn" class="mdv-pane-btn" title="Cuenta y conexión de Google">⚙ Cuenta</button>
          </div>
        </div>

        <div id="mdv-gh-toolbar" class="mdv-side-toolbar" data-overlayscrollbars-initialize hidden>
          <div class="mdv-side-toolbar-inner">
            <button type="button" id="mdv-gh-refresh" class="mdv-pane-btn" title="Actualizar proyectos, ramas y PRs de GitHub (r)">↻ Actualizar</button>
            <button type="button" id="mdv-gh-settings-btn" class="mdv-pane-btn" title="Configurar conexión y token de GitHub">⚙ Token</button>
          </div>
        </div>
      </div>

      <!-- v2.8: el visor Markdown vive ahora como panel dentro de las terminales. Este bloque queda oculto solo como andamiaje interno. -->
      <div id="mdv-tab-markdown" class="mdv-side-tabpanel" hidden style="display:none" aria-hidden="true">
        <aside class="mdv-sidebar-files">
          <div class="mdv-explorer-top">
            <div class="mdv-explorer-header">
              <h2 class="mdv-panel-title" title="{ws_full}">{ws_name}</h2>
              <div class="mdv-explorer-actions">
                <button type="button" id="mdv-tree-refresh" class="mdv-mini-btn" title="Actualizar listado de archivos .md (r)">↻</button>
                <button type="button" id="mdv-tree-expand-all" class="mdv-mini-btn" title="Expandir subcarpetas">+</button>
                <button type="button" id="mdv-tree-collapse-all" class="mdv-mini-btn" title="Colapsar subcarpetas">−</button>
              </div>
            </div>
            <div class="mdv-file-filter-wrap">
              <input id="mdv-file-filter" type="text" placeholder="Filtrar .md... (Ctrl+P)" autocomplete="off" spellcheck="false" />
            </div>
          </div>
          <div id="mdv-files-scroll" class="mdv-sidebar-scroll" data-overlayscrollbars-initialize>
            <ul id="mdv-file-list" class="mdv-file-tree">{tree_html}</ul>
          </div>
        </aside>

        <div id="mdv-md-zone" class="mdv-md-zone" data-md-count="1">
          <div id="mdv-initial-html" hidden>{body_html}</div>
        </div>

        <aside class="mdv-sidebar-toc">
          <h2 class="mdv-panel-title mdv-toc-top">En esta página</h2>
          <div id="mdv-toc-scroll" class="mdv-sidebar-scroll" data-overlayscrollbars-initialize>
            <ul id="mdv-toc-list" class="mdv-toc-list">{toc_html}</ul>
          </div>
        </aside>
      </div>

      <div id="mdv-tab-clickup" class="mdv-side-tabpanel mdv-cu-panel">
        <div id="mdv-cu-auth-view" class="mdv-cu-auth-wrap" data-overlayscrollbars-initialize>
          <div class="mdv-cu-card">
            <div class="mdv-cu-card-head">
              <div>
                <h3>Conectar con ClickUp</h3>
                <p>En ClickUp abre <strong>Settings → Apps → API Token</strong>, genera o copia tu token personal (<code>pk_...</code>) y pégalo aquí.</p>
              </div>
            </div>

            <div>
              <button type="button" id="mdv-cu-open-apps-btn" class="mdv-pane-btn">
                Abrir ClickUp → Settings / Apps ↗
              </button>
            </div>

            <label class="mdv-cu-field">
              <span>Personal API Token</span>
              <input id="mdv-cu-token" type="password" placeholder="pk_..." autocomplete="off" spellcheck="false" />
            </label>

            <div id="mdv-cu-auth-error" class="mdv-cu-error" hidden></div>

            <div class="mdv-cu-actions">
              <button type="button" id="mdv-cu-connect-btn" class="mdv-cu-primary-btn">
                Conectar cuenta
              </button>
              <button type="button" id="mdv-cu-back-tasks-btn" class="mdv-pane-btn" hidden>Volver a tareas</button>
              <button type="button" id="mdv-cu-disconnect-btn" class="mdv-pane-btn mdv-cu-danger-btn" hidden>Desconectar cuenta</button>
            </div>
          </div>
        </div>

        <div id="mdv-cu-tasks-view" class="mdv-cu-tasks-wrap" hidden>
          <div class="mdv-cu-filterbar">
            <div class="mdv-cu-filterbar-top">
              <select id="mdv-cu-team-select" class="mdv-theme-select mdv-cu-team-select" title="Workspace de ClickUp"></select>
              <select id="mdv-cu-area-select" class="mdv-theme-select mdv-cu-area-select" aria-label="Filtrar por área" title="Filtrar tareas según área">
                <option value="all">Todas las áreas</option>
                <option value="Producto (Sietea y Sieteav2)">Producto (Sietea y Sieteav2)</option>
                <option value="Producto (Dashboard y móvil)">Producto (Dashboard y móvil)</option>
                <option value="Producto Interno">Producto Interno</option>
                <option value="Infraestructura y seguridad">Infraestructura y seguridad</option>
                <option value="Automatizaciones Operativas">Automatizaciones Operativas</option>
              </select>
              <select id="mdv-cu-group-select" class="mdv-theme-select mdv-cu-group-select" aria-label="Agrupar tareas" title="Agrupar tareas por estado, asignado o creador (g)">
                <option value="status" selected>Por estado</option>
                <option value="assignee">Por asignado</option>
                <option value="creator">Por creador</option>
              </select>
              <span id="mdv-cu-user-badge" class="mdv-cu-user-badge" title="Usuario conectado"></span>
            </div>
            <div id="mdv-cu-assignee-scroll" class="mdv-cu-assignee-scroll" data-overlayscrollbars-initialize>
              <div id="mdv-cu-assignee-tabs" class="mdv-cu-assignee-tabs" role="tablist" aria-label="Responsables"></div>
            </div>
            <div class="mdv-cu-search-row">
              <div class="mdv-cu-search-field">
                <input id="mdv-cu-search" type="text" placeholder="Filtrar o pegar ID / URL de tarea (Enter busca en ClickUp)..." autocomplete="off" spellcheck="false" />
                <button type="button" id="mdv-cu-search-clear" class="mdv-cu-search-clear" title="Borrar búsqueda" aria-label="Borrar búsqueda" hidden>✕</button>
              </div>
              <button type="button" id="mdv-cu-lookup-btn" class="mdv-pane-btn mdv-cu-lookup-btn" title="Buscar tarea por ID o URL directamente en ClickUp">Buscar ID</button>
            </div>
          </div>

          <div id="mdv-cu-tasks-error" class="mdv-cu-error" hidden></div>

          <div id="mdv-cu-scroll" class="mdv-cu-scroll" data-overlayscrollbars-initialize>
            <div id="mdv-cu-loading" class="mdv-cu-empty" hidden>Cargando tareas de ClickUp...</div>
            <div id="mdv-cu-empty" class="mdv-cu-empty" hidden>No se encontraron tareas abiertas con este filtro.</div>
            <ul id="mdv-cu-task-list" class="mdv-cu-task-list"></ul>
            <div id="mdv-cu-more-wrap" class="mdv-cu-more-wrap" hidden>
              <button type="button" id="mdv-cu-load-more" class="mdv-pane-btn">Cargar más tareas</button>
            </div>
          </div>
        </div>
      </div>

      <div id="mdv-tab-calendar" class="mdv-side-tabpanel mdv-cu-panel mdv-google-panel" hidden>
        <div id="mdv-gcal-auth-view" class="mdv-cu-auth-wrap" data-overlayscrollbars-initialize>
          <div class="mdv-cu-card" data-google-auth-card="calendar"></div>
        </div>

        <div id="mdv-gcal-events-view" class="mdv-cu-tasks-wrap" hidden>
          <div class="mdv-cu-filterbar">
            <div class="mdv-cu-filterbar-top">
              <select id="mdv-gcal-range-select" class="mdv-theme-select mdv-cu-area-select" aria-label="Rango de fechas" title="Rango de eventos de Google Calendar">
                <option value="today">Hoy</option>
                <option value="week">Próximos 7 días</option>
                <option value="upcoming" selected>Próximos 14 días</option>
                <option value="recent">Últimos 7 y próximos 7 días</option>
              </select>
              <span id="mdv-gcal-user-badge" class="mdv-cu-user-badge" title="Cuenta de Google conectada" hidden></span>
            </div>
            <div class="mdv-cu-search-row">
              <div class="mdv-cu-search-field">
                <input id="mdv-gcal-search" type="text" placeholder="Filtrar eventos por título, organizador o asistente..." autocomplete="off" spellcheck="false" />
                <button type="button" id="mdv-gcal-search-clear" class="mdv-cu-search-clear" title="Borrar búsqueda" aria-label="Borrar búsqueda" hidden>✕</button>
              </div>
            </div>
          </div>

          <div id="mdv-gcal-error" class="mdv-cu-error" hidden></div>

          <div id="mdv-gcal-scroll" class="mdv-cu-scroll" data-overlayscrollbars-initialize>
            <div id="mdv-gcal-loading" class="mdv-cu-empty" hidden>Cargando eventos de Google Calendar...</div>
            <div id="mdv-gcal-empty" class="mdv-cu-empty" hidden>No hay eventos en este rango de fechas.</div>
            <ul id="mdv-gcal-list" class="mdv-cu-task-list"></ul>
          </div>
        </div>
      </div>

      <div id="mdv-tab-mail" class="mdv-side-tabpanel mdv-cu-panel mdv-google-panel" hidden>
        <div id="mdv-gmail-auth-view" class="mdv-cu-auth-wrap" data-overlayscrollbars-initialize>
          <div class="mdv-cu-card" data-google-auth-card="mail"></div>
        </div>

        <div id="mdv-gmail-messages-view" class="mdv-cu-tasks-wrap" hidden>
          <div class="mdv-cu-filterbar">
            <div class="mdv-cu-filterbar-top">
              <select id="mdv-gmail-filter-select" class="mdv-theme-select mdv-cu-area-select" aria-label="Bandeja de Gmail" title="Filtrar correos de Gmail">
                <option value="inbox" selected>Recibidos (Inbox)</option>
                <option value="unread">No leídos</option>
                <option value="important">Importantes</option>
                <option value="starred">Destacados</option>
                <option value="all">Todos los correos</option>
              </select>
              <span id="mdv-gmail-user-badge" class="mdv-cu-user-badge" title="Cuenta de Google conectada" hidden></span>
            </div>
            <div class="mdv-cu-search-row">
              <div class="mdv-cu-search-field">
                <input id="mdv-gmail-search" type="text" placeholder="Filtrar o buscar en Gmail (Enter busca en Gmail, ej: from:ana)..." autocomplete="off" spellcheck="false" />
                <button type="button" id="mdv-gmail-search-clear" class="mdv-cu-search-clear" title="Borrar búsqueda" aria-label="Borrar búsqueda" hidden>✕</button>
              </div>
              <button type="button" id="mdv-gmail-query-btn" class="mdv-pane-btn mdv-cu-lookup-btn" title="Ejecutar búsqueda directamente en Gmail">Buscar</button>
            </div>
          </div>

          <div id="mdv-gmail-error" class="mdv-cu-error" hidden></div>

          <div id="mdv-gmail-scroll" class="mdv-cu-scroll" data-overlayscrollbars-initialize>
            <div id="mdv-gmail-loading" class="mdv-cu-empty" hidden>Cargando correos de Gmail...</div>
            <div id="mdv-gmail-empty" class="mdv-cu-empty" hidden>No se encontraron correos con este filtro.</div>
            <ul id="mdv-gmail-list" class="mdv-cu-task-list"></ul>
            <div id="mdv-gmail-more-wrap" class="mdv-cu-more-wrap" hidden>
              <button type="button" id="mdv-gmail-load-more" class="mdv-pane-btn">Cargar más correos</button>
            </div>
          </div>
        </div>
      </div>

      <div id="mdv-tab-github" class="mdv-side-tabpanel mdv-cu-panel mdv-gh-panel" hidden>
        <div id="mdv-gh-auth-view" class="mdv-cu-auth-wrap" data-overlayscrollbars-initialize>
          <div class="mdv-cu-card">
            <div class="mdv-cu-card-head">
              <div>
                <h3>Conectar con GitHub</h3>
                <p><code>mdv</code> detecta automáticamente tu sesión de <strong>GitHub CLI</strong> (<code>gh auth login</code>) o <code>GH_TOKEN</code>. También puedes guardar un <strong>Personal Access Token</strong> con alcance <code>repo</code> (usado tanto aquí como para consultar los PRs en ClickUp).</p>
              </div>
            </div>

            <div id="mdv-gh-account-status" class="mdv-gh-account-status" hidden></div>

            <div>
              <button type="button" id="mdv-gh-open-tokens-btn" class="mdv-pane-btn">
                Abrir GitHub → Personal Access Tokens ↗
              </button>
            </div>

            <label class="mdv-cu-field">
              <span>Personal Access Token (opcional si usas <code>gh</code>)</span>
              <input id="mdv-gh-token" type="password" placeholder="ghp_... o github_pat_..." autocomplete="off" spellcheck="false" />
            </label>

            <div id="mdv-gh-auth-error" class="mdv-cu-error" hidden></div>

            <div class="mdv-cu-actions">
              <button type="button" id="mdv-gh-connect-btn" class="mdv-cu-primary-btn">
                Conectar cuenta
              </button>
              <button type="button" id="mdv-gh-back-btn" class="mdv-pane-btn" hidden>Volver a ramas</button>
              <button type="button" id="mdv-gh-disconnect-btn" class="mdv-pane-btn mdv-cu-danger-btn" hidden>Borrar token guardado</button>
            </div>
          </div>
        </div>

        <div id="mdv-gh-branches-view" class="mdv-cu-tasks-wrap" hidden>
          <div class="mdv-cu-filterbar">
            <div class="mdv-cu-filterbar-top">
              <select id="mdv-gh-project-select" class="mdv-theme-select mdv-cu-area-select" aria-label="Filtrar por proyecto" title="Filtrar ramas por proyecto">
                <option value="all">Todos los proyectos</option>
              </select>
              <select id="mdv-gh-pr-filter-select" class="mdv-theme-select mdv-cu-group-select" aria-label="Filtrar por estado de PR" title="Filtrar ramas según estado de PR (g)">
                <option value="active" selected>Ramas abiertas</option>
                <option value="with_pr">Con PR abierto</option>
                <option value="without_pr">Sin PR</option>
                <option value="all">Todas (incl. default)</option>
              </select>
              <span id="mdv-gh-user-badge" class="mdv-cu-user-badge" title="Usuario de GitHub conectado" hidden></span>
            </div>
            <div id="mdv-gh-author-scroll" class="mdv-cu-assignee-scroll" data-overlayscrollbars-initialize>
              <div id="mdv-gh-author-tabs" class="mdv-cu-assignee-tabs" role="tablist" aria-label="Filtrar por autor o equipo"></div>
            </div>
            <div class="mdv-cu-search-row">
              <div class="mdv-cu-search-field">
                <input id="mdv-gh-search" type="text" placeholder="Filtrar por rama, proyecto, #PR, código DEV-... o autor..." autocomplete="off" spellcheck="false" />
                <button type="button" id="mdv-gh-search-clear" class="mdv-cu-search-clear" title="Borrar búsqueda" aria-label="Borrar búsqueda" hidden>✕</button>
              </div>
            </div>
          </div>

          <div id="mdv-gh-error" class="mdv-cu-error" hidden></div>

          <div id="mdv-gh-scroll" class="mdv-cu-scroll" data-overlayscrollbars-initialize>
            <div id="mdv-gh-loading" class="mdv-cu-empty" hidden>Cargando proyectos, ramas y PRs de GitHub...</div>
            <div id="mdv-gh-empty" class="mdv-cu-empty" hidden>No se encontraron ramas abiertas con este filtro.</div>
            <ul id="mdv-gh-list" class="mdv-cu-task-list"></ul>
          </div>
        </div>
      </div>
      <div id="mdv-side-dock-slot" class="mdv-side-dock-slot" hidden aria-hidden="true"></div>
    </section>
  </div>

  <div id="mdv-search-bar" class="mdv-search-bar" hidden>
    <span class="mdv-search-Slash">/</span>
    <input id="mdv-search-input" type="text" placeholder="Buscar en documento Markdown... (Enter fijar, n/N navegar, Esc cerrar)" autocomplete="off" spellcheck="false" />
    <span id="mdv-search-count" class="mdv-search-count">0 / 0</span>
    <button type="button" id="mdv-search-prev" class="mdv-icon-btn" title="Anterior (N)">N</button>
    <button type="button" id="mdv-search-next" class="mdv-icon-btn" title="Siguiente (n)">n</button>
    <button type="button" id="mdv-search-close" class="mdv-icon-btn" title="Cerrar (Esc)">Esc</button>
  </div>

  <div class="mdv-vim-hud">
    <span id="mdv-vim-toast" class="mdv-vim-toast" hidden></span>
    <span id="mdv-vim-keys" class="mdv-vim-keys" hidden></span>
    <section id="mdv-music-widget" class="mdv-music-widget" hidden aria-label="Controles de música actual">
      <button type="button" id="mdv-music-collapse-btn" class="mdv-music-eq-btn" title="Minimizar o expandir info de canción">
        <span class="mdv-music-eq" aria-hidden="true">
          <i class="b1"></i><i class="b2"></i><i class="b3"></i>
        </span>
      </button>
      <div id="mdv-music-meta" class="mdv-music-meta">
        <span id="mdv-music-title" class="mdv-music-title">Sin reproducción</span>
        <span id="mdv-music-artist" class="mdv-music-artist" hidden></span>
      </div>
      <div class="mdv-music-controls" role="group" aria-label="Reproducción">
        <button type="button" class="mdv-music-btn" data-music-action="prev" title="Canción anterior" aria-label="Anterior">
          <svg viewBox="0 0 16 16" width="12" height="12" fill="currentColor"><path d="M3 3.2a.75.75 0 0 1 1.5 0v4.02l6.9-4.14A.75.75 0 0 1 12.5 3.72v8.56a.75.75 0 0 1-1.1.64L4.5 8.78v4.02a.75.75 0 0 1-1.5 0V3.2Z"/></svg>
        </button>
        <button type="button" id="mdv-music-play-btn" class="mdv-music-btn is-play" data-music-action="play_pause" title="Reproducir / Pausar" aria-label="Reproducir o pausar">
          <svg class="mdv-music-icon-play" viewBox="0 0 16 16" width="12" height="12" fill="currentColor"><path d="M4.5 2.9a.8.8 0 0 1 1.22-.68l7.4 4.6a.8.8 0 0 1 0 1.36l-7.4 4.6a.8.8 0 0 1-1.22-.68V2.9Z"/></svg>
          <svg class="mdv-music-icon-pause" viewBox="0 0 16 16" width="12" height="12" fill="currentColor"><path d="M4.2 2.8h2.6a.6.6 0 0 1 .6.6v9.2a.6.6 0 0 1-.6.6H4.2a.6.6 0 0 1-.6-.6V3.4a.6.6 0 0 1 .6-.6Zm5 0h2.6a.6.6 0 0 1 .6.6v9.2a.6.6 0 0 1-.6.6H9.2a.6.6 0 0 1-.6-.6V3.4a.6.6 0 0 1 .6-.6Z"/></svg>
        </button>
        <button type="button" class="mdv-music-btn" data-music-action="next" title="Siguiente canción" aria-label="Siguiente">
          <svg viewBox="0 0 16 16" width="12" height="12" fill="currentColor"><path d="M13 3.2a.75.75 0 0 0-1.5 0v4.02L4.6 3.08A.75.75 0 0 0 3.5 3.72v8.56a.75.75 0 0 0 1.1.64l6.9-4.14v4.02a.75.75 0 0 0 1.5 0V3.2Z"/></svg>
        </button>
      </div>
      <button type="button" id="mdv-music-hide-btn" class="mdv-music-close-btn" title="Ocultar controles de música (activar en ⚙)" aria-label="Ocultar controles de música">✕</button>
      <div class="mdv-music-progress" aria-hidden="true"><span id="mdv-music-progress-bar"></span></div>
    </section>
    <button type="button" id="mdv-mb-restore-pill" class="mdv-mb-restore-pill" hidden title="Restaurar mini navegador">
      <span class="mdv-mb-restore-dot"></span>
      <span id="mdv-mb-restore-label">Mini navegador</span>
    </button>
    <span id="mdv-vim-pos" class="mdv-vim-pos">TERM</span>
  </div>

  <section id="mdv-mini-browser" class="mdv-mini-browser" hidden aria-label="Mini navegador flotante">
    <div class="mdv-mb-resize-handle is-nw" data-mb-resize="nw" title="Arrastra para redimensionar · Doble clic 16:9"></div>
    <div class="mdv-mb-resize-handle is-n" data-mb-resize="n" title="Arrastra para redimensionar alto"></div>
    <div class="mdv-mb-resize-handle is-w" data-mb-resize="w" title="Arrastra para redimensionar ancho"></div>
    <div id="mdv-mb-hover-strip" class="mdv-mb-hover-strip" aria-hidden="true"></div>
    <div class="mdv-mb-topbar">
      <button type="button" id="mdv-mb-home-btn" class="mdv-mb-btn" title="Inicio y búsqueda rápida de YouTube">
        <svg viewBox="0 0 16 16" width="12" height="12" fill="currentColor"><path d="M14.7 4.3a1.9 1.9 0 0 0-1.34-1.35C12.18 2.6 8 2.6 8 2.6s-4.18 0-5.36.35A1.9 1.9 0 0 0 1.3 4.3C1 5.48 1 8 1 8s0 2.52.3 3.7a1.9 1.9 0 0 0 1.34 1.35c1.18.35 5.36.35 5.36.35s4.18 0 5.36-.35a1.9 1.9 0 0 0 1.34-1.35C15 10.52 15 8 15 8s0-2.52-.3-3.7ZM6.55 10.3V5.7L10.6 8l-4.05 2.3Z"/></svg>
      </button>
      <button type="button" id="mdv-mb-back-btn" class="mdv-mb-btn" title="Atrás">‹</button>
      <button type="button" id="mdv-mb-fwd-btn" class="mdv-mb-btn" title="Adelante">›</button>
      <form id="mdv-mb-form" class="mdv-mb-form" autocomplete="off">
        <input id="mdv-mb-input" class="mdv-mb-input" type="text" placeholder="Buscar en YouTube o pegar URL..." spellcheck="false" autocomplete="off" />
      </form>
      <button type="button" id="mdv-mb-borderless-btn" class="mdv-mb-btn" title="Modo cine / sin bordes: video al 100% y barra auto-oculta">▣</button>
      <button type="button" id="mdv-mb-dock-btn" class="mdv-mb-btn" title="Anclar abajo en la barra lateral (Clickup, Calendar, Mail y GitHub quedan arriba)" aria-label="Anclar a barra lateral">
        <svg viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"><rect x="1.5" y="2" width="13" height="12" rx="2"/><path d="M7.5 2v12"/><path d="M7.5 9.2h7"/><rect x="8.6" y="10.2" width="4.8" height="2.7" rx="0.5" fill="currentColor" stroke="none"/></svg>
      </button>
      <button type="button" id="mdv-mb-reload-btn" class="mdv-mb-btn" title="Recargar">↻</button>
      <button type="button" id="mdv-mb-ext-btn" class="mdv-mb-btn" title="Abrir en navegador externo">↗</button>
      <button type="button" id="mdv-mb-full-btn" class="mdv-mb-btn" title="Pantalla completa / Restaurar (Esc)">⤢</button>
      <button type="button" id="mdv-mb-min-btn" class="mdv-mb-btn" title="Minimizar manteniendo reproducción">─</button>
      <button type="button" id="mdv-mb-close-btn" class="mdv-mb-btn is-close" title="Cerrar mini navegador (activar en ⚙)">✕</button>
    </div>
    <div id="mdv-mb-stage" class="mdv-mb-stage">
      <div id="mdv-mb-home" class="mdv-mb-home"></div>
      <iframe
        id="mdv-mb-frame"
        class="mdv-mb-frame"
        title="Mini navegador"
        referrerpolicy="strict-origin-when-cross-origin"
        allow="autoplay; fullscreen; picture-in-picture; encrypted-media; clipboard-write"
        allowfullscreen
        hidden
      ></iframe>
      <div class="mdv-mb-drag-shield" aria-hidden="true"></div>
    </div>
  </section>

  <div id="mdv-term-park" class="mdv-term-park" aria-hidden="true"></div>

  <div id="mdv-modal" class="mdv-modal" hidden>
    <div id="mdv-modal-scroll" class="mdv-modal-content" data-overlayscrollbars-initialize>
      <div id="mdv-modal-body"></div>
    </div>
  </div>

  <script>
    window.__MDV_INITIAL__ = {init_json};
  </script>
  <script src="/vendor/overlayscrollbars/overlayscrollbars.browser.es6.min.js"></script>
  <script src="/vendor/xterm/xterm.js"></script>
  <script src="/vendor/xterm/addon-fit.js"></script>
  <script src="/vendor/fzf/fzf.umd.js"></script>
  <script src="/vendor/highlight/highlight.min.js"></script>
  <script src="/vendor/katex/katex.min.js"></script>
  <script src="/vendor/mermaid/mermaid.min.js"></script>
  <script src="/assets/app.js?v=2.46.8"></script>
</body>
</html>"#,
        theme = workspace::escape_html_attr(&state.default_theme),
        ui_scale_css = ui_scale_css,
        html_win_cls = html_win_cls,
        html_win_max = html_win_max,
        title = workspace::escape_html_attr(&page_title),
        body_cls_str = body_cls_str,
        active_btn_cls = active_btn_cls,
        total_files = root_listing.total_entries(),
        remote_badge_hidden = remote_badge_hidden,
        wsl_wrap_hidden = wsl_wrap_hidden,
        wsl_btn_label = workspace::escape_html_attr(&wsl_btn_label),
        wsl_options_html = wsl_options_html,
        ws_name = workspace::escape_html_attr(&workspace_name),
        ws_full = workspace::escape_html_attr(&ws_full_str),
        rel_display = workspace::escape_html_attr(&rel_display),
        tree_html = tree_html,
        body_html = initial_body_html,
        toc_html = toc_html,
        init_json = init_json,
        logo_svg = assets::LOGO_SVG_STR,
        app_ver = env!("CARGO_PKG_VERSION")
    )
}

async fn index_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<DocQuery>,
) -> impl IntoResponse {
    let page = tokio::task::spawn_blocking(move || {
        let ws_loc = state.workspace_loc();
        if let instabox::FsLocation::Local(ref ws_dir) = ws_loc {
            let wsl_pref = Some(load_user_config().wsl_distro).filter(|s| !s.is_empty());
            state
                .pty_mgr
                .set_primary_prewarm_target(ws_dir.clone(), wsl_pref.clone());
            state.pty_mgr.schedule_prewarm(
                ws_dir.clone(),
                wsl_pref,
                90,
                26,
                Arc::clone(&state.instabox_mgr),
                Duration::ZERO,
            );
        }
        let explicit_target = q
            .file
            .as_deref()
            .and_then(instabox::FsLocation::parse);

        match ws_loc {
            instabox::FsLocation::Local(ref ws_dir) => {
                let target_loc = explicit_target
                    .filter(|loc| loc.as_local_path().map(|p| p.is_file()).unwrap_or(false))
                    .or_else(|| {
                        state
                            .initial_file()
                            .filter(|loc| loc.as_local_path().map(|p| p.is_file()).unwrap_or(false))
                    });

                let target_path = target_loc.as_ref().and_then(|l| l.as_local_path());
                let root_listing = workspace::list_directory_html(ws_dir, ws_dir, target_path, true);
                let rendered = if let Some(fp) = target_path {
                    if let Some(sig) = compute_file_sha1(fp) {
                        if let Ok(mut map) = state.watched_files.lock() {
                            map.insert(fp.to_path_buf(), sig);
                        }
                    }
                    let raw = fs::read_to_string(fp).unwrap_or_default();
                    let base_loc = fp
                        .parent()
                        .map(|p| instabox::FsLocation::Local(p.to_path_buf()))
                        .unwrap_or_else(|| ws_loc.clone());
                    markdown::render_markdown_document_at(&raw, &base_loc)
                } else {
                    markdown::RenderedDocument {
                        html: String::new(),
                        toc: Vec::new(),
                        title: None,
                    }
                };

                build_html_shell(&state, &ws_loc, target_loc.as_ref(), &root_listing, &rendered, Some(&q))
            }
            instabox::FsLocation::Instabox {
                ref box_name,
                ref remote_path,
            } => {
                let target_cand = explicit_target.or_else(|| state.initial_file());
                let target_remote = target_cand.as_ref().and_then(|loc| match loc {
                    instabox::FsLocation::Instabox {
                        box_name: b,
                        remote_path: rp,
                    } if b == box_name => Some(rp.as_str()),
                    _ => None,
                });

                match state.instabox_mgr.read_doc(box_name, remote_path, target_remote, true) {
                    Ok(res) => {
                        let listing = res.tree_listing.unwrap_or(workspace::DirectoryListing {
                            dir_count: 0,
                            file_count: 0,
                            html: String::new(),
                        });
                        if res.found {
                            let f_loc = res.file_loc;
                            let base_loc = f_loc
                                .as_ref()
                                .and_then(|l| l.parent())
                                .unwrap_or_else(|| ws_loc.clone());
                            let rendered = markdown::render_markdown_document_at(&res.text, &base_loc);
                            build_html_shell(
                                &state,
                                &ws_loc,
                                f_loc.as_ref(),
                                &listing,
                                &rendered,
                                Some(&q),
                            )
                        } else {
                            let empty_doc = markdown::RenderedDocument {
                                html: String::new(),
                                toc: Vec::new(),
                                title: None,
                            };
                            build_html_shell(&state, &ws_loc, None, &listing, &empty_doc, Some(&q))
                        }
                    }
                    Err(err_msg) => {
                        let empty_listing = workspace::DirectoryListing {
                            dir_count: 0,
                            file_count: 0,
                            html: format!(
                                r#"<li class="mdv-tree-empty">{}</li>"#,
                                workspace::escape_html_attr(&err_msg)
                            ),
                        };
                        let empty_doc = markdown::RenderedDocument {
                            html: String::new(),
                            toc: Vec::new(),
                            title: None,
                        };
                        build_html_shell(&state, &ws_loc, None, &empty_listing, &empty_doc, Some(&q))
                    }
                }
            }
        }
    })
    .await
    .unwrap_or_default();
    Html(page)
}

async fn api_tree_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<TreeQuery>,
) -> Response {
    let res = tokio::task::spawn_blocking(move || {
        let refresh = q.refresh == Some(1);
        if refresh {
            workspace::clear_markdown_dir_cache();
        }
        let ws_loc = state.workspace_loc();
        if let instabox::FsLocation::Local(ref ws_dir) = ws_loc {
            let wsl_pref = Some(load_user_config().wsl_distro).filter(|s| !s.is_empty());
            state
                .pty_mgr
                .set_primary_prewarm_target(ws_dir.clone(), wsl_pref.clone());
            state.pty_mgr.schedule_prewarm(
                ws_dir.clone(),
                wsl_pref,
                90,
                26,
                Arc::clone(&state.instabox_mgr),
                Duration::ZERO,
            );
        }
        let raw_dir = q.dir.as_deref().map(str::trim).unwrap_or("");
        let active_loc = q
            .active
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .and_then(instabox::FsLocation::parse);

        match ws_loc {
            instabox::FsLocation::Local(ref ws_dir) => {
                let target_dir = if raw_dir.is_empty() {
                    ws_dir.clone()
                } else {
                    workspace::clean_canonical_path(Path::new(raw_dir))
                };

                if !target_dir.is_dir() || !workspace::is_within_workspace(ws_dir, &target_dir) {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(serde_json::json!({ "ok": false, "error": "Directorio fuera del workspace o inválido" })),
                    )
                        .into_response();
                }

                let active_path = active_loc
                    .as_ref()
                    .and_then(|l| l.as_local_path())
                    .map(Path::to_path_buf);
                let is_root = &target_dir == ws_dir;
                let listing = workspace::list_directory_html(
                    ws_dir,
                    &target_dir,
                    active_path.as_deref(),
                    is_root,
                );
                let rel_dir = if is_root {
                    String::new()
                } else {
                    workspace::normalize_rel_path(ws_dir, &target_dir)
                };

                Json(serde_json::json!({
                    "ok": true,
                    "dirPath": target_dir.to_string_lossy(),
                    "relDir": rel_dir,
                    "dirCount": listing.dir_count,
                    "fileCount": listing.file_count,
                    "totalEntries": listing.total_entries(),
                    "html": listing.html,
                }))
                .into_response()
            }
            instabox::FsLocation::Instabox {
                ref box_name,
                ref remote_path,
            } => {
                let target_loc = if raw_dir.is_empty() {
                    ws_loc.clone()
                } else {
                    match instabox::FsLocation::parse(raw_dir) {
                        Some(loc @ instabox::FsLocation::Instabox { .. }) => loc,
                        _ => instabox::FsLocation::instabox(box_name, raw_dir),
                    }
                };
                if !ws_loc.is_within(&target_loc) {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(serde_json::json!({ "ok": false, "error": "Directorio fuera del workspace remoto" })),
                    )
                        .into_response();
                }
                let target_remote = match target_loc {
                    instabox::FsLocation::Instabox {
                        remote_path: ref rp,
                        ..
                    } => rp.as_str(),
                    _ => remote_path.as_str(),
                };
                let is_root = target_remote == remote_path;
                match state.instabox_mgr.list_directory_html(
                    box_name,
                    remote_path,
                    target_remote,
                    active_loc.as_ref(),
                    is_root,
                    refresh,
                ) {
                    Ok((dir_uri, rel_dir, listing)) => Json(serde_json::json!({
                        "ok": true,
                        "dirPath": dir_uri,
                        "relDir": rel_dir,
                        "dirCount": listing.dir_count,
                        "fileCount": listing.file_count,
                        "totalEntries": listing.total_entries(),
                        "html": listing.html,
                    }))
                    .into_response(),
                    Err(e) => (
                        StatusCode::BAD_GATEWAY,
                        Json(serde_json::json!({ "ok": false, "error": e })),
                    )
                        .into_response(),
                }
            }
        }
    })
    .await;

    match res {
        Ok(resp) => resp,
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": "Error al leer carpeta" })),
        )
            .into_response(),
    }
}

async fn api_tree_search_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<TreeSearchQuery>,
) -> Response {
    let res = tokio::task::spawn_blocking(move || {
        let ws_loc = state.workspace_loc();
        if let instabox::FsLocation::Local(ref ws_dir) = ws_loc {
            let wsl_pref = Some(load_user_config().wsl_distro).filter(|s| !s.is_empty());
            state
                .pty_mgr
                .set_primary_prewarm_target(ws_dir.clone(), wsl_pref.clone());
            state.pty_mgr.schedule_prewarm(
                ws_dir.clone(),
                wsl_pref,
                90,
                26,
                Arc::clone(&state.instabox_mgr),
                Duration::ZERO,
            );
        }
        let query = q.q.as_deref().unwrap_or("").trim();
        let active_str = q.active.as_deref().unwrap_or("");

        match ws_loc {
            instabox::FsLocation::Local(ref ws_dir) => {
                let (count, html) = workspace::search_markdown_files_html(ws_dir, query, active_str, 60);
                Json(serde_json::json!({
                    "ok": true,
                    "count": count,
                    "html": html,
                }))
                .into_response()
            }
            instabox::FsLocation::Instabox {
                ref box_name,
                ref remote_path,
            } => match state.instabox_mgr.search_markdown_files_html(
                box_name,
                remote_path,
                query,
                active_str,
                60,
            ) {
                Ok((count, html)) => Json(serde_json::json!({
                    "ok": true,
                    "count": count,
                    "html": html,
                }))
                .into_response(),
                Err(e) => (
                    StatusCode::BAD_GATEWAY,
                    Json(serde_json::json!({ "ok": false, "error": e })),
                )
                    .into_response(),
            },
        }
    })
    .await;

    match res {
        Ok(resp) => resp,
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": "Error al filtrar archivos" })),
        )
            .into_response(),
    }
}

// ============================================================================
// MD BROWSE: explorador del buscador Alt+M (Home de mdv + carpetas internas de Claude/Gemini)
// ============================================================================

#[derive(Deserialize, Default)]
struct MdBrowseQuery {
    root: Option<String>,
    dir: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct MdBrowseRoot {
    id: String,
    label: String,
    path: String,
}

/// Raíces navegables que existen: Home de mdv (si es local), `.claude` y `.gemini`
/// (del host y, en Windows, de cada distro WSL).
fn md_browse_roots(state: &AppState) -> Vec<MdBrowseRoot> {
    let mut roots: Vec<MdBrowseRoot> = Vec::new();
    if let instabox::FsLocation::Local(ref ws_dir) = state.workspace_loc() {
        let name = ws_dir
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| ws_dir.to_string_lossy().to_string());
        roots.push(MdBrowseRoot {
            id: "home".to_string(),
            label: format!("Home de mdv · {}", name),
            path: ws_dir.to_string_lossy().to_string(),
        });
    }
    let mut seen: HashSet<String> = HashSet::new();
    let mut push_dir = |roots: &mut Vec<MdBrowseRoot>, id: String, label: String, p: PathBuf| {
        if !p.is_dir() {
            return;
        }
        let key = p.to_string_lossy().to_lowercase();
        if seen.insert(key) {
            roots.push(MdBrowseRoot {
                id,
                label,
                path: p.to_string_lossy().to_string(),
            });
        }
    };
    for (distro, claude_dir) in claude_sessions::discover_claude_roots(state, None) {
        let suffix = distro
            .as_deref()
            .map(|d| format!(" ({})", d))
            .unwrap_or_default();
        let tag = distro.as_deref().map(|d| format!(":{}", d)).unwrap_or_default();
        push_dir(&mut roots, format!("claude{}", tag), format!(".claude{}", suffix), claude_dir.clone());
        if let Some(parent) = claude_dir.parent() {
            push_dir(&mut roots, format!("gemini{}", tag), format!(".gemini{}", suffix), parent.join(".gemini"));
        }
    }
    if let Some(home) = dirs::home_dir() {
        push_dir(&mut roots, "claude".to_string(), ".claude".to_string(), home.join(".claude"));
        push_dir(&mut roots, "gemini".to_string(), ".gemini".to_string(), home.join(".gemini"));
    }
    roots
}

/// `dir` pedido por el cliente -> carpeta a listar, siempre dentro de `root`.
fn resolve_md_browse_target(root: &Path, dir: Option<&str>) -> Result<PathBuf, &'static str> {
    let root_c = workspace::clean_canonical_path(root);
    let raw = dir.map(str::trim).unwrap_or("");
    if raw.is_empty() {
        return Ok(root_c);
    }
    if Path::new(raw)
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("Ruta inválida");
    }
    let target = workspace::clean_canonical_path(Path::new(raw));
    if !target.is_dir() || !workspace::is_within_workspace(&root_c, &target) {
        return Err("Directorio fuera de la raíz permitida");
    }
    Ok(target)
}

/// Índice plano de los .md del Home local (una sola petición; el filtrado fuzzy ocurre en el cliente).
async fn api_md_files_handler(State(state): State<Arc<AppState>>) -> Response {
    let res = tokio::task::spawn_blocking(move || match state.workspace_loc() {
        instabox::FsLocation::Local(ws_dir) => {
            let idx = workspace::list_markdown_files_cached(&ws_dir);
            let list: Vec<serde_json::Value> = idx
                .files
                .iter()
                .map(|f| serde_json::json!({ "p": f.full_path, "r": f.rel_path }))
                .collect();
            Json(serde_json::json!({
                "ok": true,
                "files": list,
                "truncated": idx.truncated,
                "tookMs": idx.took_ms as u64
            }))
            .into_response()
        }
        // Home remoto (Instabox): el cliente cae a /api/tree-search
        instabox::FsLocation::Instabox { .. } => Json(serde_json::json!({
            "ok": false,
            "unsupported": true,
            "error": "Índice no disponible en Home remoto"
        }))
        .into_response(),
    })
    .await;
    match res {
        Ok(r) => r,
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": "Error al indexar archivos" })),
        )
            .into_response(),
    }
}

async fn api_md_browse_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<MdBrowseQuery>,
) -> Response {
    let res = tokio::task::spawn_blocking(move || {
        let roots = md_browse_roots(&state);
        let root_id = q.root.as_deref().map(str::trim).unwrap_or("");
        if root_id.is_empty() {
            return Json(serde_json::json!({ "ok": true, "roots": roots })).into_response();
        }
        let Some(root) = roots.iter().find(|r| r.id == root_id) else {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": "Raíz desconocida" })),
            )
                .into_response();
        };
        let root_path = PathBuf::from(&root.path);
        let target = match resolve_md_browse_target(&root_path, q.dir.as_deref()) {
            Ok(t) => t,
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "ok": false, "error": e })),
                )
                    .into_response();
            }
        };
        let root_c = workspace::clean_canonical_path(&root_path);
        let is_root = target == root_c;
        let listing = workspace::list_directory_html(&root_c, &target, None, false);
        let rel_dir = if is_root {
            String::new()
        } else {
            workspace::normalize_rel_path(&root_c, &target)
        };
        Json(serde_json::json!({
            "ok": true,
            "rootId": root.id,
            "rootLabel": root.label,
            "rootPath": root_c.to_string_lossy(),
            "dirPath": target.to_string_lossy(),
            "relDir": rel_dir,
            "html": listing.html,
        }))
        .into_response()
    })
    .await;
    match res {
        Ok(resp) => resp,
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": "Error al explorar carpetas" })),
        )
            .into_response(),
    }
}

async fn api_doc_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<DocQuery>,
) -> Response {
    let res = tokio::task::spawn_blocking(move || {
        let ws_loc = state.workspace_loc();
        if let instabox::FsLocation::Local(ref ws_dir) = ws_loc {
            let wsl_pref = Some(load_user_config().wsl_distro).filter(|s| !s.is_empty());
            state
                .pty_mgr
                .set_primary_prewarm_target(ws_dir.clone(), wsl_pref.clone());
            state.pty_mgr.schedule_prewarm(
                ws_dir.clone(),
                wsl_pref,
                90,
                26,
                Arc::clone(&state.instabox_mgr),
                Duration::ZERO,
            );
        }
        let explicit_file = q.file.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let explicit_loc = explicit_file.and_then(instabox::FsLocation::parse);
        let want_tree = q.refresh_tree == Some(1) || explicit_file.is_none();

        // Allow loading an explicit instabox:// file even while Home is local (e.g. clicking cross-link)
        if let Some(instabox::FsLocation::Instabox {
            ref box_name,
            ref remote_path,
        }) = explicit_loc
        {
            let root_remote = match ws_loc {
                instabox::FsLocation::Instabox {
                    box_name: ref wb,
                    remote_path: ref wr,
                } if wb == box_name => wr.as_str(),
                _ => remote_path.rsplit_once('/').map(|(p, _)| if p.is_empty() { "/" } else { p }).unwrap_or("/"),
            };
            return match state
                .instabox_mgr
                .read_doc(box_name, root_remote, Some(remote_path), want_tree)
            {
                Ok(doc) if doc.found => {
                    let f_loc = doc
                        .file_loc
                        .unwrap_or_else(|| instabox::FsLocation::instabox(box_name, remote_path));
                    let base_loc = f_loc.parent().unwrap_or_else(|| ws_loc.clone());
                    let rendered = markdown::render_markdown_document_at(&doc.text, &base_loc);
                    let (total_files, tree_html) = match doc.tree_listing {
                        Some(l) => (Some(l.total_entries()), Some(l.html)),
                        None => (None, None),
                    };
                    Json(ApiDocResponse {
                        file_path: f_loc.to_uri_or_path(),
                        file_name: doc.file_name,
                        rel_path: doc.rel_path,
                        total_files,
                        tree_html,
                        html: rendered.html,
                        toc: rendered.toc,
                        title: rendered.title,
                    })
                    .into_response()
                }
                Ok(_) => (
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({ "error": "No se encontró el archivo Markdown remoto" })),
                )
                    .into_response(),
                Err(e) => (
                    StatusCode::BAD_GATEWAY,
                    Json(serde_json::json!({ "error": e })),
                )
                    .into_response(),
            };
        }

        match ws_loc {
            instabox::FsLocation::Local(ref ws_dir) => {
                let target = explicit_loc
                    .and_then(|l| l.as_local_path().map(Path::to_path_buf))
                    .filter(|p| p.is_file())
                    .or_else(|| {
                        state
                            .initial_file()
                            .and_then(|l| l.as_local_path().map(Path::to_path_buf))
                            .filter(|p| p.is_file())
                    })
                    .or_else(|| {
                        let picked = workspace::pick_shallow_default_markdown_file(ws_dir);
                        if let Some(ref p) = picked {
                            if let Ok(mut init_lock) = state.initial_file.write() {
                                *init_lock = Some(instabox::FsLocation::Local(p.clone()));
                            }
                        }
                        picked
                    });

                let Some(target) = target.filter(|p| p.is_file()) else {
                    let ws_name = ws_loc.workspace_display_name();
                    let (total_files, tree_html) = if want_tree {
                        let listing = workspace::list_directory_html(ws_dir, ws_dir, None, false);
                        (Some(listing.total_entries()), Some(listing.html))
                    } else {
                        (None, None)
                    };
                    return Json(ApiDocResponse {
                        file_path: String::new(),
                        file_name: String::new(),
                        rel_path: "Sin .md".to_string(),
                        total_files,
                        tree_html,
                        html: build_empty_markdown_html(&ws_name),
                        toc: Vec::new(),
                        title: None,
                    })
                    .into_response();
                };

                if let Some(sig) = compute_file_sha1(&target) {
                    if let Ok(mut map) = state.watched_files.lock() {
                        map.insert(target.clone(), sig);
                    }
                }

                let raw = fs::read_to_string(&target).unwrap_or_default();
                let base_loc = target
                    .parent()
                    .map(|p| instabox::FsLocation::Local(p.to_path_buf()))
                    .unwrap_or_else(|| ws_loc.clone());
                let rendered = markdown::render_markdown_document_at(&raw, &base_loc);
                let file_str = target.to_string_lossy().to_string();
                let file_name = target
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let rel_raw = workspace::normalize_rel_path(ws_dir, &target);
                let rel_path = if rel_raw.is_empty() {
                    file_name.clone()
                } else {
                    rel_raw
                };

                let (total_files, tree_html) = if want_tree {
                    let listing = workspace::list_directory_html(ws_dir, ws_dir, Some(&target), true);
                    (Some(listing.total_entries()), Some(listing.html))
                } else {
                    (None, None)
                };

                Json(ApiDocResponse {
                    file_path: file_str,
                    file_name,
                    rel_path,
                    total_files,
                    tree_html,
                    html: rendered.html,
                    toc: rendered.toc,
                    title: rendered.title,
                })
                .into_response()
            }
            instabox::FsLocation::Instabox {
                ref box_name,
                ref remote_path,
            } => {
                let init_remote = state.initial_file().and_then(|l| match l {
                    instabox::FsLocation::Instabox {
                        box_name: b,
                        remote_path: rp,
                    } if &b == box_name => Some(rp),
                    _ => None,
                });
                match state.instabox_mgr.read_doc(
                    box_name,
                    remote_path,
                    init_remote.as_deref(),
                    want_tree,
                ) {
                    Ok(doc) => {
                        let (total_files, tree_html) = match doc.tree_listing {
                            Some(l) => (Some(l.total_entries()), Some(l.html)),
                            None => (None, None),
                        };
                        if !doc.found {
                            let ws_name = ws_loc.workspace_display_name();
                            return Json(ApiDocResponse {
                                file_path: String::new(),
                                file_name: String::new(),
                                rel_path: "Sin .md".to_string(),
                                total_files,
                                tree_html,
                                html: build_empty_markdown_html(&ws_name),
                                toc: Vec::new(),
                                title: None,
                            })
                            .into_response();
                        }
                        let f_loc = doc.file_loc.unwrap();
                        if let Ok(mut init_lock) = state.initial_file.write() {
                            *init_lock = Some(f_loc.clone());
                        }
                        let base_loc = f_loc.parent().unwrap_or_else(|| ws_loc.clone());
                        let rendered = markdown::render_markdown_document_at(&doc.text, &base_loc);
                        Json(ApiDocResponse {
                            file_path: f_loc.to_uri_or_path(),
                            file_name: doc.file_name,
                            rel_path: doc.rel_path,
                            total_files,
                            tree_html,
                            html: rendered.html,
                            toc: rendered.toc,
                            title: rendered.title,
                        })
                        .into_response()
                    }
                    Err(e) => (
                        StatusCode::BAD_GATEWAY,
                        Json(serde_json::json!({ "error": e })),
                    )
                        .into_response(),
                }
            }
        }
    })
    .await;

    match res {
        Ok(resp) => resp,
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": "Error al cargar documento" })),
        )
            .into_response(),
    }
}

/// Carpeta `~/Fintree` o `~/fintree` que existe (la primera que sea directorio).
fn default_home_candidate(home: &Path) -> Option<PathBuf> {
    ["Fintree", "fintree"]
        .iter()
        .map(|n| home.join(n))
        .find(|p| p.is_dir())
}

/// Sugerir `~/Fintree` como Home si: abrió sin carpeta explícita, no hay un Home guardado
/// (válido), no pidió "no volver a preguntar", la carpeta existe y no es ya el Home actual.
fn suggest_default_home_in(
    home: &Path,
    last_home: &str,
    dismissed: bool,
    explicit_launch: bool,
    current_ws: Option<&Path>,
) -> Option<PathBuf> {
    if explicit_launch || dismissed {
        return None;
    }
    let last = last_home.trim();
    if !last.is_empty() {
        match instabox::FsLocation::parse(last) {
            Some(instabox::FsLocation::Instabox { .. }) => return None,
            Some(instabox::FsLocation::Local(p)) if p.is_dir() => return None,
            _ => {} // guardado pero ya no existe: se vuelve a sugerir
        }
    }
    let candidate = default_home_candidate(home)?;
    if let Some(cur) = current_ws {
        let a = normalize_workspace_key_str(&workspace::clean_canonical_path(cur).to_string_lossy());
        let b = normalize_workspace_key_str(&workspace::clean_canonical_path(&candidate).to_string_lossy());
        if a == b {
            return None;
        }
    }
    Some(candidate)
}

fn suggest_default_home(
    cfg: &UserConfig,
    ws_loc: &instabox::FsLocation,
    explicit_launch: bool,
) -> Option<PathBuf> {
    let home = dirs::home_dir()?;
    suggest_default_home_in(
        &home,
        &cfg.last_home,
        cfg.home_suggestion_dismissed,
        explicit_launch,
        ws_loc.as_local_path(),
    )
}

async fn api_home_suggestion_dismiss_handler() -> impl IntoResponse {
    let _ = update_user_config(|c| c.home_suggestion_dismissed = true);
    Json(serde_json::json!({ "ok": true }))
}

async fn api_set_workspace_home_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<SetWorkspaceHomePayload>,
) -> Response {
    let res = tokio::task::spawn_blocking(move || {
        let raw_input = payload.path.trim();
        let Some(parsed_loc) = instabox::FsLocation::parse(raw_input) else {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "Ruta vacía" })),
            )
                .into_response();
        };

        match parsed_loc {
            instabox::FsLocation::Local(canonical) => {
                if !canonical.is_dir() {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(serde_json::json!({ "error": format!("No existe el directorio '{}'", raw_input) })),
                    )
                        .into_response();
                }

                state.instabox_mgr.clear_remote_watches_except(None);
                workspace::clear_markdown_dir_cache();
                workspace::invalidate_worktree_cache();
                state.github.invalidate_workspace_caches();
                let default_md = workspace::pick_shallow_default_markdown_file(&canonical);
                let root_listing = workspace::list_directory_html(
                    &canonical,
                    &canonical,
                    default_md.as_deref(),
                    true,
                );

                let new_ws_loc = instabox::FsLocation::Local(canonical.clone());
                let new_file_loc = default_md.as_ref().map(|p| instabox::FsLocation::Local(p.clone()));

                if let Ok(mut ws_lock) = state.workspace_loc.write() {
                    *ws_lock = new_ws_loc.clone();
                }
                if let Ok(mut init_lock) = state.initial_file.write() {
                    *init_lock = new_file_loc;
                }
                if let Ok(mut wf) = state.watched_files.lock() {
                    wf.clear();
                    if let Some(ref f) = default_md {
                        if let Some(sig) = compute_file_sha1(f) {
                            wf.insert(f.clone(), sig);
                        }
                    }
                }

                {
                    let ws_for_index = canonical.clone();
                    std::thread::spawn(move || workspace::prewarm_markdown_index(&ws_for_index));
                }
                let recent_homes = record_recent_home(&new_ws_loc);
                state.github.invalidate_workspace_caches();
                let ws_str = new_ws_loc.to_uri_or_path();
                let _ = update_user_config(|c| c.last_home = ws_str.clone());
                let ws_name = new_ws_loc.workspace_display_name();
                let wsl_pref = Some(load_user_config().wsl_distro).filter(|s| !s.is_empty());
                state
                    .pty_mgr
                    .set_primary_prewarm_target(canonical.clone(), wsl_pref.clone());
                state.pty_mgr.schedule_prewarm(
                    canonical.clone(),
                    wsl_pref,
                    90,
                    26,
                    Arc::clone(&state.instabox_mgr),
                    Duration::ZERO,
                );

                if let Some(target) = default_md.filter(|p| p.is_file()) {
                    let raw = fs::read_to_string(&target).unwrap_or_default();
                    let base_loc = target
                        .parent()
                        .map(|p| instabox::FsLocation::Local(p.to_path_buf()))
                        .unwrap_or_else(|| new_ws_loc.clone());
                    let rendered = markdown::render_markdown_document_at(&raw, &base_loc);
                    let file_str = target.to_string_lossy().to_string();
                    let file_name = target
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let rel_raw = workspace::normalize_rel_path(&canonical, &target);
                    let rel_path = if rel_raw.is_empty() {
                        file_name.clone()
                    } else {
                        rel_raw
                    };

                    Json(SetWorkspaceHomeResponse {
                        ok: true,
                        workspace_dir: ws_str,
                        workspace_name: ws_name,
                        is_remote: false,
                        box_name: None,
                        file_path: file_str,
                        file_name,
                        rel_path,
                        total_files: root_listing.total_entries(),
                        tree_html: root_listing.html,
                        html: rendered.html,
                        toc: rendered.toc,
                        title: rendered.title,
                        recent_homes,
                    })
                    .into_response()
                } else {
                    Json(SetWorkspaceHomeResponse {
                        ok: true,
                        workspace_dir: ws_str,
                        workspace_name: ws_name.clone(),
                        is_remote: false,
                        box_name: None,
                        file_path: String::new(),
                        file_name: String::new(),
                        rel_path: "Sin .md".to_string(),
                        total_files: root_listing.total_entries(),
                        tree_html: root_listing.html,
                        html: build_empty_markdown_html(&ws_name),
                        toc: Vec::new(),
                        title: None,
                        recent_homes,
                    })
                    .into_response()
                }
            }
            instabox::FsLocation::Instabox {
                box_name,
                remote_path,
            } => {
                let resolved = match state
                    .instabox_mgr
                    .resolve_target(&box_name, &remote_path, true, true)
                {
                    Ok(r) => r,
                    Err(e) => {
                        return (
                            StatusCode::BAD_GATEWAY,
                            Json(serde_json::json!({ "error": e })),
                        )
                            .into_response();
                    }
                };

                state
                    .instabox_mgr
                    .clear_remote_watches_except(Some(&box_name));
                if let Ok(mut wf) = state.watched_files.lock() {
                    wf.clear();
                }

                let new_ws_loc = resolved.workspace_loc;
                let new_file_loc = resolved.file_loc;
                if let Ok(mut ws_lock) = state.workspace_loc.write() {
                    *ws_lock = new_ws_loc.clone();
                }
                if let Ok(mut init_lock) = state.initial_file.write() {
                    *init_lock = new_file_loc.clone();
                }

                let recent_homes = record_recent_home(&new_ws_loc);
                state.github.invalidate_workspace_caches();
                let ws_str = new_ws_loc.to_uri_or_path();
                let _ = update_user_config(|c| c.last_home = ws_str.clone());
                let ws_name = new_ws_loc.workspace_display_name();
                let root_listing = resolved.tree_listing.unwrap_or(workspace::DirectoryListing {
                    dir_count: 0,
                    file_count: 0,
                    html: String::new(),
                });

                if let (Some(f_loc), Some(raw_md)) = (new_file_loc, resolved.doc_text) {
                    let base_loc = f_loc.parent().unwrap_or_else(|| new_ws_loc.clone());
                    let rendered = markdown::render_markdown_document_at(&raw_md, &base_loc);
                    let file_name = f_loc.leaf_name();
                    let rel_raw = new_ws_loc.normalize_rel_path(&f_loc);
                    let rel_path = if rel_raw.is_empty() {
                        file_name.clone()
                    } else {
                        rel_raw
                    };

                    Json(SetWorkspaceHomeResponse {
                        ok: true,
                        workspace_dir: ws_str,
                        workspace_name: ws_name,
                        is_remote: true,
                        box_name: Some(box_name),
                        file_path: f_loc.to_uri_or_path(),
                        file_name,
                        rel_path,
                        total_files: root_listing.total_entries(),
                        tree_html: root_listing.html,
                        html: rendered.html,
                        toc: rendered.toc,
                        title: rendered.title,
                        recent_homes,
                    })
                    .into_response()
                } else {
                    Json(SetWorkspaceHomeResponse {
                        ok: true,
                        workspace_dir: ws_str,
                        workspace_name: ws_name.clone(),
                        is_remote: true,
                        box_name: Some(box_name),
                        file_path: String::new(),
                        file_name: String::new(),
                        rel_path: "Sin .md".to_string(),
                        total_files: root_listing.total_entries(),
                        tree_html: root_listing.html,
                        html: build_empty_markdown_html(&ws_name),
                        toc: Vec::new(),
                        title: None,
                        recent_homes,
                    })
                    .into_response()
                }
            }
        }
    })
    .await;

    match res {
        Ok(resp) => resp,
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": "Error al cambiar Home" })),
        )
            .into_response(),
    }
}

async fn api_wsl_distros_handler(Query(q): Query<WslDistrosQuery>) -> impl IntoResponse {
    let force = q.refresh == Some(1);
    let distros = tokio::task::spawn_blocking(move || pty::discover_wsl_distros(force))
        .await
        .unwrap_or_default();
    let cfg = load_user_config();
    let effective = pty::resolve_effective_wsl_distro(None, &cfg.wsl_distro, &distros);
    Json(serde_json::json!({
        "ok": true,
        "available": !distros.is_empty(),
        "distros": distros,
        "selectedDistro": cfg.wsl_distro,
        "effectiveDistro": effective,
        "currentHostDistro": pty::current_host_wsl_distro(),
    }))
}

async fn api_instabox_boxes_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<InstaboxBoxesQuery>,
) -> impl IntoResponse {
    let force = q.refresh == Some(1);
    let resp = tokio::task::spawn_blocking(move || state.instabox_mgr.list_boxes(force))
        .await
        .unwrap_or(instabox::InstaboxBoxesResponse {
            available: false,
            boxes: Vec::new(),
            error: Some("Error interno al consultar sandboxes".to_string()),
        });
    Json(resp)
}

async fn api_instabox_shortcuts_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<InstaboxShortcutsQuery>,
) -> Response {
    let box_name = q.box_name.trim().to_string();
    if !instabox::is_valid_box_name(&box_name) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": "Nombre de sandbox inválido" })),
        )
            .into_response();
    }
    let b_clone = box_name.clone();
    let res = tokio::task::spawn_blocking(move || state.instabox_mgr.list_shortcuts(&b_clone)).await;
    match res {
        Ok(Ok(shortcuts)) => Json(serde_json::json!({
            "ok": true,
            "box": box_name,
            "shortcuts": shortcuts,
        }))
        .into_response(),
        Ok(Err(e)) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "ok": false, "error": e })),
        )
            .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": "Error al leer rutas de sandbox" })),
        )
            .into_response(),
    }
}

async fn api_homes_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let cfg = load_user_config();
    let cur = state.workspace_loc();
    let launch_loc = instabox::FsLocation::Local(state.local_launch_dir.clone());
    let term_homes: Vec<RecentHomeEntry> = state
        .pty_mgr
        .active_cwds()
        .into_iter()
        .filter_map(|raw| instabox::FsLocation::parse(&raw))
        .map(|loc| RecentHomeEntry {
            uri: loc.to_uri_or_path(),
            label: loc.workspace_display_name(),
            is_remote: loc.is_instabox(),
            box_name: loc.box_name().map(str::to_string),
        })
        .collect();

    Json(serde_json::json!({
        "ok": true,
        "currentHome": {
            "uri": cur.to_uri_or_path(),
            "label": cur.workspace_display_name(),
            "isRemote": cur.is_instabox(),
            "boxName": cur.box_name(),
        },
        "launchHome": {
            "uri": launch_loc.to_uri_or_path(),
            "label": launch_loc.workspace_display_name(),
            "isRemote": false,
        },
        "terminalHomes": term_homes,
        "recentHomes": cfg.recent_homes,
    }))
}

async fn api_open_external_handler(Json(payload): Json<OpenExternalPayload>) -> Response {
    let url = payload.url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "URL no permitida" })),
        )
            .into_response();
    }
    launch_window(url, false, false);
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn api_prefs_handler(
    State(state): State<Arc<AppState>>,
    Json(patch): Json<serde_json::Value>,
) -> impl IntoResponse {
    let new_wsl = patch
        .get("wsl_distro")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let saved = save_user_config(patch.clone());
    if patch.get("music_widget").and_then(|v| v.as_bool()) == Some(false) {
        state.media_mgr.shutdown();
    }
    if let Some(distro) = new_wsl {
        let ws_dir = state.workspace_dir();
        state
            .pty_mgr
            .set_primary_prewarm_target(ws_dir.clone(), Some(distro.clone()));
        state.pty_mgr.schedule_prewarm(
            ws_dir,
            Some(distro),
            90,
            26,
            Arc::clone(&state.instabox_mgr),
            Duration::ZERO,
        );
    }
    Json(saved)
}

async fn api_health_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(serde_json::json!({
        "ok": true,
        "pid": std::process::id(),
        "version": env!("CARGO_PKG_VERSION"),
        "workspace": state.workspace_loc().to_uri_or_path(),
        "cleanMode": state.clean_mode,
        "buildSig": current_build_signature(),
        "activePtys": state.pty_mgr.active_count(),
        "activeClients": state.active_clients.load(Ordering::Relaxed),
    }))
}

async fn api_open_tab_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<OpenTabApiPayload>,
) -> impl IntoResponse {
    let active_clients = state.active_clients.load(Ordering::Relaxed);
    if active_clients > 0 {
        let evt = serde_json::json!({
            "reason": "open_tab",
            "cwd": payload.cwd,
            "wslDistro": payload.wsl_distro,
            "file": payload.file,
            "split": payload.split,
            "horizontal": payload.horizontal,
        })
        .to_string();
        let _ = state.reload_tx.send(evt);
        Json(serde_json::json!({
            "ok": true,
            "deliveredToActiveWindow": true,
        }))
    } else {
        if let Ok(mut q) = state.pending_open_tabs.lock() {
            q.push(payload);
        }
        Json(serde_json::json!({
            "ok": true,
            "deliveredToActiveWindow": false,
        }))
    }
}

async fn api_daemon_stop_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    state.pty_mgr.kill_all();
    state.media_mgr.shutdown();
    state.instabox_mgr.shutdown_all();
    if !state.clean_mode {
        remove_daemon_info(&state.local_launch_dir);
    }
    let st = Arc::clone(&state);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(40)).await;
        if let Some(ref tmp) = st.stdin_file {
            let _ = fs::remove_file(tmp);
        }
        std::process::exit(0);
    });
    Json(serde_json::json!({ "ok": true }))
}

async fn api_get_workspace_state_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    if state.clean_mode {
        return Json(serde_json::Value::Null);
    }
    Json(load_workspace_state(&state.local_launch_dir).unwrap_or(serde_json::Value::Null))
}

async fn api_save_workspace_state_handler(
    State(state): State<Arc<AppState>>,
    bytes: axum::body::Bytes,
) -> Response {
    if state.clean_mode || state.stdin_file.is_some() {
        return Json(serde_json::json!({ "ok": true, "skipped": "clean" })).into_response();
    }
    match serde_json::from_slice::<serde_json::Value>(&bytes) {
        Ok(val) if val.is_object() => {
            let live_ptys = state.pty_mgr.live_sessions_snapshot();
            let enriched =
                overlay_live_ptys_onto_workspace_state(Some(val), &live_ptys).unwrap_or_default();
            save_workspace_state(&state.local_launch_dir, &enriched);
            Json(serde_json::json!({ "ok": true })).into_response()
        }
        _ => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Payload inválido" })),
        )
            .into_response(),
    }
}

async fn api_pty_kill_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<KillPtyPayload>,
) -> impl IntoResponse {
    let killed = state.pty_mgr.kill_session(payload.session_id.trim());
    Json(serde_json::json!({ "ok": true, "killed": killed }))
}

#[derive(Deserialize)]
struct PrewarmPtyPayload {
    #[serde(default)]
    cwd: Option<String>,
    #[serde(default, alias = "wslDistro")]
    wsl_distro: Option<String>,
    #[serde(default)]
    cols: Option<u16>,
    #[serde(default)]
    rows: Option<u16>,
}

async fn api_pty_prewarm_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<PrewarmPtyPayload>,
) -> impl IntoResponse {
    let raw_cwd = payload
        .cwd
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(c) = raw_cwd {
        if instabox::parse_instabox_spec(c).is_some() {
            return Json(serde_json::json!({ "ok": true, "skipped": "instabox" }));
        }
    }
    let target_cwd = raw_cwd
        .map(PathBuf::from)
        .unwrap_or_else(|| state.workspace_dir());
    let wsl_pref = payload
        .wsl_distro
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| Some(load_user_config().wsl_distro).filter(|s| !s.is_empty()));
    let cols = payload.cols.unwrap_or(90);
    let rows = payload.rows.unwrap_or(26);
    state.pty_mgr.schedule_prewarm(
        target_cwd,
        wsl_pref,
        cols,
        rows,
        Arc::clone(&state.instabox_mgr),
        Duration::ZERO,
    );
    Json(serde_json::json!({ "ok": true }))
}

#[derive(Deserialize)]
struct SetClipboardPayload {
    text: String,
}

#[cfg(all(unix, not(target_os = "macos")))]
struct WslClipboardWorker {
    stdin: std::process::ChildStdin,
    stdout: std::io::BufReader<std::process::ChildStdout>,
    child: std::process::Child,
}

#[cfg(all(unix, not(target_os = "macos")))]
static WSL_CLIP_WORKER: Mutex<Option<WslClipboardWorker>> = Mutex::new(None);

#[cfg(all(unix, not(target_os = "macos")))]
fn spawn_wsl_clipboard_worker() -> Option<WslClipboardWorker> {
    use std::io::{BufRead, BufReader, Write};
    let ps_wsl = Path::new("/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe");
    if !ps_wsl.is_file() {
        return None;
    }
    let script = concat!(
        "Add-Type -AssemblyName System.Windows.Forms; ",
        "[Console]::InputEncoding = [System.Text.Encoding]::UTF8; ",
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; ",
        "[Console]::Out.WriteLine('READY'); [Console]::Out.Flush(); ",
        "while (($line = [Console]::In.ReadLine()) -ne $null) { ",
        "if ($line -eq 'GET') { ",
        "$t = [System.Windows.Forms.Clipboard]::GetText(); ",
        "if ($null -eq $t) { $t = '' }; ",
        "$b = [Convert]::ToBase64String([System.Text.Encoding]::UTF8.GetBytes($t)); ",
        "[Console]::Out.WriteLine($b); [Console]::Out.Flush(); ",
        "} elseif ($line.StartsWith('SET:')) { ",
        "$raw = [Convert]::FromBase64String($line.Substring(4)); ",
        "$txt = [System.Text.Encoding]::UTF8.GetString($raw); ",
        "if ($txt.Length -eq 0) { [System.Windows.Forms.Clipboard]::Clear() } ",
        "else { [System.Windows.Forms.Clipboard]::SetText($txt) }; ",
        "[Console]::Out.WriteLine('OK'); [Console]::Out.Flush(); ",
        "} }"
    );
    let mut child = Command::new(ps_wsl)
        .args(["-NoProfile", "-NonInteractive", "-Sta", "-Command", script])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let stdin = child.stdin.take()?;
    let stdout_raw = child.stdout.take()?;
    let mut stdout = BufReader::new(stdout_raw);
    let mut banner = String::new();
    if stdout.read_line(&mut banner).is_err() || !banner.trim().eq("READY") {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    }
    let mut w = WslClipboardWorker {
        stdin,
        stdout,
        child,
    };
    let _ = w.stdin.flush();
    Some(w)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn prewarm_wsl_clipboard_worker() {
    if !Path::new("/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe").is_file() {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("mdv-wsl-clip".into())
        .spawn(|| {
            let mut guard = match WSL_CLIP_WORKER.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            if guard.is_none() {
                *guard = spawn_wsl_clipboard_worker();
            }
        });
}

#[cfg(all(unix, not(target_os = "macos")))]
fn query_wsl_clipboard_worker(cmd_line: &str) -> Option<String> {
    use std::io::{BufRead, Write};
    if !Path::new("/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe").is_file() {
        return None;
    }
    let mut guard = match WSL_CLIP_WORKER.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    for _attempt in 0..2 {
        if guard.is_none() {
            *guard = spawn_wsl_clipboard_worker();
        }
        let Some(ref mut worker) = *guard else {
            return None;
        };
        if writeln!(worker.stdin, "{}", cmd_line).is_ok() && worker.stdin.flush().is_ok() {
            let mut reply = String::new();
            if worker.stdout.read_line(&mut reply).is_ok() && !reply.is_empty() {
                return Some(reply.trim_end_matches(['\r', '\n']).to_string());
            }
        }
        if let Some(mut dead) = guard.take() {
            let _ = dead.child.kill();
            let _ = dead.child.wait();
        }
    }
    None
}

fn read_system_clipboard() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = Command::new("/usr/bin/pbpaste")
            .env("LANG", "en_US.UTF-8")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
        {
            if out.status.success() {
                return Some(String::from_utf8_lossy(&out.stdout).into_owned());
            }
        }
        None
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use base64::Engine;
        use std::process::{Command, Stdio};

        // On WSL2, query the persistent warm Win32 STA clipboard worker FIRST (~3ms vs ~1,500ms cold PowerShell
        // or delayed XWayland/WSLg clipboard sync when pasting text copied externally in Windows!).
        if let Some(b64) = query_wsl_clipboard_worker("GET") {
            if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(b64.as_bytes()) {
                return Some(String::from_utf8_lossy(&decoded).into_owned());
            }
        }

        let has_wslg_wayland = Path::new("/mnt/wslg/runtime-dir/wayland-0").exists();
        if std::env::var_os("WAYLAND_DISPLAY").is_some() || has_wslg_wayland {
            let mut cmd = Command::new("wl-paste");
            cmd.arg("--no-newline")
                .stdin(Stdio::null())
                .stderr(Stdio::null());
            if std::env::var_os("WAYLAND_DISPLAY").is_none() && has_wslg_wayland {
                cmd.env("XDG_RUNTIME_DIR", "/mnt/wslg/runtime-dir")
                    .env("WAYLAND_DISPLAY", "wayland-0");
            }
            if let Ok(out) = cmd.output() {
                if out.status.success() {
                    return Some(String::from_utf8_lossy(&out.stdout).into_owned());
                }
            }
        }

        let disp = std::env::var("DISPLAY")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| ":0".to_string());

        for xclip_args in [
            &["-selection", "clipboard", "-t", "UTF8_STRING", "-o"][..],
            &["-selection", "clipboard", "-o"][..],
        ] {
            if let Ok(out) = Command::new("xclip")
                .args(xclip_args)
                .env("DISPLAY", &disp)
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output()
            {
                if out.status.success() {
                    return Some(String::from_utf8_lossy(&out.stdout).into_owned());
                }
            }
        }

        if let Ok(out) = Command::new("xsel")
            .args(["--clipboard", "--output"])
            .env("DISPLAY", &disp)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
        {
            if out.status.success() {
                return Some(String::from_utf8_lossy(&out.stdout).into_owned());
            }
        }
        None
    }

    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        const CF_UNICODETEXT: u32 = 13;

        #[link(name = "user32")]
        extern "system" {
            fn OpenClipboard(hwnd_new_owner: isize) -> i32;
            fn CloseClipboard() -> i32;
            fn GetClipboardData(u_format: u32) -> isize;
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GlobalLock(h_mem: isize) -> *mut u16;
            fn GlobalUnlock(h_mem: isize) -> i32;
            fn GlobalSize(h_mem: isize) -> usize;
        }

        unsafe {
            let mut opened = false;
            for _ in 0..4 {
                if OpenClipboard(0) != 0 {
                    opened = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(8));
            }
            if !opened {
                return None;
            }
            let h = GetClipboardData(CF_UNICODETEXT);
            if h == 0 {
                let _ = CloseClipboard();
                return None;
            }
            let ptr = GlobalLock(h);
            if ptr.is_null() {
                let _ = CloseClipboard();
                return None;
            }
            let max_units = GlobalSize(h) / 2;
            let mut len = 0usize;
            while len < max_units && *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let out = std::ffi::OsString::from_wide(slice)
                .to_string_lossy()
                .into_owned();
            let _ = GlobalUnlock(h);
            let _ = CloseClipboard();
            Some(out)
        }
    }
}

fn write_system_clipboard(text: &str) -> bool {
    #[cfg(target_os = "macos")]
    {
        use std::io::Write;
        if let Ok(mut child) = Command::new("/usr/bin/pbcopy")
            .env("LANG", "en_US.UTF-8")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut sin) = child.stdin.take() {
                let _ = sin.write_all(text.as_bytes());
            }
            if child.wait().map(|s| s.success()).unwrap_or(false) {
                return true;
            }
        }
        false
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::io::Write;
        use std::process::{Command, Stdio};

        let has_wslg_wayland = Path::new("/mnt/wslg/runtime-dir/wayland-0").exists();
        if std::env::var_os("WAYLAND_DISPLAY").is_some() || has_wslg_wayland {
            let mut cmd = Command::new("wl-copy");
            cmd.stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            if std::env::var_os("WAYLAND_DISPLAY").is_none() && has_wslg_wayland {
                cmd.env("XDG_RUNTIME_DIR", "/mnt/wslg/runtime-dir")
                    .env("WAYLAND_DISPLAY", "wayland-0");
            }
            if let Ok(mut child) = cmd.spawn() {
                if let Some(mut sin) = child.stdin.take() {
                    let _ = sin.write_all(text.as_bytes());
                }
                if child.wait().map(|s| s.success()).unwrap_or(false) {
                    return true;
                }
            }
        }

        let disp = std::env::var("DISPLAY")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| ":0".to_string());

        if let Ok(mut child) = Command::new("xclip")
            .args(["-selection", "clipboard", "-i"])
            .env("DISPLAY", &disp)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut sin) = child.stdin.take() {
                let _ = sin.write_all(text.as_bytes());
            }
            if child.wait().map(|s| s.success()).unwrap_or(false) {
                return true;
            }
        }

        let ps_wsl = Path::new("/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe");
        if ps_wsl.is_file() {
            use base64::Engine;
            let b64 = base64::engine::general_purpose::STANDARD.encode(text.as_bytes());
            if query_wsl_clipboard_worker(&format!("SET:{}", b64)).as_deref() == Some("OK") {
                return true;
            }
        }
        false
    }

    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        const CF_UNICODETEXT: u32 = 13;
        const GMEM_MOVEABLE: u32 = 0x0002;

        #[link(name = "user32")]
        extern "system" {
            fn OpenClipboard(hwnd_new_owner: isize) -> i32;
            fn CloseClipboard() -> i32;
            fn EmptyClipboard() -> i32;
            fn SetClipboardData(u_format: u32, h_mem: isize) -> isize;
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> isize;
            fn GlobalLock(h_mem: isize) -> *mut u16;
            fn GlobalUnlock(h_mem: isize) -> i32;
            fn GlobalFree(h_mem: isize) -> isize;
        }

        let wide: Vec<u16> = std::ffi::OsStr::new(text)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        unsafe {
            let mut opened = false;
            for _ in 0..4 {
                if OpenClipboard(0) != 0 {
                    opened = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(8));
            }
            if !opened {
                return false;
            }
            let h_mem = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
            if h_mem == 0 {
                let _ = CloseClipboard();
                return false;
            }
            let dst = GlobalLock(h_mem);
            if dst.is_null() {
                let _ = GlobalFree(h_mem);
                let _ = CloseClipboard();
                return false;
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
            let _ = GlobalUnlock(h_mem);
            let _ = EmptyClipboard();
            let ok = SetClipboardData(CF_UNICODETEXT, h_mem) != 0;
            if !ok {
                let _ = GlobalFree(h_mem);
            }
            let _ = CloseClipboard();
            ok
        }
    }
}

async fn api_get_clipboard_handler() -> impl IntoResponse {
    let res = tokio::task::spawn_blocking(read_system_clipboard)
        .await
        .ok()
        .flatten();
    match res {
        Some(text) => Json(serde_json::json!({ "ok": true, "text": text })),
        None => Json(serde_json::json!({ "ok": false })),
    }
}

async fn api_set_clipboard_handler(Json(payload): Json<SetClipboardPayload>) -> impl IntoResponse {
    let text = payload.text;
    let ok = tokio::task::spawn_blocking(move || write_system_clipboard(&text))
        .await
        .unwrap_or(false);
    Json(serde_json::json!({ "ok": ok }))
}

async fn api_task_worktrees_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<TaskWorktreesQuery>,
) -> impl IntoResponse {
    let codes: Vec<String> = q
        .codes
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .take(60)
        .collect();
    if codes.is_empty() {
        return Json(serde_json::json!({ "worktreesByCode": {} }));
    }
    let ws_dir = state.workspace_dir();
    let hint_cwd = q
        .cwd
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let force_refresh = q.refresh == Some(1);
    let map = tokio::task::spawn_blocking(move || {
        workspace::discover_worktrees_for_codes_opts(
            &ws_dir,
            hint_cwd.as_deref(),
            &codes,
            force_refresh,
        )
    })
    .await
    .unwrap_or_default();
    Json(serde_json::json!({ "worktreesByCode": map }))
}

async fn api_ensure_task_worktree_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<EnsureTaskWorktreePayload>,
) -> Response {
    let ws_dir = state.workspace_dir();
    let hint_cwd = payload
        .cwd
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let hint_repo = payload
        .repo_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let code = payload.code;
    let repo = payload.repo;

    let res = tokio::task::spawn_blocking(move || {
        workspace::ensure_task_worktree(
            &ws_dir,
            hint_cwd.as_deref(),
            &code,
            &repo,
            hint_repo.as_deref(),
        )
    })
    .await;

    match res {
        Ok(Ok(outcome)) => {
            let wsl_pref = payload
                .wsl_distro
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .or_else(|| Some(load_user_config().wsl_distro).filter(|s| !s.is_empty()));
            state.pty_mgr.schedule_prewarm(
                PathBuf::from(&outcome.path),
                wsl_pref,
                90,
                26,
                Arc::clone(&state.instabox_mgr),
                Duration::ZERO,
            );
            Json(serde_json::json!({
                "ok": true,
                "repo": outcome.repo,
                "path": outcome.path,
                "created": outcome.created,
            }))
            .into_response()
        }
        Ok(Err(err)) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": err })),
        )
            .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": "Error interno al gestionar worktree" })),
        )
            .into_response(),
    }
}

async fn api_app_quit_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    if !state.clean_mode && state.stdin_file.is_none() {
        // Persist latest live PTY CWDs & WSL distros onto disk workspace state whenever a window closes
        let live_ptys = state.pty_mgr.live_sessions_snapshot();
        if !live_ptys.is_empty() {
            if let Some(updated) = overlay_live_ptys_onto_workspace_state(
                load_workspace_state(&state.local_launch_dir),
                &live_ptys,
            ) {
                save_workspace_state(&state.local_launch_dir, &updated);
            }
        }
    }

    // Terminate automatically for ephemeral stdin or `--clean` windows; primary workspace daemon stays alive
    // so open & background terminals persist when closing and reopening the app!
    if !state.keep_alive && (state.stdin_file.is_some() || state.clean_mode) {
        state.pty_mgr.kill_all();
        state.media_mgr.shutdown();
        state.instabox_mgr.shutdown_all();
        let st = Arc::clone(&state);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(40)).await;
            if let Some(ref tmp) = st.stdin_file {
                let _ = fs::remove_file(tmp);
            }
            std::process::exit(0);
        });
    }
    Json(serde_json::json!({ "ok": true }))
}

async fn local_file_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<LocalFileQuery>,
) -> Response {
    if let Some((box_name, remote_path)) = instabox::parse_instabox_spec(&q.path) {
        let mgr = Arc::clone(&state.instabox_mgr);
        let rp_for_mime = remote_path.clone();
        let bytes_res =
            tokio::task::spawn_blocking(move || mgr.read_bytes(&box_name, &remote_path)).await;
        return match bytes_res {
            Ok(Ok(bytes)) => {
                let mime = mime_guess::from_path(&rp_for_mime).first_or_octet_stream();
                let mut res = Response::new(Body::from(bytes));
                res.headers_mut().insert(
                    header::CONTENT_TYPE,
                    HeaderValue::from_str(mime.as_ref())
                        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")),
                );
                res.headers_mut()
                    .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
                res
            }
            _ => (StatusCode::NOT_FOUND, "Not found").into_response(),
        };
    }

    let p = PathBuf::from(&q.path);
    if !p.is_file() {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    }
    match tokio::fs::read(&p).await {
        Ok(bytes) => {
            let mime = mime_guess::from_path(&p).first_or_octet_stream();
            let mut res = Response::new(Body::from(bytes));
            res.headers_mut().insert(
                header::CONTENT_TYPE,
                HeaderValue::from_str(mime.as_ref())
                    .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")),
            );
            res.headers_mut()
                .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            res
        }
        Err(_) => (StatusCode::NOT_FOUND, "Not found").into_response(),
    }
}

struct ClientDropGuard {
    state: Arc<AppState>,
}

impl Drop for ClientDropGuard {
    fn drop(&mut self) {
        let prev = self.state.active_clients.fetch_sub(1, Ordering::SeqCst);
        if prev == 1
            && self.state.had_client.load(Ordering::SeqCst)
            && !self.state.keep_alive
            && (self.state.stdin_file.is_some() || self.state.clean_mode)
        {
            let st = Arc::clone(&self.state);
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(3500)).await;
                if st.active_clients.load(Ordering::SeqCst) == 0 {
                    st.pty_mgr.kill_all();
                    st.media_mgr.shutdown();
                    st.instabox_mgr.shutdown_all();
                    if let Some(tmp) = &st.stdin_file {
                        let _ = fs::remove_file(tmp);
                    }
                    std::process::exit(0);
                }
            });
        }
    }
}

async fn sse_events_handler(
    State(state): State<Arc<AppState>>,
) -> Sse<impl tokio_stream::Stream<Item = Result<SseEvent, Infallible>>> {
    state.active_clients.fetch_add(1, Ordering::SeqCst);
    state.had_client.store(true, Ordering::SeqCst);
    let guard = ClientDropGuard {
        state: Arc::clone(&state),
    };
    let rx = state.reload_tx.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(move |msg| {
        let _keep_guard_alive = &guard;
        msg.ok().map(|payload| Ok(SseEvent::default().event("reload").data(payload)))
    });
    Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)).text("ping"))
}

fn resolve_fast_pty_cwd(raw: Option<&str>, fallback: PathBuf) -> PathBuf {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return fallback;
    };
    #[cfg(windows)]
    {
        let low = s.to_ascii_lowercase();
        // Fast-path WSL UNC & POSIX paths without ANY Win32/Plan9/MUP/AV filesystem syscalls!
        // `build_shell_command` extracts the Linux path purely in memory for `wsl.exe --cd`.
        if low.starts_with(r"\\wsl.localhost\")
            || low.starts_with(r"\\wsl$\")
            || low.starts_with(r"//wsl.localhost/")
            || low.starts_with(r"//wsl$/")
            || low.starts_with(r"\\?\unc\wsl.localhost\")
            || low.starts_with(r"\\?\unc\wsl$\")
            || low.starts_with(r"unc\wsl.localhost\")
            || low.starts_with(r"unc\wsl$\")
            || s.starts_with('/')
            || s == "~"
            || s.starts_with("~/")
        {
            return PathBuf::from(s);
        }
        let cleaned = s.strip_prefix(r"\\?\").unwrap_or(s);
        if cleaned.starts_with(r"\\") {
            return fallback;
        }
        // Avoid synchronous Win32 GetFileAttributesW on Tokio worker thread before WS upgrade;
        // local drive paths like `C:\...` are already validated by active panes or workspace!
        let bytes = cleaned.as_bytes();
        if bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && (bytes[2] == b'\\' || bytes[2] == b'/')
        {
            return PathBuf::from(cleaned);
        }
        fallback
    }
    #[cfg(not(windows))]
    {
        let p = PathBuf::from(s);
        if p.is_dir() {
            p
        } else {
            fallback
        }
    }
}

async fn pty_ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
    Query(q): Query<PtyQuery>,
) -> impl IntoResponse {
    let session_id = q
        .session_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("anon-{}", ANON_PTY_SEQ.fetch_add(1, Ordering::SeqCst)));

    let parsed_uri_ibx = q.cwd.as_deref().and_then(instabox::parse_instabox_spec);
    let explicit_ibx = q
        .instabox
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| parsed_uri_ibx.as_ref().map(|(b, _)| b.clone()));
    let explicit_remote_cwd = q
        .remote_cwd
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| parsed_uri_ibx.as_ref().map(|(_, p)| p.clone()));

    let cwd = if explicit_ibx.is_some() {
        state.local_launch_dir.clone()
    } else {
        resolve_fast_pty_cwd(q.cwd.as_deref(), state.workspace_dir())
    };
    let cols = q.cols.unwrap_or(90);
    let rows = q.rows.unwrap_or(26);
    let initial_paused = q.paused == Some(1);
    let requested_wsl = q
        .wsl_distro
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            #[cfg(any(windows, target_os = "linux"))]
            {
                let cfg = load_user_config();
                let s = cfg.wsl_distro.trim();
                (!s.is_empty()).then(|| s.to_string())
            }
            #[cfg(not(any(windows, target_os = "linux")))]
            {
                None
            }
        });
    let task_env = pty::TaskPtyEnv {
        id: q.task_id,
        code: q.task_code,
        name: q.task_name,
        url: q.task_url,
        status: q.task_status,
        status_color: q.task_status_color,
        instabox: explicit_ibx,
        remote_cwd: explicit_remote_cwd,
        wsl_distro: requested_wsl,
    };
    let pty_mgr = Arc::clone(&state.pty_mgr);
    let instabox_mgr = Arc::clone(&state.instabox_mgr);
    ws.on_upgrade(move |socket| {
        pty::handle_pty_ws(
            socket,
            pty_mgr,
            instabox_mgr,
            session_id,
            cwd,
            cols,
            rows,
            initial_paused,
            task_env,
        )
    })
}

fn find_chromium_browser() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let mut candidates = Vec::new();
        for env_key in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Ok(base) = std::env::var(env_key) {
                let b = PathBuf::from(base);
                candidates.push(b.join(r"Google\Chrome\Application\chrome.exe"));
                candidates.push(b.join(r"Microsoft\Edge\Application\msedge.exe"));
                candidates.push(b.join(r"BraveSoftware\Brave-Browser\Application\brave.exe"));
            }
        }
        for c in candidates {
            if c.is_file() {
                return Some(c);
            }
        }
        None
    }

    #[cfg(unix)]
    {
        #[cfg(target_os = "macos")]
        {
            let mac_rels = [
                "Google Chrome.app/Contents/MacOS/Google Chrome",
                "Brave Browser.app/Contents/MacOS/Brave Browser",
                "Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
                "Chromium.app/Contents/MacOS/Chromium",
            ];
            for rel in mac_rels {
                let sys = Path::new("/Applications").join(rel);
                if sys.is_file() {
                    return Some(sys);
                }
                if let Some(home) = dirs::home_dir() {
                    let usr = home.join("Applications").join(rel);
                    if usr.is_file() {
                        return Some(usr);
                    }
                }
            }
        }
        let wsl_candidates = [
            "/mnt/c/Program Files/Google/Chrome/Application/chrome.exe",
            "/mnt/c/Program Files (x86)/Google/Chrome/Application/chrome.exe",
            "/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
            "/mnt/c/Program Files/Microsoft/Edge/Application/msedge.exe",
            "/mnt/c/Program Files/BraveSoftware/Brave-Browser/Application/brave.exe",
        ];
        for c in wsl_candidates {
            let p = PathBuf::from(c);
            if p.is_file() {
                return Some(p);
            }
        }
        for bin in ["google-chrome", "chromium", "chromium-browser", "microsoft-edge"] {
            if let Ok(out) = Command::new("which").arg(bin).output() {
                if out.status.success() {
                    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !s.is_empty() {
                        return Some(PathBuf::from(s));
                    }
                }
            }
        }
        None
    }
}

#[cfg(unix)]
fn find_wsl_cmd_exe() -> Option<&'static Path> {
    for c in [
        "/mnt/c/Windows/System32/cmd.exe",
        "/mnt/c/WINDOWS/system32/cmd.exe",
    ] {
        let p = Path::new(c);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

#[cfg(unix)]
pub(crate) fn get_windows_localappdata() -> Option<String> {
    if let Some(cmd_exe) = find_wsl_cmd_exe() {
        let mut cmd = Command::new(cmd_exe);
        cmd.args(["/d", "/c", "echo %LOCALAPPDATA%"]);
        if Path::new("/mnt/c").is_dir() {
            // Avoid CMD.EXE UNC path warning when invoked from a Linux filesystem path (/home/...)
            cmd.current_dir("/mnt/c");
        }
        if let Ok(out) = cmd.output() {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(line) = text
                .lines()
                .map(|l| l.trim())
                .rev()
                .find(|l| {
                    let b = l.as_bytes();
                    b.len() >= 3 && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/') && !l.contains('%')
                })
            {
                return Some(line.to_string());
            }
        }
    }

    // Fallback: inspect /mnt/c/Users/<user>/AppData/Local directly without spawning cmd.exe
    if let Ok(entries) = fs::read_dir("/mnt/c/Users") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if matches!(
                name.as_str(),
                "Public" | "Default" | "Default User" | "All Users" | "desktop.ini"
            ) {
                continue;
            }
            let local_dir = entry.path().join("AppData").join("Local");
            if local_dir.is_dir() {
                return Some(format!(r"C:\Users\{}\AppData\Local", name));
            }
        }
    }
    None
}

fn get_app_profile_dir(for_windows_browser: bool) -> Option<String> {
    #[cfg(windows)]
    {
        let _ = for_windows_browser;
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return Some(format!(r"{}\mdv-viewer-profile", local));
        }
        None
    }
    #[cfg(unix)]
    {
        if for_windows_browser {
            return get_windows_localappdata().map(|s| format!(r"{}\mdv-viewer-profile", s));
        }
        dirs::cache_dir().map(|d| d.join("mdv-viewer-profile").to_string_lossy().to_string())
    }
}

#[cfg(unix)]
pub(crate) fn win_path_to_wsl(win_path: &str) -> Option<PathBuf> {
    let trimmed = win_path.trim().replace('\\', "/");
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 3 && bytes[1] == b':' && bytes[2] == b'/' {
        let drive = (bytes[0] as char).to_ascii_lowercase();
        return Some(PathBuf::from(format!("/mnt/{}/{}", drive, &trimmed[3..])));
    }
    None
}

#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) fn find_windows_native_mdv_exe() -> Option<PathBuf> {
    if let Ok(explicit) = std::env::var("MDV_WIN_EXE") {
        let p = PathBuf::from(explicit.trim());
        if p.is_file() {
            return Some(p);
        }
    }
    if let Some(local) = get_windows_localappdata() {
        if let Some(base) = win_path_to_wsl(&local) {
            let candidate = base.join("Programs").join("mdv").join("mdv.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if let Ok(entries) = fs::read_dir("/mnt/c/Users") {
        for entry in entries.flatten() {
            let candidate = entry
                .path()
                .join("AppData")
                .join("Local")
                .join("Programs")
                .join("mdv")
                .join("mdv.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if let Ok(self_exe) = std::env::current_exe() {
        // Also check sibling Windows target builds when developing from repo
        if let Some(repo_root) = self_exe.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
            for rel in [
                "target/x86_64-pc-windows-msvc/release/mdv.exe",
                "target/x86_64-pc-windows-msvc/debug/mdv.exe",
            ] {
                let c = repo_root.join(rel);
                if c.is_file() {
                    return Some(c);
                }
            }
        }
    }
    None
}

#[cfg_attr(target_os = "macos", allow(dead_code))]
fn append_native_win_params(url: &str, maximized: bool) -> String {
    let sep = if url.contains('?') { '&' } else { '?' };
    let max_flag = if maximized { 1 } else { 0 };
    format!("{}{}native_win=1&max={}", url, sep, max_flag)
}

#[cfg(target_os = "macos")]
fn append_native_mac_params(url: &str, maximized: bool) -> String {
    let sep = if url.contains('?') { '&' } else { '?' };
    let max_flag = if maximized { 1 } else { 0 };
    format!("{}{}native_mac=1&max={}", url, sep, max_flag)
}

pub(crate) fn launch_window(url: &str, app_mode: bool, maximized: bool) {
    #[cfg(windows)]
    if app_mode {
        win_app::allow_foreground_activation(None);
        if let Ok(self_exe) = std::env::current_exe() {
            let native_url = append_native_win_params(url, maximized);
            let mut cmd = Command::new(self_exe);
            cmd.arg("--app-url").arg(&native_url);
            if !maximized {
                cmd.arg("--windowed");
            }
            cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            if let Ok(child) = cmd.spawn() {
                win_app::allow_foreground_activation(Some(child.id()));
                return;
            }
        }
    }

    #[cfg(target_os = "macos")]
    if app_mode {
        if let Ok(self_exe) = std::env::current_exe() {
            let native_url = append_native_mac_params(url, maximized);
            let mut cmd = Command::new(self_exe);
            cmd.arg("--app-url").arg(&native_url);
            if !maximized {
                cmd.arg("--windowed");
            }
            cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            if cmd.spawn().is_ok() {
                return;
            }
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    if app_mode {
        if let Some(win_mdv) = find_windows_native_mdv_exe() {
            let native_url = append_native_win_params(url, maximized);
            let mut cmd = Command::new(win_mdv);
            cmd.arg("--app-url").arg(&native_url);
            if !maximized {
                cmd.arg("--windowed");
            }
            if Path::new("/mnt/c").is_dir() {
                cmd.current_dir("/mnt/c");
            }
            cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            if cmd.spawn().is_ok() {
                return;
            }
        }
    }

    launch_browser_window(url, app_mode, maximized);
}

pub(crate) fn launch_browser_window(url: &str, app_mode: bool, maximized: bool) {
    #[cfg(target_os = "macos")]
    if !app_mode {
        let _ = Command::new("/usr/bin/open")
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        return;
    }

    if let Some(browser) = find_chromium_browser() {
        let is_win_browser = cfg!(windows)
            || browser
                .to_string_lossy()
                .to_ascii_lowercase()
                .ends_with(".exe");
        let mut cmd = Command::new(&browser);
        if app_mode {
            cmd.arg(format!("--app={}", url));
            cmd.arg("--no-first-run");
            cmd.arg("--no-default-browser-check");
            if let Some(prof) = get_app_profile_dir(is_win_browser) {
                cmd.arg(format!("--user-data-dir={}", prof));
            }
            if maximized {
                cmd.arg("--start-maximized");
            } else {
                cmd.arg("--window-size=1420,880");
            }
        } else {
            cmd.arg(url);
        }
        #[cfg(unix)]
        if is_win_browser && Path::new("/mnt/c").is_dir() {
            cmd.current_dir("/mnt/c");
        }
        cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
        let _ = cmd.spawn();
        return;
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("cmd")
            .args(["/c", "start", "", url])
            .creation_flags(0x08000000)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(unix)]
    {
        if let Some(cmd_exe) = find_wsl_cmd_exe() {
            let mut cmd = Command::new(cmd_exe);
            cmd.args(["/d", "/c", "start", "", url]);
            if Path::new("/mnt/c").is_dir() {
                cmd.current_dir("/mnt/c");
            }
            let _ = cmd
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        } else {
            let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
            let _ = Command::new(opener)
                .arg(url)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        }
    }
}

#[cfg(windows)]
fn is_windows_system_or_install_dir(dir: &Path) -> bool {
    let dir_low = dir.to_string_lossy().trim_end_matches('\\').to_ascii_lowercase();
    if let Ok(windir) = std::env::var("WINDIR") {
        let win_low = windir.trim_end_matches('\\').to_ascii_lowercase();
        if !win_low.is_empty() && (dir_low == win_low || dir_low.starts_with(&format!("{}\\", win_low))) {
            return true;
        }
    }
    if let Ok(self_exe) = std::env::current_exe() {
        if let Some(exe_dir) = self_exe.parent() {
            let exe_low = exe_dir.to_string_lossy().trim_end_matches('\\').to_ascii_lowercase();
            if !exe_low.is_empty() && dir_low == exe_low {
                return true;
            }
        }
    }
    false
}

fn sanitize_cli_path_arg(raw_arg: &str) -> String {
    #[cfg(windows)]
    {
        // Explorer context menu `"%V"` on a drive root `C:\` turns `\"` into a trailing `"` (`C:"`)
        let trimmed = raw_arg.trim().trim_matches('"');
        let bytes = trimmed.as_bytes();
        if bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            return format!("{}\\", trimmed);
        }
        trimmed.to_string()
    }
    #[cfg(not(windows))]
    {
        raw_arg.to_string()
    }
}

fn resolve_saved_home_location(
    last_home_raw: &str,
    user_home_dir: Option<&Path>,
    fallback_local_dir: &Path,
) -> instabox::FsLocation {
    let last_h = last_home_raw.trim();
    if !last_h.is_empty() {
        if let Some(parsed) = instabox::FsLocation::parse(last_h) {
            match parsed {
                instabox::FsLocation::Local(ref p) if p.is_dir() => {
                    return instabox::FsLocation::Local(workspace::clean_canonical_path(p));
                }
                instabox::FsLocation::Instabox { .. } => {
                    return parsed;
                }
                _ => {}
            }
        }
    }
    if let Some(home) = user_home_dir.filter(|p| p.is_dir()) {
        return instabox::FsLocation::Local(workspace::clean_canonical_path(home));
    }
    instabox::FsLocation::Local(fallback_local_dir.to_path_buf())
}

struct LaunchResolution {
    workspace_loc: instabox::FsLocation,
    initial_file: Option<instabox::FsLocation>,
    startup_open_dir: Option<String>,
    local_launch_dir: PathBuf,
    dir_mode: bool,
}

fn resolve_launch_target(
    user_cfg: &UserConfig,
    target_arg: Option<&str>,
    open_dir_arg: Option<&str>,
    is_server_child: bool,
    is_new_tab: bool,
    is_stdin: bool,
) -> LaunchResolution {
    #[cfg_attr(not(any(windows, target_os = "macos")), allow(unused_mut))]
    let mut cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    #[cfg(windows)]
    if target_arg.is_none() && is_windows_system_or_install_dir(&cwd) {
        if let Some(home) = dirs::home_dir().filter(|p| p.is_dir()) {
            let _ = std::env::set_current_dir(&home);
            cwd = home;
        }
    }
    #[cfg(target_os = "macos")]
    if target_arg.is_none() && mac_app::is_macos_bundle_or_root_cwd(&cwd) {
        if let Some(home) = dirs::home_dir().filter(|p| p.is_dir()) {
            let _ = std::env::set_current_dir(&home);
            cwd = home;
        }
    }
    let local_launch_dir = workspace::clean_canonical_path(&cwd);
    let user_home = dirs::home_dir();
    // Home NEVER changes on CLI launch or restoration; it ONLY changes via `/api/workspace-home`!
    let workspace_loc =
        resolve_saved_home_location(&user_cfg.last_home, user_home.as_deref(), &local_launch_dir);
    let default_home_md = match workspace_loc {
        instabox::FsLocation::Local(ref p) => {
            workspace::pick_shallow_default_markdown_file(p).map(instabox::FsLocation::Local)
        }
        instabox::FsLocation::Instabox { .. } => None,
    };

    let explicit_open_dir = open_dir_arg
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    if let Some(t) = target_arg {
        if let Some((box_name, remote_path)) = instabox::parse_instabox_spec(t) {
            let low = remote_path.to_ascii_lowercase();
            let is_md = low.ends_with(".md") || low.ends_with(".markdown");
            if is_md {
                let file_loc = instabox::FsLocation::instabox(&box_name, &remote_path);
                let open_dir = explicit_open_dir.or_else(|| {
                    is_new_tab.then(|| {
                        file_loc
                            .parent()
                            .unwrap_or_else(|| instabox::FsLocation::instabox(&box_name, "~"))
                            .to_uri_or_path()
                    })
                });
                return LaunchResolution {
                    workspace_loc,
                    initial_file: Some(file_loc),
                    startup_open_dir: open_dir,
                    local_launch_dir,
                    dir_mode: false,
                };
            }
            let dir_uri = instabox::FsLocation::instabox(&box_name, &remote_path).to_uri_or_path();
            let open_dir = if is_server_child {
                explicit_open_dir
            } else {
                Some(dir_uri)
            };
            return LaunchResolution {
                workspace_loc,
                initial_file: default_home_md,
                startup_open_dir: open_dir,
                local_launch_dir,
                dir_mode: true,
            };
        }

        let cleaned = sanitize_cli_path_arg(t);
        let p = PathBuf::from(&cleaned);
        let raw = if p.is_absolute() { p } else { cwd.join(p) };
        if !raw.exists() {
            let msg = format!("Error: no existe '{}'", raw.display());
            eprintln!("{}", msg);
            #[cfg(windows)]
            win_app::show_error_if_no_console(&msg);
            std::process::exit(1);
        }
        let canonical = workspace::clean_canonical_path(&raw);
        if canonical.is_dir() {
            let open_dir = if is_server_child {
                explicit_open_dir
            } else {
                Some(canonical.to_string_lossy().to_string())
            };
            return LaunchResolution {
                workspace_loc,
                initial_file: default_home_md,
                startup_open_dir: open_dir,
                local_launch_dir,
                dir_mode: true,
            };
        }

        let open_dir = explicit_open_dir.or_else(|| {
            if !is_stdin && is_new_tab {
                canonical
                    .parent()
                    .map(|par| par.to_string_lossy().to_string())
            } else {
                None
            }
        });
        return LaunchResolution {
            workspace_loc,
            initial_file: Some(instabox::FsLocation::Local(canonical)),
            startup_open_dir: open_dir,
            local_launch_dir,
            dir_mode: false,
        };
    }

    // No explicit target argument passed:
    // - `mdv --new-tab`: opens the caller's current working directory (`local_launch_dir`, e.g. AI's current worktree!)
    // - `mdv` / `mdv --clean`: uses saved Home (`startup_open_dir: None`)
    let open_dir = explicit_open_dir.or_else(|| {
        if !is_server_child && is_new_tab {
            Some(local_launch_dir.to_string_lossy().to_string())
        } else {
            None
        }
    });
    LaunchResolution {
        workspace_loc,
        initial_file: default_home_md,
        startup_open_dir: open_dir,
        local_launch_dir,
        dir_mode: true,
    }
}

fn run_self_update() -> ! {
    updater::run_cli_self_update()
}

#[cfg(not(windows))]
fn has_piped_unix_stdin() -> bool {
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::fs::FileTypeExt;
    let fd = std::io::stdin().as_raw_fd();
    if fd < 0 {
        return false;
    }
    let borrowed = std::mem::ManuallyDrop::new(unsafe { fs::File::from_raw_fd(fd) });
    borrowed
        .metadata()
        .map(|m| m.file_type().is_fifo())
        .unwrap_or(false)
}

fn main() {
    let panic_role = if std::env::args().any(|a| a == "--server-child") {
        "daemon"
    } else if std::env::args().any(|a| a == "--app-url" || a.starts_with("--app-url=")) {
        "native-ui"
    } else {
        "main"
    };
    error_log::install_panic_hook(panic_role);

    #[cfg(windows)]
    {
        win_app::init_windows_process();
        if let Ok(exe) = std::env::current_exe() {
            let _ = fs::remove_file(exe.with_extension("exe.old"));
            if let Some(parent) = exe.parent() {
                if let Ok(entries) = fs::read_dir(parent) {
                    for entry in entries.flatten() {
                        let name = entry.file_name();
                        let s = name.to_string_lossy();
                        if s.starts_with("mdv.exe.") && s.ends_with(".old") {
                            let _ = fs::remove_file(entry.path());
                        }
                    }
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        mac_app::ensure_app_bundle_cli_symlink();
    }

    #[cfg(target_os = "macos")]
    let mut cli = Cli::parse_from(
        std::env::args_os().filter(|a| !a.to_string_lossy().starts_with("-psn_")),
    );
    #[cfg(not(target_os = "macos"))]
    let mut cli = Cli::parse();

    #[cfg(windows)]
    if let Some(ref target_exe) = cli.apply_staged_update {
        updater::apply_staged_windows_update(
            target_exe,
            cli.target.as_deref(),
            cli.workspace.as_deref(),
        );
        return;
    }
    #[cfg(not(windows))]
    let _ = &cli.apply_staged_update;

    if cli.update {
        run_self_update();
    }

    #[cfg(windows)]
    if let Some(ref remote_url) = cli.app_url {
        win_app::run_native_window(remote_url, "mdv", !cli.windowed, true, None);
    }

    #[cfg(target_os = "macos")]
    if let Some(ref remote_url) = cli.app_url {
        mac_app::run_native_window(remote_url, "mdv", !cli.windowed, true, None);
    }

    #[cfg(all(not(windows), not(target_os = "macos")))]
    if let Some(ref remote_url) = cli.app_url {
        launch_window(remote_url, true, !cli.windowed);
        return;
    }

    // Read piped stdin into temporary file if invoked as `cat foo.md | mdv`
    let stdin_piped = {
        #[cfg(windows)]
        {
            !cli.server_child && win_app::has_piped_stdin()
        }
        #[cfg(not(windows))]
        {
            !cli.server_child && has_piped_unix_stdin()
        }
    };
    if cli.target.is_none() && cli.stdin_file.is_none() && stdin_piped {
        let mut buf = String::new();
        if std::io::stdin().read_to_string(&mut buf).is_ok() && !buf.is_empty() {
            let tmp = std::env::temp_dir().join(format!("mdv-stdin-{}.md", std::process::id()));
            if fs::write(&tmp, buf).is_ok() {
                let s = tmp.to_string_lossy().to_string();
                cli.stdin_file = Some(s.clone());
                cli.target = Some(s);
            }
        }
    } else if let Some(ref sf) = cli.stdin_file {
        cli.target = Some(sf.clone());
    }

    let user_cfg = load_user_config();
    let theme = cli.theme.clone().unwrap_or_else(|| user_cfg.theme.clone());
    let maximized = if cli.windowed { false } else { user_cfg.maximized };
    let split_arg = cli.split.clone().or_else(|| cli.second_target.clone());

    let explicit_cli_target = cli.target.is_some();
    let launch_res = resolve_launch_target(
        &user_cfg,
        cli.target.as_deref(),
        cli.open_dir.as_deref(),
        cli.server_child,
        cli.new_tab,
        cli.stdin_file.is_some(),
    );
    let initial_file = launch_res.initial_file;
    let workspace_loc = launch_res.workspace_loc;
    let startup_open_dir = launch_res.startup_open_dir;
    let local_launch_dir = launch_res.local_launch_dir;
    let effective_dir_mode = cli.dir_mode || launch_res.dir_mode;

    if cli.stop {
        if stop_existing_daemon(&local_launch_dir) {
            println!("Servidor principal de mdv y terminales detenidos.");
        } else {
            println!("No había servidor activo de mdv.");
        }
        return;
    }

    let resolved_split = split_arg.map(|s| {
        if let Some((b, rp)) = instabox::parse_instabox_spec(&s) {
            return instabox::FsLocation::instabox(&b, &rp);
        }
        let p = PathBuf::from(&s);
        let full = if p.is_absolute() {
            p
        } else {
            std::env::current_dir().unwrap_or_default().join(p)
        };
        if !full.is_file() {
            eprintln!("Error: no existe el segundo archivo '{}'", s);
            std::process::exit(1);
        }
        instabox::FsLocation::Local(full.canonicalize().unwrap_or(full))
    });

    // If `--new-tab` (`-T` / `--tab`) was requested (even combined with `--no-open`), try delivering
    // directly to the running primary `mdv` window first so AI agents open the current worktree in a tab!
    if cli.new_tab && !cli.clean && !cli.server_child && cli.stdin_file.is_none() {
        if let Some((existing_port, _)) = probe_existing_daemon_ex(&local_launch_dir, true) {
            let tab_payload = OpenTabApiPayload {
                cwd: startup_open_dir.clone(),
                wsl_distro: pty::current_host_wsl_distro(),
                file: (!effective_dir_mode)
                    .then(|| initial_file.as_ref().map(|f| f.to_uri_or_path()))
                    .flatten(),
                split: resolved_split.as_ref().map(|sp| sp.to_uri_or_path()),
                horizontal: cli.horizontal,
            };
            if let Some(delivered_live) = send_open_tab_to_daemon(existing_port, &tab_payload) {
                let target_desc = startup_open_dir
                    .as_deref()
                    .unwrap_or_else(|| "Home");
                if delivered_live {
                    println!("Nueva pestaña abierta en mdv ({})", target_desc);
                    return;
                }
                if !cli.no_open {
                    let target_url = format!("http://127.0.0.1:{}", existing_port);
                    launch_window(&target_url, !cli.browser, maximized);
                }
                println!("Reabriendo mdv con nueva pestaña en {}...", target_desc);
                return;
            }
        }
    }

    // Detach server in background by default so terminal prompt returns immediately
    if !cli.foreground && !cli.server_child && !cli.no_open {
        let label = if let Some(ref od) = startup_open_dir {
            format!("carpeta {}", od)
        } else if effective_dir_mode || initial_file.is_none() {
            format!("carpeta {}", workspace_loc.workspace_display_name())
        } else {
            initial_file
                .as_ref()
                .map(|p| p.leaf_name())
                .unwrap_or_default()
        };

        // Reuse existing unified primary daemon if alive (unless `--clean` isolated window was requested!)
        if !cli.clean && cli.port == 0 && cli.stdin_file.is_none() {
            if let Some((existing_port, _)) = probe_existing_daemon_ex(&local_launch_dir, false) {
                if startup_open_dir.is_some() || (!effective_dir_mode && explicit_cli_target) {
                    let tab_payload = OpenTabApiPayload {
                        cwd: startup_open_dir.clone(),
                        wsl_distro: pty::current_host_wsl_distro(),
                        file: (!effective_dir_mode)
                            .then(|| initial_file.as_ref().map(|f| f.to_uri_or_path()))
                            .flatten(),
                        split: resolved_split.as_ref().map(|sp| sp.to_uri_or_path()),
                        horizontal: cli.horizontal,
                    };
                    if let Some(delivered_live) = send_open_tab_to_daemon(existing_port, &tab_payload) {
                        if delivered_live {
                            println!("Abriendo {} en pestaña de mdv...", label);
                            return;
                        }
                    }
                }
                let target_url = format!("http://127.0.0.1:{}", existing_port);
                launch_window(&target_url, !cli.browser, maximized);
                println!("Reabriendo {} en ventana mdv...", label);
                return;
            }
        }

        let exe = std::env::current_exe().expect("Cannot locate mdv executable");
        let mut cmd = Command::new(exe);
        if !effective_dir_mode {
            if let Some(ref f) = initial_file {
                cmd.arg(f.to_uri_or_path());
            }
        }
        cmd.arg("--workspace")
            .arg(&local_launch_dir)
            .arg("--server-child")
            .arg("--theme")
            .arg(&theme);
        if let Some(ref od) = startup_open_dir {
            cmd.arg("--open-dir").arg(od);
        }
        if cli.clean {
            cmd.arg("--clean");
        }
        if cli.new_tab {
            cmd.arg("--new-tab");
        }
        if let Some(ref sp) = resolved_split {
            cmd.arg("--split").arg(sp.to_uri_or_path());
            if cli.horizontal {
                cmd.arg("--hz");
            }
        }
        if effective_dir_mode {
            cmd.arg("--dir-mode");
        }
        if !maximized {
            cmd.arg("--windowed");
        }
        if cli.browser {
            cmd.arg("--browser");
        }
        if cli.keep_alive {
            cmd.arg("--keep-alive");
        }
        if cli.port != 0 {
            cmd.arg("--port").arg(cli.port.to_string());
        }
        if let Some(ref sf) = cli.stdin_file {
            cmd.arg("--stdin-file").arg(sf);
        }
        cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            win_app::allow_foreground_activation(None);
            cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW on Windows!
        }
        match cmd.spawn() {
            Ok(_child) => {
                #[cfg(windows)]
                win_app::allow_foreground_activation(Some(_child.id()));
            }
            Err(e) => {
                let msg = format!("Error al iniciar el proceso en segundo plano de mdv: {}", e);
                eprintln!("{}", msg);
                #[cfg(windows)]
                win_app::show_error_if_no_console(&msg);
                std::process::exit(1);
            }
        }
        println!("Abriendo {} en ventana mdv...", label);
        return;
    }

    #[cfg(any(windows, target_os = "macos"))]
    let stdin_cleanup = cli.stdin_file.as_ref().map(PathBuf::from);
    #[cfg(any(windows, target_os = "macos"))]
    let initial_win_title = initial_file
        .as_ref()
        .filter(|_| !effective_dir_mode)
        .map(|p| format!("{} — mdv", p.leaf_name()))
        .unwrap_or_else(|| format!("{} — mdv", workspace_loc.workspace_display_name()));

    let server_future = async move {
        let (reload_tx, _) = broadcast::channel::<String>(32);
        let instabox_mgr = Arc::new(instabox::InstaboxManager::new(reload_tx.clone()));
        let mut initial_map = HashMap::new();
        if let Some(ref f) = initial_file {
            if let Some(fp) = f.as_local_path() {
                if let Some(sig) = compute_file_sha1(fp) {
                    initial_map.insert(fp.to_path_buf(), sig);
                }
            }
        }
        if let Some(ref sp) = resolved_split {
            if let Some(fp) = sp.as_local_path() {
                if let Some(sig) = compute_file_sha1(fp) {
                    initial_map.insert(fp.to_path_buf(), sig);
                }
            }
        }

        let record_daemon =
            !cli.clean && cli.stdin_file.is_none() && (cli.port == 0 || cli.server_child);
        let is_fg_win = cfg!(any(windows, target_os = "macos"))
            && cli.foreground
            && !cli.browser
            && !cli.no_open;
        let explicit_launch = explicit_cli_target
            || startup_open_dir.is_some()
            || cli.clean
            || cli.stdin_file.is_some();
        let state = Arc::new(AppState {
            initial_file: RwLock::new(initial_file.clone()),
            split_file: resolved_split,
            split_direction: if cli.horizontal {
                "horizontal".to_string()
            } else {
                "vertical".to_string()
            },
            local_launch_dir: local_launch_dir.clone(),
            explicit_launch,
            clean_mode: cli.clean,
            startup_open_dir,
            startup_new_tab: cli.new_tab,
            pending_open_tabs: Mutex::new(Vec::new()),
            workspace_loc: RwLock::new(workspace_loc.clone()),
            bound_port: AtomicU16::new(0),
            is_foreground_win: is_fg_win,
            dir_mode: effective_dir_mode,
            default_theme: theme,
            keep_alive: cli.keep_alive,
            stdin_file: cli.stdin_file.map(PathBuf::from),
            watched_files: Mutex::new(initial_map),
            reload_tx: reload_tx.clone(),
            active_clients: AtomicUsize::new(0),
            had_client: AtomicBool::new(false),
            clickup: clickup::ClickUpRuntime::default(),
            google: google::GoogleRuntime::default(),
            claude_sessions: claude_sessions::ClaudeSessionsRuntime::default(),
            github: github::GitHubRuntime::default(),
            updater: updater::UpdaterRuntime::default(),
            browsers: browsers::BrowserRuntime::default(),
            media_mgr: Arc::new(media::MediaManager::default()),
            pty_mgr: Arc::new(pty::PtyManager::default()),
            instabox_mgr,
        });

        // Índice de .md del Home listo antes de que el usuario abra Alt+M
        if let instabox::FsLocation::Local(ref ws_dir) = state.workspace_loc() {
            let ws_dir = ws_dir.clone();
            std::thread::spawn(move || workspace::prewarm_markdown_index(&ws_dir));
        }

        pty::prewarm_macos_login_env();
        #[cfg(all(unix, not(target_os = "macos")))]
        prewarm_wsl_clipboard_worker();

        // Run blocking filesystem live-reload watchers on a dedicated OS thread (never on Tokio async workers!)
        // so PTY WebSocket keystrokes and output stay 100% jitter-free.
        {
            let st = Arc::clone(&state);
            let _ = std::thread::Builder::new()
                .name("mdv-fs-watch".into())
                .spawn(move || {
                    let mut last_sig: Option<u64> = None;
                    let mut last_ws: Option<PathBuf> = None;
                    let mut tick_num: u32 = 0;
                    loop {
                        std::thread::sleep(Duration::from_millis(350));
                        if st.active_clients.load(Ordering::Relaxed) == 0 {
                            continue;
                        }
                        // When Home is an Instabox, live-reload push events come directly from InstaboxBridge!
                        let Some(cur_ws) = st.workspace_loc().as_local_path().map(Path::to_path_buf) else {
                            last_ws = None;
                            last_sig = None;
                            continue;
                        };

                        // 1. Check watched open Markdown files (every 350ms)
                        let paths_to_check: Vec<(PathBuf, String)> = st
                            .watched_files
                            .lock()
                            .map(|map| map.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                            .unwrap_or_default();

                        let mut changed_files = Vec::new();
                        for (path, prev_sig) in paths_to_check {
                            if let Some(new_sig) = compute_file_sha1(&path) {
                                if new_sig != prev_sig {
                                    if let Ok(mut map) = st.watched_files.lock() {
                                        map.insert(path.clone(), new_sig);
                                    }
                                    changed_files.push(path.to_string_lossy().to_string());
                                }
                            }
                        }
                        for f in changed_files {
                            let payload =
                                serde_json::json!({ "file": f, "reason": "content" }).to_string();
                            let _ = st.reload_tx.send(payload);
                        }

                        // 2. Check shallow root workspace directory signature (every ~4.9s, zero recursive walk!)
                        if last_ws.as_ref() != Some(&cur_ws) {
                            last_ws = Some(cur_ws.clone());
                            last_sig = None;
                        }
                        tick_num = tick_num.wrapping_add(1);
                        if last_sig.is_none() || tick_num % 14 == 0 {
                            let sig = workspace::shallow_dir_signature(&cur_ws);
                            if let Some(prev) = last_sig {
                                if sig != prev {
                                    workspace::clear_markdown_dir_cache();
                                    let payload =
                                        serde_json::json!({ "file": null, "reason": "tree" })
                                            .to_string();
                                    let _ = st.reload_tx.send(payload);
                                }
                            }
                            last_sig = Some(sig);
                        }
                    }
                });
        }

        if cli.server_child && !cli.keep_alive {
            let st = Arc::clone(&state);
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_secs(45)).await;
                if !st.had_client.load(Ordering::SeqCst) {
                    remove_daemon_info(&st.local_launch_dir);
                    std::process::exit(0);
                }
            });
        }

        let state_for_port = Arc::clone(&state);
        let app = Router::new()
            .route("/", get(index_handler))
            .route("/events", get(sse_events_handler))
            .route("/api/health", get(api_health_handler))
            .route("/api/daemon-stop", post(api_daemon_stop_handler))
            .route("/api/workspace-home", post(api_set_workspace_home_handler))
            .route(
                "/api/home-suggestion/dismiss",
                post(api_home_suggestion_dismiss_handler),
            )
            .route("/api/homes", get(api_homes_handler))
            .route("/api/wsl/distros", get(api_wsl_distros_handler))
            .route("/api/instabox/boxes", get(api_instabox_boxes_handler))
            .route("/api/instabox/shortcuts", get(api_instabox_shortcuts_handler))
            .route(
                "/api/workspace-state",
                get(api_get_workspace_state_handler).post(api_save_workspace_state_handler),
            )
            .route("/api/tabs/open", post(api_open_tab_handler))
            .route("/api/pty/kill", post(api_pty_kill_handler))
            .route("/api/pty/prewarm", post(api_pty_prewarm_handler))
            .route(
                "/api/clipboard",
                get(api_get_clipboard_handler).post(api_set_clipboard_handler),
            )
            .route("/api/task-worktrees", get(api_task_worktrees_handler))
            .route(
                "/api/task-worktrees/ensure",
                post(api_ensure_task_worktree_handler),
            )
            .route("/api/tree", get(api_tree_handler))
            .route("/api/tree-search", get(api_tree_search_handler))
            .route("/api/md-browse", get(api_md_browse_handler))
            .route("/api/md-files", get(api_md_files_handler))
            .route("/api/doc", get(api_doc_handler))
            .route("/api/prefs", post(api_prefs_handler))
            .route("/api/app-quit", post(api_app_quit_handler))
            .route("/api/open-external", post(api_open_external_handler))
            .route("/api/browsers", get(browsers::api_list_browsers_handler))
            .route("/api/open-browser", post(browsers::api_open_in_browser_handler))
            .route("/api/media/now-playing", get(media::api_media_now_playing_handler))
            .route("/api/media/control", post(media::api_media_control_handler))
            .route("/api/clickup/status", get(clickup::api_clickup_status_handler))
            .route("/api/clickup/connect", post(clickup::api_clickup_connect_handler))
            .route("/api/clickup/disconnect", post(clickup::api_clickup_disconnect_handler))
            .route("/api/clickup/tasks", get(clickup::api_clickup_tasks_handler))
            .route("/api/clickup/task-lookup", get(clickup::api_clickup_task_lookup_handler))
            .route(
                "/api/clickup/space-tags",
                get(clickup::api_clickup_space_tags_handler),
            )
            .route(
                "/api/clickup/task-tag",
                post(clickup::api_clickup_add_task_tag_handler),
            )
            .route(
                "/api/clickup/task-tag/remove",
                post(clickup::api_clickup_remove_task_tag_handler),
            )
            .route(
                "/api/clickup/prepare-context",
                post(clickup::api_clickup_prepare_context_handler),
            )
            .route(
                "/api/clickup/task-claude-sessions",
                post(claude_sessions::api_task_claude_sessions_handler),
            )
            .route(
                "/api/clickup/resolve-claude-session",
                post(claude_sessions::api_resolve_claude_session_handler),
            )
            .route(
                "/api/claude/md-activity",
                post(claude_sessions::api_claude_md_activity_handler),
            )
            .route(
                "/api/resolve-md",
                post(claude_sessions::api_resolve_md_handler),
            )
            .route("/api/google/status", get(google::api_google_status_handler))
            .route(
                "/api/google/save-client-json",
                post(google::api_google_save_client_json_handler),
            )
            .route(
                "/api/google/auth/start",
                post(google::api_google_auth_start_handler),
            )
            .route(
                "/api/google/oauth/callback",
                get(google::api_google_oauth_callback_handler),
            )
            .route(
                "/api/google/disconnect",
                post(google::api_google_disconnect_handler),
            )
            .route(
                "/api/google/calendar/events",
                get(google::api_google_calendar_events_handler),
            )
            .route(
                "/api/google/gmail/messages",
                get(google::api_google_gmail_messages_handler),
            )
            .route(
                "/api/google/prepare-context",
                post(google::api_google_prepare_context_handler),
            )
            .route("/api/google/gmail/thread", get(google::api_google_gmail_thread_handler))
            .route(
                "/api/google/gmail/mark-read",
                post(google::api_google_gmail_mark_read_handler),
            )
            .route(
                "/api/google/gmail/attachment",
                post(google::api_google_gmail_attachment_handler),
            )
            .route("/api/open-path", post(google::api_open_path_handler))
            .route("/api/github/status", get(github::api_github_status_handler))
            .route("/api/github/connect", post(github::api_github_connect_handler))
            .route("/api/github/disconnect", post(github::api_github_disconnect_handler))
            .route("/api/github/overview", get(github::api_github_overview_handler))
            .route(
                "/api/github/prepare-context",
                post(github::api_github_prepare_context_handler),
            )
            .route("/api/github/task-prs", post(github::api_github_task_prs_handler))
            .route(
                "/api/mini-browser/yt-search",
                get(api_mini_browser_yt_search_handler),
            )
            .route(
                "/api/error-log",
                get(error_log::api_get_error_log_handler)
                    .post(error_log::api_post_error_log_handler),
            )
            .route(
                "/api/error-log/clear",
                post(error_log::api_clear_error_log_handler),
            )
            .route("/api/update/check", get(updater::api_update_check_handler))
            .route("/api/update/install", post(updater::api_update_install_handler))
            .route("/local-file", get(local_file_handler))
            .route("/ws/pty", get(pty_ws_handler))
            .route(
                "/favicon.ico",
                get(|| async { assets::serve_bytes(assets::ICON_ICO, "image/x-icon", false) }),
            )
            .route(
                "/manifest.webmanifest",
                get(|| async {
                    assets::serve_bytes(
                        assets::WEB_MANIFEST_JSON,
                        "application/manifest+json; charset=utf-8",
                        false,
                    )
                }),
            )
            .route("/assets/icon-32.png", get(|| async { assets::serve_ico_png_frame(32) }))
            .route("/assets/icon-64.png", get(|| async { assets::serve_ico_png_frame(64) }))
            .route("/assets/icon-128.png", get(|| async { assets::serve_ico_png_frame(128) }))
            .route("/assets/icon-256.png", get(|| async { assets::serve_ico_png_frame(256) }))
            .route(
                "/assets/logo.svg",
                get(|| async { assets::serve_bytes(assets::LOGO_SVG, "image/svg+xml; charset=utf-8", false) }),
            )
            .route(
                "/assets/styles.css",
                get(|| async { assets::serve_bytes(assets::STYLES_CSS, "text/css; charset=utf-8", false) }),
            )
            .route(
                "/assets/app.js",
                get(|| async { assets::serve_bytes(assets::APP_JS, "application/javascript; charset=utf-8", false) }),
            )
            .route(
                "/vendor/overlayscrollbars/overlayscrollbars.min.css",
                get(|| async { assets::serve_bytes(assets::OVERLAYSCROLLBARS_CSS, "text/css; charset=utf-8", false) }),
            )
            .route(
                "/vendor/overlayscrollbars/overlayscrollbars.browser.es6.min.js",
                get(|| async {
                    assets::serve_bytes(
                        assets::OVERLAYSCROLLBARS_JS_GZ,
                        "application/javascript; charset=utf-8",
                        true,
                    )
                }),
            )
            .route(
                "/vendor/xterm/xterm.css",
                get(|| async { assets::serve_bytes(assets::XTERM_CSS, "text/css; charset=utf-8", false) }),
            )
            .route(
                "/vendor/xterm/xterm.js",
                get(|| async { assets::serve_bytes(assets::XTERM_JS_GZ, "application/javascript; charset=utf-8", true) }),
            )
            .route(
                "/vendor/xterm/addon-fit.js",
                get(|| async { assets::serve_bytes(assets::XTERM_FIT_JS, "application/javascript; charset=utf-8", false) }),
            )
            .route(
                "/vendor/fzf/fzf.umd.js",
                get(|| async { assets::serve_bytes(assets::FZF_JS, "application/javascript; charset=utf-8", false) }),
            )
            .route(
                "/vendor/highlight/highlight.min.js",
                get(|| async {
                    assets::serve_bytes(assets::HIGHLIGHT_JS_GZ, "application/javascript; charset=utf-8", true)
                }),
            )
            .route(
                "/vendor/mermaid/mermaid.min.js",
                get(|| async {
                    assets::serve_bytes(assets::MERMAID_JS_GZ, "application/javascript; charset=utf-8", true)
                }),
            )
            .route(
                "/vendor/katex/*rel",
                get(|AxumPath(rel): AxumPath<String>| async move { assets::serve_katex_asset(&rel) }),
            )
            .with_state(state);

        // When hot-restarting on a fixed `--port` after an in-app update, retry briefly while the
        // outgoing server process finishes closing its TCP listener socket.
        let listener = {
            let max_attempts = if cli.port != 0 { 50usize } else { 1usize };
            let mut bound = None;
            for attempt in 0..max_attempts {
                match tokio::net::TcpListener::bind(("127.0.0.1", cli.port)).await {
                    Ok(l) => {
                        bound = Some(l);
                        break;
                    }
                    Err(e) if attempt + 1 < max_attempts => {
                        let _ = e;
                        tokio::time::sleep(Duration::from_millis(120)).await;
                    }
                    Err(e) => panic!("Failed to bind local port {}: {}", cli.port, e),
                }
            }
            bound.expect("Failed to bind local port")
        };
        let local_addr = listener.local_addr().unwrap();
        state_for_port
            .bound_port
            .store(local_addr.port(), Ordering::Relaxed);
        pty::set_local_api_port(local_addr.port());
        {
            let init_ws_dir = state_for_port.workspace_dir();
            let init_wsl = Some(load_user_config().wsl_distro).filter(|s| !s.is_empty());
            state_for_port
                .pty_mgr
                .set_primary_prewarm_target(init_ws_dir.clone(), init_wsl.clone());
            state_for_port.pty_mgr.schedule_prewarm(
                init_ws_dir,
                init_wsl,
                90,
                26,
                Arc::clone(&state_for_port.instabox_mgr),
                Duration::ZERO,
            );
        }
        if record_daemon {
            write_daemon_info(&local_launch_dir, local_addr.port());
        }
        let url = format!("http://127.0.0.1:{}", local_addr.port());

        if !cli.server_child {
            println!(
                "mdv {} (Rust) escuchando en {} ({})",
                env!("CARGO_PKG_VERSION"),
                url,
                workspace_loc.to_uri_or_path()
            );
        }

        (listener, app, url)
    };

    #[cfg(windows)]
    if cli.foreground && !cli.browser && !cli.no_open {
        let (url_tx, url_rx) = std::sync::mpsc::sync_channel::<String>(1);
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("Failed to initialize Tokio runtime");
            rt.block_on(async move {
                let (listener, app, url) = server_future.await;
                let _ = url_tx.send(url);
                axum::serve(listener, app).tcp_nodelay(true).await.unwrap();
            });
        });

        let bound_url = append_native_win_params(&url_rx.recv().expect("Local server failed to start"), maximized);
        win_app::run_native_window(&bound_url, &initial_win_title, maximized, true, stdin_cleanup);
    }

    #[cfg(target_os = "macos")]
    if cli.foreground && !cli.browser && !cli.no_open {
        let (url_tx, url_rx) = std::sync::mpsc::sync_channel::<String>(1);
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("Failed to initialize Tokio runtime");
            rt.block_on(async move {
                let (listener, app, url) = server_future.await;
                let _ = url_tx.send(url);
                axum::serve(listener, app).tcp_nodelay(true).await.unwrap();
            });
        });

        let bound_url = append_native_mac_params(
            &url_rx.recv().expect("Local server failed to start"),
            maximized,
        );
        mac_app::run_native_window(
            &bound_url,
            &initial_win_title,
            maximized,
            true,
            stdin_cleanup,
        );
    }

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to initialize Tokio runtime");
    rt.block_on(async move {
        let (listener, app, url) = server_future.await;
        if !cli.no_open {
            launch_window(&url, !cli.browser, maximized);
        }
        axum::serve(listener, app).tcp_nodelay(true).await.unwrap();
    });
}

#[cfg(test)]
mod md_browse_tests {
    use super::*;

    #[test]
    fn md_browse_target_stays_inside_root() {
        let tmp = std::env::temp_dir().join(format!(
            "mdv-md-browse-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let root = tmp.join("root");
        let sub = root.join("plans").join("old");
        let outside = tmp.join("outside");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(sub.join("a.md"), "# a").unwrap();

        let root_c = workspace::clean_canonical_path(&root);
        assert_eq!(resolve_md_browse_target(&root, None).unwrap(), root_c);
        assert_eq!(resolve_md_browse_target(&root, Some("")).unwrap(), root_c);
        let ok = resolve_md_browse_target(&root, Some(&sub.to_string_lossy())).unwrap();
        assert_eq!(ok, workspace::clean_canonical_path(&sub));

        // Fuera de la raíz, con `..` y archivos: rechazados
        assert!(resolve_md_browse_target(&root, Some(&outside.to_string_lossy())).is_err());
        let dotdot = format!("{}/plans/../../outside", root.to_string_lossy());
        assert!(resolve_md_browse_target(&root, Some(&dotdot)).is_err());
        assert!(resolve_md_browse_target(&root, Some(&sub.join("a.md").to_string_lossy())).is_err());

        // Un symlink dentro de la raíz que apunta fuera no debe permitir escapar
        #[cfg(unix)]
        {
            let link = root.join("escape");
            std::os::unix::fs::symlink(&outside, &link).unwrap();
            assert!(resolve_md_browse_target(&root, Some(&link.to_string_lossy())).is_err());
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn suggests_fintree_home_only_when_unsaved_and_folder_exists() {
        let tmp = std::env::temp_dir().join(format!(
            "mdv-home-suggest-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        std::fs::create_dir_all(&tmp).unwrap();
        let other = tmp.join("otro");
        std::fs::create_dir_all(&other).unwrap();

        // Sin carpeta Fintree: nada que sugerir
        assert_eq!(suggest_default_home_in(&tmp, "", false, false, Some(&tmp)), None);

        let fin = tmp.join("Fintree");
        std::fs::create_dir_all(&fin).unwrap();
        // Existe y no hay Home guardado: se sugiere
        assert_eq!(suggest_default_home_in(&tmp, "", false, false, Some(&tmp)), Some(fin.clone()));
        // Home guardado válido: no se sugiere
        assert_eq!(
            suggest_default_home_in(&tmp, &other.to_string_lossy(), false, false, Some(&other)),
            None
        );
        // Home guardado que ya no existe: se vuelve a sugerir
        assert_eq!(
            suggest_default_home_in(&tmp, &tmp.join("borrada").to_string_lossy(), false, false, Some(&tmp)),
            Some(fin.clone())
        );
        // "No volver a preguntar" y apertura explícita: nunca
        assert_eq!(suggest_default_home_in(&tmp, "", true, false, Some(&tmp)), None);
        assert_eq!(suggest_default_home_in(&tmp, "", false, true, Some(&tmp)), None);
        // Ya es el Home actual: no tiene sentido sugerirlo
        assert_eq!(suggest_default_home_in(&tmp, "", false, false, Some(&fin)), None);

        // `~/fintree` en minúscula también cuenta (solo distinguible en FS sensibles a mayúsculas)
        let tmp2 = tmp.join("h2");
        std::fs::create_dir_all(tmp2.join("fintree")).unwrap();
        assert!(suggest_default_home_in(&tmp2, "", false, false, Some(&tmp2)).is_some());

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn extracts_youtube_videos_from_initial_data_json() {
        let sample_html = r#"<!DOCTYPE html><html><script>var ytInitialData = {"contents":{"twoColumnSearchResultsRenderer":{"primaryContents":{"sectionListRenderer":{"contents":[{"itemSectionRenderer":{"contents":[{"videoRenderer":{"videoId":"jfKfPfyJRdk","title":{"runs":[{"text":"lofi hip hop radio - beats to relax/study to"}]},"ownerText":{"runs":[{"text":"Lofi Girl"}]},"lengthText":{"simpleText":"EN VIVO"},"shortViewCountText":{"simpleText":"24 K espectadores"}}},{"videoRenderer":{"videoId":"dQw4w9WgXcQ","title":{"simpleText":"Video Demo"},"longBylineText":{"runs":[{"text":"Canal Demo"}]},"lengthText":{"simpleText":"3:33"}}}]}}]}}}}};</script></html>"#;
        let items = super::extract_youtube_videos_from_html(sample_html);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].video_id, "jfKfPfyJRdk");
        assert_eq!(items[0].title, "lofi hip hop radio - beats to relax/study to");
        assert_eq!(items[0].channel, "Lofi Girl");
        assert_eq!(items[0].duration, "EN VIVO");
        assert_eq!(items[1].video_id, "dQw4w9WgXcQ");
        assert_eq!(items[1].duration, "3:33");
    }
}

#[derive(Deserialize, Default)]
struct YtSearchQuery {
    #[serde(default)]
    q: String,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct YtSearchItem {
    video_id: String,
    title: String,
    channel: String,
    duration: String,
    views: String,
    thumbnail: String,
}

fn extract_yt_text_field(val: Option<&serde_json::Value>) -> String {
    let Some(v) = val else {
        return String::new();
    };
    if let Some(s) = v.get("simpleText").and_then(|x| x.as_str()) {
        return s.trim().to_string();
    }
    if let Some(arr) = v.get("runs").and_then(|x| x.as_array()) {
        let mut out = String::new();
        for item in arr {
            if let Some(t) = item.get("text").and_then(|x| x.as_str()) {
                out.push_str(t);
            }
        }
        return out.trim().to_string();
    }
    String::new()
}

fn collect_yt_video_renderers(
    node: &serde_json::Value,
    seen: &mut HashSet<String>,
    out: &mut Vec<YtSearchItem>,
) {
    if out.len() >= 16 {
        return;
    }
    match node {
        serde_json::Value::Object(map) => {
            if let Some(vr) = map.get("videoRenderer") {
                if let Some(vid) = vr
                    .get("videoId")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| s.len() >= 6 && s.len() <= 20)
                {
                    if seen.insert(vid.to_string()) {
                        let title = extract_yt_text_field(vr.get("title"));
                        if !title.is_empty() {
                            let mut channel = extract_yt_text_field(vr.get("ownerText"));
                            if channel.is_empty() {
                                channel = extract_yt_text_field(vr.get("longBylineText"));
                            }
                            let mut duration = extract_yt_text_field(vr.get("lengthText"));
                            if duration.is_empty() {
                                duration = "EN VIVO".to_string();
                            }
                            let views = extract_yt_text_field(vr.get("shortViewCountText"));
                            out.push(YtSearchItem {
                                video_id: vid.to_string(),
                                title,
                                channel,
                                duration,
                                views,
                                thumbnail: format!("https://i.ytimg.com/vi/{}/mqdefault.jpg", vid),
                            });
                        }
                    }
                }
            }
            for child in map.values() {
                if out.len() >= 16 {
                    break;
                }
                collect_yt_video_renderers(child, seen, out);
            }
        }
        serde_json::Value::Array(arr) => {
            for child in arr {
                if out.len() >= 16 {
                    break;
                }
                collect_yt_video_renderers(child, seen, out);
            }
        }
        _ => {}
    }
}

fn extract_balanced_json_object(s: &str) -> Option<&str> {
    let start = s.find('{')?;
    let bytes = s.as_bytes();
    let mut depth = 0usize;
    let mut in_str = false;
    let mut esc = false;
    for (idx, &b) in bytes[start..].iter().enumerate() {
        if in_str {
            if esc {
                esc = false;
            } else if b == b'\\' {
                esc = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'{' => depth += 1,
            b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(&s[start..=start + idx]);
                }
            }
            _ => {}
        }
    }
    None
}

fn extract_youtube_videos_from_html(html: &str) -> Vec<YtSearchItem> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for marker in ["var ytInitialData =", "window[\"ytInitialData\"] =", "ytInitialData ="] {
        if let Some(pos) = html.find(marker) {
            let after = &html[pos + marker.len()..];
            if let Some(json_slice) = extract_balanced_json_object(after) {
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(json_slice) {
                    collect_yt_video_renderers(&parsed, &mut seen, &mut out);
                    if !out.is_empty() {
                        return out;
                    }
                }
            }
        }
    }
    out
}

async fn api_mini_browser_yt_search_handler(Query(q): Query<YtSearchQuery>) -> Response {
    let query = q.q.trim().to_string();
    if query.is_empty() {
        return Json(serde_json::json!({ "ok": true, "results": [] })).into_response();
    }
    let url = format!(
        "https://www.youtube.com/results?search_query={}&hl=es&sp=EgIQAQ%253D%253D",
        urlencoding::encode(&query)
    );
    let curl_bin = if cfg!(windows) && Path::new(r"C:\Windows\System32\curl.exe").is_file() {
        r"C:\Windows\System32\curl.exe"
    } else if cfg!(windows) {
        "curl.exe"
    } else {
        "curl"
    };
    let mut cmd = tokio::process::Command::new(curl_bin);
    cmd.args([
        "-sS",
        "-L",
        "--max-time",
        "10",
        "-H",
        "Accept-Language: es-ES,es;q=0.9,en;q=0.8",
        "-A",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        &url,
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::null());

    #[cfg(windows)]
    {
        #[allow(unused_imports)]
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }

    match cmd.output().await {
        Ok(out) if out.status.success() => {
            let html = String::from_utf8_lossy(&out.stdout).into_owned();
            let items = tokio::task::spawn_blocking(move || extract_youtube_videos_from_html(&html))
                .await
                .unwrap_or_default();
            Json(serde_json::json!({
                "ok": true,
                "results": items,
            }))
            .into_response()
        }
        _ => Json(serde_json::json!({
            "ok": false,
            "results": [],
            "error": "No se pudo consultar la búsqueda de YouTube. Pega directamente la URL del video.",
        }))
        .into_response(),
    }
}

#[cfg(test)]
mod unified_workspace_and_cli_tests {
    use super::*;

    #[test]
    fn primary_workspace_state_unifies_and_migrates_legacy_hash_files() {
        let tmp = std::env::temp_dir().join(format!("mdv-ws-unify-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let older = tmp.join("aaaa1111.json");
        let newer = tmp.join("bbbb2222.json");
        fs::write(
            &older,
            r#"{"version":3,"activeTabId":"tab-old","tabs":[{"id":"tab-old"}]}"#,
        )
        .unwrap();
        std::thread::sleep(Duration::from_millis(20));
        fs::write(
            &newer,
            r#"{"version":3,"activeTabId":"tab-migrated","tabs":[{"id":"tab-migrated"}]}"#,
        )
        .unwrap();

        // Regardless of which CWD mdv is launched from, legacy migration picks the latest valid session
        let migrated = load_workspace_state_in_dir(&tmp, Path::new("/any/other/cwd")).unwrap();
        assert_eq!(
            migrated.get("activeTabId").and_then(|v| v.as_str()),
            Some("tab-migrated")
        );

        // Once primary.json exists, both startup launches and CLI launches share the exact same primary.json
        let primary = tmp.join("primary.json");
        fs::write(
            &primary,
            r#"{"version":3,"activeTabId":"tab-primary","tabs":[{"id":"tab-primary"}]}"#,
        )
        .unwrap();

        let from_home = load_workspace_state_in_dir(&tmp, Path::new("/home/user/Fintree")).unwrap();
        let from_cli =
            load_workspace_state_in_dir(&tmp, Path::new("/home/user/other-worktree")).unwrap();
        assert_eq!(from_home, from_cli);
        assert_eq!(
            from_cli.get("activeTabId").and_then(|v| v.as_str()),
            Some("tab-primary")
        );

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn saved_home_stays_immutable_and_cli_flags_parse() {
        let tmp = std::env::temp_dir().join(format!("mdv-home-immut-{}", std::process::id()));
        let saved_home = tmp.join("saved-home");
        let other_dir = tmp.join("other-worktree");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&saved_home).unwrap();
        fs::create_dir_all(&other_dir).unwrap();

        let resolved = resolve_saved_home_location(
            &saved_home.to_string_lossy(),
            Some(&other_dir),
            &other_dir,
        );
        assert_eq!(
            resolved,
            instabox::FsLocation::Local(workspace::clean_canonical_path(&saved_home))
        );

        let clean_cli = Cli::try_parse_from(["mdv", "--clean"]).unwrap();
        assert!(clean_cli.clean);
        let norestore_cli = Cli::try_parse_from(["mdv", "--no-restore"]).unwrap();
        assert!(norestore_cli.clean);

        let tab_cli = Cli::try_parse_from(["mdv", "--new-tab", "/tmp/worktree"]).unwrap();
        assert!(tab_cli.new_tab);
        assert_eq!(tab_cli.target.as_deref(), Some("/tmp/worktree"));

        let short_tab_cli = Cli::try_parse_from(["mdv", "-T"]).unwrap();
        assert!(short_tab_cli.new_tab);

        assert_eq!(
            parse_local_port_from_api_url("http://127.0.0.1:51234/"),
            Some(51234)
        );
        assert_eq!(parse_local_port_from_api_url("http://example.com:51234"), None);

        let _ = fs::remove_dir_all(&tmp);
    }
}
