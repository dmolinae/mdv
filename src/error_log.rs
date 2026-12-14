use axum::{
    extract::Query,
    response::{IntoResponse, Json},
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_LOG_FILE_BYTES: u64 = 2 * 1024 * 1024; // 2 MiB automatic rotation
const DEFAULT_READ_LIMIT: usize = 200;
const MAX_MESSAGE_CHARS: usize = 4_000;
const MAX_DETAILS_BYTES: usize = 24_000;

static LOG_WRITE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ErrorLogEntry {
    pub timestamp: String,
    pub ts_ms: u64,
    pub level: String,
    pub category: String,
    pub source: String,
    pub version: String,
    pub pid: u32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

#[derive(Deserialize, Default)]
pub struct ErrorLogQuery {
    #[serde(default)]
    pub limit: Option<usize>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ClientErrorPayload {
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub event_id: Option<String>,
    #[serde(default)]
    pub details: Option<serde_json::Value>,
}

pub fn log_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("mdv")
        .join("logs")
}

pub fn human_log_path() -> PathBuf {
    log_dir().join("mdv-errors.log")
}

fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Pure-Rust civil-from-days UTC ISO-8601 timestamp formatter (`YYYY-MM-DDTHH:MM:SS.mmmZ`).
pub fn format_utc_iso8601(unix_ms: u64) -> String {
    let total_secs = (unix_ms / 1000) as i64;
    let millis = unix_ms % 1000;
    let days = total_secs.div_euclid(86_400);
    let secs_of_day = total_secs.rem_euclid(86_400);

    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;

    // Howard Hinnant's algorithm for civil date from days since 1970-01-01
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = if m <= 2 { y + 1 } else { y };

    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        year, m, d, hour, minute, second, millis
    )
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars).collect();
    out.push_str("…[truncated]");
    out
}

fn sanitize_details(details: Option<serde_json::Value>) -> Option<serde_json::Value> {
    let val = details?;
    if val.is_null() {
        return None;
    }
    if let Ok(serialized) = serde_json::to_string(&val) {
        if serialized.len() <= MAX_DETAILS_BYTES {
            return Some(val);
        }
        return Some(serde_json::json!({
            "truncatedPreview": truncate_str(&serialized, 4096),
            "originalBytes": serialized.len(),
        }));
    }
    None
}

fn rotate_if_needed(path: &Path, prev_name: &str) {
    if let Ok(meta) = fs::metadata(path) {
        if meta.len() >= MAX_LOG_FILE_BYTES {
            if let Some(parent) = path.parent() {
                let prev = parent.join(prev_name);
                let _ = fs::remove_file(&prev);
                let _ = fs::rename(path, &prev);
            }
        }
    }
}

fn tail_contains_event_id(jsonl_path: &Path, event_id: &str) -> bool {
    if event_id.is_empty() {
        return false;
    }
    let Ok(mut f) = fs::File::open(jsonl_path) else {
        return false;
    };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let read_from = len.saturating_sub(12 * 1024);
    if f.seek(SeekFrom::Start(read_from)).is_err() {
        return false;
    }
    let mut buf = Vec::with_capacity(12 * 1024);
    if f.read_to_end(&mut buf).is_err() {
        return false;
    }
    let needle = format!("\"eventId\":\"{}\"", event_id);
    String::from_utf8_lossy(&buf).contains(&needle)
}

fn format_human_entry(entry: &ErrorLogEntry) -> String {
    let mut out = format!(
        "[{}] [{}] [{}] ({} v{} pid={}) {}\n",
        entry.timestamp,
        entry.level,
        entry.category,
        entry.source,
        entry.version,
        entry.pid,
        entry.message.replace('\r', "")
    );
    if let Some(ref details) = entry.details {
        if let Ok(pretty) = serde_json::to_string(details) {
            out.push_str("  details: ");
            out.push_str(&pretty);
            out.push('\n');
        }
    }
    out
}

pub fn append_entry_to_dir(dir: &Path, mut entry: ErrorLogEntry) {
    entry.level = entry.level.trim().to_ascii_uppercase();
    if entry.level.is_empty() {
        entry.level = "ERROR".to_string();
    }
    entry.category = truncate_str(entry.category.trim(), 80);
    if entry.category.is_empty() {
        entry.category = "UNCLASSIFIED".to_string();
    }
    entry.source = truncate_str(entry.source.trim(), 48);
    if entry.source.is_empty() {
        entry.source = "mdv".to_string();
    }
    entry.message = truncate_str(entry.message.trim(), MAX_MESSAGE_CHARS);
    entry.details = sanitize_details(entry.details);

    let guard = match LOG_WRITE_LOCK.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };

    if fs::create_dir_all(dir).is_err() {
        drop(guard);
        return;
    }

    let jsonl_path = dir.join("mdv-errors.jsonl");
    let human_path = dir.join("mdv-errors.log");

    if let Some(ref eid) = entry.event_id {
        if tail_contains_event_id(&jsonl_path, eid) {
            drop(guard);
            return;
        }
    }

    rotate_if_needed(&jsonl_path, "mdv-errors.prev.jsonl");
    rotate_if_needed(&human_path, "mdv-errors.prev.log");

    if let Ok(mut line) = serde_json::to_vec(&entry) {
        line.push(b'\n');
        if let Ok(mut f) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&jsonl_path)
        {
            let _ = f.write_all(&line);
        }
    }

    let human_block = format_human_entry(&entry);
    if let Ok(mut f) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&human_path)
    {
        let _ = f.write_all(human_block.as_bytes());
    }

    drop(guard);
}

