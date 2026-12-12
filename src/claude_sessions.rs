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

#[derive(Deserialize, Default, Clone, Debug)]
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

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ResolveClaudeSessionRequest {
    pub session_query: Option<String>,
    #[serde(default)]
    pub is_continue: bool,
    pub cwd: Option<String>,
    pub wsl_distro: Option<String>,
    pub pty_session_id: Option<String>,
    pub active_since_ms: Option<u64>,
    pub osc_title: Option<String>,
    #[serde(default)]
    pub known_tasks: Vec<TaskClaudeQueryItem>,
    #[serde(default)]
    pub exclude_session_ids: Vec<String>,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ResolveClaudeSessionResponse {
    pub ok: bool,
    pub found_session: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub matched_task_ids: Vec<String>,
    pub candidate_tokens: Vec<String>,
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

#[derive(Clone, Debug, Default)]
struct SessionMatchSignals {
    /// Explicit ClickUp task URLs (`clickup.com/t/...`) or single-task ClickUp MCP tool inputs
    explicit_tokens: HashSet<String>,
    /// Explicit custom session titles (`custom-title` / `ai-title`)
    title_tokens: HashSet<String>,
    /// Task codes / IDs present in the session's dedicated working directory (`cwd`)
    cwd_tokens: HashSet<String>,
    /// Task codes / IDs present in the session's active/final non-generic git branch
    branch_tokens: HashSet<String>,
    /// Task codes (`PREFIX-DIGITS`) written directly by the human user (non-bulk prompts)
    user_code_tokens: HashSet<String>,
    /// Standalone ClickUp task IDs written directly by the human user (non-bulk prompts)
    user_id_tokens: HashSet<String>,
}

impl SessionMatchSignals {
    fn merge_from(&mut self, other: &SessionMatchSignals) {
        self.explicit_tokens
            .extend(other.explicit_tokens.iter().cloned());
        self.title_tokens.extend(other.title_tokens.iter().cloned());
        self.cwd_tokens.extend(other.cwd_tokens.iter().cloned());
        self.branch_tokens
            .extend(other.branch_tokens.iter().cloned());
        self.user_code_tokens
            .extend(other.user_code_tokens.iter().cloned());
        self.user_id_tokens
            .extend(other.user_id_tokens.iter().cloned());
    }

    fn matches_task(&self, id_up: &str, code_up: Option<&str>) -> bool {
        // 1. Explicit ClickUp task URL (`app.clickup.com/t/...`) or single-task ClickUp MCP call
        if let Some(c) = code_up {
            if self.explicit_tokens.contains(c)
                || self.title_tokens.contains(c)
                || self.cwd_tokens.contains(c)
                || self.user_code_tokens.contains(c)
            {
                return true;
            }
        }

        if id_up.len() >= 6
            && (self.explicit_tokens.contains(id_up)
                || self.title_tokens.contains(id_up)
                || self.cwd_tokens.contains(id_up))
        {
            return true;
        }

        if id_up.len() >= 7 && self.user_id_tokens.contains(id_up) {
            return true;
        }

        // 2. Active Git branch (`feat/DEV-404`), ONLY if the user didn't explicitly converse
        //    about a *different* task code while merely standing on an old branch in the repo!
        let branch_hit = code_up
            .map(|c| self.branch_tokens.contains(c))
            .unwrap_or(false)
            || (id_up.len() >= 7 && self.branch_tokens.contains(id_up));
        if branch_hit {
            let conflicting_user_code = !self.user_code_tokens.is_empty()
                && code_up
                    .map(|c| !self.user_code_tokens.contains(c))
                    .unwrap_or(true);
            if !conflicting_user_code {
                return true;
            }
        }

        false
    }

    fn match_tier(&self, id_up: &str, code_up: Option<&str>) -> Option<u8> {
        if let Some(c) = code_up {
            if self.explicit_tokens.contains(c)
                || self.title_tokens.contains(c)
                || self.cwd_tokens.contains(c)
            {
                return Some(1);
            }
            if self.user_code_tokens.contains(c) {
                return Some(2);
            }
        }
        if id_up.len() >= 6
            && (self.explicit_tokens.contains(id_up)
                || self.title_tokens.contains(id_up)
                || self.cwd_tokens.contains(id_up))
        {
            return Some(1);
        }
        if id_up.len() >= 7 && self.user_id_tokens.contains(id_up) {
            return Some(2);
        }
        if self.matches_task(id_up, code_up) {
            return Some(3);
        }
        None
    }

    fn ranked_candidate_tokens(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        let mut push_sorted = |set: &HashSet<String>| {
            let mut items: Vec<&String> = set.iter().collect();
            items.sort();
            for tok in items {
                if seen.insert(tok.clone()) {
                    out.push(tok.clone());
                }
            }
        };
        push_sorted(&self.explicit_tokens);
        push_sorted(&self.title_tokens);
        push_sorted(&self.cwd_tokens);
        push_sorted(&self.user_code_tokens);
        push_sorted(&self.user_id_tokens);
        if self.user_code_tokens.is_empty() {
            push_sorted(&self.branch_tokens);
        }
        out
    }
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
    signals: SessionMatchSignals,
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
    signals: SessionMatchSignals,
}

#[derive(Default)]
pub struct ClaudeSessionsRuntime {
    jsonl_cache: Mutex<HashMap<PathBuf, CachedJsonlEntry>>,
    history_cache: Mutex<HashMap<PathBuf, CachedHistoryEntry>>,
    /// `.jsonl` -> `cwd` (el cwd de una sesión no cambia; evita releer la cabecera en cada sondeo).
    md_cwd_cache: Mutex<HashMap<PathBuf, String>>,
}

fn system_time_to_ms(st: Option<SystemTime>) -> u64 {
    st.and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Returns true when `start..end` lies inside a hex+hyphen UUID (`8-4-4-4-12` such as
/// `af25739e-8572-472d-8423-a1bdff2b1130`) so UUID segments like `abcd-4721` never collide with task codes.
fn is_inside_uuid_span(bytes: &[u8], start: usize, end: usize) -> bool {
    let mut left = start;
    while left > 0 && (bytes[left - 1].is_ascii_hexdigit() || bytes[left - 1] == b'-') {
        left -= 1;
    }
    let mut right = end;
    while right < bytes.len() && (bytes[right].is_ascii_hexdigit() || bytes[right] == b'-') {
        right += 1;
    }
    let span = &bytes[left..right];
    if span.len() >= 32 {
        let hyphens = span.iter().filter(|&&b| b == b'-').count();
        if hyphens >= 3 && span.iter().all(|b| b.is_ascii_hexdigit() || *b == b'-') {
            return true;
        }
    }
    false
}

fn is_generic_git_branch(branch: &str) -> bool {
    matches!(
        branch.trim().to_ascii_lowercase().as_str(),
        "" | "head"
            | "main"
            | "master"
            | "develop"
            | "development"
            | "dev"
            | "staging"
            | "stage"
            | "prod"
            | "production"
            | "trunk"
            | "release"
    )
}

fn is_noise_code_prefix(prefix_upper: &str) -> bool {
    matches!(
        prefix_upper,
        "UTF"
            | "SHA"
            | "AES"
            | "RSA"
            | "ISO"
            | "RFC"
            | "HTTP"
            | "HTTPS"
            | "IPV"
            | "TLS"
            | "SSL"
            | "SSH"
            | "WSL"
            | "WIN"
            | "MACOS"
            | "UBUNTU"
            | "DEBIAN"
            | "LINUX"
            | "NODE"
            | "RUST"
            | "CARGO"
            | "GPT"
            | "CLAUDE"
            | "SONNET"
            | "OPUS"
            | "HAIKU"
            | "LLAMA"
            | "ARM"
            | "X86"
            | "AMD"
            | "BASE"
            | "CSS"
            | "HTML"
            | "JSON"
            | "YAML"
            | "TOML"
            | "PORT"
            | "LINE"
            | "STEP"
            | "FASE"
            | "PHASE"
    )
}

/// Extracts explicit ClickUp task identifiers from `clickup.com/t/...` URLs:
/// - `https://app.clickup.com/t/86e99abcd` -> `86E99ABCD`
/// - `https://app.clickup.com/t/9012345/DEV-404` -> `DEV-404` (skips numeric workspace `team_id`)
fn collect_clickup_url_tokens(text: &str, out: &mut HashSet<String>) {
    let low = text.to_ascii_lowercase();
    let needle = "clickup.com/t/";
    let mut search_from = 0;
    while let Some(rel_idx) = low[search_from..].find(needle) {
        let after_start = search_from + rel_idx + needle.len();
        search_from = after_start;
        let tail = &text[after_start..];
        let end_url = tail
            .find(|c: char| {
                c.is_whitespace()
                    || matches!(c, '"' | '\'' | ')' | ']' | '>' | '?' | '#' | ',' | ';')
            })
            .unwrap_or(tail.len());
        let path_part = tail[..end_url].trim_matches('/');
        if path_part.is_empty() {
            continue;
        }
        let segs: Vec<&str> = path_part.split('/').filter(|s| !s.is_empty()).collect();
        let target_seg = if segs.len() >= 2 && segs[0].bytes().all(|b| b.is_ascii_digit()) {
            segs[1]
        } else {
            segs[0]
        };
        let clean = target_seg.trim().trim_start_matches('#');
        if clean.len() >= 4
            && clean.len() <= 24
            && clean
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            out.insert(clean.to_ascii_uppercase());
        }
    }
}

/// Extracts uppercase task-code tokens (`DEV-4789`) and plausible ClickUp task IDs (`86E42FRJP`)
/// into separate sets, ignoring UUIDs, 40-char git SHAs, and pure-hex short hashes unless prefixed `86`.
fn collect_structured_tokens(
    text: &str,
    codes_out: &mut HashSet<String>,
    ids_out: &mut HashSet<String>,
) {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        if !bytes[i].is_ascii_alphanumeric() {
            i += 1;
            continue;
        }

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
                if (1..=10).contains(&dig_len) && after_ok && !is_inside_uuid_span(bytes, start, i)
                {
                    let prefix_up = text[start..dig_start - 1].to_ascii_uppercase();
                    if !is_noise_code_prefix(&prefix_up) {
                        codes_out.insert(format!("{}-{}", prefix_up, &text[dig_start..i]));
                    }
                }
                continue;
            }

            let mut has_digit = false;
            while i < len && bytes[i].is_ascii_alphanumeric() {
                if bytes[i].is_ascii_digit() {
                    has_digit = true;
                }
                i += 1;
            }
            let word_len = i - start;
            if has_digit && (7..=14).contains(&word_len) && !is_inside_uuid_span(bytes, start, i) {
                let candidate = text[start..i].to_ascii_uppercase();
                let is_pure_hex = candidate.bytes().all(|b| b.is_ascii_hexdigit());
                if !is_pure_hex {
                    ids_out.insert(candidate);
                }
            }
        } else {
            let start = i;
            let mut has_alpha = false;
            while i < len && bytes[i].is_ascii_alphanumeric() {
                if bytes[i].is_ascii_alphabetic() {
                    has_alpha = true;
                }
                i += 1;
            }
            let word_len = i - start;
            if has_alpha && (7..=14).contains(&word_len) && !is_inside_uuid_span(bytes, start, i) {
                let candidate = text[start..i].to_ascii_uppercase();
                let is_pure_hex = candidate.bytes().all(|b| b.is_ascii_hexdigit());
                // Allow ClickUp's standard `86...` base-36 IDs even when all chars happen to fall in 0-9A-F,
                // while rejecting arbitrary git commit short SHAs (`5109c3c4`, `a42baec1`).
                if !is_pure_hex || (candidate.starts_with("86") && (8..=11).contains(&word_len)) {
                    ids_out.insert(candidate);
                }
            }
        }
    }
}

