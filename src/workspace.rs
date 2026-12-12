use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Mutex, OnceLock,
};
use std::time::{Duration, Instant};

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TaskWorktreeInfo {
    pub repo: String,
    pub path: String,
    pub repo_path: String,
    pub exists: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct EnsureTaskWorktreeOutcome {
    pub repo: String,
    pub path: String,
    pub created: bool,
}

#[derive(Clone, Debug)]
pub struct DiscoveredWorkspaceRepo {
    pub name: String,
    pub repo_dir: PathBuf,
    pub tasks_base_root: PathBuf,
}

#[derive(Clone, Debug)]
pub struct FileEntry {
    pub name: String,
    pub rel_path: String,
    pub full_path: String,
}

#[derive(Clone, Debug)]
pub struct DirEntryItem {
    pub name: String,
    pub rel_path: String,
    pub full_path: PathBuf,
}

pub struct DirectoryListing {
    pub dir_count: usize,
    pub file_count: usize,
    pub html: String,
}

impl DirectoryListing {
    pub fn total_entries(&self) -> usize {
        self.dir_count + self.file_count
    }
}

fn is_ignored_dir_name(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "node_modules"
            | ".git"
            | ".hg"
            | ".svn"
            | "target"
            | "dist"
            | "build"
            | "out"
            | "coverage"
            | "vendor"
            | "__pycache__"
            | "venv"
            | ".venv"
            | ".next"
            | ".nuxt"
            | ".svelte-kit"
            | ".turbo"
            | ".cache"
            | ".cargo"
            | ".rustup"
            | ".npm"
            | ".npm-global"
            | ".nvm"
            | ".fnm"
            | ".volta"
            | ".bun"
            | ".deno"
            | ".pnpm-store"
            | ".yarn"
            | ".nuget"
            | ".dotnet"
            | ".gradle"
            | ".m2"
            | ".ivy2"
            | ".sbt"
            | ".conda"
            | ".anaconda"
            | "anaconda3"
            | "miniconda3"
            | ".pyenv"
            | ".rbenv"
            | ".asdf"
            | ".mise"
            | ".sdkman"
            | ".opam"
            | ".ghcup"
            | ".elan"
            | ".local"
            | ".mozilla"
            | ".thunderbird"
            | ".pki"
            | ".gnupg"
            | ".ssh"
            | ".dbus"
            | ".gvfs"
            | ".trash"
            | "$recycle.bin"
            | "system volume information"
            | ".cursor-server"
            | ".vscode-server"
            | ".vscode-remote"
            | ".antigravity-server"
            | ".oh-my-zsh"
            | "extensions"
            | "cacheddata"
            | "cachedextensionvsixs"
            | "code cache"
            | "gpucache"
            | "dawnwebgpucache"
            | "dawngraphitecache"
            | "cache"
            | "crashpad"
            | "blob_storage"
            | "session storage"
            | "local storage"
            | "indexeddb"
            | "service worker"
            | "shell-snapshots"
            | "statsig"
            | "telemetry"
            | "appdata"
            | "application data"
            | "local settings"
            | "cookies"
            | "nethood"
            | "printhood"
            | "recent"
            | "sendto"
            | "templates"
            | "3d objects"
            | "saved games"
            | "searches"
            | "contacts"
            | "links"
            | "favorites"
            | "microsoftedgebackups"
            | "onedrivetemp"
            | "tmp"
            | "log"
            | "storage"
            | "packs"
            | "worktrees"
            | ".worktrees"
            | "dumps"
            | "backups"
            | "bundle"
            | ".bundle"
            | "bower_components"
            | "postgres"
            | "pgdata"
            | ".terraform"
            | ".direnv"
            | ".mypy_cache"
            | ".pytest_cache"
            | ".ruff_cache"
            | ".tox"
            | ".parcel-cache"
            | ".angular"
            | "pictures"
            | "videos"
            | "music"
    )
}

pub fn clean_canonical_path(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let raw_s = path.to_string_lossy();
        let norm_s = raw_s.trim().replace('/', "\\");
        let repaired_str = if let Some(unc_tail) = norm_s.strip_prefix(r"\\?\UNC\") {
            format!(r"\\{}", unc_tail)
        } else if let Some(unc_tail) = norm_s.strip_prefix(r"UNC\") {
            format!(r"\\{}", unc_tail)
        } else if let Some(stripped) = norm_s.strip_prefix(r"\\?\") {
            stripped.to_string()
        } else {
            norm_s
        };

        // Never call `std::fs::canonicalize()` (`GetFinalPathNameByHandleW`) on WSL Plan 9 UNC
        // shares (`\\wsl.localhost\...` / `\\wsl$\...`) — it triggers MUP / Plan 9 / AV UNC stalls!
        let low = repaired_str.to_ascii_lowercase();
        if low.starts_with(r"\\wsl.localhost\") || low.starts_with(r"\\wsl$\") {
            let trimmed_unc = if repaired_str.len() > 16 {
                repaired_str.trim_end_matches('\\').to_string()
            } else {
                repaired_str
            };
            return PathBuf::from(trimmed_unc);
        }

        let repaired = PathBuf::from(&repaired_str);
        let canonical = repaired.canonicalize().unwrap_or(repaired);
        let s = canonical.to_string_lossy();
        if let Some(unc_tail) = s.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{}", unc_tail));
        }
        if let Some(stripped) = s.strip_prefix(r"\\?\") {
            return PathBuf::from(stripped);
        }
        return canonical;
    }
    #[cfg(not(windows))]
    {
        path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
    }
}

pub fn escape_html_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn normalize_rel_path(root: &Path, full: &Path) -> String {
    if let Ok(rel) = full.strip_prefix(root) {
        return rel.to_string_lossy().replace('\\', "/");
    }
    #[cfg(windows)]
    {
        let r_str = root.to_string_lossy().replace('\\', "/");
        let r_trim = r_str.trim_end_matches('/');
        let f_str = full.to_string_lossy().replace('\\', "/");
        if f_str.len() > r_trim.len()
            && f_str[..r_trim.len()].eq_ignore_ascii_case(r_trim)
            && f_str.as_bytes().get(r_trim.len()) == Some(&b'/')
        {
            return f_str[r_trim.len() + 1..].to_string();
        }
    }
    full.to_string_lossy().replace('\\', "/")
}

pub fn is_markdown_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown")
}

pub fn path_is_strict_ancestor(ancestor: &Path, descendant: &Path) -> bool {
    if ancestor == descendant {
        return false;
    }
    if let Ok(rel) = descendant.strip_prefix(ancestor) {
        return !rel.as_os_str().is_empty();
    }
    #[cfg(windows)]
    {
        let a_str = ancestor.to_string_lossy().replace('\\', "/");
        let a_trim = a_str.trim_end_matches('/');
        let d_str = descendant.to_string_lossy().replace('\\', "/");
        let d_trim = d_str.trim_end_matches('/');
        if d_trim.len() > a_trim.len()
            && d_trim[..a_trim.len()].eq_ignore_ascii_case(a_trim)
            && d_trim.as_bytes().get(a_trim.len()) == Some(&b'/')
        {
            return true;
        }
    }
    false
}

pub fn is_within_workspace(root_dir: &Path, candidate: &Path) -> bool {
    if root_dir == candidate {
        return true;
    }
    #[cfg(windows)]
    {
        let r = root_dir.to_string_lossy().replace('\\', "/");
        let c = candidate.to_string_lossy().replace('\\', "/");
        if r.trim_end_matches('/').eq_ignore_ascii_case(c.trim_end_matches('/')) {
            return true;
        }
    }
    path_is_strict_ancestor(root_dir, candidate)
}

fn paths_match(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    #[cfg(windows)]
    {
        let sa = a.to_string_lossy().replace('\\', "/");
        let sb = b.to_string_lossy().replace('\\', "/");
        if sa.eq_ignore_ascii_case(&sb) {
            return true;
        }
    }
    false
}