pub fn build_entry(
    level: &str,
    category: &str,
    source: &str,
    message: &str,
    event_id: Option<String>,
    details: Option<serde_json::Value>,
) -> ErrorLogEntry {
    let ts_ms = now_unix_ms();
    ErrorLogEntry {
        timestamp: format_utc_iso8601(ts_ms),
        ts_ms,
        level: level.to_string(),
        category: category.to_string(),
        source: source.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        pid: std::process::id(),
        message: message.to_string(),
        event_id,
        details,
    }
}

pub fn log_entry(
    level: &str,
    category: &str,
    source: &str,
    message: &str,
    details: Option<serde_json::Value>,
) {
    let dir = log_dir();
    let entry = build_entry(level, category, source, message, None, details);
    append_entry_to_dir(&dir, entry);
}

pub fn log_error(
    category: &str,
    source: &str,
    message: &str,
    details: Option<serde_json::Value>,
) {
    log_entry("ERROR", category, source, message, details);
}

pub fn log_warn(
    category: &str,
    source: &str,
    message: &str,
    details: Option<serde_json::Value>,
) {
    log_entry("WARN", category, source, message, details);
}

#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
pub fn log_ipc_payload(native_source: &str, raw_json: &str) {
    let dir = log_dir();
    match serde_json::from_str::<ClientErrorPayload>(raw_json) {
        Ok(payload) => {
            let level = payload.level.as_deref().unwrap_or("ERROR");
            let category = payload.category.as_deref().unwrap_or("FRONTEND_ERROR");
            let src = payload
                .source
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(native_source);
            let eid = payload
                .event_id
                .map(|s| truncate_str(s.trim(), 80))
                .filter(|s| !s.is_empty());
            let entry = build_entry(
                level,
                category,
                src,
                &payload.message,
                eid,
                payload.details,
            );
            append_entry_to_dir(&dir, entry);
        }
        Err(_) => {
            let entry = build_entry(
                "ERROR",
                "FRONTEND_IPC_RAW",
                native_source,
                raw_json,
                None,
                None,
            );
            append_entry_to_dir(&dir, entry);
        }
    }
}

pub fn install_panic_hook(process_role: &'static str) {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread_name = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown".to_string());
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Box<dyn Any>".to_string()
        };
        let bt = std::backtrace::Backtrace::force_capture().to_string();
        let msg = format!("Rust panic at {}: {}", location, payload);
        log_entry(
            "CRITICAL",
            "RUST_PANIC",
            process_role,
            &msg,
            Some(serde_json::json!({
                "thread": thread_name,
                "location": location,
                "backtrace": truncate_str(&bt, 12_000),
            })),
        );
        prev(info);
    }));
}

pub fn read_entries_from_dir(dir: &Path, limit: usize) -> (Vec<ErrorLogEntry>, usize, u64) {
    let jsonl_path = dir.join("mdv-errors.jsonl");
    let human_path = dir.join("mdv-errors.log");
    let size_bytes = fs::metadata(&human_path)
        .map(|m| m.len())
        .or_else(|_| fs::metadata(&jsonl_path).map(|m| m.len()))
        .unwrap_or(0);

    let mut all = Vec::new();
    let mut seen_ids = std::collections::HashSet::new();

    // Include rotated `.prev.jsonl` first if current file has fewer than `limit` entries
    for file_name in ["mdv-errors.prev.jsonl", "mdv-errors.jsonl"] {
        let p = dir.join(file_name);
        let Ok(raw) = fs::read_to_string(&p) else {
            continue;
        };
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(entry) = serde_json::from_str::<ErrorLogEntry>(trimmed) {
                if let Some(ref eid) = entry.event_id {
                    if !seen_ids.insert(eid.clone()) {
                        continue;
                    }
                }
                all.push(entry);
            }
        }
    }

    let total = all.len();
    let cap = limit.clamp(1, 500);
    if all.len() > cap {
        let split_at = all.len() - cap;
        all = all.split_off(split_at);
    }
    // Reverse so newest errors appear at the top in the UI
    all.reverse();
    (all, total, size_bytes)
}

