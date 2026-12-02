use axum::{
    extract::State,
    response::{IntoResponse, Json},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

use crate::AppState;

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TaskClaudeQueryItem {
    pub id: String,
    pub code: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TaskClaudeBatchRequest {
    #[serde(default)]
    pub tasks: Vec<TaskClaudeQueryItem>,
    pub wsl_distro: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ClaudeTaskSessionSummary {
    pub session_id: String,
    pub title: String,
    pub last_prompt: Option<String>,
    pub cwd: String,
    pub display_cwd: String,
    pub wsl_distro: Option<String>,
    pub git_branch: Option<String>,
    pub updated_at: u64,
    pub message_count: u32,
}

#[derive(Clone, Debug)]
struct IndexedClaudeSession {
    session_id: String,
    title: String,
    last_prompt: Option<String>,
    raw_cwd: String,
    wsl_distro: Option<String>,
    git_branch: Option<String>,
    updated_at: u64,
    message_count: u32,
    tokens_upper: HashSet<String>,
}

#[derive(Clone, Debug)]
struct CachedJsonlEntry {
    file_len: u64,
    modified: Option<SystemTime>,
    session: Option<IndexedClaudeSession>,
}

#[derive(Clone, Debug, Default)]
struct CachedHistoryEntry {
    file_len: u64,
    modified: Option<SystemTime>,
    by_session: HashMap<String, HistorySessionHint>,
}

#[derive(Clone, Debug, Default)]
struct HistorySessionHint {
    project: String,
    first_display: String,
    last_display: String,
    updated_at: u64,
    count: u32,
    tokens_upper: HashSet<String>,
}

#[derive(Default)]
pub struct ClaudeSessionsRuntime {
    jsonl_cache: Mutex<HashMap<PathBuf, CachedJsonlEntry>>,
    history_cache: Mutex<HashMap<PathBuf, CachedHistoryEntry>>,
}

fn system_time_to_ms(st: Option<SystemTime>) -> u64 {
    st.and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Extracts uppercase task-code tokens (`DEV-4789`) and alphanumeric ClickUp IDs (`86E42FRJP`)
/// in a single O(N) pass over ASCII bytes with zero regex allocations.
fn collect_task_tokens(text: &str, out: &mut HashSet<String>) {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        if !bytes[i].is_ascii_alphanumeric() {
            i += 1;
            continue;
        }

        // Check `PREFIX-DIGITS` (`[A-Za-z]{2,12}-\d+`)
        if bytes[i].is_ascii_alphabetic() {
            let start = i;
            while i < len && bytes[i].is_ascii_alphabetic() {
                i += 1;
            }
            let alpha_len = i - start;
            if (2..=12).contains(&alpha_len)
                && i + 1 < len
                && bytes[i] == b'-'
                && bytes[i + 1].is_ascii_digit()
            {
                i += 1; // skip '-'
                let dig_start = i;
                while i < len && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                let dig_len = i - dig_start;
                let after_ok = i == len || !bytes[i].is_ascii_alphanumeric();
                if (1..=10).contains(&dig_len) && after_ok {
                    out.insert(text[start..i].to_ascii_uppercase());
                }
                continue;
            }
            // Otherwise continue consuming rest of alphanumeric word (`86e42frjp`, etc.)
            let mut has_digit = false;
            while i < len && bytes[i].is_ascii_alphanumeric() {
                if bytes[i].is_ascii_digit() {
                    has_digit = true;
                }
                i += 1;
            }
            let word_len = i - start;
            if has_digit && (6..=16).contains(&word_len) {
                out.insert(text[start..i].to_ascii_uppercase());
            }
        } else {
            // Starts with digit (e.g. ClickUp ID `86e42frjp` or numeric custom ID)
            let start = i;
            let mut has_alpha = false;
            while i < len && bytes[i].is_ascii_alphanumeric() {
                if bytes[i].is_ascii_alphabetic() {
                    has_alpha = true;
                }
                i += 1;
            }
            let word_len = i - start;
            if has_alpha && (6..=16).contains(&word_len) {
                out.insert(text[start..i].to_ascii_uppercase());
            }
        }
    }
}

fn clean_prompt_snippet(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("<local-command-")
        || trimmed.starts_with("<command-name>/clear")
        || trimmed.starts_with("<command-name>/exit")
        || trimmed.starts_with("<command-name>/quit")
        || trimmed.starts_with("[Request interrupted")
    {
        return None;
    }
    // Unwrap slash-command display tags like `<command-message>close-task</command-message> ... <command-args>DEV-123</command-args>`
    if trimmed.contains("<command-name>") {
        let mut cmd_name = "";
        let mut cmd_args = "";
        if let Some((_, after)) = trimmed.split_once("<command-name>") {
            if let Some((n, _)) = after.split_once("</command-name>") {
                cmd_name = n.trim();
            }
        }
        if let Some((_, after)) = trimmed.split_once("<command-args>") {
            if let Some((a, _)) = after.split_once("</command-args>") {
                cmd_args = a.trim();
            }
        }
        if !cmd_name.is_empty() {
            let combined = if cmd_args.is_empty() {
                cmd_name.to_string()
            } else {
                format!("{} {}", cmd_name, cmd_args)
            };
            if combined == "/clear" || combined == "/quit" || combined == "/exit" {
                return None;
            }
            return Some(truncate_chars(&combined, 96));
        }
    }

    let single_line: String = trimmed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if single_line.is_empty() || single_line == "/quit" || single_line == "/exit" || single_line == "/clear" {
        return None;
    }
    Some(truncate_chars(&single_line, 96))
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{}…", head.trim_end())
    } else {
        head
    }
}

fn extract_user_message_text(val: &serde_json::Value) -> Option<String> {
    let content = val.get("message")?.get("content")?;
    if let Some(s) = content.as_str() {
        return clean_prompt_snippet(s);
    }
    if let Some(arr) = content.as_array() {
        let mut parts = Vec::new();
        for item in arr {
            if item.get("type").and_then(|t| t.as_str()) == Some("text") {
                if let Some(txt) = item.get("text").and_then(|t| t.as_str()) {
                    if let Some(cleaned) = clean_prompt_snippet(txt) {
                        parts.push(cleaned);
                    }
                }
            }
        }
        if !parts.is_empty() {
            return Some(truncate_chars(&parts.join(" "), 96));
        }
    }
    None
}

fn parse_session_jsonl_file(
    path: &Path,
    wsl_distro: Option<&str>,
    fallback_mtime_ms: u64,
) -> Option<IndexedClaudeSession> {
    let stem = path.file_stem()?.to_string_lossy().to_string();
    if stem.is_empty() || stem.starts_with("agent-") || stem.starts_with('.') {
        return None;
    }

    let file = File::open(path).ok()?;
    let reader = BufReader::with_capacity(32 * 1024, file);

    let mut session_id = stem;
    let mut raw_cwd = String::new();
    let mut git_branch: Option<String> = None;
    let mut custom_title: Option<String> = None;
    let mut summary_title: Option<String> = None;
    let mut first_prompt: Option<String> = None;
    let mut last_prompt: Option<String> = None;
    let mut message_count: u32 = 0;
    let mut saw_non_sidechain = false;
    let mut saw_any_sidechain = false;
    let mut tokens_upper = HashSet::new();

    collect_task_tokens(&path.to_string_lossy(), &mut tokens_upper);

    for line_res in reader.lines() {
        let Ok(line) = line_res else {
            continue;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        collect_task_tokens(trimmed, &mut tokens_upper);

        // Only parse JSON metadata on lines that can affect title / cwd / branch / user count
        if !(trimmed.contains("\"type\"")
            || trimmed.contains("\"cwd\"")
            || trimmed.contains("\"customTitle\"")
            || trimmed.contains("\"summary\""))
        {
            continue;
        }

        let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) else {
            continue;
        };

        if let Some(sid) = val
            .get("sessionId")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            session_id = sid.to_string();
        }

        if raw_cwd.is_empty() {
            if let Some(c) = val
                .get("cwd")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                raw_cwd = c.to_string();
                collect_task_tokens(&raw_cwd, &mut tokens_upper);
            }
        }

        if let Some(br) = val
            .get("gitBranch")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "HEAD")
        {
            collect_task_tokens(br, &mut tokens_upper);
            git_branch = Some(br.to_string());
        }

        let is_sidechain = val
            .get("isSidechain")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if is_sidechain {
            saw_any_sidechain = true;
        } else {
            saw_non_sidechain = true;
        }

        match val.get("type").and_then(|v| v.as_str()).unwrap_or("") {
            "custom-title" => {
                if let Some(ct) = val
                    .get("customTitle")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    custom_title = Some(truncate_chars(ct, 96));
                }
            }
            "summary" => {
                if let Some(sm) = val
                    .get("summary")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    summary_title = Some(truncate_chars(sm, 96));
                }
            }
            "user" if !is_sidechain => {
                if let Some(prompt_txt) = extract_user_message_text(&val) {
                    message_count = message_count.saturating_add(1);
                    if first_prompt.is_none() {
                        first_prompt = Some(prompt_txt.clone());
                    }
                    last_prompt = Some(prompt_txt);
                }
            }
            _ => {}
        }
    }

    if saw_any_sidechain && !saw_non_sidechain {
        return None;
    }

    let title = custom_title
        .or(summary_title)
        .or_else(|| first_prompt.clone())
        .unwrap_or_default();

    if title.is_empty() && message_count == 0 {
        return None;
    }

    let distinct_last = last_prompt.filter(|lp| lp != &title);

    Some(IndexedClaudeSession {
        session_id,
        title: if title.is_empty() {
            "Conversación de Claude".to_string()
        } else {
            title
        },
        last_prompt: distinct_last,
        raw_cwd,
        wsl_distro: wsl_distro.map(str::to_string),
        git_branch,
        updated_at: fallback_mtime_ms,
        message_count,
        tokens_upper,
    })
}