pub fn render_file_li(f: &FileEntry, active_file_path: &str, show_rel_prefix: bool) -> String {
    let is_current = !active_file_path.is_empty()
        && (f.full_path == active_file_path
            || paths_match(Path::new(&f.full_path), Path::new(active_file_path)));
    let cur_cls = if is_current { " is-current" } else { "" };
    let encoded = urlencoding::encode(&f.full_path);

    let label_inner = if show_rel_prefix {
        match f.rel_path.rsplit_once('/') {
            Some((parent, leaf)) => format!(
                r#"<span class="mdv-folder-prefix">{}/</span><span class="mdv-file-name">{}</span>"#,
                escape_html_attr(parent),
                escape_html_attr(leaf)
            ),
            None => format!(r#"<span class="mdv-file-name">{}</span>"#, escape_html_attr(&f.name)),
        }
    } else {
        format!(r#"<span class="mdv-file-name">{}</span>"#, escape_html_attr(&f.name))
    };

    format!(
        r#"<li class="mdv-file-item{cur}" data-file-path="{full}" data-rel-path="{rel_lower}">
  <a href="/?file={encoded}" data-md-link title="{rel} (Alt+Clic abrir en nuevo Split)">
    <svg class="mdv-file-icon" viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round"><path d="M9.5 1.75H4.25c-.69 0-1.25.56-1.25 1.25v10c0 .69.56 1.25 1.25 1.25h7.5c.69 0 1.25-.56 1.25-1.25V5.25L9.5 1.75Z"/><path d="M9.25 1.75V5.5H13"/></svg>
    <span class="mdv-file-label">{label_inner}</span>
  </a>
  <button type="button" class="mdv-open-split-btn" data-open-in-split="{full}" title="Abrir en nuevo Split">
    <svg viewBox="0 0 16 16" width="12" height="12" fill="currentColor"><path d="M1.75 1h12.5c.966 0 1.75.784 1.75 1.75v10.5A1.75 1.75 0 0 1 14.25 15H1.75A1.75 1.75 0 0 1 0 13.25V2.75C0 1.784.784 1 1.75 1ZM1.5 2.75v10.5c0 .138.112.25.25.25h5.75v-11H1.75a.25.25 0 0 0-.25.25Zm7.25 10.75h5.5a.25.25 0 0 0 .25-.25V2.75a.25.25 0 0 0-.25-.25h-5.5Z"/></svg>
  </button>
</li>"#,
        cur = cur_cls,
        full = escape_html_attr(&f.full_path),
        rel_lower = escape_html_attr(&f.rel_path.to_lowercase()),
        encoded = encoded,
        rel = escape_html_attr(&f.rel_path),
        label_inner = label_inner,
    )
}

fn read_single_directory(root_dir: &Path, target_dir: &Path) -> (Vec<DirEntryItem>, Vec<FileEntry>) {
    let mut subdirs: Vec<DirEntryItem> = Vec::new();
    let mut md_files: Vec<FileEntry> = Vec::new();

    let Ok(read_dir) = fs::read_dir(target_dir) else {
        return (subdirs, md_files);
    };

    for entry in read_dir.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();

        if file_type.is_dir() {
            if is_ignored_dir_name(&name) {
                continue;
            }
            subdirs.push(DirEntryItem {
                rel_path: normalize_rel_path(root_dir, &path),
                name,
                full_path: path,
            });
        } else if file_type.is_file() {
            if is_markdown_file(&name) {
                md_files.push(FileEntry {
                    rel_path: normalize_rel_path(root_dir, &path),
                    full_path: path.to_string_lossy().to_string(),
                    name,
                });
            }
        } else if file_type.is_symlink() {
            if is_markdown_file(&name) && path.is_file() {
                md_files.push(FileEntry {
                    rel_path: normalize_rel_path(root_dir, &path),
                    full_path: path.to_string_lossy().to_string(),
                    name,
                });
            } else if !is_ignored_dir_name(&name) && path.is_dir() {
                subdirs.push(DirEntryItem {
                    rel_path: normalize_rel_path(root_dir, &path),
                    name,
                    full_path: path,
                });
            }
        }
    }

    // Sort regular folders first, then hidden dot-folders, both case-insensitively
    subdirs.sort_by(|a, b| {
        let a_dot = a.name.starts_with('.');
        let b_dot = b.name.starts_with('.');
        a_dot
            .cmp(&b_dot)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    md_files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    (subdirs, md_files)
}

static HAS_MD_CACHE: OnceLock<Mutex<HashMap<PathBuf, (Instant, bool)>>> = OnceLock::new();
const HAS_MD_CACHE_TTL: Duration = Duration::from_secs(60);

fn has_md_cache() -> &'static Mutex<HashMap<PathBuf, (Instant, bool)>> {
    HAS_MD_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn clear_markdown_dir_cache() {
    if let Ok(mut map) = has_md_cache().lock() {
        map.clear();
    }
}

fn cache_lookup_has_md(dir: &Path) -> Option<bool> {
    let guard = has_md_cache().lock().ok()?;
    let (ts, val) = guard.get(dir)?;
    if ts.elapsed() <= HAS_MD_CACHE_TTL {
        Some(*val)
    } else {
        None
    }
}

fn cache_store_positive_chain(start_dir: &Path, found_in_dir: &Path) {
    let Ok(mut map) = has_md_cache().lock() else {
        return;
    };
    if map.len() > 8_192 {
        map.clear();
    }
    let now = Instant::now();
    let mut cur = found_in_dir;
    loop {
        map.insert(cur.to_path_buf(), (now, true));
        if paths_match(cur, start_dir) {
            break;
        }
        match cur.parent() {
            Some(p) if !p.as_os_str().is_empty() => cur = p,
            _ => break,
        }
    }
    map.insert(start_dir.to_path_buf(), (now, true));
}

fn cache_store_negative(dir: &Path) {
    let Ok(mut map) = has_md_cache().lock() else {
        return;
    };
    if map.len() > 8_192 {
        map.clear();
    }
    map.insert(dir.to_path_buf(), (Instant::now(), false));
}

/// Short-circuiting BFS check: returns `true` the instant ANY `.md`/`.markdown` file is found
/// inside `start_dir` or its non-ignored descendants, and `false` if none exist.
fn probe_dir_contains_markdown(start_dir: &Path) -> bool {
    use std::collections::VecDeque;

    if let Some(cached) = cache_lookup_has_md(start_dir) {
        return cached;
    }

    const MAX_PROBE_DEPTH: usize = 8;
    const MAX_PROBE_ENTRIES: usize = 6_000;

    let mut visited_entries: usize = 0;
    let mut seen_symlinks: HashSet<PathBuf> = HashSet::new();
    let mut queue: VecDeque<(PathBuf, usize)> = VecDeque::new();
    queue.push_back((start_dir.to_path_buf(), 0));

    while let Some((cur_dir, depth)) = queue.pop_front() {
        if depth > MAX_PROBE_DEPTH || visited_entries >= MAX_PROBE_ENTRIES {
            break;
        }
        if depth > 0 {
            if let Some(true) = cache_lookup_has_md(&cur_dir) {
                cache_store_positive_chain(start_dir, &cur_dir);
                return true;
            }
        }

        let Ok(read_dir) = fs::read_dir(&cur_dir) else {
            continue;
        };

        let mut next_dirs: Vec<(String, PathBuf)> = Vec::new();
        for entry in read_dir.flatten() {
            visited_entries += 1;
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            let name = entry.file_name().to_string_lossy().to_string();
            let path = entry.path();

            if ft.is_file() {
                if is_markdown_file(&name) {
                    cache_store_positive_chain(start_dir, &cur_dir);
                    return true;
                }
            } else if ft.is_dir() {
                if !is_ignored_dir_name(&name) && depth < MAX_PROBE_DEPTH {
                    next_dirs.push((name, path));
                }
            } else if ft.is_symlink() {
                if is_markdown_file(&name) && path.is_file() {
                    cache_store_positive_chain(start_dir, &cur_dir);
                    return true;
                } else if depth <= 2 && !is_ignored_dir_name(&name) && path.is_dir() {
                    let canon = clean_canonical_path(&path);
                    if seen_symlinks.insert(canon) {
                        next_dirs.push((name, path));
                    }
                }
            }

            if visited_entries >= MAX_PROBE_ENTRIES {
                break;
            }
        }

        if depth < MAX_PROBE_DEPTH && visited_entries < MAX_PROBE_ENTRIES && !next_dirs.is_empty() {
            // Check doc-likely folders first, then regular folders, then dot-folders
            next_dirs.sort_by(|a, b| {
                let rank = |s: &str| -> u8 {
                    if s.eq_ignore_ascii_case("docs") || s.eq_ignore_ascii_case("doc") {
                        0
                    } else if !s.starts_with('.') {
                        1
                    } else {
                        2
                    }
                };
                rank(&a.0)
                    .cmp(&rank(&b.0))
                    .then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase()))
            });
            for (_n, p) in next_dirs {
                queue.push_back((p, depth + 1));
            }
        }
    }

    cache_store_negative(start_dir);
    false
}

/// Filters immediate subdirectories in parallel so folders with zero Markdown files anywhere inside
/// them are omitted without blocking on sequential 9P / filesystem round-trips.
fn filter_dirs_with_markdown(subdirs: Vec<DirEntryItem>) -> Vec<DirEntryItem> {
    let len = subdirs.len();
    if len == 0 {
        return subdirs;
    }
    if len == 1 {
        return if probe_dir_contains_markdown(&subdirs[0].full_path) {
            subdirs
        } else {
            Vec::new()
        };
    }

    let results: Vec<AtomicBool> = (0..len).map(|_| AtomicBool::new(false)).collect();
    let next_idx = AtomicUsize::new(0);
    let workers = len.min(6);

    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| loop {
                let idx = next_idx.fetch_add(1, Ordering::Relaxed);
                if idx >= len {
                    break;
                }
                let has_md = probe_dir_contains_markdown(&subdirs[idx].full_path);
                results[idx].store(has_md, Ordering::Relaxed);
            });
        }
    });

    subdirs
        .into_iter()
        .enumerate()
        .filter_map(|(i, item)| results[i].load(Ordering::Relaxed).then_some(item))
        .collect()
}