pub fn clear_logs_in_dir(dir: &Path) {
    let guard = match LOG_WRITE_LOCK.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    for name in [
        "mdv-errors.log",
        "mdv-errors.prev.log",
        "mdv-errors.jsonl",
        "mdv-errors.prev.jsonl",
    ] {
        let _ = fs::remove_file(dir.join(name));
    }
    drop(guard);
}

pub async fn api_get_error_log_handler(Query(q): Query<ErrorLogQuery>) -> impl IntoResponse {
    let limit = q.limit.unwrap_or(DEFAULT_READ_LIMIT);
    let res = tokio::task::spawn_blocking(move || {
        let dir = log_dir();
        let log_path = human_log_path().to_string_lossy().to_string();
        let (entries, total_entries, size_bytes) = read_entries_from_dir(&dir, limit);
        serde_json::json!({
            "ok": true,
            "logPath": log_path,
            "totalEntries": total_entries,
            "sizeBytes": size_bytes,
            "entries": entries,
        })
    })
    .await
    .unwrap_or_else(|_| {
        serde_json::json!({
            "ok": false,
            "entries": [],
            "totalEntries": 0,
            "sizeBytes": 0,
        })
    });
    Json(res)
}

pub async fn api_post_error_log_handler(
    Json(payload): Json<ClientErrorPayload>,
) -> impl IntoResponse {
    let _ = tokio::task::spawn_blocking(move || {
        let dir = log_dir();
        let level = payload.level.as_deref().unwrap_or("ERROR");
        let category = payload.category.as_deref().unwrap_or("FRONTEND_ERROR");
        let source = payload
            .source
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("frontend");
        let eid = payload
            .event_id
            .map(|s| truncate_str(s.trim(), 80))
            .filter(|s| !s.is_empty());
        let entry = build_entry(
            level,
            category,
            source,
            &payload.message,
            eid,
            payload.details,
        );
        append_entry_to_dir(&dir, entry);
    })
    .await;
    Json(serde_json::json!({ "ok": true }))
}

pub async fn api_clear_error_log_handler() -> impl IntoResponse {
    let _ = tokio::task::spawn_blocking(|| {
        let dir = log_dir();
        clear_logs_in_dir(&dir);
    })
    .await;
    Json(serde_json::json!({ "ok": true }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_temp_log_dir(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "mdv-errlog-test-{}-{}-{}",
            tag,
            std::process::id(),
            now_unix_ms()
        ))
    }

    #[test]
    fn formats_utc_iso8601_accurately() {
        assert_eq!(format_utc_iso8601(0), "1970-01-01T00:00:00.000Z");
        // 2026-12-14T15:25:20.456Z -> 1797261920456
        assert_eq!(
            format_utc_iso8601(1_797_261_920_456),
            "2026-12-14T15:25:20.456Z"
        );
    }

    #[test]
    fn appends_deduplicates_reads_and_clears_error_logs() {
        let dir = unique_temp_log_dir("basic");
        let e1 = build_entry(
            "ERROR",
            "WEBVIEW2_PROCESS_FAILED",
            "native-win",
            "RenderProcessExited (OUT_OF_MEMORY, exit=0xC0000005)",
            Some("evt-1".to_string()),
            Some(serde_json::json!({ "exitCode": -1073741819, "webview": "main" })),
        );
        append_entry_to_dir(&dir, e1.clone());
        // Duplicate event_id must be ignored
        append_entry_to_dir(&dir, e1);

        let e2 = build_entry(
            "WARN",
            "CANVAS_CONTEXT_LOST",
            "frontend",
            "Terminal 2D canvas lost GPU context",
            Some("evt-2".to_string()),
            Some(serde_json::json!({ "canvasW": 1920, "canvasH": 1080 })),
        );
        append_entry_to_dir(&dir, e2);

        let (entries, total, size_bytes) = read_entries_from_dir(&dir, 50);
        assert_eq!(total, 2);
        assert!(size_bytes > 0);
        // Newest first
        assert_eq!(entries[0].category, "CANVAS_CONTEXT_LOST");
        assert_eq!(entries[1].category, "WEBVIEW2_PROCESS_FAILED");

        let human = fs::read_to_string(dir.join("mdv-errors.log")).unwrap();
        assert!(human.contains("[WEBVIEW2_PROCESS_FAILED]"));
        assert!(human.contains("[CANVAS_CONTEXT_LOST]"));
        assert!(human.contains("OUT_OF_MEMORY"));

        clear_logs_in_dir(&dir);
        let (after, after_total, _) = read_entries_from_dir(&dir, 50);
        assert_eq!(after_total, 0);
        assert!(after.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }
}