fn load_history_hints(
    runtime: &ClaudeSessionsRuntime,
    claude_dir: &Path,
) -> HashMap<String, HistorySessionHint> {
    let hist_path = claude_dir.join("history.jsonl");
    let Ok(meta) = fs::metadata(&hist_path) else {
        return HashMap::new();
    };
    let file_len = meta.len();
    let modified = meta.modified().ok();

    if let Ok(guard) = runtime.history_cache.lock() {
        if let Some(cached) = guard.get(&hist_path) {
            if cached.file_len == file_len && cached.modified == modified {
                return cached.by_session.clone();
            }
        }
    }

    let mut by_session: HashMap<String, HistorySessionHint> = HashMap::new();
    if let Ok(file) = File::open(&hist_path) {
        let reader = BufReader::new(file);
        for line in reader.lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) else {
                continue;
            };
            let Some(sid) = val
                .get("sessionId")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            let entry = by_session.entry(sid.to_string()).or_default();
            collect_task_tokens(trimmed, &mut entry.tokens_upper);

            if let Some(proj) = val
                .get("project")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                if entry.project.is_empty() {
                    entry.project = proj.to_string();
                }
                collect_task_tokens(proj, &mut entry.tokens_upper);
            }
            if let Some(ts) = val.get("timestamp").and_then(|v| v.as_u64()) {
                if ts > entry.updated_at {
                    entry.updated_at = ts;
                }
            }
            if let Some(disp) = val
                .get("display")
                .and_then(|v| v.as_str())
                .and_then(clean_prompt_snippet)
            {
                entry.count = entry.count.saturating_add(1);
                if entry.first_display.is_empty() {
                    entry.first_display = disp.clone();
                }
                entry.last_display = disp;
            }
        }
    }

    if let Ok(mut guard) = runtime.history_cache.lock() {
        guard.insert(
            hist_path,
            CachedHistoryEntry {
                file_len,
                modified,
                by_session: by_session.clone(),
            },
        );
    }

    by_session
}