/// Fast single-level directory listing for the lazy folder explorer.
/// Only reads `target_dir` itself (plus direct ancestor chain of `active_file` when `expand_active_ancestors` is true),
/// and hides subdirectories that contain zero `.md` files in their descendants.
pub fn list_directory_html(
    root_dir: &Path,
    target_dir: &Path,
    active_file: Option<&Path>,
    expand_active_ancestors: bool,
) -> DirectoryListing {
    list_directory_html_inner(root_dir, target_dir, active_file, expand_active_ancestors, 0)
}

fn list_directory_html_inner(
    root_dir: &Path,
    target_dir: &Path,
    active_file: Option<&Path>,
    expand_active_ancestors: bool,
    depth: usize,
) -> DirectoryListing {
    let (raw_subdirs, md_files) = read_single_directory(root_dir, target_dir);
    let subdirs = filter_dirs_with_markdown(raw_subdirs);
    let dir_count = subdirs.len();
    let file_count = md_files.len();
    let active_str = active_file
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();

    if dir_count == 0 && file_count == 0 {
        let msg = if paths_match(root_dir, target_dir) {
            "Sin carpetas ni archivos .md"
        } else {
            "Sin subcarpetas ni archivos .md"
        };
        return DirectoryListing {
            dir_count: 0,
            file_count: 0,
            html: format!(r#"<li class="mdv-tree-empty">{}</li>"#, msg),
        };
    }

    let mut out = String::new();

    for d in &subdirs {
        let should_expand = expand_active_ancestors
            && depth < 10
            && active_file
                .map(|af| path_is_strict_ancestor(&d.full_path, af))
                .unwrap_or(false);

        let (count_html, inner_html) = if should_expand {
            let child = list_directory_html_inner(
                root_dir,
                &d.full_path,
                active_file,
                true,
                depth + 1,
            );
            (
                format!(
                    r#"<span class="mdv-folder-count">{}</span>"#,
                    child.total_entries()
                ),
                child.html,
            )
        } else {
            (
                r#"<span class="mdv-folder-count" hidden></span>"#.to_string(),
                String::new(),
            )
        };

        let full_str = d.full_path.to_string_lossy();
        out.push_str(&render_folder_li(
            &d.name,
            &d.rel_path,
            &full_str,
            should_expand,
            &count_html,
            &inner_html,
        ));
    }

    for f in &md_files {
        out.push_str(&render_file_li(f, &active_str, false));
    }

    DirectoryListing {
        dir_count,
        file_count,
        html: out,
    }
}

pub fn render_folder_li(
    name: &str,
    rel_path: &str,
    full_path: &str,
    is_open: bool,
    count_html: &str,
    inner_html: &str,
) -> String {
    let (prefix_html, leaf_name) = match rel_path.rsplit_once('/') {
        Some((parent, leaf)) => (
            format!(
                r#"<span class="mdv-folder-prefix">{}/</span>"#,
                escape_html_attr(parent)
            ),
            escape_html_attr(leaf),
        ),
        None => (String::new(), escape_html_attr(name)),
    };
    let open_attr = if is_open { " open" } else { "" };
    let loaded_attr = if is_open { "1" } else { "0" };

    format!(
        r#"<li class="mdv-tree-dir" data-dir-path="{rel}" data-dir-full="{full}">
  <details class="mdv-folder-details"{open} data-dir-full="{full}" data-dir-rel="{rel}" data-loaded="{loaded}">
    <summary class="mdv-folder-summary" title="{rel}">
      <svg class="mdv-chevron" viewBox="0 0 16 16" width="11" height="11" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 4 4 4-4 4"/></svg>
      <svg class="mdv-folder-icon" viewBox="0 0 16 16" width="12" height="12" fill="currentColor"><path d="M1.75 2.5A1.75 1.75 0 0 0 0 4.25v7.5C0 12.716.784 13.5 1.75 13.5h12.5A1.75 1.75 0 0 0 16 11.75v-6A1.75 1.75 0 0 0 14.25 4H8.41a.25.25 0 0 1-.177-.073L6.94 2.634A1.75 1.75 0 0 0 5.703 2.5H1.75Z"/></svg>
      <span class="mdv-folder-path">{prefix}<span class="mdv-folder-leaf">{leaf}</span></span>
      {count_html}
    </summary>
    <ul class="mdv-folder-children">{inner}</ul>
  </details>
</li>"#,
        rel = escape_html_attr(rel_path),
        full = escape_html_attr(full_path),
        open = open_attr,
        loaded = loaded_attr,
        prefix = prefix_html,
        leaf = leaf_name,
        count_html = count_html,
        inner = inner_html,
    )
}

/// Picks a default Markdown file in `root_dir` WITHOUT doing a deep recursive directory walk.
/// Checks root-level `README.md`, then any root-level `.md`, then `docs/README.md`.
pub fn pick_shallow_default_markdown_file(root_dir: &Path) -> Option<PathBuf> {
    let (_subdirs, md_files) = read_single_directory(root_dir, root_dir);
    if let Some(readme) = md_files.iter().find(|f| {
        f.name.eq_ignore_ascii_case("readme.md") || f.name.eq_ignore_ascii_case("readme.markdown")
    }) {
        return Some(PathBuf::from(&readme.full_path));
    }
    if let Some(first_md) = md_files.first() {
        return Some(PathBuf::from(&first_md.full_path));
    }
    for rel in ["docs/README.md", "docs/readme.md"] {
        let candidate = root_dir.join(rel);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Lightweight shallow signature of `root_dir` (1 single `read_dir`, zero recursion) for live-reload watcher.
pub fn shallow_dir_signature(root_dir: &Path) -> u64 {
    use std::hash::{Hash, Hasher};
    let (subdirs, md_files) = read_single_directory(root_dir, root_dir);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    subdirs.len().hash(&mut hasher);
    for d in &subdirs {
        d.name.hash(&mut hasher);
    }
    md_files.len().hash(&mut hasher);
    for f in &md_files {
        f.name.hash(&mut hasher);
    }
    hasher.finish()
}

/// Bounded BFS search used ONLY when the user types in the quick filter (`Ctrl+P`).
pub fn search_markdown_files_html(
    root_dir: &Path,
    query: &str,
    active_file_path: &str,
    max_results: usize,
) -> (usize, String) {
    use std::collections::VecDeque;

    let q_low = query.trim().to_lowercase();
    if q_low.is_empty() {
        return (0, String::new());
    }

    let mut matches: Vec<FileEntry> = Vec::new();
    let mut visited_entries: usize = 0;
    const MAX_VISITED_ENTRIES: usize = 12_000;
    const MAX_DEPTH: usize = 6;

    let mut seen_symlink_dirs: HashSet<PathBuf> = HashSet::new();
    let mut queue: VecDeque<(PathBuf, usize)> = VecDeque::new();
    queue.push_back((root_dir.to_path_buf(), 0));

    while let Some((current_dir, depth)) = queue.pop_front() {
        if depth > MAX_DEPTH || matches.len() >= max_results || visited_entries >= MAX_VISITED_ENTRIES {
            break;
        }
        let Ok(read_dir) = fs::read_dir(&current_dir) else {
            continue;
        };

        let mut subdirs: Vec<(String, PathBuf)> = Vec::new();
        let mut md_files: Vec<(String, PathBuf)> = Vec::new();

        for entry in read_dir.flatten() {
            visited_entries += 1;
            if visited_entries > MAX_VISITED_ENTRIES {
                break;
            }
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            let name = entry.file_name().to_string_lossy().to_string();
            let path = entry.path();

            if file_type.is_dir() {
                if !is_ignored_dir_name(&name) {
                    subdirs.push((name, path));
                }
            } else if file_type.is_file() {
                if is_markdown_file(&name) {
                    md_files.push((name, path));
                }
            } else if file_type.is_symlink() {
                if is_markdown_file(&name) && path.is_file() {
                    md_files.push((name, path));
                } else if depth <= 2 && !is_ignored_dir_name(&name) && path.is_dir() {
                    let target = clean_canonical_path(&path);
                    if seen_symlink_dirs.insert(target) {
                        subdirs.push((name, path));
                    }
                }
            }
        }

        md_files.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
        for (f_name, f_path) in md_files {
            let rel_path = normalize_rel_path(root_dir, &f_path);
            if rel_path.to_lowercase().contains(&q_low) {
                matches.push(FileEntry {
                    name: f_name,
                    rel_path,
                    full_path: f_path.to_string_lossy().to_string(),
                });
                if matches.len() >= max_results {
                    break;
                }
            }
        }

        if depth < MAX_DEPTH && matches.len() < max_results && visited_entries < MAX_VISITED_ENTRIES {
            subdirs.sort_by(|a, b| {
                let a_dot = a.0.starts_with('.');
                let b_dot = b.0.starts_with('.');
                a_dot
                    .cmp(&b_dot)
                    .then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase()))
            });
            for (_d_name, d_path) in subdirs {
                queue.push_back((d_path, depth + 1));
            }
        }
    }

    if matches.is_empty() {
        return (
            0,
            r#"<li class="mdv-tree-empty">Sin coincidencias .md</li>"#.to_string(),
        );
    }

    let mut html = String::new();
    for f in &matches {
        html.push_str(&render_file_li(f, active_file_path, true));
    }
    (matches.len(), html)
}

// ----------------------------------------------------------------------------
// Índice plano de .md del workspace (buscador Alt+M con fuzzy search en el cliente)
// ----------------------------------------------------------------------------

const MD_INDEX_TTL: std::time::Duration = std::time::Duration::from_secs(20);
const MD_INDEX_MAX_FILES: usize = 6_000;
const MD_INDEX_MAX_VISITED: usize = 60_000;
const MD_INDEX_MAX_DEPTH: usize = 8;
const MD_INDEX_WORKERS: usize = 8;

/// Carpetas que no aportan al buscador: las de `is_ignored_dir_name` más cachés y datos de
/// aplicaciones que suelen colgar del home (en Windows/WSL recorrerlas es lo que más tarda).
/// `.claude` y `.gemini` se exploran aparte desde el modo Explorar.
fn is_index_noise_dir(name: &str) -> bool {
    if is_ignored_dir_name(name) {
        return true;
    }
    matches!(
        name.to_ascii_lowercase().as_str(),
        ".npm"
            | ".nvm"
            | ".local"
            | ".gradle"
            | ".m2"
            | ".pnpm-store"
            | ".yarn"
            | ".bun"
            | ".docker"
            | ".oh-my-zsh"
            | ".pyenv"
            | ".rbenv"
            | ".terraform"
            | ".claude"
            | ".gemini"
            | "appdata"
            | "library"
            | ".trash"
            | "snap"
            | "bower_components"
    )
}

struct MdIndexEntry {
    root: PathBuf,
    built_at: std::time::Instant,
    files: Vec<FileEntry>,
    truncated: bool,
    took_ms: u128,
}

static MD_INDEX_CACHE: std::sync::OnceLock<std::sync::Mutex<Option<MdIndexEntry>>> =
    std::sync::OnceLock::new();
static MD_INDEX_REFRESHING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub struct MdIndex {
    pub files: Vec<FileEntry>,
    pub truncated: bool,
    pub took_ms: u128,
}

fn build_and_store_md_index(root_dir: &Path) -> MdIndex {
    let started = std::time::Instant::now();
    let (files, truncated) = list_markdown_files(root_dir);
    let took_ms = started.elapsed().as_millis();
    let cache = MD_INDEX_CACHE.get_or_init(|| std::sync::Mutex::new(None));
    if let Ok(mut g) = cache.lock() {
        *g = Some(MdIndexEntry {
            root: root_dir.to_path_buf(),
            built_at: std::time::Instant::now(),
            files: files.clone(),
            truncated,
            took_ms,
        });
    }
    MdIndex {
        files,
        truncated,
        took_ms,
    }
}

/// Precalienta el índice (al iniciar y al cambiar de Home) para que Alt+M no espere al disco.
pub fn prewarm_markdown_index(root_dir: &Path) {
    let _ = build_and_store_md_index(root_dir);
}

/// Índice con "stale-while-revalidate": si ya hay uno de esta raíz se devuelve al instante
/// (aunque tenga más de 20 s) y, si está viejo, se refresca en segundo plano. Solo la primera
/// vez para una raíz espera al recorrido.
pub fn list_markdown_files_cached(root_dir: &Path) -> MdIndex {
    let cache = MD_INDEX_CACHE.get_or_init(|| std::sync::Mutex::new(None));
    let mut stale_hit: Option<MdIndex> = None;
    if let Ok(g) = cache.lock() {
        if let Some(e) = g.as_ref() {
            if e.root == root_dir {
                let hit = MdIndex {
                    files: e.files.clone(),
                    truncated: e.truncated,
                    took_ms: e.took_ms,
                };
                if e.built_at.elapsed() < MD_INDEX_TTL {
                    return hit;
                }
                stale_hit = Some(hit);
            }
        }
    }
    if let Some(hit) = stale_hit {
        use std::sync::atomic::Ordering;
        if MD_INDEX_REFRESHING
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            let root = root_dir.to_path_buf();
            std::thread::spawn(move || {
                let _ = build_and_store_md_index(&root);
                MD_INDEX_REFRESHING.store(false, Ordering::Release);
            });
        }
        return hit;
    }
    build_and_store_md_index(root_dir)
}

