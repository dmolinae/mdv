use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use futures_util::future::join_all;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};
use tokio::io::AsyncWriteExt;

use crate::{load_user_config, update_user_config, workspace, AppState};

const INDEX_CACHE_TTL: Duration = Duration::from_secs(25);
const OVERVIEW_CACHE_TTL: Duration = Duration::from_secs(25);
const SCOPE_CACHE_TTL: Duration = Duration::from_secs(600);
const MAX_OVERVIEW_REPOS: usize = 18;
const REPO_GQL_BATCH_SIZE: usize = 6;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct GitHubConfig {
    #[serde(default)]
    pub api_token: Option<String>,
}

impl GitHubConfig {
    pub fn saved_token(&self) -> Option<String> {
        self.api_token
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    }

    pub fn has_saved_token(&self) -> bool {
        self.saved_token().is_some()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct GitHubViewerSummary {
    pub login: String,
    pub name: String,
}

#[derive(Clone, Debug)]
struct RemoteRepoStub {
    owner: String,
    name: String,
    url: String,
    default_branch: String,
}

#[derive(Clone, Debug)]
struct GitHubScope {
    viewer: GitHubViewerSummary,
    allowed_owners: HashSet<String>,
    qualifier_str: String,
    recent_repos: Vec<RemoteRepoStub>,
    fetched_at: Instant,
}

#[derive(Clone, Debug)]
struct CachedPrIndex {
    /// Maps uppercase key (both `DEV-4789` custom codes AND `86E42FRJP` ClickUp task IDs) -> PRs
    by_key: HashMap<String, Vec<GitHubPrSummary>>,
    fetched_at: Instant,
}

#[derive(Clone, Debug)]
struct CachedOverviewSnapshot {
    payload: GitHubOverviewPayload,
    by_task_key: HashMap<String, Vec<GitHubPrSummary>>,
    workspace_key: String,
    fetched_at: Instant,
}

#[derive(Default)]
pub struct GitHubRuntime {
    cached_token: Mutex<Option<(String, &'static str)>>,
    cached_scope: Mutex<Option<GitHubScope>>,
    cached_index: Mutex<Option<CachedPrIndex>>,
    cached_overview: Mutex<Option<CachedOverviewSnapshot>>,
}

impl GitHubRuntime {
    pub fn invalidate_all(&self) {
        if let Ok(mut g) = self.cached_token.lock() {
            *g = None;
        }
        if let Ok(mut g) = self.cached_scope.lock() {
            *g = None;
        }
        if let Ok(mut g) = self.cached_index.lock() {
            *g = None;
        }
        if let Ok(mut g) = self.cached_overview.lock() {
            *g = None;
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ConnectGitHubPayload {
    pub api_token: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OverviewQuery {
    #[serde(default)]
    pub refresh: Option<bool>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TaskPrQueryItem {
    pub id: String,
    pub code: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TaskPrBatchRequest {
    #[serde(default)]
    pub tasks: Vec<TaskPrQueryItem>,
    #[serde(default)]
    pub refresh: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GitHubPrSummary {
    pub number: u64,
    pub title: String,
    pub url: String,
    pub repo: String,
    #[serde(default)]
    pub owner: String,
    pub state: String,
    pub is_draft: bool,
    pub review_decision: Option<String>,
    pub mergeable: Option<String>,
    pub ci_state: Option<String>,
    pub changed_files: u64,
    pub additions: u64,
    pub deletions: u64,
    pub status_key: String,
    pub status_label: String,
    #[serde(default)]
    pub head_ref_name: String,
    #[serde(default)]
    pub base_ref_name: String,
    #[serde(default)]
    pub author_login: Option<String>,
    #[serde(default)]
    pub author_name: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GitHubBranchSummary {
    pub item_key: String,
    pub owner: String,
    pub repo: String,
    pub repo_full_name: String,
    pub repo_url: String,
    pub name: String,
    pub branch_url: String,
    pub create_pr_url: String,
    pub is_default: bool,
    pub is_remote: bool,
    pub is_local: bool,
    pub local_repo_path: Option<String>,
    pub local_worktree_path: Option<String>,
    pub commit_oid: String,
    pub committed_date: Option<String>,
    pub commit_message: String,
    pub author_key: String,
    pub author_login: Option<String>,
    pub author_name: String,
    pub author_initials: String,
    pub is_mine: bool,
    pub task_codes: Vec<String>,
    pub pr: Option<GitHubPrSummary>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GitHubProjectSummary {
    pub owner: String,
    pub name: String,
    pub full_name: String,
    pub url: String,
    pub default_branch: String,
    pub is_local_workspace: bool,
    pub local_path: Option<String>,
    pub open_branch_count: usize,
    pub total_branch_count: usize,
    pub open_pr_count: usize,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GitHubAuthorSummary {
    pub key: String,
    pub login: Option<String>,
    pub name: String,
    pub initials: String,
    pub is_mine: bool,
    pub count: usize,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GitHubOverviewPayload {
    pub ok: bool,
    pub connected: bool,
    pub has_saved_token: bool,
    pub token_source: String,
    pub viewer: GitHubViewerSummary,
    pub projects: Vec<GitHubProjectSummary>,
    pub branches: Vec<GitHubBranchSummary>,
    pub authors: Vec<GitHubAuthorSummary>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrepareGitHubContextPayload {
    pub branch: GitHubBranchSummary,
    #[serde(default)]
    pub wsl_distro: Option<String>,
    #[serde(default)]
    pub is_instabox: bool,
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

fn find_gh_bin() -> String {
    #[cfg(windows)]
    {
        for env_key in ["ProgramFiles", "LOCALAPPDATA"] {
            if let Ok(base) = std::env::var(env_key) {
                let p = PathBuf::from(&base).join("GitHub CLI").join("gh.exe");
                if p.is_file() {
                    return p.to_string_lossy().to_string();
                }
                let p2 = PathBuf::from(&base)
                    .join("Programs")
                    .join("GitHub CLI")
                    .join("gh.exe");
                if p2.is_file() {
                    return p2.to_string_lossy().to_string();
                }
            }
        }
        "gh.exe".to_string()
    }
    #[cfg(not(windows))]
    {
        for candidate in [
            "/usr/bin/gh",
            "/usr/local/bin/gh",
            "/opt/homebrew/bin/gh",
            "/home/linuxbrew/.linuxbrew/bin/gh",
        ] {
            if Path::new(candidate).is_file() {
                return candidate.to_string();
            }
        }
        "gh".to_string()
    }
}

fn escape_curl_cfg(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(ch),
        }
    }
    out
}

fn read_token_from_mcp_configs() -> Option<String> {
    let home = dirs::home_dir()?;
    let candidates = [
        home.join(".gemini").join("config").join("mcp_config.json"),
        home.join(".claude.json"),
        home.join(".cursor").join("mcp.json"),
    ];
    for path in candidates {
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
            continue;
        };
        if let Some(env_obj) = val
            .get("mcpServers")
            .and_then(|m| m.get("github"))
            .and_then(|g| g.get("env"))
        {
            for key in ["GITHUB_TOKEN", "GITHUB_PERSONAL_ACCESS_TOKEN", "GH_TOKEN"] {
                if let Some(tok) = env_obj
                    .get(key)
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                {
                    return Some(tok.to_string());
                }
            }
        }
    }
    None
}

fn read_token_from_gh_hosts_yml() -> Option<String> {
    let mut paths = Vec::new();
    if let Some(cfg) = dirs::config_dir() {
        paths.push(cfg.join("gh").join("hosts.yml"));
    }
    if let Some(home) = dirs::home_dir() {
        paths.push(home.join(".config").join("gh").join("hosts.yml"));
    }
    for p in paths {
        let Ok(raw) = fs::read_to_string(&p) else {
            continue;
        };
        for line in raw.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("oauth_token:") {
                let tok = rest.trim().trim_matches(['"', '\'']).trim();
                if !tok.is_empty() {
                    return Some(tok.to_string());
                }
            }
        }
    }
    None
}

pub fn has_instant_github_token_hint(cfg: &GitHubConfig) -> bool {
    if cfg.has_saved_token() {
        return true;
    }
    for env_key in ["GH_TOKEN", "GITHUB_TOKEN", "GITHUB_PERSONAL_ACCESS_TOKEN"] {
        if let Ok(val) = std::env::var(env_key) {
            if !val.trim().is_empty() {
                return true;
            }
        }
    }
    read_token_from_gh_hosts_yml()
        .or_else(read_token_from_mcp_configs)
        .is_some()
}

async fn resolve_github_token_info(state: &AppState) -> Option<(String, &'static str)> {
    // 1. Saved token in mdv config always takes highest precedence
    if let Some(saved) = load_user_config().github.saved_token() {
        if let Ok(mut g) = state.github.cached_token.lock() {
            *g = Some((saved.clone(), "saved"));
        }
        return Some((saved, "saved"));
    }

    if let Ok(guard) = state.github.cached_token.lock() {
        if let Some((ref tok, src)) = *guard {
            if src != "saved" {
                return Some((tok.clone(), src));
            }
        }
    }

    // 2. Environment variables
    for env_key in ["GH_TOKEN", "GITHUB_TOKEN", "GITHUB_PERSONAL_ACCESS_TOKEN"] {
        if let Ok(val) = std::env::var(env_key) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                let owned = trimmed.to_string();
                if let Ok(mut g) = state.github.cached_token.lock() {
                    *g = Some((owned.clone(), "env"));
                }
                return Some((owned, "env"));
            }
        }
    }

    // 3. `gh auth token`
    {
        let mut cmd = tokio::process::Command::new(find_gh_bin());
        cmd.args(["auth", "token"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null());
        #[cfg(windows)]
        {
            #[allow(unused_imports)]
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        if let Ok(Ok(out)) = tokio::time::timeout(Duration::from_secs(3), cmd.output()).await {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    if let Ok(mut g) = state.github.cached_token.lock() {
                        *g = Some((s.clone(), "gh_cli"));
                    }
                    return Some((s, "gh_cli"));
                }
            }
        }
    }

    // 4. `gh/hosts.yml` or MCP configs
    if let Some(tok) = read_token_from_gh_hosts_yml() {
        if let Ok(mut g) = state.github.cached_token.lock() {
            *g = Some((tok.clone(), "gh_cli"));
        }
        return Some((tok, "gh_cli"));
    }
    if let Some(tok) = read_token_from_mcp_configs() {
        if let Ok(mut g) = state.github.cached_token.lock() {
            *g = Some((tok.clone(), "mcp"));
        }
        return Some((tok, "mcp"));
    }

    None
}

async fn github_graphql_request_with_token(
    token: &str,
    query: &str,
) -> Result<serde_json::Value, (u16, String)> {
    let body_json = serde_json::json!({ "query": query }).to_string();

    let mut cfg = String::new();
    cfg.push_str("url = \"https://api.github.com/graphql\"\n");
    cfg.push_str("request = \"POST\"\n");
    cfg.push_str("header = \"Accept: application/vnd.github+json\"\n");
    cfg.push_str("header = \"Content-Type: application/json\"\n");
    cfg.push_str("header = \"User-Agent: mdv-workspace\"\n");
    cfg.push_str(&format!(
        "header = \"Authorization: Bearer {}\"\n",
        escape_curl_cfg(token)
    ));
    cfg.push_str(&format!("data = \"{}\"\n", escape_curl_cfg(&body_json)));

    let mut cmd = tokio::process::Command::new(find_curl_bin());
    cmd.args([
        "-sS",
        "-L",
        "--max-time",
        "20",
        "-w",
        "\n__MDV_GH_STATUS__:%{http_code}",
        "--config",
        "-",
    ])
    .stdin(std::process::Stdio::piped())
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::piped());

    #[cfg(windows)]
    {
        #[allow(unused_imports)]
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| (0u16, format!("No se pudo ejecutar curl para GitHub: {}", e)))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(cfg.as_bytes())
            .await
            .map_err(|e| (0u16, format!("Error enviando query GraphQL a curl: {}", e)))?;
    }

    let out = child
        .wait_with_output()
        .await
        .map_err(|e| (0u16, format!("Error esperando respuesta de GitHub: {}", e)))?;

    let stdout_str = String::from_utf8_lossy(&out.stdout);
    let Some((raw_body, code_str)) = stdout_str.rsplit_once("\n__MDV_GH_STATUS__:") else {
        return Err((0u16, "Sin respuesta HTTP de api.github.com".to_string()));
    };

    let status_code = code_str.trim().parse::<u16>().unwrap_or(0);
    if status_code == 401 {
        return Err((401, "Token de GitHub inválido o expirado (401)".to_string()));
    }
    if status_code == 0 || status_code >= 400 {
        return Err((status_code, format!("GitHub GraphQL HTTP {}", status_code)));
    }

    serde_json::from_str::<serde_json::Value>(raw_body.trim())
        .map_err(|e| (status_code, format!("JSON inválido de GitHub GraphQL: {}", e)))
}

async fn github_graphql_request(
    state: &AppState,
    query: &str,
) -> Result<serde_json::Value, String> {
    let (token, _src) = resolve_github_token_info(state)
        .await
        .ok_or_else(|| "Sin token de GitHub disponible".to_string())?;

    match github_graphql_request_with_token(&token, query).await {
        Ok(val) => Ok(val),
        Err((401, msg)) => {
            if let Ok(mut g) = state.github.cached_token.lock() {
                *g = None;
            }
            Err(msg)
        }
        Err((_, msg)) => Err(msg),
    }
}

pub(crate) fn parse_github_repo_from_git_config(raw: &str) -> Vec<(String, String)> {
    let mut repos = Vec::new();
    let mut seen = HashSet::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if !trimmed.contains("github.com") {
            continue;
        }
        let Some(after) = trimmed.split("github.com").nth(1) else {
            continue;
        };
        let stripped = after
            .trim_start_matches([':', '/'])
            .trim_end_matches(['"', '\'', ' ']);
        let mut parts = stripped.split('/');
        let Some(owner_raw) = parts.next() else {
            continue;
        };
        let Some(repo_raw) = parts.next() else {
            continue;
        };
        let owner = owner_raw.trim();
        let repo = repo_raw
            .trim()
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_end_matches('/')
            .trim_end_matches(".git");
        let valid_ident = |s: &str| {
            !s.is_empty()
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
        };
        if valid_ident(owner) && valid_ident(repo) {
            let key = format!("{}/{}", owner.to_ascii_lowercase(), repo.to_ascii_lowercase());
            if seen.insert(key) {
                repos.push((owner.to_string(), repo.to_string()));
            }
        }
    }
    repos
}

fn parse_github_owner_from_git_config(raw: &str) -> Vec<String> {
    let mut owners = Vec::new();
    for (owner, _) in parse_github_repo_from_git_config(raw) {
        if !owners.iter().any(|x: &String| x.eq_ignore_ascii_case(&owner)) {
            owners.push(owner);
        }
    }
    owners
}

fn discover_local_git_owners(workspace_dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut check_dir = |dir: &Path| {
        let git_cfg = dir.join(".git").join("config");
        if let Ok(raw) = fs::read_to_string(git_cfg) {
            for owner in parse_github_owner_from_git_config(&raw) {
                if !found.iter().any(|x: &String| x.eq_ignore_ascii_case(&owner)) {
                    found.push(owner);
                }
            }
        }
    };

    check_dir(workspace_dir);
    if let Some(parent) = workspace_dir.parent() {
        check_dir(parent);
    }
    if let Ok(entries) = fs::read_dir(workspace_dir) {
        for entry in entries.flatten().take(40) {
            if entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false) {
                check_dir(&entry.path());
            }
        }
    }
    found
}

#[derive(Clone, Debug)]
struct LocalBranchSnapshot {
    name: String,
    oid: String,
    committed_date: Option<String>,
    author_name: String,
    author_email: String,
    subject: String,
}

#[derive(Clone, Debug)]
struct LocalRepoSnapshot {
    folder_name: String,
    repo_dir: PathBuf,
    github_owner: Option<String>,
    github_repo: Option<String>,
    git_user_name: Option<String>,
    git_user_email: Option<String>,
    branches: Vec<LocalBranchSnapshot>,
    worktree_by_branch: HashMap<String, String>,
}

fn is_wsl_unc_path(path: &Path) -> bool {
    let low = path.to_string_lossy().to_ascii_lowercase();
    low.starts_with(r"\\wsl.localhost\") || low.starts_with(r"\\wsl$\")
}

fn new_silent_git_cmd(repo_dir: &Path) -> std::process::Command {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C")
        .arg(repo_dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd
}

fn inspect_worktrees_from_dot_git(repo_dir: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    // 1. Main repo `.git/HEAD`
    if let Ok(head_raw) = fs::read_to_string(repo_dir.join(".git").join("HEAD")) {
        if let Some(branch) = head_raw.trim().strip_prefix("ref: refs/heads/") {
            let b = branch.trim();
            if !b.is_empty() {
                map.insert(b.to_string(), repo_dir.to_string_lossy().to_string());
            }
        }
    }
    // 2. Linked worktrees `.git/worktrees/*`
    let wt_root = repo_dir.join(".git").join("worktrees");
    if let Ok(entries) = fs::read_dir(wt_root) {
        for entry in entries.flatten().take(60) {
            let p = entry.path();
            let Ok(head_raw) = fs::read_to_string(p.join("HEAD")) else {
                continue;
            };
            let Some(branch) = head_raw.trim().strip_prefix("ref: refs/heads/") else {
                continue;
            };
            let Ok(gitdir_raw) = fs::read_to_string(p.join("gitdir")) else {
                continue;
            };
            let wt_git = PathBuf::from(gitdir_raw.trim());
            if let Some(wt_dir) = wt_git.parent() {
                if wt_dir.is_dir() {
                    map.insert(
                        branch.trim().to_string(),
                        workspace::clean_canonical_path(wt_dir)
                            .to_string_lossy()
                            .to_string(),
                    );
                }
            }
        }
    }
    map
}

fn discover_local_workspace_repos_snapshot(workspace_dir: &Path) -> Vec<LocalRepoSnapshot> {
    let discovered = workspace::discover_workspace_git_repos(workspace_dir, None);
    let mut out = Vec::new();

    for item in discovered.into_iter().take(24) {
        let git_cfg_path = item.repo_dir.join(".git").join("config");
        let raw_cfg = fs::read_to_string(&git_cfg_path).unwrap_or_default();
        let gh_pair = parse_github_repo_from_git_config(&raw_cfg).into_iter().next();
        let worktree_by_branch = inspect_worktrees_from_dot_git(&item.repo_dir);

        let mut git_user_name = None;
        let mut git_user_email = None;
        let mut branches = Vec::new();

        if !is_wsl_unc_path(&item.repo_dir) {
            if let Ok(cfg_out) = new_silent_git_cmd(&item.repo_dir)
                .args(["config", "--get-regexp", r"^user\.(name|email)$"])
                .output()
            {
                if cfg_out.status.success() {
                    for line in String::from_utf8_lossy(&cfg_out.stdout).lines() {
                        if let Some((k, v)) = line.trim().split_once(' ') {
                            let val = v.trim();
                            if !val.is_empty() {
                                if k.eq_ignore_ascii_case("user.name") {
                                    git_user_name = Some(val.to_string());
                                } else if k.eq_ignore_ascii_case("user.email") {
                                    git_user_email = Some(val.to_string());
                                }
                            }
                        }
                    }
                }
            }

            if let Ok(refs_out) = new_silent_git_cmd(&item.repo_dir)
                .args([
                    "for-each-ref",
                    "--sort=-committerdate",
                    "--count=60",
                    "--format=%(refname:short)\t%(objectname)\t%(committerdate:iso-strict)\t%(authorname)\t%(authoremail:trim)\t%(subject)",
                    "refs/heads",
                ])
                .output()
            {
                if refs_out.status.success() {
                    for line in String::from_utf8_lossy(&refs_out.stdout).lines() {
                        let parts: Vec<&str> = line.splitn(6, '\t').collect();
                        if parts.len() < 6 {
                            continue;
                        }
                        let bname = parts[0].trim();
                        if bname.is_empty() {
                            continue;
                        }
                        let date_opt = Some(parts[2].trim())
                            .filter(|s| !s.is_empty())
                            .map(str::to_string);
                        branches.push(LocalBranchSnapshot {
                            name: bname.to_string(),
                            oid: parts[1].trim().to_string(),
                            committed_date: date_opt,
                            author_name: parts[3].trim().to_string(),
                            author_email: parts[4]
                                .trim()
                                .trim_matches(['<', '>'])
                                .to_string(),
                            subject: parts[5].trim().to_string(),
                        });
                    }
                }
            }
        }

        out.push(LocalRepoSnapshot {
            folder_name: item.name,
            repo_dir: item.repo_dir,
            github_owner: gh_pair.as_ref().map(|(o, _)| o.clone()),
            github_repo: gh_pair.as_ref().map(|(_, r)| r.clone()),
            git_user_name,
            git_user_email,
            branches,
            worktree_by_branch,
        });
    }

    out
}

async fn resolve_github_scope(state: &AppState, force_refresh: bool) -> Result<GitHubScope, String> {
    if !force_refresh {
        if let Ok(guard) = state.github.cached_scope.lock() {
            if let Some(ref sc) = *guard {
                if sc.fetched_at.elapsed() < SCOPE_CACHE_TTL {
                    return Ok(sc.clone());
                }
            }
        }
    }

    // Uses ONLY `repo`-scoped fields (`viewer.repositories`) — never requires `read:org`!
    let viewer_q = r#"query {
  viewer {
    login
    name
    repositories(first: 40, affiliations: [OWNER, ORGANIZATION_MEMBER, COLLABORATOR], isArchived: false, orderBy: {field: PUSHED_AT, direction: DESC}) {
      nodes {
        name
        url
        defaultBranchRef { name }
        owner { login __typename }
      }
    }
  }
}"#;

    let ws_dir = state.workspace_dir();
    let local_owners_fut = tokio::task::spawn_blocking(move || discover_local_git_owners(&ws_dir));
    let (gql_res, local_owners_res) =
        tokio::join!(github_graphql_request(state, viewer_q), local_owners_fut);

    let json = gql_res?;
    let viewer_node = json
        .get("data")
        .and_then(|d| d.get("viewer"))
        .ok_or_else(|| "GitHub GraphQL no devolvió viewer".to_string())?;

    let viewer_login = viewer_node
        .get("login")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let viewer_name = viewer_node
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    let mut allowed_owners = HashSet::new();
    let mut qualifiers = Vec::new();
    let mut recent_repos = Vec::new();

    if !viewer_login.is_empty() {
        allowed_owners.insert(viewer_login.to_ascii_lowercase());
        qualifiers.push(format!("user:{}", viewer_login));
    }

    if let Some(nodes) = viewer_node
        .get("repositories")
        .and_then(|r| r.get("nodes"))
        .and_then(|n| n.as_array())
    {
        for repo_node in nodes {
            let Some(owner_obj) = repo_node.get("owner") else {
                continue;
            };
            let Some(ologin) = owner_obj
                .get("login")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            if allowed_owners.insert(ologin.to_ascii_lowercase()) {
                let typename = owner_obj
                    .get("__typename")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Organization");
                if typename == "User" {
                    qualifiers.push(format!("user:{}", ologin));
                } else {
                    qualifiers.push(format!("org:{}", ologin));
                }
            }
            if let Some(rname) = repo_node
                .get("name")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
            {
                let rurl = repo_node
                    .get("url")
                    .and_then(|v| v.as_str())
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("https://github.com/{}/{}", ologin, rname));
                let def_branch = repo_node
                    .get("defaultBranchRef")
                    .and_then(|d| d.get("name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("main")
                    .to_string();
                recent_repos.push(RemoteRepoStub {
                    owner: ologin.to_string(),
                    name: rname.to_string(),
                    url: rurl,
                    default_branch: def_branch,
                });
            }
        }
    }

    if let Ok(local_owners) = local_owners_res {
        for owner in local_owners {
            if allowed_owners.insert(owner.to_ascii_lowercase()) {
                qualifiers.push(format!("org:{}", owner));
            }
        }
    }

    let scope = GitHubScope {
        viewer: GitHubViewerSummary {
            login: viewer_login,
            name: viewer_name,
        },
        allowed_owners,
        qualifier_str: qualifiers.join(" "),
        recent_repos,
        fetched_at: Instant::now(),
    };

    if let Ok(mut guard) = state.github.cached_scope.lock() {
        *guard = Some(scope.clone());
    }
    Ok(scope)
}

fn escape_gql_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

pub(crate) fn encode_github_ref_path(branch_name: &str) -> String {
    branch_name
        .split('/')
        .map(|seg| urlencoding::encode(seg).into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

pub(crate) fn compute_initials(label: &str) -> String {
    let clean = label.trim().trim_start_matches('@').trim();
    if clean.is_empty() {
        return "?".to_string();
    }
    let words: Vec<&str> = clean.split_whitespace().filter(|w| !w.is_empty()).collect();
    if words.len() >= 2 {
        let a = words[0].chars().next().unwrap_or('?');
        let b = words[1].chars().next().unwrap_or(' ');
        return format!("{}{}", a, b).to_uppercase();
    }
    clean
        .chars()
        .filter(|c| c.is_alphanumeric())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

fn extract_noreply_github_login(email: &str) -> Option<String> {
    let low = email.trim().to_ascii_lowercase();
    let local = low.strip_suffix("@users.noreply.github.com")?;
    let login = match local.rsplit_once('+') {
        Some((_, user)) => user,
        None => local,
    };
    if !login.is_empty() {
        Some(login.to_string())
    } else {
        None
    }
}

fn task_code_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\b([a-z]{2,10}-\d+)\b").unwrap())
}

fn clickup_url_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)clickup\.com/t/(?:[a-z0-9_-]+/)?([a-z0-9_-]{4,40})").unwrap()
    })
}

fn extract_task_codes_from_text(text: &str) -> Vec<String> {
    let mut codes = Vec::new();
    for cap in task_code_regex().captures_iter(text) {
        let up = cap[1].to_ascii_uppercase();
        if !codes.contains(&up) {
            codes.push(up);
        }
    }
    codes
}

/// Extracts all task identifiers (`DEV-4789`, `DOC-14`, and ClickUp task IDs `86E42FRJP`)
/// associated with a Pull Request, prioritizing branch name, title, and explicit ClickUp links
/// so incidental mentions of other task IDs in PR prose do not cross-link unrelated tasks.
fn extract_task_keys_from_pr(head_ref: &str, title: &str, body: &str) -> HashSet<String> {
    let mut keys = HashSet::new();
    let code_re = task_code_regex();
    let cu_re = clickup_url_regex();

    // 1. Branch name (e.g. `DEV-4791/pdf-configs` or `DOC-14-readme`) & PR title
    for cap in code_re.captures_iter(head_ref) {
        keys.insert(cap[1].to_ascii_uppercase());
    }
    for cap in code_re.captures_iter(title) {
        keys.insert(cap[1].to_ascii_uppercase());
    }

    // 2. Explicit ClickUp URLs and `ClickUp:` reference lines in PR body
    for cap in cu_re.captures_iter(body) {
        keys.insert(cap[1].to_ascii_uppercase());
    }
    for line in body.lines() {
        if line.to_ascii_lowercase().contains("clickup") {
            for cap in code_re.captures_iter(line) {
                keys.insert(cap[1].to_ascii_uppercase());
            }
        }
    }

    // 3. Fallback: free-form body codes ONLY if neither branch, title, nor ClickUp link had any key
    if keys.is_empty() {
        for cap in code_re.captures_iter(body) {
            keys.insert(cap[1].to_ascii_uppercase());
        }
    }

    keys
}

fn compute_pr_status(
    state: &str,
    is_draft: bool,
    review_decision: Option<&str>,
    mergeable: Option<&str>,
) -> (String, String) {
    match state {
        "MERGED" => ("merged".to_string(), "Mergeado".to_string()),
        "CLOSED" => ("closed".to_string(), "Cerrado".to_string()),
        _ => {
            if is_draft {
                ("draft".to_string(), "Draft".to_string())
            } else if mergeable == Some("CONFLICTING") {
                ("conflict".to_string(), "Conflicto".to_string())
            } else if review_decision == Some("CHANGES_REQUESTED") {
                ("changes".to_string(), "Cambios".to_string())
            } else if review_decision == Some("APPROVED") {
                ("approved".to_string(), "Aprobado".to_string())
            } else {
                ("open".to_string(), "PR Abierto".to_string())
            }
        }
    }
}

fn parse_pr_summary_node(
    node: &serde_json::Value,
    fallback_owner: &str,
    fallback_repo: &str,
) -> Option<(String, GitHubPrSummary)> {
    let number = node.get("number")?.as_u64()?;
    let url = node.get("url")?.as_str()?.to_string();
    let title = node
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let body = node
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let head_ref_name = node
        .get("headRefName")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let base_ref_name = node
        .get("baseRefName")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let updated_at = node
        .get("updatedAt")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let repo = node
        .get("repository")
        .and_then(|r| r.get("name"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_repo)
        .to_string();
    let owner = node
        .get("repository")
        .and_then(|r| r.get("owner"))
        .and_then(|o| o.get("login"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_owner)
        .to_string();

    let state = node
        .get("state")
        .and_then(|v| v.as_str())
        .unwrap_or("OPEN")
        .to_string();
    let is_draft = node
        .get("isDraft")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let review_decision = node
        .get("reviewDecision")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let mergeable = node
        .get("mergeable")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let ci_state = node
        .get("commits")
        .and_then(|c| c.get("nodes"))
        .and_then(|arr| arr.as_array())
        .and_then(|arr| arr.first())
        .and_then(|n| n.get("commit"))
        .and_then(|c| c.get("statusCheckRollup"))
        .and_then(|r| r.get("state"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let author_obj = node.get("author");
    let author_login = author_obj
        .and_then(|a| a.get("login"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let author_name = author_obj
        .and_then(|a| a.get("name"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let changed_files = node
        .get("changedFiles")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let additions = node.get("additions").and_then(|v| v.as_u64()).unwrap_or(0);
    let deletions = node.get("deletions").and_then(|v| v.as_u64()).unwrap_or(0);

    let (status_key, status_label) = compute_pr_status(
        &state,
        is_draft,
        review_decision.as_deref(),
        mergeable.as_deref(),
    );

    Some((
        body,
        GitHubPrSummary {
            number,
            title,
            url,
            repo,
            owner,
            state,
            is_draft,
            review_decision,
            mergeable,
            ci_state,
            changed_files,
            additions,
            deletions,
            status_key,
            status_label,
            head_ref_name,
            base_ref_name,
            author_login,
            author_name,
            updated_at,
        },
    ))
}

fn parse_pr_node(
    node: &serde_json::Value,
    allowed_owners: &HashSet<String>,
) -> Option<(HashSet<String>, GitHubPrSummary)> {
    let (body, pr) = parse_pr_summary_node(node, "", "repo")?;
    if !allowed_owners.is_empty() && !allowed_owners.contains(&pr.owner.to_ascii_lowercase()) {
        return None;
    }
    let task_keys = extract_task_keys_from_pr(&pr.head_ref_name, &pr.title, &body);
    if task_keys.is_empty() {
        return None;
    }
    Some((task_keys, pr))
}

fn state_sort_rank(state: &str) -> u8 {
    match state {
        "OPEN" => 0,
        "MERGED" => 1,
        _ => 2,
    }
}

const PR_PAGE_SIZE: usize = 50;
const PR_MAX_PAGES: usize = 2;

const PR_FIELDS_FRAGMENT: &str = r#"fragment PrFields on PullRequest {
  number
  title
  body
  url
  state
  isDraft
  reviewDecision
  mergeable
  headRefName
  baseRefName
  updatedAt
  changedFiles
  additions
  deletions
  author {
    login
    ... on User { name }
  }
  repository {
    name
    owner { login }
  }
  commits(last: 1) {
    nodes {
      commit {
        statusCheckRollup {
          state
        }
      }
    }
  }
}"#;

const REPO_PR_FIELDS_FRAGMENT: &str = r#"fragment RepoPrFields on PullRequest {
  number
  title
  body
  url
  state
  isDraft
  reviewDecision
  mergeable
  headRefName
  baseRefName
  updatedAt
  changedFiles
  additions
  deletions
  author {
    login
    ... on User { name }
  }
  commits(last: 1) {
    nodes {
      commit {
        statusCheckRollup {
          state
        }
      }
    }
  }
}"#;

/// Consulta GraphQL de una página de búsqueda de PRs.
fn pr_search_query(search: &str, first: usize, after: Option<&str>) -> String {
    let after_arg = after
        .map(|c| format!(", after: \"{}\"", escape_gql_string(c)))
        .unwrap_or_default();
    format!(
        "query {{\n  s: search(query: \"{q}\", type: ISSUE, first: {first}{after}) {{\n    pageInfo {{ hasNextPage endCursor }}\n    nodes {{ ...PrFields }}\n  }}\n}}\n{frag}",
        q = escape_gql_string(search),
        first = first,
        after = after_arg,
        frag = PR_FIELDS_FRAGMENT,
    )
}

fn build_batched_repos_overview_query(repos: &[(String, String)]) -> String {
    let mut q = String::from("query {\n");
    for (idx, (owner, name)) in repos.iter().enumerate() {
        q.push_str(&format!(
            r#"  r{idx}: repository(owner: "{owner}", name: "{name}") {{
    name
    url
    isArchived
    owner {{ login }}
    defaultBranchRef {{ name }}
    refs(refPrefix: "refs/heads/", first: 80, orderBy: {{field: TAG_COMMIT_DATE, direction: DESC}}) {{
      totalCount
      nodes {{
        name
        target {{
          ... on Commit {{
            oid
            committedDate
            messageHeadline
            author {{
              name
              email
              user {{ login name }}
            }}
          }}
        }}
      }}
    }}
    openPrs: pullRequests(states: [OPEN], first: 40, orderBy: {{field: UPDATED_AT, direction: DESC}}) {{
      nodes {{ ...RepoPrFields }}
    }}
    closedPrs: pullRequests(states: [MERGED, CLOSED], first: 20, orderBy: {{field: UPDATED_AT, direction: DESC}}) {{
      nodes {{ ...RepoPrFields }}
    }}
  }}
"#,
            idx = idx,
            owner = escape_gql_string(owner),
            name = escape_gql_string(name),
        ));
    }
    q.push_str("}\n");
    q.push_str(REPO_PR_FIELDS_FRAGMENT);
    q
}

/// Trae hasta `PR_MAX_PAGES` páginas de una búsqueda. Si GitHub responde 502 (consulta lenta),
/// reintenta una vez con páginas más chicas.
async fn fetch_pr_search_nodes(
    state: &AppState,
    search: &str,
) -> Result<Vec<serde_json::Value>, String> {
    let mut page_size = PR_PAGE_SIZE;
    let mut retried_smaller = false;
    let mut nodes: Vec<serde_json::Value> = Vec::new();
    let mut cursor: Option<String> = None;
    let mut pages = 0usize;
    while pages < PR_MAX_PAGES {
        let gql = pr_search_query(search, page_size, cursor.as_deref());
        let json = match github_graphql_request(state, &gql).await {
            Ok(j) => j,
            Err(e) if e.contains("502") && !retried_smaller && page_size > 20 => {
                retried_smaller = true;
                page_size = 20;
                continue;
            }
            Err(e) if nodes.is_empty() => return Err(e),
            Err(_) => break,
        };
        let Some(s) = json.get("data").and_then(|d| d.get("s")) else {
            return Err("GitHub GraphQL sin campo data".to_string());
        };
        if let Some(arr) = s.get("nodes").and_then(|n| n.as_array()) {
            nodes.extend(arr.iter().cloned());
        }
        pages += 1;
        let page_info = s.get("pageInfo");
        let has_next = page_info
            .and_then(|p| p.get("hasNextPage"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        cursor = page_info
            .and_then(|p| p.get("endCursor"))
            .and_then(|v| v.as_str())
            .map(str::to_string);
        if !has_next || cursor.is_none() {
            break;
        }
    }
    Ok(nodes)
}

fn merge_task_pr_maps(
    target: &mut HashMap<String, Vec<GitHubPrSummary>>,
    extra: &HashMap<String, Vec<GitHubPrSummary>>,
) {
    for (key, prs) in extra {
        let entry = target.entry(key.clone()).or_default();
        for pr in prs {
            if !entry.iter().any(|existing| existing.url == pr.url) {
                entry.push(pr.clone());
            }
        }
    }
    finalize_task_pr_map(target);
}

fn finalize_task_pr_map(by_key: &mut HashMap<String, Vec<GitHubPrSummary>>) {
    for prs in by_key.values_mut() {
        let active_repos: HashSet<String> = prs
            .iter()
            .filter(|p| p.state == "OPEN" || p.state == "MERGED")
            .map(|p| p.repo.clone())
            .collect();
        if !active_repos.is_empty() {
            prs.retain(|p| p.state != "CLOSED" || !active_repos.contains(&p.repo));
        }
        prs.sort_by(|a, b| {
            state_sort_rank(&a.state)
                .cmp(&state_sort_rank(&b.state))
                .then_with(|| a.repo.cmp(&b.repo))
                .then_with(|| b.number.cmp(&a.number))
        });
    }
}

#[derive(Clone, Debug)]
struct TargetProjectCandidate {
    owner: String,
    name: String,
    url: String,
    default_branch: String,
    local: Option<LocalRepoSnapshot>,
}

async fn ensure_overview_snapshot(
    state: &AppState,
    scope: &GitHubScope,
    token_source: &str,
    force_refresh: bool,
) -> Result<CachedOverviewSnapshot, String> {
    let ws_dir = state.workspace_dir();
    let ws_key = ws_dir.to_string_lossy().to_string();

    if !force_refresh {
        if let Ok(guard) = state.github.cached_overview.lock() {
            if let Some(ref snap) = *guard {
                if snap.workspace_key == ws_key && snap.fetched_at.elapsed() < OVERVIEW_CACHE_TTL {
                    return Ok(snap.clone());
                }
            }
        }
    }

    let ws_dir_for_scan = ws_dir.clone();
    let local_repos =
        tokio::task::spawn_blocking(move || discover_local_workspace_repos_snapshot(&ws_dir_for_scan))
            .await
            .unwrap_or_default();

    let mut local_git_emails: HashSet<String> = HashSet::new();
    let mut local_git_names: HashSet<String> = HashSet::new();
    let mut workspace_owners: HashSet<String> = HashSet::new();
    for lr in &local_repos {
        if let Some(ref em) = lr.git_user_email {
            local_git_emails.insert(em.to_ascii_lowercase());
        }
        if let Some(ref nm) = lr.git_user_name {
            local_git_names.insert(nm.to_ascii_lowercase());
        }
        if let Some(ref ow) = lr.github_owner {
            workspace_owners.insert(ow.to_ascii_lowercase());
        }
    }

    let mut candidates: Vec<TargetProjectCandidate> = Vec::new();
    let mut seen_full: HashSet<String> = HashSet::new();

    // 1. Always prioritize local workspace repositories
    for lr in &local_repos {
        if let (Some(ref owner), Some(ref name)) = (&lr.github_owner, &lr.github_repo) {
            let full_low = format!("{}/{}", owner.to_ascii_lowercase(), name.to_ascii_lowercase());
            if seen_full.insert(full_low) {
                candidates.push(TargetProjectCandidate {
                    owner: owner.clone(),
                    name: name.clone(),
                    url: format!("https://github.com/{}/{}", owner, name),
                    default_branch: "main".to_string(),
                    local: Some(lr.clone()),
                });
            }
        } else if !lr.branches.is_empty() {
            let full_low = format!("local/{}", lr.folder_name.to_ascii_lowercase());
            if seen_full.insert(full_low) {
                candidates.push(TargetProjectCandidate {
                    owner: "local".to_string(),
                    name: lr.folder_name.clone(),
                    url: String::new(),
                    default_branch: "main".to_string(),
                    local: Some(lr.clone()),
                });
            }
        }
    }

    // 2. Add active remote repositories from the same workspace organization(s) first, then other viewer repos
    let mut same_owner_remotes = Vec::new();
    let mut other_remotes = Vec::new();
    for rr in &scope.recent_repos {
        if workspace_owners.contains(&rr.owner.to_ascii_lowercase()) {
            same_owner_remotes.push(rr);
        } else {
            other_remotes.push(rr);
        }
    }
    for rr in same_owner_remotes.into_iter().chain(other_remotes.into_iter()) {
        if candidates.len() >= MAX_OVERVIEW_REPOS {
            break;
        }
        let full_low = format!(
            "{}/{}",
            rr.owner.to_ascii_lowercase(),
            rr.name.to_ascii_lowercase()
        );
        if seen_full.insert(full_low) {
            candidates.push(TargetProjectCandidate {
                owner: rr.owner.clone(),
                name: rr.name.clone(),
                url: rr.url.clone(),
                default_branch: rr.default_branch.clone(),
                local: None,
            });
        }
    }

    // 3. Fetch open branches + open/recent PRs in parallel batches of 6 repositories
    let pairs: Vec<(String, String)> = candidates
        .iter()
        .filter(|c| c.owner != "local")
        .map(|c| (c.owner.clone(), c.name.clone()))
        .collect();

    let batch_futs = pairs.chunks(REPO_GQL_BATCH_SIZE).map(|chunk| {
        let chunk_vec = chunk.to_vec();
        async move {
            let gql = build_batched_repos_overview_query(&chunk_vec);
            let res = github_graphql_request(state, &gql).await;
            (chunk_vec, res)
        }
    });
    let batch_results = join_all(batch_futs).await;

    let mut repo_json_by_full_low: HashMap<String, serde_json::Value> = HashMap::new();
    let mut any_gql_ok = pairs.is_empty();
    let mut first_err: Option<String> = None;

    for (chunk_vec, res) in batch_results {
        match res {
            Ok(json) => {
                any_gql_ok = true;
                if let Some(data_obj) = json.get("data").and_then(|d| d.as_object()) {
                    for (idx, (ow, nm)) in chunk_vec.iter().enumerate() {
                        let alias = format!("r{}", idx);
                        if let Some(repo_val) = data_obj.get(&alias) {
                            if !repo_val.is_null() {
                                repo_json_by_full_low.insert(
                                    format!("{}/{}", ow.to_ascii_lowercase(), nm.to_ascii_lowercase()),
                                    repo_val.clone(),
                                );
                            }
                        }
                    }
                }
            }
            Err(e) => {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
        }
    }

    if !any_gql_ok && local_repos.is_empty() {
        if let Some(err) = first_err {
            return Err(err);
        }
    }

    let viewer_login_low = scope.viewer.login.to_ascii_lowercase();
    let viewer_name_low = scope.viewer.name.to_ascii_lowercase();

    let mut by_task_key: HashMap<String, Vec<GitHubPrSummary>> = HashMap::new();
    let mut seen_task_pr: HashSet<(String, String)> = HashSet::new();
    let mut projects: Vec<GitHubProjectSummary> = Vec::new();
    let mut all_branches: Vec<GitHubBranchSummary> = Vec::new();

    let resolve_author = |pr_opt: Option<&GitHubPrSummary>,
                          commit_login: Option<&str>,
                          commit_user_name: Option<&str>,
                          commit_git_name: &str,
                          commit_git_email: &str|
     -> (String, Option<String>, String, String, bool) {
        let inferred_login = pr_opt
            .and_then(|p| p.author_login.as_deref())
            .or(commit_login)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| extract_noreply_github_login(commit_git_email));

        let display_name = pr_opt
            .and_then(|p| {
                if p.author_login.is_some() {
                    p.author_name.as_deref().or(p.author_login.as_deref())
                } else {
                    None
                }
            })
            .or(commit_user_name)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| {
                let gn = commit_git_name.trim();
                if !gn.is_empty() {
                    Some(gn.to_string())
                } else {
                    inferred_login.clone()
                }
            })
            .unwrap_or_else(|| "Sin autor".to_string());

        let email_low = commit_git_email.trim().to_ascii_lowercase();
        let name_low = display_name.to_ascii_lowercase();
        let is_mine = inferred_login
            .as_deref()
            .map(|l| !viewer_login_low.is_empty() && l.eq_ignore_ascii_case(&viewer_login_low))
            .unwrap_or(false)
            || (!email_low.is_empty() && local_git_emails.contains(&email_low))
            || (!viewer_name_low.is_empty() && name_low == viewer_name_low)
            || (!name_low.is_empty() && local_git_names.contains(&name_low));

        let final_login = if is_mine && inferred_login.is_none() && !scope.viewer.login.is_empty() {
            Some(scope.viewer.login.clone())
        } else {
            inferred_login
        };

        let final_name = if is_mine && !scope.viewer.name.is_empty() {
            scope.viewer.name.clone()
        } else if is_mine && !scope.viewer.login.is_empty() && display_name == "Sin autor" {
            scope.viewer.login.clone()
        } else {
            display_name
        };

        let author_key = if let Some(ref lg) = final_login {
            format!("login:{}", lg.to_ascii_lowercase())
        } else if !name_low.is_empty() && final_name != "Sin autor" {
            format!("name:{}", final_name.to_ascii_lowercase())
        } else {
            "__unknown__".to_string()
        };

        let initials = compute_initials(&final_name);
        (author_key, final_login, final_name, initials, is_mine)
    };

    for cand in &candidates {
        let full_low = format!(
            "{}/{}",
            cand.owner.to_ascii_lowercase(),
            cand.name.to_ascii_lowercase()
        );
        let repo_node_opt = repo_json_by_full_low.get(&full_low);
        if let Some(rn) = repo_node_opt {
            if rn
                .get("isArchived")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
                && cand.local.is_none()
            {
                continue;
            }
        }

        let owner = repo_node_opt
            .and_then(|r| r.get("owner"))
            .and_then(|o| o.get("login"))
            .and_then(|v| v.as_str())
            .unwrap_or(&cand.owner)
            .to_string();
        let repo_name = repo_node_opt
            .and_then(|r| r.get("name"))
            .and_then(|v| v.as_str())
            .unwrap_or(&cand.name)
            .to_string();
        let repo_url = repo_node_opt
            .and_then(|r| r.get("url"))
            .and_then(|v| v.as_str())
            .unwrap_or(&cand.url)
            .to_string();
        let default_branch = repo_node_opt
            .and_then(|r| r.get("defaultBranchRef"))
            .and_then(|d| d.get("name"))
            .and_then(|v| v.as_str())
            .unwrap_or(&cand.default_branch)
            .to_string();
        let full_name = format!("{}/{}", owner, repo_name);
        let local_repo_path = cand
            .local
            .as_ref()
            .map(|l| l.repo_dir.to_string_lossy().to_string());

        // Collect PRs for this repo (both for branch linking AND ClickUp task indexing!)
        let mut prs_by_head: HashMap<String, Vec<GitHubPrSummary>> = HashMap::new();
        let mut open_prs_list: Vec<GitHubPrSummary> = Vec::new();

        if let Some(rn) = repo_node_opt {
            for field in ["openPrs", "closedPrs"] {
                if let Some(arr) = rn
                    .get(field)
                    .and_then(|p| p.get("nodes"))
                    .and_then(|n| n.as_array())
                {
                    for pr_node in arr {
                        let Some((body, pr)) = parse_pr_summary_node(pr_node, &owner, &repo_name)
                        else {
                            continue;
                        };
                        let keys = extract_task_keys_from_pr(&pr.head_ref_name, &pr.title, &body);
                        for k in keys {
                            if seen_task_pr.insert((k.clone(), pr.url.clone())) {
                                by_task_key.entry(k).or_default().push(pr.clone());
                            }
                        }
                        if pr.state == "OPEN" {
                            open_prs_list.push(pr.clone());
                        }
                        if !pr.head_ref_name.is_empty() {
                            prs_by_head
                                .entry(pr.head_ref_name.clone())
                                .or_default()
                                .push(pr);
                        }
                    }
                }
            }
        }

        for list in prs_by_head.values_mut() {
            list.sort_by(|a, b| {
                state_sort_rank(&a.state)
                    .cmp(&state_sort_rank(&b.state))
                    .then_with(|| b.number.cmp(&a.number))
            });
        }

        let local_branch_map: HashMap<String, &LocalBranchSnapshot> = cand
            .local
            .as_ref()
            .map(|l| l.branches.iter().map(|b| (b.name.clone(), b)).collect())
            .unwrap_or_default();

        let mut repo_branches: Vec<GitHubBranchSummary> = Vec::new();
        let mut seen_branch_names: HashSet<String> = HashSet::new();

        // A) Remote branches from GraphQL `refs(refPrefix: "refs/heads/")`
        if let Some(ref_nodes) = repo_node_opt
            .and_then(|r| r.get("refs"))
            .and_then(|rf| rf.get("nodes"))
            .and_then(|n| n.as_array())
        {
            for rnode in ref_nodes {
                let Some(bname) = rnode
                    .get("name")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                else {
                    continue;
                };
                if !seen_branch_names.insert(bname.to_string()) {
                    continue;
                }

                let target = rnode.get("target");
                let oid = target
                    .and_then(|t| t.get("oid"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let committed_date = target
                    .and_then(|t| t.get("committedDate"))
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(str::to_string);
                let commit_message = target
                    .and_then(|t| t.get("messageHeadline"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let author_node = target.and_then(|t| t.get("author"));
                let commit_git_name = author_node
                    .and_then(|a| a.get("name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let commit_git_email = author_node
                    .and_then(|a| a.get("email"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let commit_user = author_node.and_then(|a| a.get("user"));
                let commit_login = commit_user
                    .and_then(|u| u.get("login"))
                    .and_then(|v| v.as_str());
                let commit_user_name = commit_user
                    .and_then(|u| u.get("name"))
                    .and_then(|v| v.as_str());

                let best_pr = prs_by_head.get(bname).and_then(|v| v.first()).cloned();
                let (author_key, author_login, author_name, author_initials, is_mine) =
                    resolve_author(
                        best_pr.as_ref(),
                        commit_login,
                        commit_user_name,
                        commit_git_name,
                        commit_git_email,
                    );

                let encoded_ref = encode_github_ref_path(bname);
                let branch_url = format!("{}/tree/{}", repo_url, encoded_ref);
                let create_pr_url = format!("{}/compare/{}?expand=1", repo_url, encoded_ref);
                let is_local = local_branch_map.contains_key(bname);
                let local_wt = cand
                    .local
                    .as_ref()
                    .and_then(|l| l.worktree_by_branch.get(bname).cloned());

                let mut task_codes = extract_task_codes_from_text(bname);
                if let Some(ref pr) = best_pr {
                    for tc in extract_task_codes_from_text(&pr.title) {
                        if !task_codes.contains(&tc) {
                            task_codes.push(tc);
                        }
                    }
                }

                repo_branches.push(GitHubBranchSummary {
                    item_key: format!("gh:{}#{}", full_name, bname),
                    owner: owner.clone(),
                    repo: repo_name.clone(),
                    repo_full_name: full_name.clone(),
                    repo_url: repo_url.clone(),
                    name: bname.to_string(),
                    branch_url,
                    create_pr_url,
                    is_default: bname == default_branch,
                    is_remote: true,
                    is_local,
                    local_repo_path: local_repo_path.clone(),
                    local_worktree_path: local_wt,
                    commit_oid: oid,
                    committed_date,
                    commit_message,
                    author_key,
                    author_login,
                    author_name,
                    author_initials,
                    is_mine,
                    task_codes,
                    pr: best_pr,
                });
            }
        }

        // B) Guarantee any OPEN PR branch not returned in the first 80 refs is also included
        for pr in &open_prs_list {
            let bname = pr.head_ref_name.trim();
            if bname.is_empty() || !seen_branch_names.insert(bname.to_string()) {
                continue;
            }
            let (author_key, author_login, author_name, author_initials, is_mine) =
                resolve_author(Some(pr), None, None, "", "");
            let encoded_ref = encode_github_ref_path(bname);
            let mut task_codes = extract_task_codes_from_text(bname);
            for tc in extract_task_codes_from_text(&pr.title) {
                if !task_codes.contains(&tc) {
                    task_codes.push(tc);
                }
            }
            let is_local = local_branch_map.contains_key(bname);
            let local_wt = cand
                .local
                .as_ref()
                .and_then(|l| l.worktree_by_branch.get(bname).cloned());

            repo_branches.push(GitHubBranchSummary {
                item_key: format!("gh:{}#{}", full_name, bname),
                owner: owner.clone(),
                repo: repo_name.clone(),
                repo_full_name: full_name.clone(),
                repo_url: repo_url.clone(),
                name: bname.to_string(),
                branch_url: format!("{}/tree/{}", repo_url, encoded_ref),
                create_pr_url: format!("{}/compare/{}?expand=1", repo_url, encoded_ref),
                is_default: bname == default_branch,
                is_remote: true,
                is_local,
                local_repo_path: local_repo_path.clone(),
                local_worktree_path: local_wt,
                commit_oid: String::new(),
                committed_date: pr.updated_at.clone(),
                commit_message: pr.title.clone(),
                author_key,
                author_login,
                author_name,
                author_initials,
                is_mine,
                task_codes,
                pr: Some(pr.clone()),
            });
        }

        // C) Local-only unpushed branches from workspace repository
        if let Some(ref lr) = cand.local {
            for lb in &lr.branches {
                if !seen_branch_names.insert(lb.name.clone()) {
                    continue;
                }
                let best_pr = prs_by_head.get(&lb.name).and_then(|v| v.first()).cloned();
                let (author_key, author_login, author_name, author_initials, is_mine) =
                    resolve_author(
                        best_pr.as_ref(),
                        None,
                        None,
                        &lb.author_name,
                        &lb.author_email,
                    );
                let encoded_ref = encode_github_ref_path(&lb.name);
                let local_wt = lr.worktree_by_branch.get(&lb.name).cloned();
                let mut task_codes = extract_task_codes_from_text(&lb.name);
                for tc in extract_task_codes_from_text(&lb.subject) {
                    if !task_codes.contains(&tc) {
                        task_codes.push(tc);
                    }
                }

                repo_branches.push(GitHubBranchSummary {
                    item_key: format!("gh:{}#{}", full_name, lb.name),
                    owner: owner.clone(),
                    repo: repo_name.clone(),
                    repo_full_name: full_name.clone(),
                    repo_url: repo_url.clone(),
                    name: lb.name.clone(),
                    branch_url: repo_url.clone(),
                    create_pr_url: format!("{}/compare/{}?expand=1", repo_url, encoded_ref),
                    is_default: lb.name == default_branch,
                    is_remote: false,
                    is_local: true,
                    local_repo_path: local_repo_path.clone(),
                    local_worktree_path: local_wt,
                    commit_oid: lb.oid.clone(),
                    committed_date: lb.committed_date.clone(),
                    commit_message: lb.subject.clone(),
                    author_key,
                    author_login,
                    author_name,
                    author_initials,
                    is_mine,
                    task_codes,
                    pr: best_pr,
                });
            }
        }

        // Sort branches within project: non-default first, OPEN PRs first, then Sin PR, then MERGED/CLOSED, then most recent
        repo_branches.sort_by(|a, b| {
            a.is_default
                .cmp(&b.is_default)
                .then_with(|| {
                    let rank = |br: &GitHubBranchSummary| -> u8 {
                        match br.pr.as_ref().map(|p| p.state.as_str()) {
                            Some("OPEN") => 0,
                            None => 1,
                            Some("MERGED") => 2,
                            _ => 3,
                        }
                    };
                    rank(a).cmp(&rank(b))
                })
                .then_with(|| {
                    let da = a
                        .pr
                        .as_ref()
                        .and_then(|p| p.updated_at.as_deref())
                        .or(a.committed_date.as_deref())
                        .unwrap_or("");
                    let db = b
                        .pr
                        .as_ref()
                        .and_then(|p| p.updated_at.as_deref())
                        .or(b.committed_date.as_deref())
                        .unwrap_or("");
                    db.cmp(da)
                })
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });

        let open_branch_count = repo_branches.iter().filter(|b| !b.is_default).count();
        let total_branch_count = repo_branches.len();
        let open_pr_count = repo_branches
            .iter()
            .filter(|b| b.pr.as_ref().map(|p| p.state == "OPEN").unwrap_or(false))
            .count();

        // Skip remote-only repos that have 0 non-default open branches and 0 open PRs so the panel stays clean
        if cand.local.is_none() && open_branch_count == 0 && open_pr_count == 0 {
            continue;
        }

        projects.push(GitHubProjectSummary {
            owner,
            name: repo_name,
            full_name,
            url: repo_url,
            default_branch,
            is_local_workspace: cand.local.is_some(),
            local_path: local_repo_path,
            open_branch_count,
            total_branch_count,
            open_pr_count,
        });
        all_branches.extend(repo_branches);
    }

    // Sort projects: local workspace projects first, then those with open branches/PRs, then alphabetical
    let mut project_order: HashMap<String, usize> = HashMap::new();
    projects.sort_by(|a, b| {
        b.is_local_workspace
            .cmp(&a.is_local_workspace)
            .then_with(|| (b.open_branch_count > 0).cmp(&(a.open_branch_count > 0)))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    for (idx, p) in projects.iter().enumerate() {
        project_order.insert(p.full_name.clone(), idx);
    }
    all_branches.sort_by_key(|b| project_order.get(&b.repo_full_name).copied().unwrap_or(999));

    // Build team authors summary across non-default branches
    let mut author_map: HashMap<String, GitHubAuthorSummary> = HashMap::new();
    for br in all_branches.iter().filter(|b| !b.is_default) {
        let entry = author_map
            .entry(br.author_key.clone())
            .or_insert_with(|| GitHubAuthorSummary {
                key: br.author_key.clone(),
                login: br.author_login.clone(),
                name: br.author_name.clone(),
                initials: br.author_initials.clone(),
                is_mine: br.is_mine,
                count: 0,
            });
        entry.count += 1;
        if br.is_mine {
            entry.is_mine = true;
        }
    }
    let mut authors: Vec<GitHubAuthorSummary> = author_map.into_values().collect();
    authors.sort_by(|a, b| {
        b.is_mine
            .cmp(&a.is_mine)
            .then_with(|| (a.key == "__unknown__").cmp(&(b.key == "__unknown__")))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    finalize_task_pr_map(&mut by_task_key);

    // Enrich global ClickUp PR cache immediately if present so ClickUp sees freshly fetched project PRs
    if let Ok(mut idx_guard) = state.github.cached_index.lock() {
        if let Some(ref mut cached_idx) = *idx_guard {
            merge_task_pr_maps(&mut cached_idx.by_key, &by_task_key);
        }
    }

    let payload = GitHubOverviewPayload {
        ok: true,
        connected: true,
        has_saved_token: load_user_config().github.has_saved_token(),
        token_source: token_source.to_string(),
        viewer: scope.viewer.clone(),
        projects,
        branches: all_branches,
        authors,
    };

    let snap = CachedOverviewSnapshot {
        payload,
        by_task_key,
        workspace_key: ws_key,
        fetched_at: Instant::now(),
    };
    if let Ok(mut g) = state.github.cached_overview.lock() {
        *g = Some(snap.clone());
    }
    Ok(snap)
}

async fn ensure_pr_index(
    state: &AppState,
    scope: &GitHubScope,
    force_refresh: bool,
) -> Result<HashMap<String, Vec<GitHubPrSummary>>, String> {
    if !force_refresh {
        if let Ok(guard) = state.github.cached_index.lock() {
            if let Some(ref idx) = *guard {
                if idx.fetched_at.elapsed() < INDEX_CACHE_TTL {
                    let mut combined = idx.by_key.clone();
                    if let Ok(ov_guard) = state.github.cached_overview.lock() {
                        if let Some(ref ov) = *ov_guard {
                            merge_task_pr_maps(&mut combined, &ov.by_task_key);
                        }
                    }
                    return Ok(combined);
                }
            }
        }
    }

    let owners = &scope.qualifier_str;
    let q_open = if owners.is_empty() {
        "is:pr is:open sort:updated-desc".to_string()
    } else {
        format!("is:pr is:open {} sort:updated-desc", owners)
    };
    let q_closed = if owners.is_empty() {
        "is:pr is:closed sort:updated-desc".to_string()
    } else {
        format!("is:pr is:closed {} sort:updated-desc", owners)
    };

    // Run global PR search AND direct project overview PR fetch concurrently so newly opened
    // workspace PRs appear in ClickUp immediately without waiting for GitHub's search indexer!
    let (_, src) = resolve_github_token_info(state)
        .await
        .unwrap_or_else(|| (String::new(), "auto"));
    let (open_res, closed_res, ov_res) = tokio::join!(
        fetch_pr_search_nodes(state, &q_open),
        fetch_pr_search_nodes(state, &q_closed),
        ensure_overview_snapshot(state, scope, src, force_refresh)
    );
    let (open_nodes, closed_nodes) = match (open_res, closed_res) {
        (Err(e), Err(_)) if ov_res.is_err() => return Err(e),
        (o, c) => (o.unwrap_or_default(), c.unwrap_or_default()),
    };

    let mut by_key: HashMap<String, Vec<GitHubPrSummary>> = HashMap::new();
    let mut seen_key_url: HashSet<(String, String)> = HashSet::new();

    for node in open_nodes.iter().chain(closed_nodes.iter()) {
        if let Some((keys, pr)) = parse_pr_node(node, &scope.allowed_owners) {
            for key in keys {
                if seen_key_url.insert((key.clone(), pr.url.clone())) {
                    by_key.entry(key).or_default().push(pr.clone());
                }
            }
        }
    }

    if let Ok(ov_snap) = ov_res {
        merge_task_pr_maps(&mut by_key, &ov_snap.by_task_key);
    } else {
        finalize_task_pr_map(&mut by_key);
    }

    if let Ok(mut guard) = state.github.cached_index.lock() {
        *guard = Some(CachedPrIndex {
            by_key: by_key.clone(),
            fetched_at: Instant::now(),
        });
    }

    Ok(by_key)
}

pub async fn api_github_status_handler(State(state): State<Arc<AppState>>) -> Response {
    let has_saved = load_user_config().github.has_saved_token();
    let Some((_, src)) = resolve_github_token_info(&state).await else {
        return Json(serde_json::json!({
            "connected": false,
            "hasSavedToken": has_saved,
            "tokenSource": "",
            "viewer": null,
        }))
        .into_response();
    };

    match resolve_github_scope(&state, false).await {
        Ok(scope) => Json(serde_json::json!({
            "connected": true,
            "hasSavedToken": has_saved,
            "tokenSource": src,
            "viewer": scope.viewer,
        }))
        .into_response(),
        Err(err) => Json(serde_json::json!({
            "connected": false,
            "hasSavedToken": has_saved,
            "tokenSource": src,
            "error": err,
            "viewer": null,
        }))
        .into_response(),
    }
}

pub async fn api_github_connect_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<ConnectGitHubPayload>,
) -> Response {
    let provided = payload
        .api_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let candidate_token = match provided.clone() {
        Some(tok) => tok,
        None => match resolve_github_token_info(&state).await {
            Some((tok, _)) => tok,
            None => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({
                        "ok": false,
                        "error": "Pega un Personal Access Token de GitHub (ghp_... o github_pat_...) o inicia sesión con `gh auth login`."
                    })),
                )
                    .into_response();
            }
        },
    };

    let verify_q = "query { viewer { login name } }";
    let json = match github_graphql_request_with_token(&candidate_token, verify_q).await {
        Ok(j) => j,
        Err((code, msg)) => {
            let err_txt = if code == 401 {
                "Token de GitHub inválido o sin permisos (401). Verifica que tenga alcance `repo`."
                    .to_string()
            } else {
                msg
            };
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({ "ok": false, "error": err_txt })),
            )
                .into_response();
        }
    };

    let Some(viewer_obj) = json.get("data").and_then(|d| d.get("viewer")) else {
        return (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({
                "ok": false,
                "error": "GitHub no devolvió los datos del usuario autenticado."
            })),
        )
            .into_response();
    };

    let login = viewer_obj
        .get("login")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let name = viewer_obj
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    if let Some(saved_tok) = provided {
        update_user_config(|cfg| {
            cfg.github.api_token = Some(saved_tok);
        });
    }
    state.github.invalidate_all();

    let (_, src) = resolve_github_token_info(&state)
        .await
        .unwrap_or_else(|| (String::new(), "saved"));

    Json(serde_json::json!({
        "ok": true,
        "connected": true,
        "hasSavedToken": load_user_config().github.has_saved_token(),
        "tokenSource": src,
        "viewer": {
            "login": login,
            "name": name,
        }
    }))
    .into_response()
}

pub async fn api_github_disconnect_handler(State(state): State<Arc<AppState>>) -> Response {
    update_user_config(|cfg| {
        cfg.github.api_token = None;
    });
    state.github.invalidate_all();

    // Check if an automatic token (e.g. `gh auth token` or env) is still active
    let auto = resolve_github_token_info(&state).await;
    let (still_connected, src, viewer) = if let Some((_, s)) = auto {
        match resolve_github_scope(&state, true).await {
            Ok(sc) => (true, s, Some(sc.viewer)),
            Err(_) => (false, "", None),
        }
    } else {
        (false, "", None)
    };

    Json(serde_json::json!({
        "ok": true,
        "connected": still_connected,
        "hasSavedToken": false,
        "tokenSource": src,
        "viewer": viewer,
    }))
    .into_response()
}

pub async fn api_github_overview_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<OverviewQuery>,
) -> Response {
    let force = q.refresh.unwrap_or(false);
    let has_saved = load_user_config().github.has_saved_token();

    let Some((_, src)) = resolve_github_token_info(&state).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "ok": false,
                "unauthorized": true,
                "hasSavedToken": has_saved,
                "error": "Conecta tu cuenta de GitHub con un Personal Access Token o ejecuta `gh auth login`."
            })),
        )
            .into_response();
    };

    let scope = match resolve_github_scope(&state, force).await {
        Ok(sc) => sc,
        Err(err) => {
            let unauth = err.contains("401") || err.contains("Sin token");
            return (
                if unauth {
                    StatusCode::UNAUTHORIZED
                } else {
                    StatusCode::BAD_GATEWAY
                },
                Json(serde_json::json!({
                    "ok": false,
                    "unauthorized": unauth,
                    "hasSavedToken": has_saved,
                    "error": err,
                })),
            )
                .into_response();
        }
    };

    match ensure_overview_snapshot(&state, &scope, src, force).await {
        Ok(snap) => Json(snap.payload).into_response(),
        Err(err) => {
            let fallback = state
                .github
                .cached_overview
                .lock()
                .ok()
                .and_then(|g| g.as_ref().map(|s| s.payload.clone()));
            if let Some(cached_payload) = fallback {
                return Json(cached_payload).into_response();
            }
            (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({
                    "ok": false,
                    "hasSavedToken": has_saved,
                    "error": err,
                })),
            )
                .into_response()
        }
    }
}

fn github_context_dir() -> PathBuf {
    std::env::temp_dir().join("mdv-github-context")
}

pub(crate) fn build_github_branch_markdown_context(br: &GitHubBranchSummary) -> (String, String) {
    let mut md = String::new();
    md.push_str(&format!("# Rama GitHub: `{}` ({})\n\n", br.name, br.repo_full_name));
    md.push_str(&format!("- **Proyecto:** `{}` ({})\n", br.repo_full_name, br.repo_url));
    md.push_str(&format!("- **Rama:** `{}`\n", br.name));
    md.push_str(&format!("- **Autor:** {}\n", br.author_name));
    if !br.commit_oid.is_empty() {
        md.push_str(&format!("- **Último commit:** `{}`", br.commit_oid));
        if !br.commit_message.is_empty() {
            md.push_str(&format!(" — {}", br.commit_message));
        }
        md.push('\n');
    }
    if let Some(ref dt) = br.committed_date {
        md.push_str(&format!("- **Última actividad:** {}\n", dt));
    }
    if let Some(ref wt) = br.local_worktree_path {
        md.push_str(&format!("- **Worktree local activo:** `{}`\n", wt));
    } else if let Some(ref rp) = br.local_repo_path {
        md.push_str(&format!("- **Repositorio local:** `{}`\n", rp));
    }
    if !br.task_codes.is_empty() {
        md.push_str(&format!(
            "- **Códigos de tarea detectados:** {}\n",
            br.task_codes.join(", ")
        ));
    }

    if let Some(ref pr) = br.pr {
        md.push_str("\n## Pull Request asociado\n\n");
        md.push_str(&format!("- **PR:** #{} — {}\n", pr.number, pr.title));
        md.push_str(&format!("- **Estado:** {} (`{}`)\n", pr.status_label, pr.state));
        md.push_str(&format!("- **URL:** {}\n", pr.url));
        if !pr.base_ref_name.is_empty() {
            md.push_str(&format!("- **Base:** `{}` ← `{}`\n", pr.base_ref_name, br.name));
        }
        if let Some(ref ci) = pr.ci_state {
            md.push_str(&format!("- **Estado de CI / Checks:** `{}`\n", ci));
        }
        if let Some(ref rev) = pr.review_decision {
            md.push_str(&format!("- **Revisión:** `{}`\n", rev));
        }
        md.push_str(&format!(
            "- **Cambios:** {} archivos (+{} / -{} líneas)\n",
            pr.changed_files, pr.additions, pr.deletions
        ));
    } else {
        md.push_str("\n## Pull Request\n\n- **Estado:** Sin PR abierto todavía.\n");
        md.push_str(&format!("- **Crear PR:** {}\n", br.create_pr_url));
    }

    let pr_inline = match br.pr {
        Some(ref pr) => format!(
            "Tiene el PR #{} ({}) \"{}\" [{} archivos, +{} / -{}, CI: {}]. URL: {}.",
            pr.number,
            pr.status_label,
            pr.title,
            pr.changed_files,
            pr.additions,
            pr.deletions,
            pr.ci_state.as_deref().unwrap_or("sin checks"),
            pr.url
        ),
        None => "Actualmente no tiene ningún PR abierto.".to_string(),
    };
    let inline = format!(
        "Contexto de la rama Git '{}' en el proyecto {}: último commit '{}' por {}. {} Revisa el estado local/remoto de esta rama y dime en qué estado está y cómo quieres continuar.",
        br.name, br.repo_full_name, br.commit_message, br.author_name, pr_inline
    );

    (md, inline)
}

pub async fn api_github_prepare_context_handler(
    State(_state): State<Arc<AppState>>,
    Json(payload): Json<PrepareGitHubContextPayload>,
) -> Response {
    if payload.branch.name.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": "Falta el nombre de la rama." })),
        )
            .into_response();
    }

    let (markdown_content, inline_fallback) = build_github_branch_markdown_context(&payload.branch);

    if payload.is_instabox {
        let escaped = crate::google::shell_escape_double_quoted(&inline_fallback);
        return Json(serde_json::json!({
            "ok": true,
            "shellCommand": format!("claude \"{}\"", escaped),
        }))
        .into_response();
    }

    let dir = github_context_dir();
    if let Err(e) = fs::create_dir_all(&dir) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "ok": false,
                "error": format!("No se pudo crear directorio de contexto: {}", e)
            })),
        )
            .into_response();
    }

    let stem = format!(
        "gh-{}-{}",
        crate::google::sanitize_context_filename(&payload.branch.repo),
        crate::google::sanitize_context_filename(&payload.branch.name)
    );
    let file_path = dir.join(format!("{}.md", stem));
    if let Err(e) = fs::write(&file_path, &markdown_content) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "ok": false,
                "error": format!("No se pudo escribir archivo de contexto: {}", e)
            })),
        )
            .into_response();
    }

    let shell_path =
        crate::google::host_path_for_terminal_shell(&file_path, payload.wsl_distro.as_deref());
    let prompt = format!(
        "Lee el archivo '{}' con el contexto de la rama '{}' ({}) y su estado de PR en GitHub. Revisa el estado actual del repositorio/rama, hazme un resumen breve y pregúntame qué hacemos.",
        shell_path.replace('\'', "'\\''"),
        payload.branch.name.replace('\'', "'\\''"),
        payload.branch.repo_full_name.replace('\'', "'\\''"),
    );
    let shell_cmd = format!("claude \"{}\"", crate::google::shell_escape_double_quoted(&prompt));

    Json(serde_json::json!({
        "ok": true,
        "contextPath": shell_path,
        "shellCommand": shell_cmd,
    }))
    .into_response()
}