fn scan_claude_dir_sessions(
    runtime: &ClaudeSessionsRuntime,
    claude_dir: &Path,
    wsl_distro: Option<&str>,
) -> Vec<IndexedClaudeSession> {
    let mut sessions_by_id: HashMap<String, IndexedClaudeSession> = HashMap::new();
    let history_hints = load_history_hints(runtime, claude_dir);

    let projects_dir = claude_dir.join("projects");
    if let Ok(proj_entries) = fs::read_dir(&projects_dir) {
        for proj_entry in proj_entries.flatten() {
            if !proj_entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false) {
                continue;
            }
            let Ok(files) = fs::read_dir(proj_entry.path()) else {
                continue;
            };
            for f_entry in files.flatten() {
                let path = f_entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("jsonl") {
                    continue;
                }
                let fname = f_entry.file_name();
                let fname_str = fname.to_string_lossy();
                if fname_str.starts_with("agent-") || fname_str.starts_with('.') {
                    continue;
                }

                let Ok(meta) = f_entry.metadata() else {
                    continue;
                };
                let file_len = meta.len();
                let modified = meta.modified().ok();
                let mtime_ms = system_time_to_ms(modified);

                let cached_hit = runtime
                    .jsonl_cache
                    .lock()
                    .ok()
                    .and_then(|g| g.get(&path).cloned())
                    .filter(|c| c.file_len == file_len && c.modified == modified);

                let parsed_opt = if let Some(hit) = cached_hit {
                    hit.session
                } else {
                    let parsed = parse_session_jsonl_file(&path, wsl_distro, mtime_ms);
                    if let Ok(mut g) = runtime.jsonl_cache.lock() {
                        g.insert(
                            path.clone(),
                            CachedJsonlEntry {
                                file_len,
                                modified,
                                session: parsed.clone(),
                            },
                        );
                    }
                    parsed
                };

                if let Some(mut sess) = parsed_opt {
                    if let Some(hint) = history_hints.get(&sess.session_id) {
                        if sess.raw_cwd.is_empty() && !hint.project.is_empty() {
                            sess.raw_cwd = hint.project.clone();
                        }
                        if hint.updated_at > sess.updated_at {
                            sess.updated_at = hint.updated_at;
                        }
                        if sess.message_count == 0 && hint.count > 0 {
                            sess.message_count = hint.count;
                        }
                        sess.tokens_upper.extend(hint.tokens_upper.iter().cloned());
                    }

                    let replace = sessions_by_id
                        .get(&sess.session_id)
                        .map(|prev| sess.updated_at > prev.updated_at)
                        .unwrap_or(true);
                    if replace {
                        sessions_by_id.insert(sess.session_id.clone(), sess);
                    }
                }
            }
        }
    }

    // Also surface history-only sessions if not found under `projects/` yet
    for (sid, hint) in history_hints {
        if sessions_by_id.contains_key(&sid) || hint.first_display.is_empty() {
            continue;
        }
        sessions_by_id.insert(
            sid.clone(),
            IndexedClaudeSession {
                session_id: sid,
                title: hint.first_display.clone(),
                last_prompt: if hint.last_display != hint.first_display
                    && !hint.last_display.is_empty()
                {
                    Some(hint.last_display)
                } else {
                    None
                },
                raw_cwd: hint.project,
                wsl_distro: wsl_distro.map(str::to_string),
                git_branch: None,
                updated_at: hint.updated_at,
                message_count: hint.count.max(1),
                tokens_upper: hint.tokens_upper,
            },
        );
    }

    sessions_by_id.into_values().collect()
}