struct DirScan {
    files: Vec<FileEntry>,
    subdirs: Vec<(PathBuf, usize)>,
}

fn scan_dir_for_index(
    root_dir: &Path,
    dir: &Path,
    depth: usize,
    visited: &std::sync::atomic::AtomicUsize,
    seen_symlinks: &std::sync::Mutex<HashSet<PathBuf>>,
) -> DirScan {
    use std::sync::atomic::Ordering;
    let mut scan = DirScan {
        files: Vec::new(),
        subdirs: Vec::new(),
    };
    let Ok(read_dir) = fs::read_dir(dir) else {
        return scan;
    };
    for entry in read_dir.flatten() {
        if visited.fetch_add(1, Ordering::Relaxed) >= MD_INDEX_MAX_VISITED {
            break;
        }
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        let mut push_md = |path: PathBuf, name: String| {
            scan.files.push(FileEntry {
                rel_path: normalize_rel_path(root_dir, &path),
                full_path: path.to_string_lossy().to_string(),
                name,
            });
        };
        if ft.is_dir() {
            if depth < MD_INDEX_MAX_DEPTH && !is_index_noise_dir(&name) {
                scan.subdirs.push((path, depth + 1));
            }
        } else if ft.is_file() {
            if is_markdown_file(&name) {
                push_md(path, name);
            }
        } else if ft.is_symlink() {
            if is_markdown_file(&name) && path.is_file() {
                push_md(path, name);
            } else if depth <= 2 && depth < MD_INDEX_MAX_DEPTH && !is_index_noise_dir(&name) && path.is_dir() {
                let fresh = seen_symlinks
                    .lock()
                    .map(|mut g| g.insert(clean_canonical_path(&path)))
                    .unwrap_or(false);
                if fresh {
                    scan.subdirs.push((path, depth + 1));
                }
            }
        }
    }
    scan
}