fn strip_tagged_sections(input: &str, tag_name: &str) -> String {
    let open_pat = format!("<{}", tag_name);
    if !input.contains(&open_pat) {
        return input.to_string();
    }
    let close_pat = format!("</{}>", tag_name);
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find(&open_pat) {
        let after_open = &rest[start + open_pat.len()..];
        let is_boundary = after_open
            .as_bytes()
            .first()
            .map(|b| *b == b'>' || *b == b'/' || b.is_ascii_whitespace())
            .unwrap_or(false);
        if !is_boundary {
            out.push_str(&rest[..start + open_pat.len()]);
            rest = after_open;
            continue;
        }
        out.push_str(&rest[..start]);
        if let Some(end_rel) = after_open.find(&close_pat) {
            rest = &after_open[end_rel + close_pat.len()..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

/// Cleans a human user message for task-token indexing (without truncating to 96 chars),
/// stripping IDE / gitStatus `<system-reminder>` and `<local-command-*>` noise blocks.
fn sanitize_human_text_for_indexing(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("<local-command-")
        || trimmed.starts_with("[Request interrupted")
        || trimmed.starts_with("<task-notification>")
    {
        return None;
    }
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
        if matches!(
            cmd_name,
            "/clear" | "/exit" | "/quit" | "/compact" | "/login" | "/logout" | "/cost" | "/status"
        ) {
            return None;
        }
        let combined = if cmd_args.is_empty() {
            cmd_name.to_string()
        } else {
            format!("{} {}", cmd_name, cmd_args)
        };
        let cleaned = combined.trim();
        return (!cleaned.is_empty()).then(|| cleaned.to_string());
    }

    let mut cleaned = trimmed.to_string();
    for noisy_tag in [
        "system-reminder",
        "local-command-stdout",
        "local-command-stderr",
        "local-command-caveat",
        "ide_opened_file",
        "ide_selection",
        "ide_diagnostics",
        "user-prompt-submit-hook",
        "fast_mode_info",
    ] {
        cleaned = strip_tagged_sections(&cleaned, noisy_tag);
    }
    let final_trim = cleaned.trim();
    if final_trim.is_empty()
        || matches!(final_trim, "/quit" | "/exit" | "/clear" | "/compact")
    {
        None
    } else {
        Some(final_trim.to_string())
    }
}

fn ingest_human_prompt_signals(human_text: &str, signals: &mut SessionMatchSignals) {
    collect_clickup_url_tokens(human_text, &mut signals.explicit_tokens);
    let mut prompt_codes = HashSet::new();
    let mut prompt_ids = HashSet::new();
    collect_structured_tokens(human_text, &mut prompt_codes, &mut prompt_ids);
    // Ignore pasted sprint tables / changelogs containing > 5 distinct task codes in one message
    if prompt_codes.len() <= 5 {
        signals.user_code_tokens.extend(prompt_codes);
    }
    if prompt_ids.len() <= 5 {
        signals.user_id_tokens.extend(prompt_ids);
    }
}

fn ingest_path_or_branch_tokens(raw: &str, out: &mut HashSet<String>) {
    let mut codes = HashSet::new();
    let mut ids = HashSet::new();
    collect_structured_tokens(raw, &mut codes, &mut ids);
    out.extend(codes);
    out.extend(ids);
}

fn clean_prompt_snippet(raw: &str) -> Option<String> {
    let sanitized = sanitize_human_text_for_indexing(raw)?;
    let single_line: String = sanitized
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if single_line.is_empty() {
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

/// Extracts `(display_snippet, full_sanitized_human_text)` from a `type == "user"` JSONL entry,
/// strictly ignoring `tool_result` blocks so command/MCP outputs never pollute task matching!
fn extract_user_message_parts(val: &serde_json::Value) -> (Option<String>, Option<String>) {
    let Some(content) = val.get("message").and_then(|m| m.get("content")) else {
        return (None, None);
    };
    if let Some(s) = content.as_str() {
        let full = sanitize_human_text_for_indexing(s);
        let snippet = full.as_deref().and_then(clean_prompt_snippet);
        return (snippet, full);
    }
    if let Some(arr) = content.as_array() {
        let mut snippet_parts = Vec::new();
        let mut full_parts = Vec::new();
        for item in arr {
            if item.get("type").and_then(|t| t.as_str()) == Some("text") {
                if let Some(txt) = item.get("text").and_then(|t| t.as_str()) {
                    if let Some(full) = sanitize_human_text_for_indexing(txt) {
                        if let Some(sn) = clean_prompt_snippet(&full) {
                            snippet_parts.push(sn);
                        }
                        full_parts.push(full);
                    }
                }
            }
        }
        let snippet = (!snippet_parts.is_empty())
            .then(|| truncate_chars(&snippet_parts.join(" "), 96));
        let full = (!full_parts.is_empty()).then(|| full_parts.join("\n"));
        return (snippet, full);
    }
    (None, None)
}

/// Inspects ONLY targeted single-task tool invocations inside `assistant` messages:
/// 1) Single-task ClickUp MCP tools (`get_task`, `update_task`, etc. — NEVER `get_tasks`/`search`/`list`)
/// 2) Targeted branch/worktree/PR creation commands (`git checkout -b`, `git switch -c`, `git worktree add`, `gh pr create`)
fn ingest_assistant_targeted_tool_uses(val: &serde_json::Value, signals: &mut SessionMatchSignals) {
    let Some(arr) = val
        .get("message")
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_array())
    else {
        return;
    };

    for item in arr {
        if item.get("type").and_then(|t| t.as_str()) != Some("tool_use") {
            continue;
        }
        let Some(name) = item.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(input) = item.get("input") else {
            continue;
        };
        let name_low = name.to_ascii_lowercase();

        // Single-task ClickUp MCP tool (exclude list/search/workspace bulk endpoints!)
        if name_low.contains("clickup")
            && name_low.contains("task")
            && !name_low.contains("tasks")
            && !name_low.contains("list")
            && !name_low.contains("search")
        {
            for key in [
                "task_id",
                "taskId",
                "id",
                "custom_task_id",
                "customTaskId",
                "task_url",
                "url",
            ] {
                if let Some(s) = input.get(key).and_then(|v| v.as_str()).map(str::trim) {
                    if !s.is_empty() {
                        collect_clickup_url_tokens(s, &mut signals.explicit_tokens);
                        let clean = s.trim_start_matches('#');
                        if (4..=24).contains(&clean.len())
                            && clean
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                        {
                            signals.explicit_tokens.insert(clean.to_ascii_uppercase());
                        }
                    }
                }
            }
            continue;
        }

        // Targeted branch / worktree / PR creation command
        if name_low == "bash" {
            if let Some(cmd) = input.get("command").and_then(|v| v.as_str()) {
                if cmd.contains("git checkout -b ")
                    || cmd.contains("git switch -c ")
                    || cmd.contains("git worktree add ")
                    || cmd.contains("gh pr create")
                {
                    let mut codes = HashSet::new();
                    let mut _ids = HashSet::new();
                    collect_structured_tokens(cmd, &mut codes, &mut _ids);
                    if codes.len() <= 2 {
                        signals.branch_tokens.extend(codes);
                    }
                }
            }
        }
    }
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
    let mut first_cwd = String::new();
    let mut last_cwd = String::new();
    let mut git_branch: Option<String> = None;
    let mut custom_title: Option<String> = None;
    let mut summary_title: Option<String> = None;
    let mut first_prompt: Option<String> = None;
    let mut last_prompt: Option<String> = None;
    let mut message_count: u32 = 0;
    let mut saw_non_sidechain = false;
    let mut saw_any_sidechain = false;
    let mut signals = SessionMatchSignals::default();

    for line_res in reader.lines() {
        let Ok(line) = line_res else {
            continue;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        // Fast skip for non-message / snapshot / progress JSONL lines
        if !(trimmed.contains("\"type\"")
            || trimmed.contains("\"cwd\"")
            || trimmed.contains("\"customTitle\"")
            || trimmed.contains("\"aiTitle\"")
            || trimmed.contains("\"summary\""))
        {
            continue;
        }

        let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) else {
            continue;
        };

        let is_sidechain = val
            .get("isSidechain")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if is_sidechain {
            saw_any_sidechain = true;
            continue;
        }
        saw_non_sidechain = true;

        if let Some(sid) = val
            .get("sessionId")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            session_id = sid.to_string();
        }

        if let Some(c) = val
            .get("cwd")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if !is_ephemeral_claude_cwd(c) {
                if first_cwd.is_empty() {
                    first_cwd = c.to_string();
                }
                last_cwd = c.to_string();
            }
        }

        if let Some(br) = val
            .get("gitBranch")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "HEAD")
        {
            git_branch = Some(br.to_string());
        }

        // Ignore synthetic skill-template / local-command caveat expansions (`"isMeta": true`)
        let is_meta = val
            .get("isMeta")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        match val.get("type").and_then(|v| v.as_str()).unwrap_or("") {
            "custom-title" => {
                if let Some(ct) = val
                    .get("customTitle")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    collect_clickup_url_tokens(ct, &mut signals.explicit_tokens);
                    ingest_path_or_branch_tokens(ct, &mut signals.title_tokens);
                    custom_title = Some(truncate_chars(ct, 96));
                }
            }
            "ai-title" => {
                if let Some(at) = val
                    .get("aiTitle")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    let mut codes = HashSet::new();
                    let mut _ids = HashSet::new();
                    collect_structured_tokens(at, &mut codes, &mut _ids);
                    if codes.len() <= 2 {
                        signals.title_tokens.extend(codes);
                    }
                    if custom_title.is_none() {
                        custom_title = Some(truncate_chars(at, 96));
                    }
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
            "user" if !is_meta => {
                let (snippet_opt, full_human_opt) = extract_user_message_parts(&val);
                if let Some(ref full_txt) = full_human_opt {
                    ingest_human_prompt_signals(full_txt, &mut signals);
                }
                if let Some(prompt_txt) = snippet_opt {
                    message_count = message_count.saturating_add(1);
                    if first_prompt.is_none() {
                        first_prompt = Some(prompt_txt.clone());
                    }
                    last_prompt = Some(prompt_txt);
                }
            }
            "assistant" => {
                ingest_assistant_targeted_tool_uses(&val, &mut signals);
            }
            _ => {}
        }
    }

    if saw_any_sidechain && !saw_non_sidechain {
        return None;
    }

    // Require at least 1 real user message or an explicit custom title (skip empty aborted shells)
    if message_count == 0 && custom_title.is_none() {
        return None;
    }

    let raw_cwd = if !last_cwd.is_empty() {
        last_cwd
    } else {
        first_cwd
    };
    if !raw_cwd.is_empty() {
        ingest_path_or_branch_tokens(&raw_cwd, &mut signals.cwd_tokens);
    }

    // Only index the session's final/current non-generic branch so starting on an old branch
    // before switching to `main` or another task's branch never pollutes the old task!
    if let Some(ref final_br) = git_branch {
        if !is_generic_git_branch(final_br) {
            ingest_path_or_branch_tokens(final_br, &mut signals.branch_tokens);
        }
    }

    let title = custom_title
        .or(summary_title)
        .or_else(|| first_prompt.clone())
        .unwrap_or_default();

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
        signals,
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

            if let Some(proj) = val
                .get("project")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                entry.project = proj.to_string();
                ingest_path_or_branch_tokens(proj, &mut entry.signals.cwd_tokens);
            }
            if let Some(ts) = val.get("timestamp").and_then(|v| v.as_u64()) {
                if ts > entry.updated_at {
                    entry.updated_at = ts;
                }
            }
            if let Some(raw_disp) = val.get("display").and_then(|v| v.as_str()) {
                if let Some(full_human) = sanitize_human_text_for_indexing(raw_disp) {
                    ingest_human_prompt_signals(&full_human, &mut entry.signals);
                }
                if let Some(disp) = clean_prompt_snippet(raw_disp) {
                    entry.count = entry.count.saturating_add(1);
                    if entry.first_display.is_empty() {
                        entry.first_display = disp.clone();
                    }
                    entry.last_display = disp;
                }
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
                        sess.signals.merge_from(&hint.signals);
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
        if sessions_by_id.contains_key(&sid) || hint.first_display.is_empty() || hint.count == 0 {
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
                signals: hint.signals,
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

fn is_ephemeral_claude_cwd(raw_cwd: &str) -> bool {
    let norm = raw_cwd.trim().replace('\\', "/").to_ascii_lowercase();
    if norm.is_empty() {
        return false;
    }
    norm.contains("/.claude-empty-")
        || norm.starts_with(".claude-empty-")
        || norm.contains("/.claude/shell-snapshots")
        || norm.contains("/claude-empty-")
}

fn resolve_spawn_cwd_for_session(
    raw_cwd: &str,
    wsl_distro: Option<&str>,
    dir_exists_cache: &mut HashMap<String, bool>,
) -> String {
    if raw_cwd.is_empty() || is_ephemeral_claude_cwd(raw_cwd) {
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

type ClaudeRoots = Vec<(Option<String>, PathBuf)>;
const CLAUDE_ROOTS_TTL: std::time::Duration = std::time::Duration::from_secs(30);
static CLAUDE_ROOTS_CACHE: std::sync::OnceLock<
    Mutex<HashMap<String, (std::time::Instant, ClaudeRoots)>>,
> = std::sync::OnceLock::new();

/// Raíces `.claude` (host y distros WSL). Enumerarlas toca el sistema de archivos de WSL (lento en
/// Windows) y se llamaba en cada sondeo de actividad, así que se cachea 30 s por pista de distro.
pub(crate) fn discover_claude_roots(
    state: &AppState,
    hint_wsl_distro: Option<&str>,
) -> Vec<(Option<String>, PathBuf)> {
    let key = hint_wsl_distro.unwrap_or("").to_ascii_lowercase();
    let cache = CLAUDE_ROOTS_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(g) = cache.lock() {
        if let Some((at, roots)) = g.get(&key) {
            if at.elapsed() < CLAUDE_ROOTS_TTL {
                return roots.clone();
            }
        }
    }
    let roots = discover_claude_roots_uncached(state, hint_wsl_distro);
    if let Ok(mut g) = cache.lock() {
        g.insert(key, (std::time::Instant::now(), roots.clone()));
    }
    roots
}

fn discover_claude_roots_uncached(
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
            .filter(|c| c.len() >= 3 && c != &id_up);

        let mut matched: Vec<&IndexedClaudeSession> = all_sessions
            .iter()
            .filter(|sess| sess.signals.matches_task(&id_up, code_up.as_deref()))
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

fn canonical_session_cwd_keys(raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.to_ascii_lowercase().starts_with("instabox://") {
        return Vec::new();
    }
    let mut s = trimmed.replace('\\', "/");
    if let Some(rest) = s.strip_prefix("//?/") {
        if let Some(unc) = rest.strip_prefix("UNC/").or_else(|| rest.strip_prefix("unc/")) {
            s = format!("//{}", unc);
        } else {
            s = rest.to_string();
        }
    }
    while s.len() > 1 && s.ends_with('/') {
        if s.len() == 3 && s.as_bytes()[1] == b':' {
            break;
        }
        s.pop();
    }

    let mut keys = Vec::with_capacity(2);
    let low = s.to_ascii_lowercase();
    if let Some(after_wsl) = low
        .strip_prefix("//wsl.localhost/")
        .or_else(|| low.strip_prefix("//wsl$/"))
    {
        if let Some((_, sub)) = after_wsl.split_once('/') {
            let linux_p = format!("/{}", sub.trim_start_matches('/'));
            keys.push(linux_p.clone());
            if let Some(mnt_rest) = linux_p.strip_prefix("/mnt/") {
                let mb = mnt_rest.as_bytes();
                if !mb.is_empty() && mb[0].is_ascii_alphabetic() && (mb.len() == 1 || mb[1] == b'/')
                {
                    keys.push(format!("mnt:{}", mnt_rest.trim_end_matches('/')));
                }
            }
            return keys;
        }
    }

    let bytes = low.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        let drive = bytes[0] as char;
        let tail = low[2..].trim_matches('/');
        keys.push(low.clone());
        if tail.is_empty() {
            keys.push(format!("mnt:{}", drive));
            keys.push(format!("/mnt/{}", drive));
        } else {
            keys.push(format!("mnt:{}/{}", drive, tail));
            keys.push(format!("/mnt/{}/{}", drive, tail));
        }
        return keys;
    }

    if let Some(after_mnt) = low.strip_prefix("/mnt/") {
        let mb = after_mnt.as_bytes();
        if !mb.is_empty() && mb[0].is_ascii_alphabetic() && (mb.len() == 1 || mb[1] == b'/') {
            keys.push(low.clone());
            keys.push(format!("mnt:{}", after_mnt.trim_end_matches('/')));
            return keys;
        }
    }

    keys.push(s);
    if keys[0] != low {
        keys.push(low);
    }
    keys
}

fn session_cwd_matches_request(sess_raw_cwd: &str, req_cwd: &str) -> bool {
    let a = canonical_session_cwd_keys(sess_raw_cwd);
    let b = canonical_session_cwd_keys(req_cwd);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    a.iter().any(|ka| b.iter().any(|kb| ka == kb))
}

fn clean_claude_osc_title(raw: &str) -> Option<String> {
    let mut s = raw.trim();
    if s.is_empty() {
        return None;
    }
    s = s.trim_start_matches(|c: char| {
        c.is_whitespace()
            || ('\u{2800}'..='\u{28ff}').contains(&c)
            || matches!(c, '✳' | '✦' | '●' | '•' | '·' | '⚡' | '⏳' | '🔄')
    });
    for suffix in [" - Claude Code", " — Claude Code", " · Claude Code", " - Claude"] {
        if let Some(stripped) = s.strip_suffix(suffix) {
            s = stripped.trim();
        }
    }
    for prefix in ["Claude Code - ", "Claude Code — ", "Claude Code: ", "Claude: "] {
        if let Some(stripped) = s.strip_prefix(prefix) {
            s = stripped.trim();
        }
    }
    s = s.trim_end_matches('…').trim_end_matches("...").trim();
    let low = s.to_ascii_lowercase();
    if s.len() < 5
        || matches!(
            low.as_str(),
            "claude"
                | "claude code"
                | "bash"
                | "zsh"
                | "fish"
                | "sh"
                | "wsl"
                | "powershell"
                | "pwsh"
                | "cmd"
                | "cmd.exe"
        )
        || s.starts_with('/')
        || s.starts_with("~/")
        || s.starts_with('\\')
        || (s.len() >= 3 && s.as_bytes()[1] == b':')
    {
        return None;
    }
    // Reject classic shell user@host:dir prompt titles
    if let Some((before_colon, _)) = s.split_once(':') {
        if before_colon.contains('@') && !before_colon.contains(' ') {
            return None;
        }
    }
    Some(s.to_string())
}

fn rank_known_tasks_for_signals(
    signals: &SessionMatchSignals,
    known_tasks: &[TaskClaudeQueryItem],
) -> Vec<String> {
    let mut hits: Vec<(u8, usize, String)> = Vec::new();
    let mut seen = HashSet::new();
    for (idx, task) in known_tasks.iter().take(200).enumerate() {
        let tid = task.id.trim();
        if tid.is_empty() || !seen.insert(tid.to_string()) {
            continue;
        }
        let id_up = tid.to_ascii_uppercase();
        let code_up = task
            .code
            .as_deref()
            .map(|c| c.trim().trim_start_matches('#').to_ascii_uppercase())
            .filter(|c| c.len() >= 3 && c != &id_up);
        if let Some(tier) = signals.match_tier(&id_up, code_up.as_deref()) {
            hits.push((tier, idx, tid.to_string()));
        }
    }
    hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    hits.into_iter().map(|(_, _, id)| id).collect()
}

fn best_task_tier_for_session(
    signals: &SessionMatchSignals,
    known_tasks: &[TaskClaudeQueryItem],
) -> Option<u8> {
    let mut best: Option<u8> = None;
    for task in known_tasks.iter().take(200) {
        let tid = task.id.trim();
        if tid.is_empty() {
            continue;
        }
        let id_up = tid.to_ascii_uppercase();
        let code_up = task
            .code
            .as_deref()
            .map(|c| c.trim().trim_start_matches('#').to_ascii_uppercase())
            .filter(|c| c.len() >= 3 && c != &id_up);
        if let Some(tier) = signals.match_tier(&id_up, code_up.as_deref()) {
            best = Some(best.map(|b| b.min(tier)).unwrap_or(tier));
        }
    }
    best
}

fn osc_title_matches_session(sess: &IndexedClaudeSession, clean_osc: &str) -> bool {
    let trunc_osc = truncate_chars(clean_osc, 96);
    if sess.title.eq_ignore_ascii_case(clean_osc) || sess.title.eq_ignore_ascii_case(&trunc_osc) {
        return true;
    }
    if let Some(ref lp) = sess.last_prompt {
        if lp.eq_ignore_ascii_case(clean_osc) || lp.eq_ignore_ascii_case(&trunc_osc) {
            return true;
        }
    }
    // Claude TUI truncates OSC 0 titles to terminal column width (~40-65 cols), whereas
    // JSONL `sess.title` is stored up to 96 chars: allow prefix match when >= 10 chars!
    if clean_osc.chars().count() >= 10 {
        let osc_low = clean_osc.to_ascii_lowercase();
        let title_low = sess.title.to_ascii_lowercase();
        if title_low.starts_with(&osc_low) || osc_low.starts_with(title_low.trim_end_matches('…')) {
            return true;
        }
        if let Some(ref lp) = sess.last_prompt {
            let lp_low = lp.to_ascii_lowercase();
            if lp_low.starts_with(&osc_low) {
                return true;
            }
        }
    }
    false
}

fn resolve_claude_session_against_index(
    all_sessions: &[IndexedClaudeSession],
    req: &ResolveClaudeSessionRequest,
) -> ResolveClaudeSessionResponse {
    let req_cwd = req.cwd.as_deref().map(str::trim).unwrap_or("");
    let has_req_cwd = !req_cwd.is_empty() && !req_cwd.to_ascii_lowercase().starts_with("instabox://");
    let raw_query = req
        .session_query
        .as_deref()
        .map(|s| s.trim().trim_matches('"').trim_matches('\'').trim())
        .filter(|s| !s.is_empty());
    let excluded: HashSet<String> = req
        .exclude_session_ids
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    let is_excluded = |sid: &str| excluded.contains(&sid.to_ascii_lowercase());
    let clean_osc_opt = req.osc_title.as_deref().and_then(clean_claude_osc_title);

    let mut chosen: Option<(&IndexedClaudeSession, &'static str)> = None;

    if let Some(q) = raw_query {
        let q_low = q.to_ascii_lowercase();
        // 1. Exact session_id match
        if let Some(exact) = all_sessions
            .iter()
            .filter(|s| s.session_id.eq_ignore_ascii_case(q))
            .max_by_key(|s| {
                (
                    has_req_cwd && session_cwd_matches_request(&s.raw_cwd, req_cwd),
                    s.updated_at,
                )
            })
        {
            chosen = Some((exact, "session_id"));
        }

        // 2. Prefix session_id match (e.g. short UUID prefix >= 6 chars)
        if chosen.is_none() && q_low.len() >= 6 {
            let prefix_hits: Vec<&IndexedClaudeSession> = all_sessions
                .iter()
                .filter(|s| s.session_id.to_ascii_lowercase().starts_with(&q_low))
                .collect();
            if prefix_hits.len() == 1 {
                chosen = Some((prefix_hits[0], "session_prefix"));
            } else if prefix_hits.len() > 1 && has_req_cwd {
                let cwd_hits: Vec<&IndexedClaudeSession> = prefix_hits
                    .into_iter()
                    .filter(|s| session_cwd_matches_request(&s.raw_cwd, req_cwd))
                    .collect();
                if cwd_hits.len() == 1 {
                    chosen = Some((cwd_hits[0], "session_prefix"));
                }
            }
        }

        // 3. Exact or substring custom/session title match (`claude --resume "mi titulo"`)
        if chosen.is_none() && q_low.len() >= 4 {
            if let Some(title_exact) = all_sessions
                .iter()
                .filter(|s| s.title.eq_ignore_ascii_case(q))
                .max_by_key(|s| {
                    (
                        has_req_cwd && session_cwd_matches_request(&s.raw_cwd, req_cwd),
                        s.updated_at,
                    )
                })
            {
                chosen = Some((title_exact, "session_title"));
            } else if let Some(title_sub) = all_sessions
                .iter()
                .filter(|s| {
                    (!has_req_cwd || session_cwd_matches_request(&s.raw_cwd, req_cwd))
                        && s.title.to_ascii_lowercase().contains(&q_low)
                })
                .max_by_key(|s| s.updated_at)
            {
                chosen = Some((title_sub, "session_title"));
            }
        }
    } else if req.is_continue {
        // 1. If the pane belongs to a known ClickUp task, prefer the task's own unclaimed session
        //    (preventing two task terminals in the same Home repo from colliding on generic CWD recency!).
        if !req.known_tasks.is_empty() {
            if let Some(task_hit) = all_sessions
                .iter()
                .filter(|s| !is_excluded(&s.session_id))
                .filter_map(|s| {
                    let tier = best_task_tier_for_session(&s.signals, &req.known_tasks)?;
                    let cwd_ok = !has_req_cwd || session_cwd_matches_request(&s.raw_cwd, req_cwd);
                    if !cwd_ok && tier > 2 {
                        return None;
                    }
                    Some((s, cwd_ok, std::cmp::Reverse(tier), s.updated_at))
                })
                .max_by_key(|&(_, cwd_ok, rev_tier, updated)| (cwd_ok, rev_tier, updated))
                .map(|(s, _, _, _)| s)
            {
                chosen = Some((task_hit, "continue_task"));
            }
        }

        // 2. Otherwise pick the most recent unclaimed session in `req_cwd`
        if chosen.is_none() && has_req_cwd {
            if let Some(latest_in_cwd) = all_sessions
                .iter()
                .filter(|s| {
                    !is_excluded(&s.session_id)
                        && session_cwd_matches_request(&s.raw_cwd, req_cwd)
                })
                .max_by_key(|s| s.updated_at)
            {
                chosen = Some((latest_in_cwd, "continue_cwd"));
            }
        }
    } else {
        // Interactive `claude --resume` picker / `/resume` / active Claude process:
        // A) Newly touched `.jsonl` / `history.jsonl` entry since Claude launched in this pane,
        //    excluding sessions already claimed by sibling open panes in the same directory!
        if let Some(since_ms) = req.active_since_ms.filter(|&ms| ms > 0) {
            let threshold = since_ms.saturating_sub(4000);
            if let Some(recent_in_cwd) = all_sessions
                .iter()
                .filter(|s| {
                    !is_excluded(&s.session_id)
                        && s.updated_at >= threshold
                        && (!has_req_cwd || session_cwd_matches_request(&s.raw_cwd, req_cwd))
                })
                .max_by_key(|s| {
                    let task_rank = if !req.known_tasks.is_empty() {
                        best_task_tier_for_session(&s.signals, &req.known_tasks)
                            .map(|tier| 10u8.saturating_sub(tier))
                            .unwrap_or(0)
                    } else {
                        0
                    };
                    let osc_match = clean_osc_opt
                        .as_deref()
                        .map(|osc| osc_title_matches_session(s, osc))
                        .unwrap_or(false);
                    (task_rank, osc_match, s.updated_at)
                })
            {
                chosen = Some((recent_in_cwd, "active_recent"));
            }
        }

        // B) OSC terminal title emitted by Claude TUI matching an unclaimed session title in this CWD
        if chosen.is_none() {
            if let Some(ref clean_osc) = clean_osc_opt {
                if let Some(osc_hit) = all_sessions
                    .iter()
                    .filter(|s| {
                        !is_excluded(&s.session_id)
                            && (!has_req_cwd || session_cwd_matches_request(&s.raw_cwd, req_cwd))
                            && osc_title_matches_session(s, clean_osc)
                    })
                    .max_by_key(|s| s.updated_at)
                {
                    chosen = Some((osc_hit, "osc_title"));
                }
            }
        }

        // C) Task-associated pane fallback when `active_since_ms` was not set or predated a quiet resume
        if chosen.is_none() && !req.known_tasks.is_empty() {
            let min_ts = req
                .active_since_ms
                .filter(|&ms| ms > 0)
                .map(|ms| ms.saturating_sub(60_000))
                .unwrap_or(0);
            if let Some(task_hit) = all_sessions
                .iter()
                .filter(|s| {
                    !is_excluded(&s.session_id)
                        && s.updated_at >= min_ts
                        && (!has_req_cwd || session_cwd_matches_request(&s.raw_cwd, req_cwd))
                })
                .filter_map(|s| {
                    let tier = best_task_tier_for_session(&s.signals, &req.known_tasks)?;
                    Some((s, std::cmp::Reverse(tier), s.updated_at))
                })
                .max_by_key(|&(_, rev_tier, updated)| (rev_tier, updated))
                .map(|(s, _, _)| s)
            {
                chosen = Some((task_hit, "active_task"));
            }
        }
    }

    if let Some((sess, source)) = chosen {
        let matched_task_ids = rank_known_tasks_for_signals(&sess.signals, &req.known_tasks);
        let candidate_tokens = sess.signals.ranked_candidate_tokens();
        return ResolveClaudeSessionResponse {
            ok: true,
            found_session: true,
            session_id: Some(sess.session_id.clone()),
            session_title: Some(sess.title.clone()),
            source: Some(source.to_string()),
            matched_task_ids,
            candidate_tokens,
        };
    }

    // Fallback when Claude is launched/resumed inside a dedicated task worktree directory (`worktrees/DEV-404`)
    // or OSC title explicitly contains a task code (`✳ Fix DEV-404`), even before `.jsonl` flushes!
    let mut fallback_signals = SessionMatchSignals::default();
    if has_req_cwd {
        ingest_path_or_branch_tokens(req_cwd, &mut fallback_signals.cwd_tokens);
    }
    if let Some(clean_osc) = req.osc_title.as_deref().and_then(clean_claude_osc_title) {
        collect_clickup_url_tokens(&clean_osc, &mut fallback_signals.explicit_tokens);
        ingest_path_or_branch_tokens(&clean_osc, &mut fallback_signals.title_tokens);
    }
    let matched_task_ids = rank_known_tasks_for_signals(&fallback_signals, &req.known_tasks);
    let candidate_tokens = fallback_signals.ranked_candidate_tokens();
    if !matched_task_ids.is_empty() || !candidate_tokens.is_empty() {
        return ResolveClaudeSessionResponse {
            ok: true,
            found_session: false,
            session_id: None,
            session_title: None,
            source: Some("cwd_or_title".to_string()),
            matched_task_ids,
            candidate_tokens,
        };
    }

    ResolveClaudeSessionResponse {
        ok: true,
        found_session: false,
        ..Default::default()
    }
}

pub async fn api_resolve_claude_session_handler(
    State(state): State<Arc<AppState>>,
    Json(mut req): Json<ResolveClaudeSessionRequest>,
) -> impl IntoResponse {
    let resp = tokio::task::spawn_blocking(move || {
        if req
            .session_query
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .is_empty()
            && !req.is_continue
        {
            if let Some(ref pid) = req.pty_session_id {
                if let Some((cli_query, cli_continue)) = state.pty_mgr.detect_claude_cli_hint(pid) {
                    if cli_query.is_some() {
                        req.session_query = cli_query;
                    } else if cli_continue {
                        req.is_continue = true;
                    }
                }
            }
        }

        let roots = discover_claude_roots(&state, req.wsl_distro.as_deref());
        let mut all_sessions = Vec::new();
        for (distro, root) in roots {
            let mut batch =
                scan_claude_dir_sessions(&state.claude_sessions, &root, distro.as_deref());
            all_sessions.append(&mut batch);
        }
        resolve_claude_session_against_index(&all_sessions, &req)
    })
    .await
    .unwrap_or_else(|_| ResolveClaudeSessionResponse {
        ok: false,
        ..Default::default()
    });

    Json(resp)
}


// ============================================================================
// MD ACTIVITY: detecta qué archivos .md toca Claude Code en una carpeta (chip en el pane)
// ============================================================================

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MdActivityRequest {
    pub cwd: Option<String>,
    pub wsl_distro: Option<String>,
    /// ID exacto de la sesión de Claude asociada a este pane (evita mezclar 2 panes en el mismo CWD).
    pub session_id: Option<String>,
    /// IDs de sesiones ya reclamadas por otros panes abiertos.
    #[serde(default)]
    pub exclude_session_ids: Vec<String>,
    /// Solo eventos con timestamp >= este valor (inicio de Claude en ese pane).
    #[serde(default)]
    pub since_ms: u64,
    /// `.jsonl` leído en la respuesta anterior (si cambia de sesión se ignora `cursor`).
    pub file: Option<String>,
    /// Offset de bytes ya consumido en `file`.
    pub cursor: Option<u64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MdActivityEvent {
    pub path: String,
    /// `read` | `edit` | `write`
    pub action: String,
    pub ts_ms: u64,
}

#[derive(Serialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct MdActivityResponse {
    pub ok: bool,
    pub found: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    pub cursor: u64,
    pub events: Vec<MdActivityEvent>,
}

const MD_ACTIVITY_FIRST_READ_BYTES: u64 = 256 * 1024;
const MD_ACTIVITY_MAX_CHUNK_BYTES: u64 = 1024 * 1024;

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// `2026-12-05T17:10:29.123Z` -> ms desde epoch (UTC). Ignora offsets distintos de `Z`.
fn parse_iso8601_ms(ts: &str) -> Option<u64> {
    let t = ts.trim();
    let (date, time) = t.split_once('T')?;
    let mut dp = date.split('-');
    let y: i64 = dp.next()?.parse().ok()?;
    let mo: i64 = dp.next()?.parse().ok()?;
    let d: i64 = dp.next()?.parse().ok()?;
    let time = time.trim_end_matches('Z');
    let (hms, frac) = match time.split_once('.') {
        Some((a, b)) => (a, b),
        None => (time, ""),
    };
    let mut tp = hms.split(':');
    let h: i64 = tp.next()?.parse().ok()?;
    let mi: i64 = tp.next()?.parse().ok()?;
    let sec: i64 = tp.next()?.parse().ok()?;
    let mut ms: i64 = 0;
    if !frac.is_empty() {
        let digits: String = frac.chars().filter(|c| c.is_ascii_digit()).take(3).collect();
        if !digits.is_empty() {
            ms = format!("{:0<3}", digits).parse().ok()?;
        }
    }
    let days = days_from_civil(y, mo, d);
    let total = ((days * 24 + h) * 60 + mi) * 60 + sec;
    if total < 0 {
        return None;
    }
    Some(total as u64 * 1000 + ms as u64)
}

fn is_markdown_like_path(p: &str) -> bool {
    let low = p.trim().to_ascii_lowercase();
    low.ends_with(".md") || low.ends_with(".markdown") || low.ends_with(".mdx")
}

/// Ruta absoluta de Linux (dentro de WSL) -> ruta que mdv puede abrir en este host
/// (UNC `\\wsl.localhost\<distro>\...` en Windows; sin cambios en el resto).
pub(crate) fn linux_path_to_host(abs: &str, wsl_distro: Option<&str>) -> String {
    if cfg!(windows) {
        if let Some(distro) = wsl_distro.filter(|d| !d.is_empty()) {
            if abs.starts_with('/') {
                let rel = abs.trim_start_matches('/').replace('/', "\\");
                return format!(r"\\wsl.localhost\{}\{}", distro, rel);
            }
        }
    }
    abs.to_string()
}

/// Ruta tal como la reporta Claude -> ruta que mdv puede abrir en este host.
fn md_activity_host_path(raw: &str, session_cwd: &str, wsl_distro: Option<&str>) -> String {
    let raw = raw.trim();
    let is_abs = raw.starts_with('/') || raw.starts_with('\\') || raw.as_bytes().get(1) == Some(&b':');
    let abs = if is_abs || session_cwd.is_empty() {
        raw.to_string()
    } else {
        format!("{}/{}", session_cwd.trim_end_matches('/'), raw.trim_start_matches("./"))
    };
    linux_path_to_host(&abs, wsl_distro)
}

// ----------------------------------------------------------------------------
// RESOLVE MD: ruta impresa en la terminal (`~/x.md`, `docs/A.md`, `/abs/y.md`) -> ruta abrible
// ----------------------------------------------------------------------------

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ResolveMdRequest {
    pub path: Option<String>,
    pub cwd: Option<String>,
    pub wsl_distro: Option<String>,
}

#[derive(Serialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ResolveMdResponse {
    pub ok: bool,
    pub exists: bool,
    pub path: String,
}

/// cwd del pane (UNC WSL o ruta Linux) -> ruta Linux normalizada con `/`.
#[cfg_attr(not(windows), allow(dead_code))]
fn cwd_as_linux_path(cwd: &str) -> String {
    let s = cwd.trim().replace('\\', "/");
    let low = s.to_ascii_lowercase();
    for pref in ["//wsl.localhost/", "//wsl$/"] {
        if let Some(rest) = low.strip_prefix(pref) {
            let skip = pref.len() + rest.split('/').next().map(str::len).unwrap_or(0);
            let tail = s[skip.min(s.len())..].trim_end_matches('/');
            return if tail.is_empty() { "/".to_string() } else { tail.to_string() };
        }
    }
    s
}

/// `/home/<user>[/...]` o `/root[/...]` -> home de ese usuario.
#[cfg_attr(not(windows), allow(dead_code))]
fn wsl_home_from_linux_cwd(linux_cwd: &str) -> Option<String> {
    if linux_cwd == "/root" || linux_cwd.starts_with("/root/") {
        return Some("/root".to_string());
    }
    let rest = linux_cwd.strip_prefix("/home/")?;
    let user = rest.split('/').next().filter(|u| !u.is_empty())?;
    Some(format!("/home/{}", user))
}

/// Home Linux dentro de la distro: primero el del cwd del pane; si no, el único usuario de `/home`.
#[cfg(windows)]
fn wsl_home_for_distro(distro: &str, cwd: &str) -> Option<String> {
    if let Some(h) = wsl_home_from_linux_cwd(&cwd_as_linux_path(cwd)) {
        return Some(h);
    }
    let base = PathBuf::from(format!(r"\\wsl.localhost\{}\home", distro));
    let users: Vec<String> = fs::read_dir(base)
        .ok()?
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    if users.len() == 1 {
        Some(format!("/home/{}", users[0]))
    } else {
        None
    }
}

#[cfg(not(windows))]
fn wsl_home_for_distro(_distro: &str, _cwd: &str) -> Option<String> {
    None
}

/// `home_override`: solo para tests; en producción se usa el home del host o el de la distro WSL.
fn resolve_md_path(
    raw: &str,
    cwd: &str,
    wsl_distro: Option<&str>,
    home_override: Option<&str>,
) -> ResolveMdResponse {
    let raw = raw.trim();
    let distro = wsl_distro.filter(|d| !d.is_empty() && cfg!(windows));
    let mut resp = ResolveMdResponse {
        ok: true,
        ..Default::default()
    };
    if raw.is_empty() || !is_markdown_like_path(raw) {
        return resp;
    }

    // 1) `~` / `~/x`
    let expanded: String = if raw == "~" || raw.starts_with("~/") || raw.starts_with("~\\") {
        let home = match (home_override, distro) {
            (Some(h), _) => Some(h.to_string()),
            (None, Some(d)) => wsl_home_for_distro(d, cwd),
            (None, None) => dirs::home_dir().map(|h| h.to_string_lossy().to_string()),
        };
        let Some(home) = home else {
            return resp;
        };
        let rest = raw[1..].trim_start_matches(['/', '\\']);
        let sep = if home.contains('\\') && !home.contains('/') { '\\' } else { '/' };
        format!("{}{}{}", home.trim_end_matches(['/', '\\']), sep, rest)
    } else if raw.starts_with('~') {
        return resp; // `~otro/…` no se soporta
    } else {
        raw.to_string()
    };

    // 2) relativa -> cwd del pane
    let is_abs =
        expanded.starts_with('/') || expanded.starts_with('\\') || expanded.as_bytes().get(1) == Some(&b':');
    let abs = if is_abs {
        expanded
    } else {
        let base = cwd.trim().trim_end_matches(['/', '\\']);
        if base.is_empty() {
            return resp;
        }
        let sep = if base.contains('\\') && !base.contains('/') { '\\' } else { '/' };
        format!("{}{}{}", base, sep, expanded.trim_start_matches("./"))
    };

    // 3) Linux de WSL -> UNC en Windows
    let host = linux_path_to_host(&abs, distro);
    resp.exists = Path::new(&host).is_file();
    resp.path = host;
    resp
}

pub async fn api_resolve_md_handler(Json(req): Json<ResolveMdRequest>) -> impl IntoResponse {
    let resp = tokio::task::spawn_blocking(move || {
        resolve_md_path(
            req.path.as_deref().unwrap_or(""),
            req.cwd.as_deref().unwrap_or(""),
            req.wsl_distro.as_deref(),
            None,
        )
    })
    .await
    .unwrap_or_default();
    Json(resp)
}

/// Extrae los `tool_use` sobre archivos .md de un trozo de `.jsonl` (líneas completas).
fn md_activity_from_jsonl_chunk(
    chunk: &str,
    since_ms: u64,
    session_cwd: &str,
    wsl_distro: Option<&str>,
) -> Vec<MdActivityEvent> {
    let mut best: HashMap<(String, String), MdActivityEvent> = HashMap::new();
    for line in chunk.lines() {
        let line = line.trim();
        if line.is_empty() || !line.contains("tool_use") {
            continue;
        }
        let Ok(val) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if val.get("type").and_then(|v| v.as_str()) != Some("assistant") {
            continue;
        }
        let ts_ms = val
            .get("timestamp")
            .and_then(|v| v.as_str())
            .and_then(parse_iso8601_ms)
            .unwrap_or(0);
        if ts_ms < since_ms {
            continue;
        }
        let Some(blocks) = val
            .get("message")
            .and_then(|m| m.get("content"))
            .and_then(|c| c.as_array())
        else {
            continue;
        };
        for block in blocks {
            if block.get("type").and_then(|v| v.as_str()) != Some("tool_use") {
                continue;
            }
            let action = match block.get("name").and_then(|v| v.as_str()) {
                Some("Read") => "read",
                Some("Edit") | Some("MultiEdit") | Some("NotebookEdit") => "edit",
                Some("Write") => "write",
                _ => continue,
            };
            let input = block.get("input");
            let Some(raw_path) = input
                .and_then(|i| i.get("file_path").or_else(|| i.get("notebook_path")))
                .and_then(|v| v.as_str())
            else {
                continue;
            };
            if !is_markdown_like_path(raw_path) {
                continue;
            }
            let path = md_activity_host_path(raw_path, session_cwd, wsl_distro);
            let key = (path.clone(), action.to_string());
            let ev = MdActivityEvent {
                path,
                action: action.to_string(),
                ts_ms,
            };
            match best.get(&key) {
                Some(prev) if prev.ts_ms >= ts_ms => {}
                _ => {
                    best.insert(key, ev);
                }
            }
        }
    }
    let mut out: Vec<MdActivityEvent> = best.into_values().collect();
    out.sort_by(|a, b| a.ts_ms.cmp(&b.ts_ms).then_with(|| a.path.cmp(&b.path)));
    out
}

/// Lee solo la cola del archivo: desde `cursor` (si es válido) o los últimos 256 KB.
/// Devuelve el texto de las líneas completas y el nuevo offset.
fn read_jsonl_new_lines(path: &Path, cursor: Option<u64>) -> Option<(String, u64)> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    let mut start = match cursor {
        Some(c) if c <= len => c,
        _ => len.saturating_sub(MD_ACTIVITY_FIRST_READ_BYTES),
    };
    if len.saturating_sub(start) > MD_ACTIVITY_MAX_CHUNK_BYTES {
        start = len - MD_ACTIVITY_MAX_CHUNK_BYTES;
    }
    // Si empezamos a mitad de archivo hay que descartar la línea parcial inicial.
    let drop_first_partial = start > 0 && cursor.map(|c| c != start).unwrap_or(true);
    f.seek(SeekFrom::Start(start)).ok()?;
    let mut buf = Vec::with_capacity((len - start) as usize);
    f.take(len - start).read_to_end(&mut buf).ok()?;

    let mut begin = 0usize;
    if drop_first_partial {
        match buf.iter().position(|b| *b == b'\n') {
            Some(i) => begin = i + 1,
            None => return Some((String::new(), start + buf.len() as u64)),
        }
    }
    let last_nl = buf.iter().rposition(|b| *b == b'\n');
    let Some(last_nl) = last_nl else {
        // Sin línea completa nueva: mantener el cursor donde estaba.
        return Some((String::new(), start + begin as u64));
    };
    if last_nl < begin {
        return Some((String::new(), start + begin as u64));
    }
    let text = String::from_utf8_lossy(&buf[begin..=last_nl]).to_string();
    Some((text, start + last_nl as u64 + 1))
}

fn jsonl_file_cwd(runtime: &ClaudeSessionsRuntime, path: &Path) -> Option<String> {
    if let Ok(g) = runtime.md_cwd_cache.lock() {
        if let Some(c) = g.get(path) {
            return Some(c.clone());
        }
    }
    let f = File::open(path).ok()?;
    for line in BufReader::new(f).lines().take(60).flatten() {
        if !line.contains("\"cwd\"") {
            continue;
        }
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) {
            if let Some(cwd) = val.get("cwd").and_then(|v| v.as_str()).filter(|c| !c.is_empty()) {
                if let Ok(mut g) = runtime.md_cwd_cache.lock() {
                    g.insert(path.to_path_buf(), cwd.to_string());
                }
                return Some(cwd.to_string());
            }
        }
    }
    None
}

struct ActiveSessionFile {
    path: PathBuf,
    wsl_distro: Option<String>,
    raw_cwd: String,
}

/// `.jsonl` de la sesión exacta del pane (`session_id`) o el más reciente no reclamado cuyo cwd coincide.
fn find_active_session_file(
    runtime: &ClaudeSessionsRuntime,
    roots: &[(Option<String>, PathBuf)],
    req_cwd: &str,
    since_ms: u64,
    explicit_session_id: Option<&str>,
    exclude_session_ids: &[String],
) -> Option<ActiveSessionFile> {
    let want_sid = explicit_session_id
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(sid) = want_sid {
        let target_fname = format!("{}.jsonl", sid);
        for (distro, claude_dir) in roots {
            let Ok(proj_entries) = fs::read_dir(claude_dir.join("projects")) else {
                continue;
            };
            for proj in proj_entries.flatten() {
                if !proj.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    continue;
                }
                let cand = proj.path().join(&target_fname);
                if cand.is_file() {
                    let raw_cwd =
                        jsonl_file_cwd(runtime, &cand).unwrap_or_else(|| req_cwd.to_string());
                    return Some(ActiveSessionFile {
                        path: cand,
                        wsl_distro: distro.clone(),
                        raw_cwd,
                    });
                }
            }
        }
        return None;
    }

    let excluded: HashSet<String> = exclude_session_ids
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    let mut candidates: Vec<(u64, PathBuf, Option<String>)> = Vec::new();
    for (distro, claude_dir) in roots {
        let Ok(proj_entries) = fs::read_dir(claude_dir.join("projects")) else {
            continue;
        };
        for proj in proj_entries.flatten() {
            if !proj.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let Ok(files) = fs::read_dir(proj.path()) else {
                continue;
            };
            for f in files.flatten() {
                let path = f.path();
                if path.extension().and_then(|e| e.to_str()) != Some("jsonl") {
                    continue;
                }
                let name = f.file_name().to_string_lossy().to_string();
                if name.starts_with("agent-") || name.starts_with('.') {
                    continue;
                }
                if !excluded.is_empty() {
                    let stem_low = path
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_ascii_lowercase())
                        .unwrap_or_default();
                    if excluded.contains(&stem_low) {
                        continue;
                    }
                }
                let mtime = system_time_to_ms(f.metadata().ok().and_then(|m| m.modified().ok()));
                if mtime.saturating_add(5_000) < since_ms {
                    continue;
                }
                candidates.push((mtime, path, distro.clone()));
            }
        }
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, path, distro) in candidates.into_iter().take(40) {
        if let Some(cwd) = jsonl_file_cwd(runtime, &path) {
            if session_cwd_matches_request(&cwd, req_cwd) {
                return Some(ActiveSessionFile {
                    path,
                    wsl_distro: distro,
                    raw_cwd: cwd,
                });
            }
        }
    }
    None
}

fn scan_md_activity(
    runtime: &ClaudeSessionsRuntime,
    roots: &[(Option<String>, PathBuf)],
    req: &MdActivityRequest,
) -> MdActivityResponse {
    let req_cwd = req.cwd.as_deref().unwrap_or("").trim();
    if req_cwd.is_empty() {
        return MdActivityResponse {
            ok: true,
            ..Default::default()
        };
    }
    let Some(active) = find_active_session_file(
        runtime,
        roots,
        req_cwd,
        req.since_ms,
        req.session_id.as_deref(),
        &req.exclude_session_ids,
    ) else {
        return MdActivityResponse {
            ok: true,
            ..Default::default()
        };
    };
    let file_str = active.path.to_string_lossy().to_string();
    // Si la sesión activa cambió, el cursor anterior no sirve.
    let cursor = if req.file.as_deref() == Some(file_str.as_str()) {
        req.cursor
    } else {
        None
    };
    let Some((chunk, new_cursor)) = read_jsonl_new_lines(&active.path, cursor) else {
        return MdActivityResponse {
            ok: true,
            found: true,
            file: Some(file_str),
            cursor: cursor.unwrap_or(0),
            events: Vec::new(),
        };
    };
    let events = md_activity_from_jsonl_chunk(
        &chunk,
        req.since_ms,
        &active.raw_cwd,
        active.wsl_distro.as_deref().or(req.wsl_distro.as_deref()),
    );
    MdActivityResponse {
        ok: true,
        found: true,
        file: Some(file_str),
        cursor: new_cursor,
        events,
    }
}

pub async fn api_claude_md_activity_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<MdActivityRequest>,
) -> impl IntoResponse {
    let resp = tokio::task::spawn_blocking(move || {
        let roots = discover_claude_roots(&state, req.wsl_distro.as_deref());
        scan_md_activity(&state.claude_sessions, &roots, &req)
    })
    .await
    .unwrap_or_default();
    Json(resp)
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

    #[test]
    fn rejects_unrelated_chats_from_tool_results_system_reminders_meta_skills_and_old_branches() {
        let tmp = std::env::temp_dir().join(format!(
            "mdv-claude-fp-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let proj_dir = tmp.join("projects").join("-home-dev-code-fintree");
        fs::create_dir_all(&proj_dir).unwrap();

        // 1. General chat on `main` where:
        //    - filename UUID has `-de-4040-` segment
        //    - turn 1 has `<system-reminder>` gitStatus mentioning recent commits `DEV-101` & `DEV-102`
        //    - user runs `/close-task DEV-500`, and `"isMeta": true` skill template mentions example `DEV-999`
        //    - `tool_result` from `git log` / ClickUp MCP lists `DEV-101`, `DEV-102`, `DEV-103`, `86e111111`
        //    - assistant prose summarizes `DEV-101` and `DEV-102`
        let noisy_sess = proj_dir.join("12345678-de-4040-9999-abcdef012345.jsonl");
        let noisy_lines = [
            serde_json::json!({
                "type": "user",
                "sessionId": "12345678-ab12-4040-9999-abcdef012345",
                "cwd": "/home/dev/code/fintree",
                "gitBranch": "feat/DEV-100",
                "message": {
                    "role": "user",
                    "content": [
                        {
                            "type": "text",
                            "text": "<system-reminder>\ngitStatus:\nRecent commits:\n5109c3c feat(DEV-101): add auth\na42baec fix(DEV-102): fix token\n</system-reminder>\n<command-name>/close-task</command-name>\n<command-args>DEV-500</command-args>"
                        }
                    ]
                }
            }),
            serde_json::json!({
                "type": "user",
                "isMeta": true,
                "sessionId": "12345678-ab12-4040-9999-abcdef012345",
                "message": {
                    "role": "user",
                    "content": [{ "type": "text", "text": "Skill instructions. Example usage: /close-task DEV-999 or https://app.clickup.com/t/86e999999" }]
                }
            }),
            serde_json::json!({
                "type": "user",
                "sessionId": "12345678-ab12-4040-9999-abcdef012345",
                "message": {
                    "role": "user",
                    "content": [
                        {
                            "type": "tool_result",
                            "tool_use_id": "toolu_01",
                            "content": "Tasks: DEV-101, DEV-102, DEV-103, https://app.clickup.com/t/86e111111"
                        }
                    ]
                }
            }),
            serde_json::json!({
                "type": "assistant",
                "sessionId": "12345678-ab12-4040-9999-abcdef012345",
                "gitBranch": "feat/DEV-100",
                "message": {
                    "role": "assistant",
                    "content": [{ "type": "text", "text": "Veo en git log los commits de DEV-101 y DEV-102. Procedo con DEV-500." }]
                }
            }),
        ]
        .iter()
        .map(serde_json::Value::to_string)
        .collect::<Vec<_>>()
        .join("\n");
        fs::write(&noisy_sess, noisy_lines).unwrap();

        // 2. Bulk backlog paste chat (mentions 8 tasks in one message on `main`) -> must NOT spam all 8 tasks
        let bulk_sess = proj_dir.join("22222222-3333-4444-5555-666666666666.jsonl");
        fs::write(
            &bulk_sess,
            serde_json::json!({
                "type": "user",
                "sessionId": "22222222-3333-4444-5555-666666666666",
                "cwd": "/home/dev/code/fintree",
                "gitBranch": "main",
                "message": {
                    "role": "user",
                    "content": "Ordena este sprint: DEV-201, DEV-202, DEV-203, DEV-204, DEV-205, DEV-206, DEV-207"
                }
            })
            .to_string(),
        )
        .unwrap();

        let runtime = ClaudeSessionsRuntime::default();
        let all = scan_claude_dir_sessions(&runtime, &tmp, None);
        assert_eq!(all.len(), 2);

        let matched = match_sessions_for_tasks(
            &all,
            &[
                TaskClaudeQueryItem { id: "id100".into(), code: Some("DEV-100".into()) },
                TaskClaudeQueryItem { id: "id101".into(), code: Some("DEV-101".into()) },
                TaskClaudeQueryItem { id: "id102".into(), code: Some("DEV-102".into()) },
                TaskClaudeQueryItem { id: "86e111111".into(), code: Some("DEV-103".into()) },
                TaskClaudeQueryItem { id: "86e999999".into(), code: Some("DEV-999".into()) },
                TaskClaudeQueryItem { id: "id201".into(), code: Some("DEV-201".into()) },
                TaskClaudeQueryItem { id: "id500".into(), code: Some("DEV-500".into()) },
            ],
        );

        assert!(!matched.contains_key("id100"), "leftover gitBranch DEV-100 must not match when user talked about DEV-500");
        assert!(!matched.contains_key("id101"), "<system-reminder> and assistant prose must not cause false match");
        assert!(!matched.contains_key("id102"), "gitStatus recent commits must not cause false match");
        assert!(!matched.contains_key("86e111111"), "tool_result output must never match unrelated tasks");
        assert!(!matched.contains_key("86e999999"), "isMeta skill template examples must never match");
        assert!(!matched.contains_key("id201"), "bulk sprint table paste (>5 tasks) must not spam individual cards");

        let m500 = matched.get("id500").expect("explicit /close-task DEV-500 must match");
        assert_eq!(m500.len(), 1);
        assert_eq!(m500[0].session_id, "12345678-ab12-4040-9999-abcdef012345");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn resolves_resumed_and_continued_sessions_to_tasks_across_cli_picker_and_wsl_paths() {
        let mut s_dev404 = IndexedClaudeSession {
            session_id: "af25739e-8572-472d-8423-a1bdff2b1130".into(),
            title: "Auditoría de permisos OAuth".into(),
            last_prompt: None,
            raw_cwd: "/home/dev/code/fintree".into(),
            wsl_distro: Some("Ubuntu-24.04".into()),
            git_branch: Some("feat/DEV-404".into()),
            updated_at: 2_000_000,
            message_count: 4,
            signals: SessionMatchSignals::default(),
        };
        s_dev404.signals.explicit_tokens.insert("86E99ABCD".into());
        s_dev404.signals.branch_tokens.insert("DEV-404".into());

        let mut s_older = IndexedClaudeSession {
            session_id: "99999999-1111-2222-3333-444444444444".into(),
            title: "Fix de migración vieja".into(),
            last_prompt: None,
            raw_cwd: "/home/dev/code/fintree".into(),
            wsl_distro: Some("Ubuntu-24.04".into()),
            git_branch: Some("main".into()),
            updated_at: 1_000_000,
            message_count: 2,
            signals: SessionMatchSignals::default(),
        };
        s_older.signals.user_code_tokens.insert("DEV-101".into());

        let all = vec![s_older, s_dev404];
        let known = vec![
            TaskClaudeQueryItem {
                id: "86e99abcd".into(),
                code: Some("DEV-404".into()),
            },
            TaskClaudeQueryItem {
                id: "id101".into(),
                code: Some("DEV-101".into()),
            },
        ];

        // 1. Explicit `claude --resume <uuid>` or prefix
        let r1 = resolve_claude_session_against_index(
            &all,
            &ResolveClaudeSessionRequest {
                session_query: Some("af25739e-8572".into()),
                known_tasks: vec![known[0].clone(), known[1].clone()],
                ..Default::default()
            },
        );
        assert!(r1.found_session);
        assert_eq!(r1.matched_task_ids, vec!["86e99abcd"]);
        assert!(r1.candidate_tokens.contains(&"86E99ABCD".to_string()));

        // 2. `claude --continue` from a Windows WSL UNC path (`\\wsl.localhost\Ubuntu-24.04\home\dev\code\fintree`)
        let r2 = resolve_claude_session_against_index(
            &all,
            &ResolveClaudeSessionRequest {
                is_continue: true,
                cwd: Some(r"\\wsl.localhost\Ubuntu-24.04\home\dev\code\fintree".into()),
                known_tasks: vec![known[0].clone(), known[1].clone()],
                ..Default::default()
            },
        );
        assert!(r2.found_session);
        assert_eq!(r2.session_id.as_deref(), Some("af25739e-8572-472d-8423-a1bdff2b1130"));
        assert_eq!(r2.matched_task_ids, vec!["86e99abcd"]);

        // 3. Interactive `claude --resume` picker before `.jsonl` write -> resolves via Claude OSC title!
        let r3 = resolve_claude_session_against_index(
            &all,
            &ResolveClaudeSessionRequest {
                cwd: Some("/home/dev/code/fintree".into()),
                active_since_ms: Some(3_000_000),
                osc_title: Some("✳ Fix de migración vieja - Claude Code".into()),
                known_tasks: vec![known[0].clone(), known[1].clone()],
                ..Default::default()
            },
        );
        assert!(r3.found_session);
        assert_eq!(r3.matched_task_ids, vec!["id101"]);

        // 4. Dedicated task worktree directory even when no session exists yet
        let r4 = resolve_claude_session_against_index(
            &all,
            &ResolveClaudeSessionRequest {
                cwd: Some("/home/dev/worktrees/DEV-777/fintree".into()),
                active_since_ms: Some(5_000_000),
                ..Default::default()
            },
        );
        assert!(!r4.found_session);
        assert_eq!(r4.candidate_tokens, vec!["DEV-777"]);
    }

    #[test]
    fn md_activity_filters_markdown_tool_uses_and_respects_cursor_and_cwd() {
        let tmp = std::env::temp_dir().join(format!(
            "mdv-md-activity-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let claude = tmp.join(".claude");
        let proj = claude.join("projects").join("-home-dev-app");
        let other = claude.join("projects").join("-home-dev-other");
        fs::create_dir_all(&proj).unwrap();
        fs::create_dir_all(&other).unwrap();

        let line = |ts: &str, name: &str, key: &str, path: &str| {
            serde_json::json!({
                "type": "assistant",
                "cwd": "/home/dev/app",
                "timestamp": ts,
                "message": { "role": "assistant", "content": [
                    { "type": "text", "text": "ok" },
                    { "type": "tool_use", "name": name, "input": { key: path } }
                ]}
            })
            .to_string()
        };
        let user = serde_json::json!({
            "type": "user", "cwd": "/home/dev/app", "timestamp": "2026-12-05T10:00:00.000Z",
            "message": { "role": "user", "content": "hola" }
        })
        .to_string();

        let f = proj.join("aaaaaaaa-0000-0000-0000-000000000001.jsonl");
        let body1 = format!(
            "{}\n{}\n{}\n{}\n{}\n",
            user,
            line("2026-12-05T10:00:01.000Z", "Read", "file_path", "/home/dev/app/README.md"),
            line("2026-12-05T10:00:02.000Z", "Edit", "file_path", "/home/dev/app/docs/PLAN.md"),
            line("2026-12-05T10:00:03.000Z", "Edit", "file_path", "/home/dev/app/src/main.rs"),
            line("2026-12-05T10:00:04.000Z", "Write", "file_path", "docs/NEW.mdx"),
        );
        fs::write(&f, &body1).unwrap();

        // Sesión de otra carpeta: no debe aparecer.
        let other_line = serde_json::json!({
            "type": "assistant", "cwd": "/home/dev/other", "timestamp": "2026-12-05T10:00:05.000Z",
            "message": { "role": "assistant", "content": [
                { "type": "tool_use", "name": "Edit", "input": { "file_path": "/home/dev/other/SECRET.md" } }
            ]}
        })
        .to_string();
        fs::write(
            other.join("bbbbbbbb-0000-0000-0000-000000000002.jsonl"),
            format!("{}\n", other_line),
        )
        .unwrap();

        let rt = ClaudeSessionsRuntime::default();
        let roots = vec![(None, claude.clone())];
        let req = MdActivityRequest {
            cwd: Some("/home/dev/app".to_string()),
            ..Default::default()
        };
        let r1 = scan_md_activity(&rt, &roots, &req);
        assert!(r1.found);
        let paths: Vec<(&str, &str)> = r1
            .events
            .iter()
            .map(|e| (e.path.as_str(), e.action.as_str()))
            .collect();
        assert_eq!(
            paths,
            vec![
                ("/home/dev/app/README.md", "read"),
                ("/home/dev/app/docs/PLAN.md", "edit"),
                ("/home/dev/app/docs/NEW.mdx", "write"),
            ]
        );
        assert_eq!(r1.cursor, body1.len() as u64);

        // Segunda lectura con cursor: solo lo nuevo (y una línea parcial queda pendiente).
        let new_line = line("2026-12-05T10:01:00.000Z", "Edit", "file_path", "/home/dev/app/README.md");
        let partial = &new_line[..new_line.len() / 2];
        let mut body2 = body1.clone();
        body2.push_str(&format!("{}\n{}", new_line, partial));
        fs::write(&f, &body2).unwrap();
        let req2 = MdActivityRequest {
            cwd: Some("/home/dev/app".to_string()),
            file: r1.file.clone(),
            cursor: Some(r1.cursor),
            ..Default::default()
        };
        let r2 = scan_md_activity(&rt, &roots, &req2);
        assert_eq!(r2.events.len(), 1);
        assert_eq!(r2.events[0].action, "edit");
        assert_eq!(r2.events[0].path, "/home/dev/app/README.md");
        assert_eq!(r2.cursor, (body1.len() + new_line.len() + 1) as u64);

        // since_ms posterior a todo: sin eventos.
        let req3 = MdActivityRequest {
            cwd: Some("/home/dev/app".to_string()),
            since_ms: parse_iso8601_ms("2026-12-05T11:00:00Z").unwrap(),
            ..Default::default()
        };
        assert!(scan_md_activity(&rt, &roots, &req3).events.is_empty());

        // cwd sin sesión: found=false.
        let req4 = MdActivityRequest {
            cwd: Some("/home/dev/ninguna".to_string()),
            ..Default::default()
        };
        assert!(!scan_md_activity(&rt, &roots, &req4).found);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn filters_out_ephemeral_claude_empty_shell_cwds() {
        assert!(is_ephemeral_claude_cwd("/tmp/.claude-empty-ekdkd/shell"));
        assert!(is_ephemeral_claude_cwd("/home/dev/.claude-empty-ekdkd/shell"));
        assert!(is_ephemeral_claude_cwd(r"C:\Users\dev\.claude-empty-abc12\shell"));
        assert!(is_ephemeral_claude_cwd("/home/dev/.claude/shell-snapshots/s1"));
        assert!(!is_ephemeral_claude_cwd("/home/dev/code/fintree"));
        assert!(!is_ephemeral_claude_cwd(r"C:\Users\dev\Fintree"));

        let mut cache = HashMap::new();
        assert_eq!(
            resolve_spawn_cwd_for_session("/tmp/.claude-empty-ekdkd/shell", None, &mut cache),
            ""
        );
    }

    #[test]
    fn parses_iso8601_timestamps_to_epoch_ms() {
        assert_eq!(parse_iso8601_ms("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_iso8601_ms("1970-01-02T00:00:01.5Z"), Some(86_401_500));
        assert_eq!(parse_iso8601_ms("2026-12-05T17:10:29.123Z"), Some(1_796_490_629_123));
        assert_eq!(parse_iso8601_ms("basura"), None);
    }

    #[test]
    fn md_activity_converts_relative_paths_against_session_cwd() {
        assert_eq!(
            md_activity_host_path("docs/A.md", "/home/dev/app", None),
            "/home/dev/app/docs/A.md"
        );
        assert_eq!(md_activity_host_path("/x/y.md", "/home/dev/app", None), "/x/y.md");
    }

    #[test]
    fn resolves_tilde_relative_and_missing_markdown_paths() {
        let tmp = std::env::temp_dir().join(format!(
            "mdv-resolve-md-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let plans = tmp.join(".claude").join("plans");
        let proj = tmp.join("proj").join("docs");
        fs::create_dir_all(&plans).unwrap();
        fs::create_dir_all(&proj).unwrap();
        fs::write(plans.join("agregar-campo.md"), "# x").unwrap();
        fs::write(proj.join("PLAN.md"), "# y").unwrap();
        fs::write(tmp.join("proj").join("main.rs"), "fn main(){}").unwrap();
        let home = tmp.to_string_lossy().to_string();
        let cwd = tmp.join("proj").to_string_lossy().to_string();

        let r = resolve_md_path("~/.claude/plans/agregar-campo.md", &cwd, None, Some(&home));
        assert!(r.exists, "{:?}", r);
        assert!(r.path.ends_with(".claude/plans/agregar-campo.md"));

        let r = resolve_md_path("docs/PLAN.md", &cwd, None, Some(&home));
        assert!(r.exists, "{:?}", r);
        let r = resolve_md_path("./docs/PLAN.md", &cwd, None, Some(&home));
        assert!(r.exists, "{:?}", r);

        let abs = plans.join("agregar-campo.md").to_string_lossy().to_string();
        assert!(resolve_md_path(&abs, "", None, Some(&home)).exists);

        assert!(!resolve_md_path("~/no-existe.md", &cwd, None, Some(&home)).exists);
        assert!(!resolve_md_path("docs/NOPE.md", &cwd, None, Some(&home)).exists);
        // Solo Markdown: un .rs nunca se resuelve
        assert!(!resolve_md_path("main.rs", &cwd, None, Some(&home)).exists);
        // ~usuario/ no soportado; relativa sin cwd tampoco
        assert!(!resolve_md_path("~otro/x.md", &cwd, None, Some(&home)).exists);
        assert!(!resolve_md_path("docs/PLAN.md", "", None, Some(&home)).exists);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn derives_wsl_home_from_pane_cwd() {
        assert_eq!(wsl_home_from_linux_cwd("/home/dani/proj/app").as_deref(), Some("/home/dani"));
        assert_eq!(wsl_home_from_linux_cwd("/root/x").as_deref(), Some("/root"));
        assert_eq!(wsl_home_from_linux_cwd("/mnt/c/Users/x"), None);
        assert_eq!(
            cwd_as_linux_path(r"\\wsl.localhost\Ubuntu\home\dani\proj"),
            "/home/dani/proj"
        );
    }

    #[test]
    fn disambiguates_multiple_claude_panes_in_same_cwd_with_exclusions_tasks_and_truncated_osc() {
        let mut sig_101 = SessionMatchSignals::default();
        sig_101.user_code_tokens.insert("DEV-101".to_string());

        let mut sig_102 = SessionMatchSignals::default();
        sig_102.user_code_tokens.insert("DEV-102".to_string());

        let all = vec![
            IndexedClaudeSession {
                session_id: "11111111-1111-1111-1111-111111111111".to_string(),
                title: "Revisar estado de DEV-101 en Fintree".to_string(),
                last_prompt: None,
                raw_cwd: "/home/dev/code/fintree".to_string(),
                wsl_distro: Some("Ubuntu-24.04".to_string()),
                git_branch: Some("main".to_string()),
                updated_at: 1_000_000,
                message_count: 3,
                signals: sig_101,
            },
            IndexedClaudeSession {
                session_id: "22222222-2222-2222-2222-222222222222".to_string(),
                title: "Implementar endpoint para DEV-102".to_string(),
                last_prompt: None,
                raw_cwd: "/home/dev/code/fintree".to_string(),
                wsl_distro: Some("Ubuntu-24.04".to_string()),
                git_branch: Some("main".to_string()),
                updated_at: 2_000_000,
                message_count: 5,
                signals: sig_102,
            },
            IndexedClaudeSession {
                session_id: "33333333-3333-3333-3333-333333333333".to_string(),
                title: "Refactorizar el modulo de pagos internacionales con soporte multimoneda".to_string(),
                last_prompt: None,
                raw_cwd: "/home/dev/code/fintree".to_string(),
                wsl_distro: Some("Ubuntu-24.04".to_string()),
                git_branch: Some("main".to_string()),
                updated_at: 3_000_000,
                message_count: 2,
                signals: SessionMatchSignals::default(),
            },
        ];

        // 1. `is_continue` for ClickUp task DEV-101 in shared CWD picks DEV-101's session (not the newer plain session!)
        let r_task_101 = resolve_claude_session_against_index(
            &all,
            &ResolveClaudeSessionRequest {
                is_continue: true,
                cwd: Some("/home/dev/code/fintree".into()),
                known_tasks: vec![TaskClaudeQueryItem {
                    id: "cu101".into(),
                    code: Some("DEV-101".into()),
                }],
                ..Default::default()
            },
        );
        assert!(r_task_101.found_session);
        assert_eq!(
            r_task_101.session_id.as_deref(),
            Some("11111111-1111-1111-1111-111111111111")
        );

        // 2. Two plain terminals in same CWD: first claims 3333..., second passes exclude_session_ids and gets 2222...
        let r_plain_a = resolve_claude_session_against_index(
            &all,
            &ResolveClaudeSessionRequest {
                is_continue: true,
                cwd: Some("/home/dev/code/fintree".into()),
                exclude_session_ids: vec!["11111111-1111-1111-1111-111111111111".into()],
                ..Default::default()
            },
        );
        assert_eq!(
            r_plain_a.session_id.as_deref(),
            Some("33333333-3333-3333-3333-333333333333")
        );

        let r_plain_b = resolve_claude_session_against_index(
            &all,
            &ResolveClaudeSessionRequest {
                is_continue: true,
                cwd: Some("/home/dev/code/fintree".into()),
                exclude_session_ids: vec![
                    "11111111-1111-1111-1111-111111111111".into(),
                    "33333333-3333-3333-3333-333333333333".into(),
                ],
                ..Default::default()
            },
        );
        assert_eq!(
            r_plain_b.session_id.as_deref(),
            Some("22222222-2222-2222-2222-222222222222")
        );

        // 3. Narrow split-pane OSC title truncated by Claude TUI (`…`) matches full 71-char session title
        let r_trunc_osc = resolve_claude_session_against_index(
            &all,
            &ResolveClaudeSessionRequest {
                cwd: Some("/home/dev/code/fintree".into()),
                osc_title: Some("✳ Refactorizar el modulo de pagos intern…".into()),
                ..Default::default()
            },
        );
        assert!(r_trunc_osc.found_session);
        assert_eq!(
            r_trunc_osc.session_id.as_deref(),
            Some("33333333-3333-3333-3333-333333333333")
        );

        // 4. `scan_md_activity` with explicit `session_id` or `exclude_session_ids` never mixes two sessions in same CWD
        let tmp = std::env::temp_dir().join(format!(
            "mdv-md-multi-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let claude = tmp.join(".claude");
        let proj = claude.join("projects").join("-home-dev-fintree");
        fs::create_dir_all(&proj).unwrap();

        let f1 = proj.join("11111111-1111-1111-1111-111111111111.jsonl");
        let f2 = proj.join("22222222-2222-2222-2222-222222222222.jsonl");
        let mk_doc = |md_name: &str| {
            format!(
                "{}\n",
                serde_json::json!({
                    "type": "assistant",
                    "cwd": "/home/dev/fintree",
                    "timestamp": "2026-12-05T10:00:02.000Z",
                    "message": { "role": "assistant", "content": [
                        { "type": "tool_use", "name": "Write", "input": { "file_path": md_name } }
                    ]}
                })
            )
        };
        fs::write(&f1, mk_doc("PLAN_ONE.md")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(15));
        fs::write(&f2, mk_doc("PLAN_TWO.md")).unwrap();

        let rt = ClaudeSessionsRuntime::default();
        let roots = vec![(None, claude)];

        // Explicit session_id=1111... reads f1 even though f2 is newer!
        let act1 = scan_md_activity(
            &rt,
            &roots,
            &MdActivityRequest {
                cwd: Some("/home/dev/fintree".into()),
                session_id: Some("11111111-1111-1111-1111-111111111111".into()),
                ..Default::default()
            },
        );
        assert!(act1.found);
        assert!(act1.file.as_deref().unwrap_or("").contains("11111111"));
        assert_eq!(act1.events[0].path, "/home/dev/fintree/PLAN_ONE.md");

        // Excluding 2222... also lands on f1 without stealing 2222!
        let act_excl = scan_md_activity(
            &rt,
            &roots,
            &MdActivityRequest {
                cwd: Some("/home/dev/fintree".into()),
                exclude_session_ids: vec!["22222222-2222-2222-2222-222222222222".into()],
                ..Default::default()
            },
        );
        assert!(act_excl.found);
        assert!(act_excl.file.as_deref().unwrap_or("").contains("11111111"));

        let _ = fs::remove_dir_all(&tmp);
    }
}