fn shorten_display_cwd(raw_cwd: &str) -> String {
    let norm = raw_cwd.replace('\\', "/");
    if let Some(rest) = norm.strip_prefix("/home/") {
        if let Some((_, after_user)) = rest.split_once('/') {
            return format!("~/{}", after_user);
        }
        return "~".to_string();
    }
    if let Some(rest) = norm.strip_prefix("/Users/") {
        if let Some((_, after_user)) = rest.split_once('/') {
            return format!("~/{}", after_user);
        }
        return "~".to_string();
    }
    if let Some(home) = dirs::home_dir() {
        let h_norm = home.to_string_lossy().replace('\\', "/");
        if norm == h_norm {
            return "~".to_string();
        }
        if let Some(sub) = norm.strip_prefix(&(h_norm + "/")) {
            return format!("~/{}", sub);
        }
    }
    raw_cwd.to_string()
}

fn resolve_spawn_cwd_for_session(
    raw_cwd: &str,
    wsl_distro: Option<&str>,
    dir_exists_cache: &mut HashMap<String, bool>,
) -> String {
    if raw_cwd.is_empty() {
        return String::new();
    }
    let candidate = if cfg!(windows) {
        if let Some(distro) = wsl_distro.filter(|d| !d.is_empty()) {
            if raw_cwd.starts_with('/') {
                let rel = raw_cwd.trim_start_matches('/').replace('/', "\\");
                if rel.is_empty() {
                    format!(r"\\wsl.localhost\{}\", distro)
                } else {
                    format!(r"\\wsl.localhost\{}\{}", distro, rel)
                }
            } else {
                raw_cwd.to_string()
            }
        } else {
            raw_cwd.to_string()
        }
    } else {
        raw_cwd.to_string()
    };

    let exists = *dir_exists_cache
        .entry(candidate.clone())
        .or_insert_with(|| Path::new(&candidate).is_dir());
    if exists {
        candidate
    } else {
        String::new()
    }
}

fn discover_claude_roots(
    state: &AppState,
    hint_wsl_distro: Option<&str>,
) -> Vec<(Option<String>, PathBuf)> {
    let mut roots: Vec<(Option<String>, PathBuf)> = Vec::new();
    let mut seen = HashSet::new();

    if let Some(home) = dirs::home_dir() {
        let local_claude = home.join(".claude");
        if local_claude.is_dir() {
            let key = local_claude.to_string_lossy().to_lowercase();
            if seen.insert(key) {
                roots.push((None, local_claude));
            }
        }
    }

    #[cfg(windows)]
    {
        let mut wanted_distros: Vec<String> = Vec::new();
        fn push_unique_distro(list: &mut Vec<String>, d: &str) {
            let trimmed = d.trim();
            if !trimmed.is_empty() && !list.iter().any(|x| x.eq_ignore_ascii_case(trimmed)) {
                list.push(trimmed.to_string());
            }
        }

        if let Some(h) = hint_wsl_distro {
            push_unique_distro(&mut wanted_distros, h);
        }
        let cfg_distro = crate::load_user_config().wsl_distro;
        if !cfg_distro.is_empty() {
            push_unique_distro(&mut wanted_distros, &cfg_distro);
        }
        for snap in state.pty_mgr.live_sessions_snapshot() {
            if let Some(d) = snap.wsl_distro {
                push_unique_distro(&mut wanted_distros, &d);
            }
        }
        if let Some((unc_d, _)) = crate::pty::parse_wsl_unc_path(&state.workspace_dir()) {
            push_unique_distro(&mut wanted_distros, &unc_d);
        }
        if wanted_distros.is_empty() {
            for info in crate::pty::discover_wsl_distros(false) {
                if info.is_default {
                    push_unique_distro(&mut wanted_distros, &info.name);
                }
            }
        }

        for distro in wanted_distros.into_iter().take(3) {
            let home_base = PathBuf::from(format!(r"\\wsl.localhost\{}\home", distro));
            let mut found_in_home = false;
            if let Ok(entries) = fs::read_dir(&home_base) {
                for entry in entries.flatten().take(8) {
                    let claude_p = entry.path().join(".claude");
                    if claude_p.is_dir() {
                        let key = claude_p.to_string_lossy().to_lowercase();
                        if seen.insert(key) {
                            roots.push((Some(distro.clone()), claude_p));
                            found_in_home = true;
                        }
                    }
                }
            }
            if !found_in_home {
                let root_claude =
                    PathBuf::from(format!(r"\\wsl.localhost\{}\root\.claude", distro));
                if root_claude.is_dir() {
                    let key = root_claude.to_string_lossy().to_lowercase();
                    if seen.insert(key) {
                        roots.push((Some(distro), root_claude));
                    }
                }
            }
        }
    }

    #[cfg(not(windows))]
    {
        let _ = (state, hint_wsl_distro);
    }

    roots
}

fn match_sessions_for_tasks(
    all_sessions: &[IndexedClaudeSession],
    tasks: &[TaskClaudeQueryItem],
) -> HashMap<String, Vec<ClaudeTaskSessionSummary>> {
    let mut dir_exists_cache: HashMap<String, bool> = HashMap::new();
    let mut out: HashMap<String, Vec<ClaudeTaskSessionSummary>> = HashMap::new();

    for task in tasks.iter().take(120) {
        let task_id = task.id.trim();
        if task_id.is_empty() {
            continue;
        }
        let id_up = task_id.to_ascii_uppercase();
        let code_up = task
            .code
            .as_deref()
            .map(|c| c.trim().trim_start_matches('#').to_ascii_uppercase())
            .filter(|c| c.len() >= 3);

        let mut matched: Vec<&IndexedClaudeSession> = all_sessions
            .iter()
            .filter(|sess| {
                let by_code = code_up
                    .as_ref()
                    .map(|c| sess.tokens_upper.contains(c))
                    .unwrap_or(false);
                let by_id = id_up.len() >= 5 && sess.tokens_upper.contains(&id_up);
                by_code || by_id
            })
            .collect();

        if matched.is_empty() {
            continue;
        }

        matched.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        let mut seen_ids = HashSet::new();
        let mut summaries = Vec::new();

        for sess in matched {
            if !seen_ids.insert(sess.session_id.clone()) {
                continue;
            }
            let spawn_cwd = resolve_spawn_cwd_for_session(
                &sess.raw_cwd,
                sess.wsl_distro.as_deref(),
                &mut dir_exists_cache,
            );
            summaries.push(ClaudeTaskSessionSummary {
                session_id: sess.session_id.clone(),
                title: sess.title.clone(),
                last_prompt: sess.last_prompt.clone(),
                cwd: spawn_cwd,
                display_cwd: shorten_display_cwd(&sess.raw_cwd),
                wsl_distro: sess.wsl_distro.clone(),
                git_branch: sess.git_branch.clone(),
                updated_at: sess.updated_at,
                message_count: sess.message_count,
            });
            if summaries.len() >= 20 {
                break;
            }
        }

        if !summaries.is_empty() {
            out.insert(task_id.to_string(), summaries);
        }
    }

    out
}

pub async fn api_task_claude_sessions_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TaskClaudeBatchRequest>,
) -> impl IntoResponse {
    if req.tasks.is_empty() {
        return Json(serde_json::json!({
            "ok": true,
            "sessionsByTask": {}
        }));
    }

    let sessions_by_task = tokio::task::spawn_blocking(move || {
        let roots = discover_claude_roots(&state, req.wsl_distro.as_deref());
        let mut all_sessions = Vec::new();
        for (distro, root) in roots {
            let mut batch =
                scan_claude_dir_sessions(&state.claude_sessions, &root, distro.as_deref());
            all_sessions.append(&mut batch);
        }
        match_sessions_for_tasks(&all_sessions, &req.tasks)
    })
    .await
    .unwrap_or_default();

    Json(serde_json::json!({
        "ok": true,
        "sessionsByTask": sessions_by_task,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexes_claude_jsonl_sessions_and_matches_by_task_code_branch_cwd_and_clickup_id() {
        let tmp = std::env::temp_dir().join(format!(
            "mdv-claude-sess-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let proj_dir = tmp.join("projects").join("-home-dev-Fintree");
        let existing_cwd = tmp.join("worktree-dev-404");
        fs::create_dir_all(&proj_dir).unwrap();
        fs::create_dir_all(&existing_cwd).unwrap();

        // Session 1: Matches by gitBranch `feat/DEV-404` and user prompt
        let s1 = proj_dir.join("11111111-2222-3333-4444-555555555555.jsonl");
        let s1_lines = format!(
            "{}\n{}\n",
            serde_json::json!({
                "type": "user",
                "sessionId": "11111111-2222-3333-4444-555555555555",
                "cwd": existing_cwd.to_string_lossy(),
                "gitBranch": "feat/DEV-404",
                "message": { "role": "user", "content": "Corrige el cálculo de intereses en sietea" }
            }),
            serde_json::json!({
                "type": "user",
                "sessionId": "11111111-2222-3333-4444-555555555555",
                "message": { "role": "user", "content": "Agrega tests unitarios" }
            })
        );
        fs::write(&s1, s1_lines).unwrap();

        // Session 2: Matches by ClickUp URL ID `86e99abcd` and uses `customTitle`
        let s2 = proj_dir.join("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee.jsonl");
        let s2_lines = format!(
            "{}\n{}\n",
            serde_json::json!({
                "type": "user",
                "sessionId": "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee",
                "cwd": "/nonexistent/deleted/worktree",
                "message": { "role": "user", "content": "Revisa https://app.clickup.com/t/86e99abcd por favor" }
            }),
            serde_json::json!({
                "type": "custom-title",
                "sessionId": "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee",
                "customTitle": "Auditoría de permisos OAuth"
            })
        );
        fs::write(&s2, s2_lines).unwrap();

        // Subagent sidecar `agent-*.jsonl` must be ignored
        fs::write(
            proj_dir.join("agent-9999.jsonl"),
            r#"{"type":"user","message":{"role":"user","content":"DEV-404"}}"#,
        )
        .unwrap();

        let runtime = ClaudeSessionsRuntime::default();
        let all = scan_claude_dir_sessions(&runtime, &tmp, None);
        assert_eq!(all.len(), 2);

        let matched = match_sessions_for_tasks(
            &all,
            &[
                TaskClaudeQueryItem {
                    id: "t1".into(),
                    code: Some("#DEV-404".into()),
                },
                TaskClaudeQueryItem {
                    id: "86e99abcd".into(),
                    code: Some("OTHER-1".into()),
                },
            ],
        );

        let m1 = matched.get("t1").expect("should match DEV-404");
        assert_eq!(m1.len(), 1);
        assert_eq!(m1[0].session_id, "11111111-2222-3333-4444-555555555555");
        assert_eq!(m1[0].title, "Corrige el cálculo de intereses en sietea");
        assert_eq!(m1[0].last_prompt.as_deref(), Some("Agrega tests unitarios"));
        assert_eq!(m1[0].message_count, 2);
        assert!(!m1[0].cwd.is_empty(), "existing cwd should be preserved");

        let m2 = matched.get("86e99abcd").expect("should match ClickUp ID");
        assert_eq!(m2.len(), 1);
        assert_eq!(m2[0].title, "Auditoría de permisos OAuth");
        assert!(
            m2[0].cwd.is_empty(),
            "deleted cwd should safely fall back to empty"
        );

        let _ = fs::remove_dir_all(&tmp);
    }
}