/// Recorre `root_dir` por niveles, leyendo las carpetas de cada nivel en paralelo (en sistemas de
/// archivos lentos, como `\\wsl.localhost`, la latencia domina y esto la reparte entre hilos).
pub fn list_markdown_files(root_dir: &Path) -> (Vec<FileEntry>, bool) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let visited = AtomicUsize::new(0);
    let seen_symlinks: std::sync::Mutex<HashSet<PathBuf>> = std::sync::Mutex::new(HashSet::new());
    let mut out: Vec<FileEntry> = Vec::new();
    let mut truncated = false;
    let mut level: Vec<(PathBuf, usize)> = vec![(root_dir.to_path_buf(), 0)];

    while !level.is_empty() {
        let n = level.len();
        let slots: Vec<std::sync::Mutex<Option<DirScan>>> =
            (0..n).map(|_| std::sync::Mutex::new(None)).collect();
        let next_idx = AtomicUsize::new(0);
        let workers = n.min(MD_INDEX_WORKERS);
        std::thread::scope(|sc| {
            for _ in 0..workers {
                sc.spawn(|| loop {
                    let idx = next_idx.fetch_add(1, Ordering::Relaxed);
                    if idx >= n {
                        break;
                    }
                    let (dir, depth) = &level[idx];
                    let res = scan_dir_for_index(root_dir, dir, *depth, &visited, &seen_symlinks);
                    if let Ok(mut slot) = slots[idx].lock() {
                        *slot = Some(res);
                    }
                });
            }
        });
        let mut next: Vec<(PathBuf, usize)> = Vec::new();
        for slot in slots {
            if let Some(scan) = slot.into_inner().ok().flatten() {
                out.extend(scan.files);
                next.extend(scan.subdirs);
            }
        }
        if out.len() >= MD_INDEX_MAX_FILES {
            out.truncate(MD_INDEX_MAX_FILES);
            truncated = true;
            break;
        }
        if visited.load(Ordering::Relaxed) >= MD_INDEX_MAX_VISITED {
            truncated = true;
            break;
        }
        level = next;
    }
    (out, truncated)
}

fn contains_exact_task_code(haystack: &str, code_upper: &str) -> bool {
    let hay_up = haystack.to_ascii_uppercase();
    let bytes = hay_up.as_bytes();
    let needle = code_upper.as_bytes();
    if needle.is_empty() || bytes.len() < needle.len() {
        return false;
    }

    let mut start = 0usize;
    while let Some(rel_idx) = hay_up[start..].find(code_upper) {
        let idx = start + rel_idx;
        let end = idx + needle.len();
        let before_ok = idx == 0 || !bytes[idx - 1].is_ascii_alphanumeric();
        let after_ok = end == bytes.len() || !bytes[end].is_ascii_digit();
        if before_ok && after_ok {
            return true;
        }
        start = idx + 1;
    }
    false
}

fn resolve_wt_root_from_gitdir(git_worktrees_dir: &Path, gitdir_trimmed: &str) -> PathBuf {
    if gitdir_trimmed.starts_with('/') {
        if let Some((distro, _)) = crate::pty::parse_wsl_unc_path(git_worktrees_dir) {
            let trimmed_rel = gitdir_trimmed.trim_start_matches('/').replace('/', "\\");
            let unc_git = PathBuf::from(format!(r"\\wsl.localhost\{}\{}", distro, trimmed_rel));
            return unc_git.parent().map(Path::to_path_buf).unwrap_or(unc_git);
        }
    }
    Path::new(gitdir_trimmed)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(gitdir_trimmed))
}

fn inspect_git_worktrees_dir(
    git_worktrees_dir: &Path,
    repo_fallback: &str,
    codes_upper: &[String],
    out: &mut HashMap<String, Vec<(String, PathBuf)>>,
) {
    let Ok(entries) = fs::read_dir(git_worktrees_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let wt_meta_dir = entry.path();
        let Ok(gitdir_raw) = fs::read_to_string(wt_meta_dir.join("gitdir")) else {
            continue;
        };
        let trimmed = gitdir_raw.trim();
        let wt_root = resolve_wt_root_from_gitdir(git_worktrees_dir, trimmed);
        if !wt_root.is_dir() {
            continue;
        }
        let head_raw = fs::read_to_string(wt_meta_dir.join("HEAD")).unwrap_or_default();
        let wt_path_str = wt_root.to_string_lossy();

        let repo_name = if !repo_fallback.is_empty() {
            repo_fallback.to_string()
        } else {
            wt_root
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "worktree".to_string())
        };

        for code in codes_upper {
            if contains_exact_task_code(&wt_path_str, code)
                || contains_exact_task_code(head_raw.trim(), code)
            {
                out.entry(code.clone())
                    .or_default()
                    .push((repo_name.clone(), wt_root.clone()));
            }
        }
    }
}

fn is_shallow_wsl_unc_parent(p: &Path) -> bool {
    let norm = p.to_string_lossy().replace('\\', "/");
    let Some(rest) = norm
        .strip_prefix("//wsl.localhost/")
        .or_else(|| norm.strip_prefix("//wsl$/"))
    else {
        return false;
    };
    let parts: Vec<&str> = rest.split('/').filter(|s| !s.is_empty()).collect();
    // `<distro>` (len 1) or `<distro>/home` (len 2 when second is "home") — never scan 60 subdirs over Plan 9!
    parts.len() <= 1 || (parts.len() == 2 && parts[1].eq_ignore_ascii_case("home"))
}

fn is_user_home_root(p: &Path) -> bool {
    let canon = clean_canonical_path(p);
    if let Some(h) = dirs::home_dir() {
        if clean_canonical_path(&h) == canon {
            return true;
        }
    }
    let norm = canon.to_string_lossy().replace('\\', "/");
    let trimmed = norm.trim_end_matches('/');
    if let Some(rest) = trimmed
        .strip_prefix("//wsl.localhost/")
        .or_else(|| trimmed.strip_prefix("//wsl$/"))
    {
        let parts: Vec<&str> = rest.split('/').filter(|s| !s.is_empty()).collect();
        if (parts.len() == 3 && parts[1].eq_ignore_ascii_case("home"))
            || (parts.len() == 2 && parts[1].eq_ignore_ascii_case("root"))
        {
            return true;
        }
    }
    if let Some(rest) = trimmed
        .strip_prefix("/home/")
        .or_else(|| trimmed.strip_prefix("/Users/"))
    {
        if !rest.is_empty() && !rest.contains('/') {
            return true;
        }
    }
    if trimmed.len() >= 9 && trimmed.as_bytes()[1] == b':' {
        let after_drive = &trimmed[2..];
        if let Some(u) = after_drive
            .strip_prefix("/Users/")
            .or_else(|| after_drive.strip_prefix("/users/"))
        {
            if !u.is_empty() && !u.contains('/') {
                return true;
            }
        }
    }
    false
}