pub async fn api_github_task_prs_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<TaskPrBatchRequest>,
) -> Response {
    if payload.tasks.is_empty() {
        return Json(serde_json::json!({
            "available": true,
            "prsByTask": {}
        }))
        .into_response();
    }

    let scope = match resolve_github_scope(&state, false).await {
        Ok(sc) => sc,
        Err(err) => {
            return Json(serde_json::json!({
                "available": false,
                "reason": err,
                "prsByTask": {}
            }))
            .into_response();
        }
    };

    let index = match ensure_pr_index(&state, &scope, payload.refresh).await {
        Ok(idx) => idx,
        Err(err) => {
            let fallback = state
                .github
                .cached_index
                .lock()
                .ok()
                .and_then(|g| g.as_ref().map(|c| c.by_key.clone()));
            match fallback {
                Some(idx) => idx,
                None => {
                    return Json(serde_json::json!({
                        "available": false,
                        "reason": err,
                        "prsByTask": {}
                    }))
                    .into_response();
                }
            }
        }
    };

    let mut prs_by_task: HashMap<String, Vec<GitHubPrSummary>> = HashMap::new();

    for item in payload.tasks.iter().take(150) {
        let mut combined: Vec<GitHubPrSummary> = Vec::new();
        let mut seen_urls: HashSet<String> = HashSet::new();

        let id_key = item.id.trim().trim_start_matches('#').to_ascii_uppercase();
        if !id_key.is_empty() {
            if let Some(prs) = index.get(&id_key) {
                for pr in prs {
                    if seen_urls.insert(pr.url.clone()) {
                        combined.push(pr.clone());
                    }
                }
            }
        }

        if let Some(ref raw_code) = item.code {
            let code_key = raw_code.trim().trim_start_matches('#').to_ascii_uppercase();
            if !code_key.is_empty() && code_key != id_key {
                if let Some(prs) = index.get(&code_key) {
                    for pr in prs {
                        if seen_urls.insert(pr.url.clone()) {
                            combined.push(pr.clone());
                        }
                    }
                }
            }
        }

        if !combined.is_empty() {
            combined.sort_by(|a, b| {
                state_sort_rank(&a.state)
                    .cmp(&state_sort_rank(&b.state))
                    .then_with(|| a.repo.cmp(&b.repo))
                    .then_with(|| b.number.cmp(&a.number))
            });
            prs_by_task.insert(item.id.clone(), combined);
        }
    }

    Json(serde_json::json!({
        "available": true,
        "prsByTask": prs_by_task,
    }))
    .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pr_search_query_is_paged_and_escaped() {
        let q = pr_search_query("is:pr is:open user:\"x\" sort:updated-desc", 50, None);
        assert!(q.contains("first: 50"));
        assert!(!q.contains("after:"));
        assert!(q.contains("pageInfo { hasNextPage endCursor }"));
        assert!(q.contains("...PrFields"));
        assert!(q.contains("fragment PrFields on PullRequest"));
        assert!(q.contains("user:\\\"x\\\""));

        let q2 = pr_search_query("is:pr", 20, Some("Y3Vyc29yOjUw"));
        assert!(q2.contains("first: 20, after: \"Y3Vyc29yOjUw\""));
    }

    #[test]
    fn parses_github_owner_and_repo_from_ssh_and_https_remotes() {
        let raw = r#"
[remote "origin"]
    url = git@github.com:Fintree-Org/sieteav2.git
[remote "upstream"]
    url = https://github.com/dmolinae/mdv
"#;
        let pairs = parse_github_repo_from_git_config(raw);
        assert_eq!(
            pairs,
            vec![
                ("Fintree-Org".to_string(), "sieteav2".to_string()),
                ("dmolinae".to_string(), "mdv".to_string()),
            ]
        );
    }

    #[test]
    fn encodes_branch_paths_and_extracts_noreply_logins_and_context() {
        assert_eq!(
            encode_github_ref_path("feature/DEV-4872/fix#1"),
            "feature/DEV-4872/fix%231"
        );
        assert_eq!(
            extract_noreply_github_login("123456+dmolinae@users.noreply.github.com"),
            Some("dmolinae".to_string())
        );
        assert_eq!(compute_initials("Daniel Molina"), "DM");
        assert_eq!(compute_initials("@dmolinae"), "DM");

        let br = GitHubBranchSummary {
            item_key: "gh:dmolinae/mdv#DEV-4872/github-tab".to_string(),
            owner: "dmolinae".to_string(),
            repo: "mdv".to_string(),
            repo_full_name: "dmolinae/mdv".to_string(),
            repo_url: "https://github.com/dmolinae/mdv".to_string(),
            name: "DEV-4872/github-tab".to_string(),
            branch_url: "https://github.com/dmolinae/mdv/tree/DEV-4872/github-tab".to_string(),
            create_pr_url: "https://github.com/dmolinae/mdv/compare/DEV-4872/github-tab?expand=1"
                .to_string(),
            is_default: false,
            is_remote: true,
            is_local: true,
            local_repo_path: Some("/data/home/code/mdv".to_string()),
            local_worktree_path: None,
            commit_oid: "abc1234".to_string(),
            committed_date: Some("2026-12-11T12:00:00Z".to_string()),
            commit_message: "feat: add github tab".to_string(),
            author_key: "login:dmolinae".to_string(),
            author_login: Some("dmolinae".to_string()),
            author_name: "Daniel Molina".to_string(),
            author_initials: "DM".to_string(),
            is_mine: true,
            task_codes: vec!["DEV-4872".to_string()],
            pr: None,
        };
        let (md, inline) = build_github_branch_markdown_context(&br);
        assert!(md.contains("DEV-4872/github-tab"));
        assert!(md.contains("Sin PR abierto todavía"));
        assert!(inline.contains("Actualmente no tiene ningún PR abierto"));
    }
}
