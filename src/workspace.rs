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
        let wt_root = Path::new(trimmed)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(trimmed));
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

pub fn discover_worktrees_for_codes(
    workspace_dir: &Path,
    raw_codes: &[String],
) -> HashMap<String, Vec<TaskWorktreeInfo>> {
    static WORKTREE_CACHE: std::sync::OnceLock<
         std::sync::Mutex< Option<(String, std::time::Instant, HashMap<String, Vec<TaskWorktreeInfo>>)>>,
    > = std::sync::OnceLock::new();

    let mut codes_upper: Vec<String> = raw_codes
        .iter()
        .map(|c| c.trim().trim_start_matches('#').to_ascii_uppercase())
        .filter(|c| c.len() >= 3 && c.len() <= 48)
        .collect();
    codes_upper.sort();
    codes_upper.dedup();

    if codes_upper.is_empty() {
        return HashMap::new();
    }

    let cache_key = format!(
        "{}||{}",
        workspace_dir.to_string_lossy(),
        codes_upper.join(",")
    );
    let cache_mtx = WORKTREE_CACHE.get_or_init(|| std::sync::Mutex::new(None));
    if let Ok(guard) = cache_mtx.lock() {
        if let Some((ref k, ts, ref cached)) = *guard {
            if k == &cache_key && ts.elapsed() < std::time::Duration::from_secs(4) {
                return cached.clone();
            }
        }
    }

    let mut base_roots: Vec<PathBuf> = Vec::new();
    let mut push_root = |p: PathBuf| {
        if is_shallow_wsl_unc_parent(&p) {
            return;
        }
        let canon = clean_canonical_path(&p);
        if canon.is_dir() && !base_roots.contains(&canon) {
            base_roots.push(canon);
        }
    };

    push_root(workspace_dir.to_path_buf());
    if let Some(parent) = workspace_dir.parent() {
        push_root(parent.to_path_buf());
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
    for (code, items) in raw_matches {
        let mut seen_paths = HashSet::new();
        let mut list = Vec::new();
        for (repo, path) in items {
            let canon = clean_canonical_path(&path);
            let path_str = canon.to_string_lossy().to_string();
            if seen_paths.insert(path_str.clone()) {
                list.push(TaskWorktreeInfo {
                    repo,
                    path: path_str,
                });
            }
        }
        if !list.is_empty() {
            list.sort_by(|a, b| a.repo.to_lowercase().cmp(&b.repo.to_lowercase()));
            result.insert(code, list);
        }
    }

    if let Ok(mut guard) = cache_mtx.lock() {
        *guard = Some((cache_key, std::time::Instant::now(), result.clone()));
    }

    result
}