fn scan_main_repos_at_root(root: &Path) -> Vec<DiscoveredWorkspaceRepo> {
    if is_shallow_wsl_unc_parent(root) || is_user_home_root(root) || !root.is_dir() {
        return Vec::new();
    }
    let canon_root = clean_canonical_path(root);
    if canon_root.join(".git").is_dir() {
        let Some(name) = canon_root
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .filter(|s| !s.is_empty())
        else {
            return Vec::new();
        };
        let tasks_base_root = canon_root
            .parent()
            .filter(|par| !is_shallow_wsl_unc_parent(par) && par.parent().is_some())
            .map(clean_canonical_path)
            .unwrap_or_else(|| canon_root.clone());
        return vec![DiscoveredWorkspaceRepo {
            name,
            repo_dir: canon_root,
            tasks_base_root,
        }];
    }

    let mut repos = Vec::new();
    let mut seen_dirs = HashSet::new();
    if let Ok(entries) = fs::read_dir(&canon_root) {
        for entry in entries.flatten().take(300) {
            if !entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false) {
                continue;
            }
            let child_name = entry.file_name().to_string_lossy().to_string();
            if child_name.starts_with('.')
                || child_name.eq_ignore_ascii_case("work")
                || is_ignored_dir_name(&child_name)
            {
                continue;
            }
            let child_path = clean_canonical_path(&entry.path());
            if child_path.join(".git").is_dir() {
                if seen_dirs.insert(child_path.clone()) {
                    repos.push(DiscoveredWorkspaceRepo {
                        name: child_name,
                        repo_dir: child_path,
                        tasks_base_root: canon_root.clone(),
                    });
                }
            }
        }
    }
    repos.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    repos
}

pub fn discover_workspace_git_repos(
    workspace_dir: &Path,
    hint_cwd: Option<&Path>,
) -> Vec<DiscoveredWorkspaceRepo> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    let mut push_cand = |p: PathBuf| {
        if p.as_os_str().is_empty() {
            return;
        }
        if is_user_home_root(&p) {
            for sub in ["Fintree", "code", "projects", "repos", "dev"] {
                let candidate_sub = p.join(sub);
                if !candidates.contains(&candidate_sub) {
                    candidates.push(candidate_sub);
                }
            }
            return;
        }
        if !is_shallow_wsl_unc_parent(&p) && !candidates.contains(&p) {
            candidates.push(p);
        }
    };

    if let Some(hc) = hint_cwd {
        let s = hc.to_string_lossy();
        if !s.starts_with("instabox://") {
            push_cand(hc.to_path_buf());
            if !is_user_home_root(hc) {
                if let Some(par) = hc.parent() {
                    push_cand(par.to_path_buf());
                }
            }
        }
    }

    push_cand(workspace_dir.to_path_buf());
    if !is_user_home_root(workspace_dir) {
        if let Some(par) = workspace_dir.parent() {
            push_cand(par.to_path_buf());
        }
    }
    if let Some(home) = dirs::home_dir() {
        let ft = home.join("Fintree");
        if !candidates.contains(&ft) {
            candidates.push(ft);
        }
    }

    for cand in candidates {
        let found = scan_main_repos_at_root(&cand);
        if !found.is_empty() {
            return found;
        }
    }
    Vec::new()
}

type WorktreeCacheSlot = Option<(String, Instant, HashMap<String, Vec<TaskWorktreeInfo>>)>;

fn worktree_cache_mutex() -> &'static Mutex<WorktreeCacheSlot> {
    static WORKTREE_CACHE: OnceLock<Mutex<WorktreeCacheSlot>> = OnceLock::new();
    WORKTREE_CACHE.get_or_init(|| Mutex::new(None))
}

pub fn invalidate_worktree_cache() {
    if let Ok(mut g) = worktree_cache_mutex().lock() {
        *g = None;
    }
}

pub fn discover_worktrees_for_codes_opts(
    workspace_dir: &Path,
    hint_cwd: Option<&Path>,
    raw_codes: &[String],
    force_refresh: bool,
) -> HashMap<String, Vec<TaskWorktreeInfo>> {
    let mut codes_upper: Vec<String> = raw_codes
        .iter()
        .map(|c| c.trim().trim_start_matches('#').to_ascii_uppercase())
        .filter(|c| c.len() >= 2 && c.len() <= 48)
        .collect();
    codes_upper.sort();
    codes_upper.dedup();

    if codes_upper.is_empty() {
        return HashMap::new();
    }

    let hint_str = hint_cwd
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let cache_key = format!(
        "{}|{}||{}",
        workspace_dir.to_string_lossy(),
        hint_str,
        codes_upper.join(",")
    );
    let cache_mtx = worktree_cache_mutex();
    if !force_refresh {
        if let Ok(guard) = cache_mtx.lock() {
            if let Some((ref k, ts, ref cached)) = *guard {
                if k == &cache_key && ts.elapsed() < Duration::from_secs(4) {
                    return cached.clone();
                }
            }
        }
    }

    let workspace_repos = discover_workspace_git_repos(workspace_dir, hint_cwd);
    let repo_dir_by_lower: HashMap<String, PathBuf> = workspace_repos
        .iter()
        .map(|r| (r.name.to_lowercase(), r.repo_dir.clone()))
        .collect();

    let mut base_roots: Vec<PathBuf> = Vec::new();
    let mut push_root = |p: PathBuf| {
        if is_shallow_wsl_unc_parent(&p) || is_user_home_root(&p) {
            return;
        }
        let canon = clean_canonical_path(&p);
        if canon.is_dir() && !base_roots.contains(&canon) {
            base_roots.push(canon);
        }
    };

    if let Some(hc) = hint_cwd {
        if !hc.to_string_lossy().starts_with("instabox://") {
            push_root(hc.to_path_buf());
            if let Some(par) = hc.parent() {
                push_root(par.to_path_buf());
            }
        }
    }
    push_root(workspace_dir.to_path_buf());
    if let Some(parent) = workspace_dir.parent() {
        push_root(parent.to_path_buf());
    }
    for r in &workspace_repos {
        push_root(r.tasks_base_root.clone());
    }
    if let Some(home) = dirs::home_dir() {
        push_root(home.join("Fintree"));
    }

    let mut raw_matches: HashMap<String, Vec<(String, PathBuf)>> = HashMap::new();

    for root in &base_roots {
        // 1. Check `<root>/work/tasks/<TASK>*/worktrees/<repo>`
        let tasks_dir = root.join("work").join("tasks");
        if let Ok(task_entries) = fs::read_dir(&tasks_dir) {
            for t_entry in task_entries.flatten() {
                if !t_entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false) {
                    continue;
                }
                let folder_name = t_entry.file_name().to_string_lossy().to_string();
                let matching_codes: Vec<&String> = codes_upper
                    .iter()
                    .filter(|code| contains_exact_task_code(&folder_name, code))
                    .collect();
                if matching_codes.is_empty() {
                    continue;
                }

                let t_path = t_entry.path();
                let wt_container = t_path.join("worktrees");
                if let Ok(wt_entries) = fs::read_dir(&wt_container) {
                    for wt_entry in wt_entries.flatten() {
                        let p = wt_entry.path();
                        if p.is_dir() {
                            let repo_name = wt_entry.file_name().to_string_lossy().to_string();
                            for &code in &matching_codes {
                                raw_matches
                                    .entry(code.clone())
                                    .or_default()
                                    .push((repo_name.clone(), p.clone()));
                            }
                        }
                    }
                } else if let Ok(sub_entries) = fs::read_dir(&t_path) {
                    for sub_entry in sub_entries.flatten() {
                        let p = sub_entry.path();
                        if p.is_dir() && p.join(".git").exists() {
                            let repo_name = sub_entry.file_name().to_string_lossy().to_string();
                            for &code in &matching_codes {
                                raw_matches
                                    .entry(code.clone())
                                    .or_default()
                                    .push((repo_name.clone(), p.clone()));
                            }
                        }
                    }
                }
            }
        }

        // 2. Check `<root>/.git/worktrees/*` and `<root>/<repo>/.git/worktrees/*`
        let root_name = root
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let direct_wt = root.join(".git").join("worktrees");
        if direct_wt.is_dir() {
            inspect_git_worktrees_dir(&direct_wt, &root_name, &codes_upper, &mut raw_matches);
        }

        if let Ok(children) = fs::read_dir(root) {
            for child in children.flatten().take(60) {
                if !child.file_type().map(|ft| ft.is_dir()).unwrap_or(false) {
                    continue;
                }
                let child_name = child.file_name().to_string_lossy().to_string();
                if child_name.starts_with('.') || child_name == "work" {
                    continue;
                }
                let sub_wt = child.path().join(".git").join("worktrees");
                if sub_wt.is_dir() {
                    inspect_git_worktrees_dir(&sub_wt, &child_name, &codes_upper, &mut raw_matches);
                }
            }
        }
    }

    let mut result: HashMap<String, Vec<TaskWorktreeInfo>> = HashMap::new();
    for code in &codes_upper {
        let mut seen_paths = HashSet::new();
        let mut seen_repos_lower = HashSet::new();
        let mut list = Vec::new();

        if let Some(items) = raw_matches.remove(code) {
            for (repo, path) in items {
                let canon = clean_canonical_path(&path);
                let path_str = canon.to_string_lossy().to_string();
                if seen_paths.insert(path_str.clone()) {
                    seen_repos_lower.insert(repo.to_lowercase());
                    let repo_path_str = repo_dir_by_lower
                        .get(&repo.to_lowercase())
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default();
                    list.push(TaskWorktreeInfo {
                        repo,
                        path: path_str,
                        repo_path: repo_path_str,
                        exists: true,
                    });
                }
            }
        }

        // Include candidate workspace repos that don't yet have a worktree for this task code
        for ws_repo in &workspace_repos {
            if seen_repos_lower.insert(ws_repo.name.to_lowercase()) {
                let planned = ws_repo
                    .tasks_base_root
                    .join("work")
                    .join("tasks")
                    .join(code)
                    .join("worktrees")
                    .join(&ws_repo.name);
                let already_exists = planned.join(".git").exists();
                list.push(TaskWorktreeInfo {
                    repo: ws_repo.name.clone(),
                    path: planned.to_string_lossy().to_string(),
                    repo_path: ws_repo.repo_dir.to_string_lossy().to_string(),
                    exists: already_exists,
                });
            }
        }

        if !list.is_empty() {
            list.sort_by(|a, b| a.repo.to_lowercase().cmp(&b.repo.to_lowercase()));
            result.insert(code.clone(), list);
        }
    }

    if let Ok(mut guard) = cache_mtx.lock() {
        *guard = Some((cache_key, Instant::now(), result.clone()));
    }

    result
}

fn new_git_cmd(repo_dir: &Path) -> std::process::Command {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C")
        .arg(repo_dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    cmd
}

fn create_worktree_native_git(
    repo_dir: &Path,
    target_wt_dir: &Path,
    code: &str,
) -> Result<(), String> {
    if target_wt_dir.join(".git").exists() {
        return Ok(());
    }
    if let Some(parent) = target_wt_dir.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear directorio padre del worktree: {}", e))?;
    }

    let _ = new_git_cmd(repo_dir).args(["worktree", "prune"]).output();

    // 1. Exact local branch `refs/heads/<CODE>`
    let exact_local_ok = new_git_cmd(repo_dir)
        .args(["show-ref", "--verify", "--quiet", &format!("refs/heads/{}", code)])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if exact_local_ok {
        let out = new_git_cmd(repo_dir)
            .arg("worktree")
            .arg("add")
            .arg(target_wt_dir)
            .arg(code)
            .output()
            .map_err(|e| format!("No se pudo ejecutar git worktree add: {}", e))?;
        if out.status.success() {
            return Ok(());
        }
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }

    // 2. Existing local branch ending with `/<CODE>` or matching `<CODE>` case-insensitively
    if let Ok(out) = new_git_cmd(repo_dir)
        .args(["for-each-ref", "--format=%(refname:short)", "refs/heads"])
        .output()
    {
        if out.status.success() {
            let code_low = code.to_ascii_lowercase();
            let suffix = format!("/{}", code_low);
            let stdout = String::from_utf8_lossy(&out.stdout);
            if let Some(existing_branch) = stdout.lines().map(str::trim).find(|b| {
                let bl = b.to_ascii_lowercase();
                bl == code_low || bl.ends_with(&suffix)
            }) {
                let add_out = new_git_cmd(repo_dir)
                    .arg("worktree")
                    .arg("add")
                    .arg(target_wt_dir)
                    .arg(existing_branch)
                    .output()
                    .map_err(|e| format!("No se pudo ejecutar git worktree add: {}", e))?;
                if add_out.status.success() {
                    return Ok(());
                }
                return Err(String::from_utf8_lossy(&add_out.stderr).trim().to_string());
            }
        }
    }

    // 3. Remote branch `origin/<CODE>`
    let remote_exact_ok = new_git_cmd(repo_dir)
        .args([
            "show-ref",
            "--verify",
            "--quiet",
            &format!("refs/remotes/origin/{}", code),
        ])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if remote_exact_ok {
        let out = new_git_cmd(repo_dir)
            .arg("worktree")
            .arg("add")
            .arg("-b")
            .arg(code)
            .arg(target_wt_dir)
            .arg(format!("origin/{}", code))
            .output()
            .map_err(|e| format!("No se pudo ejecutar git worktree add: {}", e))?;
        if out.status.success() {
            return Ok(());
        }
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }

    // 4. Create new branch `<CODE>` from default base ref
    let mut base_ref = String::new();
    if let Ok(sym) = new_git_cmd(repo_dir)
        .args(["symbolic-ref", "--quiet", "--short", "refs/remotes/origin/HEAD"])
        .output()
    {
        if sym.status.success() {
            base_ref = String::from_utf8_lossy(&sym.stdout).trim().to_string();
        }
    }
    if base_ref.is_empty() {
        for cand in [
            "origin/main",
            "origin/master",
            "origin/develop",
            "main",
            "master",
            "HEAD",
        ] {
            let ok = new_git_cmd(repo_dir)
                .args(["rev-parse", "--verify", "--quiet", cand])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if ok {
                base_ref = cand.to_string();
                break;
            }
        }
    }
    if base_ref.is_empty() {
        base_ref = "HEAD".to_string();
    }

    let out = new_git_cmd(repo_dir)
        .arg("worktree")
        .arg("add")
        .arg("-b")
        .arg(code)
        .arg(target_wt_dir)
        .arg(&base_ref)
        .output()
        .map_err(|e| format!("No se pudo ejecutar git worktree add: {}", e))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

#[cfg(windows)]
fn create_worktree_wsl_git(
    distro: &str,
    linux_repo_dir: &str,
    linux_target_wt: &str,
    code: &str,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const WSL_SCRIPT: &str = r#"set -e
code="$1"
target="$2"
if [ -e "$target/.git" ]; then
  exit 0
fi
mkdir -p "$(dirname "$target")"
git worktree prune >/dev/null 2>&1 || true
if git show-ref --verify --quiet "refs/heads/$code"; then
  git worktree add "$target" "$code"
  exit 0
fi
existing_local="$(git for-each-ref --format='%(refname:short)' refs/heads | grep -i -E "(^|/)${code}$" | head -n 1 || true)"
if [ -n "$existing_local" ]; then
  git worktree add "$target" "$existing_local"
  exit 0
fi
if git show-ref --verify --quiet "refs/remotes/origin/$code"; then
  git worktree add -b "$code" "$target" "origin/$code"
  exit 0
fi
base_ref="$(git symbolic-ref --quiet --short refs/remotes/origin/HEAD 2>/dev/null || true)"
if [ -z "$base_ref" ]; then
  for cand in origin/main origin/master origin/develop main master HEAD; do
    if git rev-parse --verify --quiet "$cand" >/dev/null 2>&1; then
      base_ref="$cand"
      break
    fi
  done
fi
git worktree add -b "$code" "$target" "${base_ref:-HEAD}"
"#;

    let wsl_exe = if Path::new(r"C:\Windows\System32\wsl.exe").is_file() {
        r"C:\Windows\System32\wsl.exe"
    } else {
        "wsl.exe"
    };
    let out = std::process::Command::new(wsl_exe)
        .args([
            "-d",
            distro,
            "--cd",
            linux_repo_dir,
            "--",
            "sh",
            "-c",
            WSL_SCRIPT,
            "--",
            code,
            linux_target_wt,
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .creation_flags(0x08000000)
        .output()
        .map_err(|e| format!("No se pudo ejecutar git en WSL ({}): {}", distro, e))?;

    if out.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Err(if !stderr.is_empty() { stderr } else { stdout })
    }
}

pub fn ensure_task_worktree(
    workspace_dir: &Path,
    hint_cwd: Option<&Path>,
    raw_code: &str,
    raw_repo: &str,
    hint_repo_path: Option<&Path>,
) -> Result<EnsureTaskWorktreeOutcome, String> {
    let code = raw_code.trim().trim_start_matches('#').to_ascii_uppercase();
    if code.len() < 2
        || code.len() > 48
        || !code
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("Código de tarea inválido para crear worktree".to_string());
    }

    let repo_req = raw_repo.trim();
    if repo_req.is_empty()
        || repo_req.len() > 80
        || repo_req.contains('/')
        || repo_req.contains('\\')
        || repo_req == "."
        || repo_req == ".."
    {
        return Err("Nombre de repositorio inválido".to_string());
    }

    // 1. Idempotency check: if worktree for (code, repo) already exists, do nothing!
    let fresh = discover_worktrees_for_codes_opts(
        workspace_dir,
        hint_cwd,
        std::slice::from_ref(&code),
        true,
    );
    if let Some(items) = fresh.get(&code) {
        if let Some(existing) = items
            .iter()
            .find(|it| it.exists && it.repo.eq_ignore_ascii_case(repo_req))
        {
            if Path::new(&existing.path).is_dir() {
                return Ok(EnsureTaskWorktreeOutcome {
                    repo: existing.repo.clone(),
                    path: existing.path.clone(),
                    created: false,
                });
            }
        }
    }

    // 2. Resolve source git repository and target `<base>/work/tasks/<CODE>/worktrees/<repo>`
    let discovered = discover_workspace_git_repos(workspace_dir, hint_cwd);
    let resolved_repo = discovered
        .into_iter()
        .find(|r| r.name.eq_ignore_ascii_case(repo_req))
        .or_else(|| {
            let hp = hint_repo_path?;
            let canon_hp = clean_canonical_path(hp);
            if !canon_hp.join(".git").is_dir() {
                return None;
            }
            let name = canon_hp
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| repo_req.to_string());
            let tasks_base_root = canon_hp
                .parent()
                .filter(|par| !is_shallow_wsl_unc_parent(par) && par.parent().is_some())
                .map(clean_canonical_path)
                .unwrap_or_else(|| canon_hp.clone());
            Some(DiscoveredWorkspaceRepo {
                name,
                repo_dir: canon_hp,
                tasks_base_root,
            })
        })
        .ok_or_else(|| {
            format!(
                "No se encontró el repositorio Git '{}' en el workspace actual",
                repo_req
            )
        })?;

    let target_wt_dir = resolved_repo
        .tasks_base_root
        .join("work")
        .join("tasks")
        .join(&code)
        .join("worktrees")
        .join(&resolved_repo.name);

    if target_wt_dir.join(".git").exists() {
        return Ok(EnsureTaskWorktreeOutcome {
            repo: resolved_repo.name,
            path: clean_canonical_path(&target_wt_dir)
                .to_string_lossy()
                .to_string(),
            created: false,
        });
    }

    #[cfg(windows)]
    let add_res = if let Some((distro, linux_repo_dir)) =
        crate::pty::parse_wsl_unc_path(&resolved_repo.repo_dir)
    {
        let (_, linux_target_wt) = crate::pty::parse_wsl_unc_path(&target_wt_dir)
            .ok_or_else(|| "Ruta destino UNC inválida para worktree WSL".to_string())?;
        create_worktree_wsl_git(&distro, &linux_repo_dir, &linux_target_wt, &code)
    } else {
        create_worktree_native_git(&resolved_repo.repo_dir, &target_wt_dir, &code)
    };

    #[cfg(not(windows))]
    let add_res = create_worktree_native_git(&resolved_repo.repo_dir, &target_wt_dir, &code);

    if let Err(err_msg) = add_res {
        // In case the branch was already checked out in a differently named worktree directory,
        // re-check fresh worktrees before failing!
        let retry = discover_worktrees_for_codes_opts(
            workspace_dir,
            hint_cwd,
            std::slice::from_ref(&code),
            true,
        );
        if let Some(existing) = retry
            .get(&code)
            .and_then(|v| v.iter().find(|it| it.exists && it.repo.eq_ignore_ascii_case(&resolved_repo.name)))
        {
            return Ok(EnsureTaskWorktreeOutcome {
                repo: existing.repo.clone(),
                path: existing.path.clone(),
                created: false,
            });
        }
        return Err(err_msg);
    }

    invalidate_worktree_cache();
    Ok(EnsureTaskWorktreeOutcome {
        repo: resolved_repo.name,
        path: clean_canonical_path(&target_wt_dir)
            .to_string_lossy()
            .to_string(),
        created: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_repos_and_creates_task_worktree_idempotently() {
        let tmp_base = std::env::temp_dir().join(format!(
            "mdv-wt-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let repo_a = tmp_base.join("repo-alpha");
        let repo_b = tmp_base.join("repo-beta");
        fs::create_dir_all(&repo_a).unwrap();
        fs::create_dir_all(&repo_b).unwrap();

        for r in [&repo_a, &repo_b] {
            assert!(new_git_cmd(r).arg("init").status().unwrap().success());
            let _ = new_git_cmd(r).args(["config", "user.email", "test@example.com"]).status();
            let _ = new_git_cmd(r).args(["config", "user.name", "Test"]).status();
            fs::write(r.join("README.md"), "# Test\n").unwrap();
            assert!(new_git_cmd(r).args(["add", "."]).status().unwrap().success());
            assert!(new_git_cmd(r)
                .args(["commit", "-m", "init"])
                .status()
                .unwrap()
                .success());
        }

        // 1. Both workspace repos appear immediately with `exists == false`
        let codes = vec!["DEV-777".to_string()];
        let initial = discover_worktrees_for_codes_opts(&tmp_base, None, &codes, true);
        let items = initial.get("DEV-777").expect("should return candidate repos");
        assert_eq!(items.len(), 2);
        assert!(items.iter().all(|it| !it.exists));

        // 2. First ensure creates the worktree (`created == true`)
        let first = ensure_task_worktree(&tmp_base, None, "DEV-777", "repo-alpha", None)
            .expect("first ensure should create worktree");
        assert!(first.created);
        assert!(Path::new(&first.path).join(".git").exists());

        // 3. Second ensure does nothing (`created == false`) and returns the exact same path
        let second = ensure_task_worktree(&tmp_base, None, "DEV-777", "repo-alpha", None)
            .expect("second ensure should be a no-op");
        assert!(!second.created);
        assert_eq!(second.path, first.path);

        let _ = fs::remove_dir_all(&tmp_base);
    }
}

#[cfg(test)]
mod md_index_tests {
    use super::*;

    #[test]
    fn lists_markdown_files_skipping_ignored_dirs() {
        let tmp = std::env::temp_dir().join(format!(
            "mdv-md-index-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        fs::create_dir_all(tmp.join("docs/deep/er")).unwrap();
        fs::create_dir_all(tmp.join("node_modules/x")).unwrap();
        fs::create_dir_all(tmp.join(".git")).unwrap();
        fs::create_dir_all(tmp.join(".npm/cache")).unwrap();
        fs::create_dir_all(tmp.join(".claude/plans")).unwrap();
        fs::write(tmp.join(".npm/cache/NOISE.md"), "#").unwrap();
        fs::write(tmp.join(".claude/plans/p.md"), "#").unwrap();
        fs::write(tmp.join("README.md"), "#").unwrap();
        fs::write(tmp.join("docs/PLAN.md"), "#").unwrap();
        fs::write(tmp.join("docs/deep/er/NOTE.markdown"), "#").unwrap();
        fs::write(tmp.join("docs/code.rs"), "x").unwrap();
        fs::write(tmp.join("node_modules/x/IGNORED.md"), "#").unwrap();
        fs::write(tmp.join(".git/INFO.md"), "#").unwrap();

        let (files, truncated) = list_markdown_files(&tmp);
        let mut rels: Vec<String> = files.iter().map(|f| f.rel_path.clone()).collect();
        rels.sort();
        assert_eq!(rels, vec!["README.md", "docs/PLAN.md", "docs/deep/er/NOTE.markdown"]);
        assert!(!truncated);
        assert!(files.iter().all(|f| f.full_path.contains("mdv-md-index-")));

        // La versión con caché devuelve lo mismo
        let cached = list_markdown_files_cached(&tmp);
        assert_eq!(cached.files.len(), 3);
        // Con caché fresca devuelve lo mismo sin volver a recorrer
        assert_eq!(list_markdown_files_cached(&tmp).files.len(), 3);
        let _ = fs::remove_dir_all(&tmp);
    }
}
