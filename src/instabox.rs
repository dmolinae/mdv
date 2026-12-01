use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use portable_pty::CommandBuilder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    mpsc, Arc, Mutex,
};
use std::time::{Duration, Instant};
use tokio::sync::broadcast;

use crate::workspace::{self, DirectoryListing, FileEntry};

pub const INSTABOX_URI_PREFIX: &str = "instabox://";

/// Self-contained Python 3 JSONL RPC + Live-Reload bridge executed over `instabox ssh <box> -- python3 -u -c ...`.
/// Uses only the Python 3 standard library (preinstalled on all Instabox Linux templates) and emits ZERO bytes
/// while idle so Instabox's 30-minute idle auto-pause continues working naturally when no `.md` files change.
pub const INLINE_BRIDGE_PY: &str = r#"
import base64, hashlib, json, os, sys, threading, time
from collections import deque

IGNORED_DIRS = {
    "node_modules", ".git", ".hg", ".svn", "target", "dist", "build", "out",
    "coverage", "vendor", "__pycache__", "venv", ".venv", ".next", ".nuxt",
    ".svelte-kit", ".turbo", ".cache", ".cargo", ".rustup", ".npm", ".npm-global",
    ".nvm", ".fnm", ".volta", ".bun", ".deno", ".pnpm-store", ".yarn", ".nuget",
    ".dotnet", ".gradle", ".m2", ".ivy2", ".sbt", ".conda", ".anaconda",
    "anaconda3", "miniconda3", ".pyenv", ".rbenv", ".asdf", ".mise", ".sdkman",
    ".opam", ".ghcup", ".elan", ".local", ".mozilla", ".thunderbird", ".pki",
    ".gnupg", ".ssh", ".dbus", ".gvfs", ".trash", "$recycle.bin",
    "system volume information", ".cursor-server", ".vscode-server",
    ".vscode-remote", ".antigravity-server", ".oh-my-zsh", "extensions",
    "cacheddata", "cachedextensionvsixs", "code cache", "gpucache",
    "dawnwebgpucache", "dawngraphitecache", "cache", "crashpad", "blob_storage",
    "session storage", "local storage", "indexeddb", "service worker",
    "shell-snapshots", "statsig", "telemetry", "appdata", "application data",
    "local settings", "cookies", "tmp", "log", "storage", "packs", "worktrees",
    ".worktrees", "dumps", "backups", "bundle", ".bundle", "bower_components",
    "postgres", "pgdata", ".terraform", ".direnv", ".mypy_cache", ".pytest_cache",
    ".ruff_cache", ".tox", ".parcel-cache", ".angular", "pictures", "videos", "music",
    ".system_generated"
}

HOME_DIR = os.path.realpath(os.path.expanduser("~"))
out_lock = threading.Lock()
state_lock = threading.Lock()

watched_root = None
watched_files = {}  # path -> sha1
has_md_cache = {}   # dir -> (ts, bool)
HAS_MD_TTL = 60.0

def emit(obj):
    line = json.dumps(obj, ensure_ascii=False) + "\n"
    with out_lock:
        sys.stdout.write(line)
        sys.stdout.flush()

def is_md(name):
    low = name.lower()
    return low.endswith(".md") or low.endswith(".markdown")

def expand_target(raw):
    s = (raw or "").strip()
    if not s or s == "~":
        return HOME_DIR
    if s.startswith("~/"):
        return os.path.normpath(os.path.join(HOME_DIR, s[2:]))
    if not s.startswith("/"):
        return os.path.normpath(os.path.join(HOME_DIR, s))
    return os.path.normpath(s)

def file_sha1(path):
    try:
        h = hashlib.sha1()
        with open(path, "rb") as f:
            while True:
                chunk = f.read(65536)
                if not chunk:
                    break
                h.update(chunk)
        return h.hexdigest()
    except Exception:
        return None

def norm_rel(root_dir, full_path):
    r = root_dir.rstrip("/")
    if not r:
        return full_path.lstrip("/")
    if full_path == r:
        return ""
    prefix = r + "/"
    if full_path.startswith(prefix):
        return full_path[len(prefix):]
    return full_path

def is_strict_ancestor(anc, desc):
    if not anc or not desc or anc == desc:
        return False
    prefix = anc.rstrip("/") + "/"
    return desc.startswith(prefix)

def read_single_dir(root_dir, target_dir):
    subdirs = []
    md_files = []
    try:
        with os.scandir(target_dir) as it:
            for entry in it:
                name = entry.name
                full = os.path.join(target_dir, name)
                try:
                    if entry.is_dir(follow_symlinks=False):
                        if name.lower() not in IGNORED_DIRS:
                            subdirs.append((name, norm_rel(root_dir, full), full))
                    elif entry.is_file(follow_symlinks=False):
                        if is_md(name):
                            md_files.append({"name": name, "rel_path": norm_rel(root_dir, full), "full_path": full})
                    elif entry.is_symlink():
                        if is_md(name) and os.path.isfile(full):
                            md_files.append({"name": name, "rel_path": norm_rel(root_dir, full), "full_path": full})
                        elif name.lower() not in IGNORED_DIRS and os.path.isdir(full):
                            subdirs.append((name, norm_rel(root_dir, full), full))
                except OSError:
                    continue
    except OSError:
        return ([], [])

    subdirs.sort(key=lambda x: (x[0].startswith("."), x[0].lower()))
    md_files.sort(key=lambda x: x["name"].lower())
    return (subdirs, md_files)

def probe_has_md(start_dir):
    now = time.monotonic()
    with state_lock:
        hit = has_md_cache.get(start_dir)
        if hit and (now - hit[0]) <= HAS_MD_TTL:
            return hit[1]

    max_depth = 8
    max_entries = 6000
    visited = 0
    seen_real = set()
    q = deque([(start_dir, 0)])

    def store_pos(found_dir):
        t = time.monotonic()
        with state_lock:
            if len(has_md_cache) > 8192:
                has_md_cache.clear()
            cur = found_dir
            while True:
                has_md_cache[cur] = (t, True)
                if cur == start_dir or cur == "/" or not cur:
                    break
                parent = os.path.dirname(cur)
                if parent == cur:
                    break
                cur = parent
            has_md_cache[start_dir] = (t, True)

    while q:
        cur_dir, depth = q.popleft()
        if depth > max_depth or visited >= max_entries:
            break
        if depth > 0:
            with state_lock:
                c = has_md_cache.get(cur_dir)
            if c and (now - c[0]) <= HAS_MD_TTL and c[1]:
                store_pos(cur_dir)
                return True
        try:
            next_dirs = []
            with os.scandir(cur_dir) as it:
                for entry in it:
                    visited += 1
                    name = entry.name
                    full = os.path.join(cur_dir, name)
                    try:
                        if entry.is_file(follow_symlinks=False):
                            if is_md(name):
                                store_pos(cur_dir)
                                return True
                        elif entry.is_dir(follow_symlinks=False):
                            if name.lower() not in IGNORED_DIRS and depth < max_depth:
                                next_dirs.append((name, full))
                        elif entry.is_symlink():
                            if is_md(name) and os.path.isfile(full):
                                store_pos(cur_dir)
                                return True
                            elif depth <= 2 and name.lower() not in IGNORED_DIRS and os.path.isdir(full):
                                rp = os.path.realpath(full)
                                if rp not in seen_real:
                                    seen_real.add(rp)
                                    next_dirs.append((name, full))
                    except OSError:
                        continue
                    if visited >= max_entries:
                        break
            if depth < max_depth and visited < max_entries and next_dirs:
                def rank(item):
                    low = item[0].lower()
                    r = 0 if low in ("docs", "doc") else (1 if not item[0].startswith(".") else 2)
                    return (r, low)
                next_dirs.sort(key=rank)
                for _, p in next_dirs:
                    q.append((p, depth + 1))
        except OSError:
            continue

    with state_lock:
        if len(has_md_cache) > 8192:
            has_md_cache.clear()
        has_md_cache[start_dir] = (time.monotonic(), False)
    return False

def build_tree(root_dir, target_dir, active_file, expand_ancestors, depth=0):
    raw_subdirs, md_files = read_single_dir(root_dir, target_dir)
    subdirs = [d for d in raw_subdirs if probe_has_md(d[2])]
    dir_nodes = []
    for (name, rel_p, full_p) in subdirs:
        should_expand = bool(expand_ancestors and depth < 10 and active_file and is_strict_ancestor(full_p, active_file))
        child = None
        if should_expand:
            child = build_tree(root_dir, full_p, active_file, True, depth + 1)
        dir_nodes.append({
            "name": name,
            "rel_path": rel_p,
            "full_path": full_p,
            "expanded": should_expand,
            "child": child,
        })
    return {
        "dir_count": len(dir_nodes),
        "file_count": len(md_files),
        "dirs": dir_nodes,
        "files": md_files,
    }

def pick_default_md(root_dir):
    _, md_files = read_single_dir(root_dir, root_dir)
    for f in md_files:
        if f["name"].lower() in ("readme.md", "readme.markdown"):
            return f["full_path"]
    if md_files:
        return md_files[0]["full_path"]
    for rel in ("docs/README.md", "docs/readme.md"):
        cand = os.path.join(root_dir, rel)
        if os.path.isfile(cand):
            return cand
    # For agent brain folders with no root README, pick newest root-level or 1-level .md if any
    best_md = None
    best_mtime = -1.0
    try:
        with os.scandir(root_dir) as it:
            for entry in it:
                if entry.is_dir(follow_symlinks=False) and entry.name.lower() not in IGNORED_DIRS:
                    sub = os.path.join(root_dir, entry.name)
                    try:
                        with os.scandir(sub) as sit:
                            for se in sit:
                                if se.is_file(follow_symlinks=False) and is_md(se.name):
                                    st = se.stat()
                                    if st.st_mtime > best_mtime:
                                        best_mtime = st.st_mtime
                                        best_md = os.path.join(sub, se.name)
                    except OSError:
                        pass
    except OSError:
        pass
    return best_md

def shallow_sig(root_dir):
    subdirs, md_files = read_single_dir(root_dir, root_dir)
    return (tuple(d[0] for d in subdirs), tuple(f["name"] for f in md_files))

def search_md_bfs(root_dir, query, max_results):
    q_low = (query or "").strip().lower()
    if not q_low:
        return []
    matches = []
    visited = 0
    max_visited = 12000
    max_depth = 6
    seen_real = set()
    queue = deque([(root_dir, 0)])

    while queue:
        cur_dir, depth = queue.popleft()
        if depth > max_depth or len(matches) >= max_results or visited >= max_visited:
            break
        try:
            subdirs = []
            md_files = []
            with os.scandir(cur_dir) as it:
                for entry in it:
                    visited += 1
                    if visited > max_visited:
                        break
                    name = entry.name
                    full = os.path.join(cur_dir, name)
                    try:
                        if entry.is_dir(follow_symlinks=False):
                            if name.lower() not in IGNORED_DIRS:
                                subdirs.append((name, full))
                        elif entry.is_file(follow_symlinks=False):
                            if is_md(name):
                                md_files.append((name, full))
                        elif entry.is_symlink():
                            if is_md(name) and os.path.isfile(full):
                                md_files.append((name, full))
                            elif depth <= 2 and name.lower() not in IGNORED_DIRS and os.path.isdir(full):
                                rp = os.path.realpath(full)
                                if rp not in seen_real:
                                    seen_real.add(rp)
                                    subdirs.append((name, full))
                    except OSError:
                        continue
            md_files.sort(key=lambda x: x[0].lower())
            for f_name, f_path in md_files:
                rel = norm_rel(root_dir, f_path)
                if q_low in rel.lower():
                    matches.append({"name": f_name, "rel_path": rel, "full_path": f_path})
                    if len(matches) >= max_results:
                        break
            if depth < max_depth and len(matches) < max_results and visited < max_visited:
                subdirs.sort(key=lambda x: (x[0].startswith("."), x[0].lower()))
                for _, d_path in subdirs:
                    queue.append((d_path, depth + 1))
        except OSError:
            continue
    return matches

def discover_shortcuts():
    items = []
    seen = set()
    def add_dir(label, path, kind):
        rp = os.path.normpath(path)
        if rp not in seen and os.path.isdir(rp):
            seen.add(rp)
            items.append({"label": label, "path": rp, "kind": kind})

    brain = os.path.join(HOME_DIR, ".gemini", "antigravity-cli", "brain")
    if os.path.isdir(brain):
        add_dir("Artifacts Agentes (brain)", brain, "brain")
        try:
            convs = []
            with os.scandir(brain) as it:
                for e in it:
                    if e.is_dir(follow_symlinks=False) and not e.name.startswith("."):
                        p = os.path.join(brain, e.name)
                        has_top_md = False
                        try:
                            with os.scandir(p) as sit:
                                for se in sit:
                                    if se.is_file(follow_symlinks=False) and is_md(se.name):
                                        has_top_md = True
                                        break
                        except OSError:
                            pass
                        if has_top_md:
                            convs.append((e.stat().st_mtime, e.name, p))
            convs.sort(reverse=True)
            for _, cname, cpath in convs[:4]:
                short_id = cname[:8]
                add_dir(f"Sesión {short_id}…", cpath, "brain-session")
        except OSError:
            pass

    for base_label, base_dir in [("~/code", os.path.join(HOME_DIR, "code")), ("/data/workspace", "/data/workspace")]:
        if os.path.isdir(base_dir):
            add_dir(base_label, base_dir, "workspace")
            try:
                children = []
                with os.scandir(base_dir) as it:
                    for e in it:
                        if e.is_dir(follow_symlinks=False) and not e.name.startswith("."):
                            children.append((e.name.lower(), e.name, os.path.join(base_dir, e.name)))
                children.sort()
                for _, cname, cpath in children[:16]:
                    add_dir(cname, cpath, "repo")
            except OSError:
                pass

    add_dir("Home (~)", HOME_DIR, "home")
    return items

def watcher_loop():
    last_root = None
    last_sig = None
    tick = 0
    while True:
        time.sleep(0.5)
        with state_lock:
            cur_root = watched_root
            files_snap = list(watched_files.items())
        if not cur_root and not files_snap:
            continue
        for fpath, prev_sha in files_snap:
            new_sha = file_sha1(fpath)
            if new_sha and new_sha != prev_sha:
                with state_lock:
                    if fpath in watched_files:
                        watched_files[fpath] = new_sha
                emit({"push": "reload", "path": fpath, "reason": "content"})
        if cur_root:
            if cur_root != last_root:
                last_root = cur_root
                last_sig = None
            tick += 1
            if last_sig is None or (tick % 9 == 0):
                sig = shallow_sig(cur_root)
                if last_sig is not None and sig != last_sig:
                    with state_lock:
                        has_md_cache.clear()
                    emit({"push": "reload", "path": None, "reason": "tree"})
                last_sig = sig

t = threading.Thread(target=watcher_loop, daemon=True)
t.start()
emit({"ready": True, "home": HOME_DIR})

while True:
    raw_line = sys.stdin.readline()
    if not raw_line:
        break
    line = raw_line.strip()
    if not line:
        continue
    try:
        req = json.loads(line)
    except Exception:
        continue
    req_id = req.get("id")
    op = req.get("op", "")
    try:
        if op == "ping":
            emit({"id": req_id, "ok": True, "home": HOME_DIR})
        elif op == "shortcuts":
            emit({"id": req_id, "ok": True, "home": HOME_DIR, "shortcuts": discover_shortcuts()})
        elif op == "clear_watch":
            with state_lock:
                watched_root = None
                watched_files.clear()
            emit({"id": req_id, "ok": True})
        elif op == "resolve_target":
            p = expand_target(req.get("target", ""))
            rp = os.path.realpath(p) if os.path.exists(p) else p
            if os.path.isdir(rp):
                def_md = pick_default_md(rp)
                if req.get("watch", True):
                    with state_lock:
                        watched_root = rp
                        watched_files.clear()
                tree = build_tree(rp, rp, def_md, True) if req.get("want_tree", False) else None
                doc_text = None
                if def_md and os.path.isfile(def_md):
                    with open(def_md, "r", encoding="utf-8", errors="replace") as f:
                        doc_text = f.read()
                    sha = file_sha1(def_md)
                    if sha and req.get("watch", True):
                        with state_lock:
                            watched_files[def_md] = sha
                emit({
                    "id": req_id, "ok": True, "exists": True, "is_dir": True, "is_file": False,
                    "path": rp, "home": HOME_DIR, "default_md": def_md, "doc_text": doc_text, "tree": tree
                })
            elif os.path.isfile(rp):
                ws = os.path.dirname(rp) or HOME_DIR
                with open(rp, "r", encoding="utf-8", errors="replace") as f:
                    doc_text = f.read()
                sha = file_sha1(rp)
                if req.get("watch", True):
                    with state_lock:
                        watched_root = ws
                        if sha:
                            watched_files[rp] = sha
                tree = build_tree(ws, ws, rp, True) if req.get("want_tree", False) else None
                emit({
                    "id": req_id, "ok": True, "exists": True, "is_dir": False, "is_file": True,
                    "path": rp, "workspace": ws, "home": HOME_DIR, "doc_text": doc_text, "tree": tree
                })
            else:
                emit({"id": req_id, "ok": False, "exists": False, "path": rp, "error": f"No existe '{rp}' en la sandbox"})
        elif op == "list_dir":
            root_p = expand_target(req.get("root", ""))
            dir_p = expand_target(req.get("dir", "")) if req.get("dir") else root_p
            if req.get("refresh"):
                with state_lock:
                    has_md_cache.clear()
            if not os.path.isdir(dir_p):
                emit({"id": req_id, "ok": False, "error": "Directorio inválido en la sandbox"})
            else:
                with state_lock:
                    watched_root = root_p
                active_p = expand_target(req.get("active", "")) if req.get("active") else None
                tree = build_tree(root_p, dir_p, active_p, bool(req.get("expand_ancestors", False)))
                emit({"id": req_id, "ok": True, "dir_path": dir_p, "rel_dir": norm_rel(root_p, dir_p), "tree": tree})
        elif op == "search_md":
            root_p = expand_target(req.get("root", ""))
            matches = search_md_bfs(root_p, req.get("query", ""), int(req.get("max_results", 60)))
            emit({"id": req_id, "ok": True, "files": matches})
        elif op == "read_doc":
            root_p = expand_target(req.get("root", ""))
            target_raw = req.get("path", "")
            target_p = expand_target(target_raw) if target_raw else pick_default_md(root_p)
            if not target_p or not os.path.isfile(target_p):
                tree = build_tree(root_p, root_p, None, False) if req.get("want_tree") else None
                emit({"id": req_id, "ok": True, "found": False, "root": root_p, "tree": tree})
            else:
                with open(target_p, "r", encoding="utf-8", errors="replace") as f:
                    txt = f.read()
                sha = file_sha1(target_p)
                with state_lock:
                    watched_root = root_p
                    if sha:
                        watched_files[target_p] = sha
                tree = build_tree(root_p, root_p, target_p, True) if req.get("want_tree") else None
                emit({
                    "id": req_id, "ok": True, "found": True,
                    "path": target_p, "name": os.path.basename(target_p),
                    "rel_path": norm_rel(root_p, target_p),
                    "text": txt, "tree": tree
                })
        elif op == "read_bytes":
            p = expand_target(req.get("path", ""))
            if not os.path.isfile(p):
                emit({"id": req_id, "ok": False, "error": "Not found"})
            else:
                sz = os.path.getsize(p)
                if sz > 30 * 1024 * 1024:
                    emit({"id": req_id, "ok": False, "error": "File too large"})
                else:
                    with open(p, "rb") as f:
                        b64 = base64.b64encode(f.read()).decode("ascii")
                    emit({"id": req_id, "ok": True, "b64": b64})
        else:
            emit({"id": req_id, "ok": False, "error": f"Unknown op {op}"})
    except Exception as exc:
        emit({"id": req_id, "ok": False, "error": str(exc)})
"#;

pub fn is_valid_box_name(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.is_empty() || bytes.len() > 63 {
        return false;
    }
    if !bytes[0].is_ascii_alphanumeric() {
        return false;
    }
    bytes
        .iter()
        .all(|&b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn shell_single_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

pub fn normalize_remote_posix_path(raw: &str) -> String {
    let trimmed = raw.trim().replace('\\', "/");
    if trimmed.is_empty() || trimmed == "~" {
        return "~".to_string();
    }
    if let Some(after_tilde) = trimmed.strip_prefix("~/") {
        let mut stack: Vec<&str> = Vec::new();
        for seg in after_tilde.split('/') {
            if seg.is_empty() || seg == "." {
                continue;
            }
            if seg == ".." {
                stack.pop();
            } else {
                stack.push(seg);
            }
        }
        return if stack.is_empty() {
            "~".to_string()
        } else {
            format!("~/{}", stack.join("/"))
        };
    }

    let mut stack: Vec<&str> = Vec::new();
    for seg in trimmed.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            stack.pop();
        } else {
            stack.push(seg);
        }
    }
    if stack.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", stack.join("/"))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FsLocation {
    Local(PathBuf),
    Instabox {
        box_name: String,
        remote_path: String,
    },
}

impl FsLocation {
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        if let Some((box_name, remote_path)) = parse_instabox_spec(trimmed) {
            return Some(Self::Instabox {
                box_name,
                remote_path,
            });
        }
        Some(Self::Local(workspace::clean_canonical_path(Path::new(trimmed))))
    }

    pub fn instabox(box_name: impl Into<String>, remote_path: impl AsRef<str>) -> Self {
        Self::Instabox {
            box_name: box_name.into(),
            remote_path: normalize_remote_posix_path(remote_path.as_ref()),
        }
    }

    pub fn is_instabox(&self) -> bool {
        matches!(self, Self::Instabox { .. })
    }

    pub fn box_name(&self) -> Option<&str> {
        match self {
            Self::Local(_) => None,
            Self::Instabox { box_name, .. } => Some(box_name.as_str()),
        }
    }

    pub fn as_local_path(&self) -> Option<&Path> {
        match self {
            Self::Local(p) => Some(p.as_path()),
            Self::Instabox { .. } => None,
        }
    }

    pub fn to_uri_or_path(&self) -> String {
        match self {
            Self::Local(p) => p.to_string_lossy().to_string(),
            Self::Instabox {
                box_name,
                remote_path,
            } => format_instabox_uri(box_name, remote_path),
        }
    }

    pub fn leaf_name(&self) -> String {
        match self {
            Self::Local(p) => p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| p.to_string_lossy().to_string()),
            Self::Instabox { remote_path, .. } => {
                if remote_path == "~" || remote_path == "/" {
                    remote_path.clone()
                } else {
                    remote_path
                        .trim_end_matches('/')
                        .rsplit('/')
                        .next()
                        .filter(|s| !s.is_empty())
                        .unwrap_or(remote_path.as_str())
                        .to_string()
                }
            }
        }
    }

    pub fn workspace_display_name(&self) -> String {
        match self {
            Self::Local(_) => self.leaf_name(),
            Self::Instabox { box_name, .. } => {
                let leaf = self.leaf_name();
                format!("{} · {}", box_name, leaf)
            }
        }
    }

    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Local(p) => p.parent().map(|pp| Self::Local(pp.to_path_buf())),
            Self::Instabox {
                box_name,
                remote_path,
            } => {
                if remote_path == "/" || remote_path == "~" {
                    return None;
                }
                if let Some(after) = remote_path.strip_prefix("~/") {
                    let parent = match after.rsplit_once('/') {
                        Some((p, _)) if !p.is_empty() => format!("~/{}", p),
                        _ => "~".to_string(),
                    };
                    return Some(Self::Instabox {
                        box_name: box_name.clone(),
                        remote_path: parent,
                    });
                }
                let trimmed = remote_path.trim_end_matches('/');
                let parent = match trimmed.rsplit_once('/') {
                    Some(("", _)) => "/".to_string(),
                    Some((p, _)) => p.to_string(),
                    None => "/".to_string(),
                };
                Some(Self::Instabox {
                    box_name: box_name.clone(),
                    remote_path: parent,
                })
            }
        }
    }

    pub fn join_relative(&self, rel: &str) -> Self {
        match self {
            Self::Local(base) => {
                let joined = base.join(rel);
                Self::Local(joined.canonicalize().unwrap_or(joined))
            }
            Self::Instabox {
                box_name,
                remote_path,
            } => {
                let rel_norm = rel.trim().replace('\\', "/");
                let combined = if rel_norm.starts_with('/') || rel_norm == "~" || rel_norm.starts_with("~/") {
                    rel_norm
                } else if remote_path == "/" {
                    format!("/{}", rel_norm)
                } else {
                    format!("{}/{}", remote_path.trim_end_matches('/'), rel_norm)
                };
                Self::Instabox {
                    box_name: box_name.clone(),
                    remote_path: normalize_remote_posix_path(&combined),
                }
            }
        }
    }

    pub fn normalize_rel_path(&self, child: &Self) -> String {
        match (self, child) {
            (Self::Local(root), Self::Local(full)) => workspace::normalize_rel_path(root, full),
            (
                Self::Instabox {
                    box_name: b1,
                    remote_path: r_root,
                },
                Self::Instabox {
                    box_name: b2,
                    remote_path: r_full,
                },
            ) if b1 == b2 => {
                if r_root == r_full {
                    return String::new();
                }
                let prefix = if r_root == "/" {
                    "/".to_string()
                } else {
                    format!("{}/", r_root.trim_end_matches('/'))
                };
                if let Some(stripped) = r_full.strip_prefix(&prefix) {
                    stripped.to_string()
                } else {
                    r_full.clone()
                }
            }
            (_, other) => other.to_uri_or_path(),
        }
    }

    pub fn is_within(&self, candidate: &Self) -> bool {
        match (self, candidate) {
            (Self::Local(root), Self::Local(cand)) => workspace::is_within_workspace(root, cand),
            (
                Self::Instabox {
                    box_name: b1,
                    remote_path: r_root,
                },
                Self::Instabox {
                    box_name: b2,
                    remote_path: r_cand,
                },
            ) if b1 == b2 => {
                if r_root == "/" || r_root == r_cand {
                    return true;
                }
                let prefix = format!("{}/", r_root.trim_end_matches('/'));
                r_cand.starts_with(&prefix)
            }
            _ => false,
        }
    }
}

pub fn format_instabox_uri(box_name: &str, remote_path: &str) -> String {
    let norm = normalize_remote_posix_path(remote_path);
    if norm == "~" {
        format!("instabox://{}/~", box_name)
    } else if norm.starts_with("~/") {
        format!("instabox://{}/{}", box_name, norm)
    } else if norm.starts_with('/') {
        format!("instabox://{}{}", box_name, norm)
    } else {
        format!("instabox://{}/{}", box_name, norm)
    }
}

pub fn parse_instabox_spec(raw: &str) -> Option<(String, String)> {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix(INSTABOX_URI_PREFIX) {
        let (box_part, path_part) = match rest.split_once('/') {
            Some((b, p)) => (b.trim(), p.trim()),
            None => (rest.trim(), "~"),
        };
        if !is_valid_box_name(box_part) {
            return None;
        }
        let remote = if path_part.is_empty() || path_part == "~" {
            "~".to_string()
        } else if path_part.starts_with("~/") {
            normalize_remote_posix_path(path_part)
        } else {
            normalize_remote_posix_path(&format!("/{}", path_part))
        };
        return Some((box_part.to_string(), remote));
    }

    if let Some(rest) = s.strip_prefix("instabox:") {
        let rest = rest.trim_start_matches('/');
        let (box_part, path_part) = match rest.split_once(':') {
            Some((b, p)) => (b.trim(), p.trim()),
            None => match rest.split_once('/') {
                Some((b, p)) => (b.trim(), p.trim()),
                None => (rest.trim(), "~"),
            },
        };
        if !is_valid_box_name(box_part) {
            return None;
        }
        let remote = if path_part.is_empty() {
            "~".to_string()
        } else if path_part == "~" || path_part.starts_with("~/") || path_part.starts_with('/') {
            normalize_remote_posix_path(path_part)
        } else {
            normalize_remote_posix_path(&format!("/{}", path_part))
        };
        return Some((box_part.to_string(), remote));
    }

    None
}

#[derive(Clone, Debug)]
enum CliBackend {
    Native(PathBuf),
    #[cfg(windows)]
    Wsl {
        wsl_exe: PathBuf,
        instabox_bin: String,
    },
    Unavailable,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InstaboxMachineInfo {
    pub id: String,
    pub name: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InstaboxBoxesResponse {
    pub available: bool,
    pub boxes: Vec<InstaboxMachineInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RemoteShortcutItem {
    pub label: String,
    pub path: String,
    pub uri: String,
    pub kind: String,
}

pub struct RemoteResolvedTarget {
    pub workspace_loc: FsLocation,
    pub file_loc: Option<FsLocation>,
    pub doc_text: Option<String>,
    pub tree_listing: Option<DirectoryListing>,
}

pub struct RemoteDocResult {
    pub found: bool,
    pub file_loc: Option<FsLocation>,
    pub file_name: String,
    pub rel_path: String,
    pub text: String,
    pub tree_listing: Option<DirectoryListing>,
}

fn configure_bg_command(cmd: &mut Command) {
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
}

#[cfg(not(windows))]
fn prepend_bin_parent_to_std_cmd(cmd: &mut Command, bin: &Path) {
    if let Some(parent) = bin.parent() {
        let cur_path = std::env::var_os("PATH").unwrap_or_default();
        let mut dirs = vec![parent.to_path_buf()];
        dirs.extend(std::env::split_paths(&cur_path));
        if let Ok(joined) = std::env::join_paths(dirs) {
            cmd.env("PATH", joined);
        }
    }
}

#[cfg(not(windows))]
fn prepend_bin_parent_to_pty_cmd(cmd: &mut CommandBuilder, bin: &Path) {
    if let Some(parent) = bin.parent() {
        let cur_path = std::env::var_os("PATH").unwrap_or_default();
        let mut dirs = vec![parent.to_path_buf()];
        dirs.extend(std::env::split_paths(&cur_path));
        if let Ok(joined) = std::env::join_paths(dirs) {
            cmd.env("PATH", joined);
        }
    }
}

#[cfg(windows)]
fn build_wsl_instabox_exec_line(instabox_bin: &str, args_shell: &str) -> String {
    let parent_dir = instabox_bin
        .rsplit_once('/')
        .map(|(dir, _)| dir)
        .filter(|d| !d.is_empty());
    match parent_dir {
        Some(dir) => format!(
            "PATH={}:$HOME/.local/bin:/usr/local/bin:\"$PATH\" exec {} {}",
            shell_single_quote(dir),
            shell_single_quote(instabox_bin),
            args_shell
        ),
        None => format!(
            "PATH=$HOME/.local/bin:/usr/local/bin:\"$PATH\" exec {} {}",
            shell_single_quote(instabox_bin),
            args_shell
        ),
    }
}

fn detect_instabox_backend() -> CliBackend {
    #[cfg(unix)]
    {
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Ok(path_var) = std::env::var("PATH") {
            for dir in std::env::split_paths(&path_var) {
                candidates.push(dir.join("instabox"));
            }
        }
        if let Some(home) = dirs::home_dir() {
            for rel in [
                ".local/bin/instabox",
                ".npm-global/bin/instabox",
                ".bun/bin/instabox",
                ".local/share/pnpm/instabox",
                ".volta/bin/instabox",
                ".asdf/shims/instabox",
                ".local/share/mise/shims/instabox",
                ".fnm/current/bin/instabox",
                ".local/share/fnm/aliases/default/bin/instabox",
            ] {
                candidates.push(home.join(rel));
            }
            let nvm_nodes = home.join(".nvm/versions/node");
            if let Ok(entries) = std::fs::read_dir(&nvm_nodes) {
                let mut nvm_bins: Vec<PathBuf> = entries
                    .flatten()
                    .map(|e| e.path().join("bin/instabox"))
                    .filter(|p| p.is_file())
                    .collect();
                nvm_bins.sort();
                if let Some(newest) = nvm_bins.pop() {
                    candidates.push(newest);
                }
            }
        }
        candidates.push(PathBuf::from("/opt/homebrew/bin/instabox"));
        candidates.push(PathBuf::from("/usr/local/bin/instabox"));
        candidates.push(PathBuf::from("/usr/bin/instabox"));

        for c in candidates {
            if c.is_file() {
                return CliBackend::Native(c);
            }
        }

        // Check interactive login shell PATH (covers ~/.zshrc / ~/.bashrc nvm/fnm/mise setups)
        let user_shell = std::env::var("SHELL").unwrap_or_else(|_| "bash".to_string());
        for (sh_bin, sh_flag) in [(user_shell.as_str(), "-lic"), ("bash", "-lic"), ("bash", "-lc")] {
            let mut probe = Command::new(sh_bin);
            probe.args([sh_flag, "command -v instabox"]);
            configure_bg_command(&mut probe);
            if let Ok(out) = probe.output() {
                if out.status.success() {
                    let found = String::from_utf8_lossy(&out.stdout)
                        .lines()
                        .rev()
                        .map(str::trim)
                        .find(|l| l.starts_with('/') && Path::new(l).is_file())
                        .map(PathBuf::from);
                    if let Some(bin_p) = found {
                        return CliBackend::Native(bin_p);
                    }
                }
            }
        }
        CliBackend::Unavailable
    }

    #[cfg(windows)]
    {
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Ok(path_var) = std::env::var("PATH") {
            for dir in std::env::split_paths(&path_var) {
                candidates.push(dir.join("instabox.cmd"));
                candidates.push(dir.join("instabox.exe"));
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            candidates.push(PathBuf::from(&appdata).join(r"npm\instabox.cmd"));
        }
        if let Ok(localappdata) = std::env::var("LOCALAPPDATA") {
            candidates.push(PathBuf::from(&localappdata).join(r"pnpm\instabox.cmd"));
            candidates.push(PathBuf::from(&localappdata).join(r"Volta\bin\instabox.exe"));
        }
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join(r".bun\bin\instabox.exe"));
            candidates.push(home.join(r".local\bin\instabox.exe"));
            candidates.push(home.join(r"scoop\shims\instabox.cmd"));
            candidates.push(home.join(r"scoop\shims\instabox.exe"));
        }
        for c in candidates {
            if c.is_file() {
                return CliBackend::Native(c);
            }
        }

        let wsl_exe = PathBuf::from(r"C:\Windows\System32\wsl.exe");
        if wsl_exe.is_file() {
            // Fast POSIX scan across common WSL2 Node/Bun/user bin dirs + nvm + interactive $SHELL fallback
            // (`bash -lc` alone skips `~/.bashrc` after `case $- in *i*)` and never reads `~/.zshrc`!).
            let probe_script = concat!(
                "for d in \"$HOME/.local/bin\" \"$HOME/.npm-global/bin\" \"$HOME/.bun/bin\" ",
                "\"$HOME/.local/share/pnpm\" \"$HOME/.volta/bin\" \"$HOME/.asdf/shims\" ",
                "\"$HOME/.local/share/mise/shims\" \"$HOME/.fnm/current/bin\" ",
                "\"$HOME/.local/share/fnm/aliases/default/bin\" /usr/local/bin /usr/bin; do ",
                "if [ -x \"$d/instabox\" ]; then printf '%s\\n' \"$d/instabox\"; exit 0; fi; done; ",
                "LAST_NVM=''; for p in \"$HOME\"/.nvm/versions/node/*/bin/instabox; do ",
                "if [ -x \"$p\" ]; then LAST_NVM=\"$p\"; fi; done; ",
                "if [ -n \"$LAST_NVM\" ]; then printf '%s\\n' \"$LAST_NVM\"; exit 0; fi; ",
                "command -v instabox 2>/dev/null && exit 0; ",
                "\"${SHELL:-bash}\" -lic 'command -v instabox' 2>/dev/null"
            );
            let mut probe = Command::new(&wsl_exe);
            probe.args(["--", "sh", "-c", probe_script]);
            configure_bg_command(&mut probe);
            if let Ok(out) = probe.output() {
                if out.status.success() {
                    if let Some(found) = String::from_utf8_lossy(&out.stdout)
                        .lines()
                        .rev()
                        .map(|l| l.trim().trim_end_matches('\r'))
                        .find(|l| l.starts_with('/'))
                    {
                        return CliBackend::Wsl {
                            wsl_exe,
                            instabox_bin: found.to_string(),
                        };
                    }
                }
            }
        }

        CliBackend::Unavailable
    }
}

fn parse_instabox_ls_json(raw_json: &str) -> Result<Vec<InstaboxMachineInfo>, String> {
    let trimmed = raw_json.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let val: serde_json::Value =
        serde_json::from_str(trimmed).map_err(|e| format!("JSON inválido de instabox ls: {}", e))?;

    if let Some(err_obj) = val.get("error") {
        let msg = err_obj
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("Error al consultar instabox ls");
        return Err(msg.to_string());
    }

    let arr_opt = val
        .as_array()
        .or_else(|| val.get("machines").and_then(|v| v.as_array()))
        .or_else(|| val.get("sandboxes").and_then(|v| v.as_array()))
        .or_else(|| val.get("items").and_then(|v| v.as_array()));

    let Some(arr) = arr_opt else {
        return Ok(Vec::new());
    };

    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let id = item
            .get("id")
            .or_else(|| item.get("machineId"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let name = item
            .get("name")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| id.clone());
        if name.is_empty() {
            continue;
        }
        let status = item
            .get("status")
            .or_else(|| item.get("state"))
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_ascii_lowercase();
        let template = item
            .get("template")
            .or_else(|| item.get("templateId"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        out.push(InstaboxMachineInfo {
            id: if id.is_empty() { name.clone() } else { id },
            name,
            status,
            template,
        });
    }

    // Sort running boxes first, then paused/suspended, then others alphabetically
    out.sort_by(|a, b| {
        let rank = |s: &str| match s {
            "running" | "started" => 0u8,
            "paused" | "suspended" | "waking" | "starting" => 1u8,
            _ => 2u8,
        };
        rank(&a.status)
            .cmp(&rank(&b.status))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(out)
}

fn convert_remote_tree_json(
    box_name: &str,
    tree: &serde_json::Value,
    active_file_uri: Option<&str>,
    is_root: bool,
) -> DirectoryListing {
    let dirs = tree
        .get("dirs")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let files = tree
        .get("files")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let dir_count = dirs.len();
    let file_count = files.len();
    let active_str = active_file_uri.unwrap_or("");

    if dir_count == 0 && file_count == 0 {
        let msg = if is_root {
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
    for d in &dirs {
        let name = d.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let rel_path = d.get("rel_path").and_then(|v| v.as_str()).unwrap_or(name);
        let full_posix = d.get("full_path").and_then(|v| v.as_str()).unwrap_or("/");
        let full_uri = format_instabox_uri(box_name, full_posix);
        let expanded = d.get("expanded").and_then(|v| v.as_bool()).unwrap_or(false);

        let (is_open, count_html, inner_html) = if expanded {
            if let Some(child_obj) = d.get("child").filter(|v| v.is_object()) {
                let child_listing = convert_remote_tree_json(box_name, child_obj, active_file_uri, false);
                (
                    true,
                    format!(
                        r#"<span class="mdv-folder-count">{}</span>"#,
                        child_listing.total_entries()
                    ),
                    child_listing.html,
                )
            } else {
                (
                    false,
                    r#"<span class="mdv-folder-count" hidden></span>"#.to_string(),
                    String::new(),
                )
            }
        } else {
            (
                false,
                r#"<span class="mdv-folder-count" hidden></span>"#.to_string(),
                String::new(),
            )
        };

        out.push_str(&workspace::render_folder_li(
            name,
            rel_path,
            &full_uri,
            is_open,
            &count_html,
            &inner_html,
        ));
    }

    for f in &files {
        let name = f.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let rel_path = f
            .get("rel_path")
            .and_then(|v| v.as_str())
            .unwrap_or(&name)
            .to_string();
        let full_posix = f.get("full_path").and_then(|v| v.as_str()).unwrap_or("/");
        let entry = FileEntry {
            name,
            rel_path,
            full_path: format_instabox_uri(box_name, full_posix),
        };
        out.push_str(&workspace::render_file_li(&entry, active_str, false));
    }

    DirectoryListing {
        dir_count,
        file_count,
        html: out,
    }
}

struct InstaboxBridge {
    box_name: String,
    stdin: Mutex<ChildStdin>,
    child: Mutex<Child>,
    pending: Arc<Mutex<HashMap<u64, mpsc::Sender<serde_json::Value>>>>,
    alive: Arc<std::sync::atomic::AtomicBool>,
    next_id: AtomicU64,
    remote_home: String,
}

/// Remote shell command passed as a SINGLE argument after `instabox ssh <box> --`.
/// Critical: OpenSSH concatenates remote argv with spaces and passes the result to `$SHELL -c`
/// (e.g. `/usr/bin/zsh -c` on Instabox sandboxes), so the Python one-liner MUST be single-quoted
/// inside the remote shell string, and the 27 KB bridge source is streamed as line 1 of `stdin`
/// (avoiding both remote Zsh `;`/`()` parsing errors and Windows `cmd.exe`'s 8191-char limit!).
const BRIDGE_REMOTE_SH_CMD: &str =
    "exec python3 -u -c 'import base64,sys;exec(base64.b64decode(sys.stdin.readline()).decode())'";

#[cfg(windows)]
fn build_win_cmd_script_command(bin: &Path, args: &[&str]) -> Command {
    use std::os::windows::process::CommandExt;
    let quoted_args: Vec<String> = args
        .iter()
        .map(|a| {
            if a.is_empty() || a.contains([' ', '\t', '"', '&', '|', '<', '>', '^', '(', ')']) {
                format!("\"{}\"", a.replace('"', "\"\""))
            } else {
                (*a).to_string()
            }
        })
        .collect();
    // `cmd.exe /d /s /c ""C:\path\instabox.cmd" arg1 "arg2""` — `/s` strips outer quotes cleanly without MSVCRT `\"`!
    let inner = if quoted_args.is_empty() {
        format!("\"\"{}\"", bin.display()) + "\""
    } else {
        format!("\"\"{}\" {}\"", bin.display(), quoted_args.join(" "))
    };
    let mut c = Command::new("cmd.exe");
    c.raw_arg("/d").raw_arg("/s").raw_arg("/c").raw_arg(&inner);
    c
}

impl InstaboxBridge {
    fn spawn(
        backend: &CliBackend,
        box_name: &str,
        reload_tx: broadcast::Sender<String>,
    ) -> Result<Arc<Self>, String> {
        if !is_valid_box_name(box_name) {
            return Err(format!("Nombre de sandbox inválido: '{}'", box_name));
        }

        let py_b64 = B64.encode(INLINE_BRIDGE_PY.as_bytes());

        let mut cmd = match backend {
            CliBackend::Native(bin) => {
                #[cfg(windows)]
                {
                    let lower = bin.to_string_lossy().to_ascii_lowercase();
                    if lower.ends_with(".cmd") || lower.ends_with(".bat") {
                        build_win_cmd_script_command(
                            bin,
                            &["ssh", box_name, "--", BRIDGE_REMOTE_SH_CMD],
                        )
                    } else {
                        let mut c = Command::new(bin);
                        c.args(["ssh", box_name, "--", BRIDGE_REMOTE_SH_CMD]);
                        c
                    }
                }
                #[cfg(not(windows))]
                {
                    let mut c = Command::new(bin);
                    prepend_bin_parent_to_std_cmd(&mut c, bin);
                    c.args(["ssh", box_name, "--", BRIDGE_REMOTE_SH_CMD]);
                    c
                }
            }
            #[cfg(windows)]
            CliBackend::Wsl {
                wsl_exe,
                instabox_bin,
            } => {
                let mut c = Command::new(wsl_exe);
                let args_shell = format!(
                    "ssh {} -- {}",
                    shell_single_quote(box_name),
                    shell_single_quote(BRIDGE_REMOTE_SH_CMD)
                );
                let shell_cmd = build_wsl_instabox_exec_line(instabox_bin, &args_shell);
                c.args(["--", "sh", "-c", &shell_cmd]);
                c
            }
            CliBackend::Unavailable => {
                return Err(
                    "No se encontró el CLI 'instabox' instalado en PATH ni en WSL2.".to_string(),
                );
            }
        };

        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("No se pudo iniciar instabox ssh {}: {}", box_name, e))?;

        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| "Sin stdin hacia puente instabox".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "Sin stdout desde puente instabox".to_string())?;
        let stderr = child.stderr.take();

        // Feed the base64-encoded Python bridge as the first line on stdin!
        if let Err(e) = stdin
            .write_all(format!("{}\n", py_b64).as_bytes())
            .and_then(|_| stdin.flush())
        {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!(
                "No se pudo enviar puente inicial a '{}': {}",
                box_name, e
            ));
        }

        let err_tail = Arc::new(Mutex::new(String::new()));
        if let Some(se) = stderr {
            let err_clone = Arc::clone(&err_tail);
            let _ = std::thread::Builder::new()
                .name(format!("mdv-ibx-err-{}", box_name))
                .spawn(move || {
                    let reader = BufReader::new(se);
                    for line in reader.lines().map_while(Result::ok) {
                        if let Ok(mut guard) = err_clone.lock() {
                            if guard.len() > 1024 {
                                guard.clear();
                            }
                            if !guard.is_empty() {
                                guard.push('\n');
                            }
                            guard.push_str(line.trim());
                        }
                    }
                });
        }

        let pending: Arc<Mutex<HashMap<u64, mpsc::Sender<serde_json::Value>>>> =
            Arc::new(Mutex::new(HashMap::new()));
        let alive = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<String, String>>(1);

        let pending_reader = Arc::clone(&pending);
        let alive_reader = Arc::clone(&alive);
        let box_owned = box_name.to_string();

        let _ = std::thread::Builder::new()
            .name(format!("mdv-ibx-out-{}", box_name))
            .spawn(move || {
                let reader = BufReader::new(stdout);
                let mut sent_ready = false;

                for line in reader.lines() {
                    let Ok(text) = line else {
                        break;
                    };
                    let trimmed = text.trim();
                    if trimmed.is_empty() || !trimmed.starts_with('{') {
                        continue;
                    }
                    let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) else {
                        continue;
                    };

                    if !sent_ready && val.get("ready").and_then(|v| v.as_bool()) == Some(true) {
                        let home = val
                            .get("home")
                            .and_then(|v| v.as_str())
                            .unwrap_or("/data/home")
                            .to_string();
                        sent_ready = true;
                        let _ = ready_tx.send(Ok(home));
                        continue;
                    }

                    if val.get("push").and_then(|v| v.as_str()) == Some("reload") {
                        let reason = val
                            .get("reason")
                            .and_then(|v| v.as_str())
                            .unwrap_or("content");
                        let file_val = val
                            .get("path")
                            .and_then(|v| v.as_str())
                            .map(|p| serde_json::Value::String(format_instabox_uri(&box_owned, p)))
                            .unwrap_or(serde_json::Value::Null);
                        let payload = serde_json::json!({
                            "file": file_val,
                            "reason": reason,
                        })
                        .to_string();
                        let _ = reload_tx.send(payload);
                        continue;
                    }

                    if let Some(id) = val.get("id").and_then(|v| v.as_u64()) {
                        let tx_opt = pending_reader
                            .lock()
                            .ok()
                            .and_then(|mut map| map.remove(&id));
                        if let Some(tx) = tx_opt {
                            let _ = tx.send(val);
                        }
                    }
                }

                alive_reader.store(false, Ordering::SeqCst);
                if !sent_ready {
                    let _ = ready_tx.send(Err("Conexión cerrada antes de iniciar puente".to_string()));
                }
                if let Ok(mut map) = pending_reader.lock() {
                    for (_, tx) in map.drain() {
                        let _ = tx.send(serde_json::json!({
                            "ok": false,
                            "error": "La conexión con la sandbox se cerró"
                        }));
                    }
                }
            });

        // Wait up to 22s for handshake (covers waking an idle-paused Instabox)
        let remote_home = match ready_rx.recv_timeout(Duration::from_secs(22)) {
            Ok(Ok(home)) => home,
            Ok(Err(msg)) => {
                let _ = child.kill();
                let _ = child.wait();
                let extra = err_tail
                    .lock()
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                return Err(match extra {
                    Some(detail) => format!("{} ({})", msg, detail),
                    None => msg,
                });
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "Tiempo de espera agotado conectando a la sandbox '{}'",
                    box_name
                ));
            }
        };

        Ok(Arc::new(Self {
            box_name: box_name.to_string(),
            stdin: Mutex::new(stdin),
            child: Mutex::new(child),
            pending,
            alive,
            next_id: AtomicU64::new(1),
            remote_home,
        }))
    }

    fn is_alive(&self) -> bool {
        self.alive.load(Ordering::SeqCst)
    }

    fn call(&self, mut payload: serde_json::Value, timeout: Duration) -> Result<serde_json::Value, String> {
        if !self.is_alive() {
            return Err("Puente desconectado".to_string());
        }
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        if let Some(obj) = payload.as_object_mut() {
            obj.insert("id".to_string(), serde_json::Value::from(id));
        }

        let (tx, rx) = mpsc::channel();
        if let Ok(mut map) = self.pending.lock() {
            map.insert(id, tx);
        }

        let mut line = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
        line.push('\n');

        {
            let mut guard = self
                .stdin
                .lock()
                .map_err(|_| "Error de lock en puente Instabox".to_string())?;
            if let Err(e) = guard.write_all(line.as_bytes()).and_then(|_| guard.flush()) {
                self.alive.store(false, Ordering::SeqCst);
                if let Ok(mut map) = self.pending.lock() {
                    map.remove(&id);
                }
                return Err(format!("Fallo de escritura hacia '{}': {}", self.box_name, e));
            }
        }

        match rx.recv_timeout(timeout) {
            Ok(resp) => Ok(resp),
            Err(_) => {
                if let Ok(mut map) = self.pending.lock() {
                    map.remove(&id);
                }
                Err(format!(
                    "Tiempo de espera agotado leyendo respuesta de '{}'",
                    self.box_name
                ))
            }
        }
    }

    fn shutdown(&self) {
        self.alive.store(false, Ordering::SeqCst);
        if let Ok(mut ch) = self.child.lock() {
            let _ = ch.kill();
            let _ = ch.wait();
        }
    }
}

pub struct InstaboxManager {
    backend: Mutex<Option<CliBackend>>,
    boxes_cache: Mutex<Option<(Instant, InstaboxBoxesResponse)>>,
    bridges: Mutex<HashMap<String, Arc<InstaboxBridge>>>,
    known_homes: Mutex<HashMap<String, String>>,
    reload_tx: broadcast::Sender<String>,
}

impl InstaboxManager {
    pub fn new(reload_tx: broadcast::Sender<String>) -> Self {
        Self {
            backend: Mutex::new(None),
            boxes_cache: Mutex::new(None),
            bridges: Mutex::new(HashMap::new()),
            known_homes: Mutex::new(HashMap::new()),
            reload_tx,
        }
    }

    fn resolve_backend(&self, force_recheck: bool) -> CliBackend {
        if let Ok(mut guard) = self.backend.lock() {
            if !force_recheck {
                if let Some(ref cached) = *guard {
                    if !matches!(cached, CliBackend::Unavailable) {
                        return cached.clone();
                    }
                }
            }
            let detected = detect_instabox_backend();
            if !matches!(detected, CliBackend::Unavailable) {
                *guard = Some(detected.clone());
            } else {
                *guard = None;
            }
            detected
        } else {
            detect_instabox_backend()
        }
    }

    pub fn known_home_for_box(&self, box_name: &str) -> String {
        self.known_homes
            .lock()
            .ok()
            .and_then(|m| m.get(box_name).cloned())
            .unwrap_or_else(|| "/data/home".to_string())
    }

    pub fn list_boxes(&self, force_refresh: bool) -> InstaboxBoxesResponse {
        if !force_refresh {
            if let Ok(guard) = self.boxes_cache.lock() {
                if let Some((ts, ref resp)) = *guard {
                    if ts.elapsed() <= Duration::from_secs(15) {
                        return resp.clone();
                    }
                }
            }
        }

        let backend = self.resolve_backend(force_refresh);
        let mut cmd = match backend {
            CliBackend::Native(ref bin) => {
                #[cfg(windows)]
                {
                    let lower = bin.to_string_lossy().to_ascii_lowercase();
                    if lower.ends_with(".cmd") || lower.ends_with(".bat") {
                        build_win_cmd_script_command(bin, &["ls", "--json"])
                    } else {
                        let mut c = Command::new(bin);
                        c.args(["ls", "--json"]);
                        c
                    }
                }
                #[cfg(not(windows))]
                {
                    let mut c = Command::new(bin);
                    prepend_bin_parent_to_std_cmd(&mut c, bin);
                    c.args(["ls", "--json"]);
                    c
                }
            }
            #[cfg(windows)]
            CliBackend::Wsl {
                ref wsl_exe,
                ref instabox_bin,
            } => {
                let mut c = Command::new(wsl_exe);
                let shell_cmd = build_wsl_instabox_exec_line(instabox_bin, "ls --json");
                c.args(["--", "sh", "-c", &shell_cmd]);
                c
            }
            CliBackend::Unavailable => {
                return InstaboxBoxesResponse {
                    available: false,
                    boxes: Vec::new(),
                    error: Some(
                        "CLI 'instabox' no detectado. Instálalo con npm i -g instabox y ejecuta instabox login."
                            .to_string(),
                    ),
                };
            }
        };

        configure_bg_command(&mut cmd);
        let resp = match cmd.output() {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let stderr = String::from_utf8_lossy(&out.stderr);
                if out.status.success() {
                    match parse_instabox_ls_json(&stdout) {
                        Ok(boxes) => InstaboxBoxesResponse {
                            available: true,
                            boxes,
                            error: None,
                        },
                        Err(e) => InstaboxBoxesResponse {
                            available: true,
                            boxes: Vec::new(),
                            error: Some(e),
                        },
                    }
                } else {
                    let err_msg = parse_instabox_ls_json(&stdout)
                        .err()
                        .or_else(|| {
                            let st = stderr.trim();
                            (!st.is_empty()).then(|| st.to_string())
                        })
                        .unwrap_or_else(|| "Error al ejecutar 'instabox ls' (¿iniciaste sesión con instabox login?)".to_string());
                    InstaboxBoxesResponse {
                        available: true,
                        boxes: Vec::new(),
                        error: Some(err_msg),
                    }
                }
            }
            Err(e) => InstaboxBoxesResponse {
                available: false,
                boxes: Vec::new(),
                error: Some(format!("No se pudo ejecutar instabox ls: {}", e)),
            },
        };

        if let Ok(mut guard) = self.boxes_cache.lock() {
            *guard = Some((Instant::now(), resp.clone()));
        }
        resp
    }

    pub fn build_pty_ssh_command(&self, box_name: &str) -> Option<CommandBuilder> {
        if !is_valid_box_name(box_name) {
            return None;
        }
        let backend = self.resolve_backend(false);
        match backend {
            CliBackend::Native(bin) => {
                #[cfg(windows)]
                {
                    let safe_cwd = dirs::home_dir()
                        .filter(|p| p.is_dir())
                        .unwrap_or_else(|| PathBuf::from(r"C:\"));
                    let lower = bin.to_string_lossy().to_ascii_lowercase();
                    let mut cmd = if lower.ends_with(".cmd") || lower.ends_with(".bat") {
                        let mut c = CommandBuilder::new("powershell.exe");
                        let esc_bin = bin.to_string_lossy().replace('\'', "''");
                        let esc_box = box_name.replace('\'', "''");
                        c.args([
                            "-NoLogo",
                            "-NoProfile",
                            "-ExecutionPolicy",
                            "Bypass",
                            "-Command",
                            &format!("& '{}' ssh '{}'", esc_bin, esc_box),
                        ]);
                        c
                    } else {
                        let mut c = CommandBuilder::new(bin);
                        c.args(["ssh", box_name]);
                        c
                    };
                    cmd.cwd(safe_cwd);
                    cmd.env("TERM", "xterm-256color");
                    cmd.env("COLORTERM", "truecolor");
                    Some(cmd)
                }
                #[cfg(not(windows))]
                {
                    let mut cmd = CommandBuilder::new(&bin);
                    prepend_bin_parent_to_pty_cmd(&mut cmd, &bin);
                    cmd.args(["ssh", box_name]);
                    if let Some(home) = dirs::home_dir().filter(|p| p.is_dir()) {
                        cmd.cwd(home);
                    }
                    cmd.env("TERM", "xterm-256color");
                    cmd.env("COLORTERM", "truecolor");
                    Some(cmd)
                }
            }
            #[cfg(windows)]
            CliBackend::Wsl {
                wsl_exe,
                instabox_bin,
            } => {
                let safe_cwd = dirs::home_dir()
                    .filter(|p| p.is_dir())
                    .unwrap_or_else(|| PathBuf::from(r"C:\"));
                let mut cmd = CommandBuilder::new(wsl_exe);
                cmd.cwd(safe_cwd);
                let shell_cmd = build_wsl_instabox_exec_line(
                    &instabox_bin,
                    &format!("ssh {}", shell_single_quote(box_name)),
                );
                cmd.args(["--cd", "~", "--", "sh", "-c", &shell_cmd]);
                cmd.env("TERM", "xterm-256color");
                cmd.env("COLORTERM", "truecolor");
                Some(cmd)
            }
            CliBackend::Unavailable => None,
        }
    }

    fn get_or_connect_bridge(&self, box_name: &str) -> Result<Arc<InstaboxBridge>, String> {
        if let Ok(map) = self.bridges.lock() {
            if let Some(existing) = map.get(box_name) {
                if existing.is_alive() {
                    return Ok(Arc::clone(existing));
                }
            }
        }

        let backend = self.resolve_backend(false);
        let bridge = InstaboxBridge::spawn(&backend, box_name, self.reload_tx.clone())?;
        if let Ok(mut homes) = self.known_homes.lock() {
            homes.insert(box_name.to_string(), bridge.remote_home.clone());
        }
        if let Ok(mut map) = self.bridges.lock() {
            map.insert(box_name.to_string(), Arc::clone(&bridge));
        }
        Ok(bridge)
    }

    fn call_with_retry(
        &self,
        box_name: &str,
        payload: serde_json::Value,
        timeout: Duration,
    ) -> Result<serde_json::Value, String> {
        let bridge = self.get_or_connect_bridge(box_name)?;
        match bridge.call(payload.clone(), timeout) {
            Ok(val) => Ok(val),
            Err(_) if !bridge.is_alive() => {
                if let Ok(mut map) = self.bridges.lock() {
                    map.remove(box_name);
                }
                let reconnected = self.get_or_connect_bridge(box_name)?;
                reconnected.call(payload, timeout)
            }
            Err(e) => Err(e),
        }
    }

    pub fn clear_remote_watches_except(&self, keep_box: Option<&str>) {
        let active_bridges: Vec<(String, Arc<InstaboxBridge>)> = self
            .bridges
            .lock()
            .map(|m| m.iter().map(|(k, v)| (k.clone(), Arc::clone(v))).collect())
            .unwrap_or_default();

        for (bname, br) in active_bridges {
            if Some(bname.as_str()) != keep_box && br.is_alive() {
                let _ = br.call(
                    serde_json::json!({ "op": "clear_watch" }),
                    Duration::from_secs(2),
                );
            }
        }
    }

    pub fn shutdown_all(&self) {
        let all: Vec<Arc<InstaboxBridge>> = self
            .bridges
            .lock()
            .map(|mut m| m.drain().map(|(_, v)| v).collect())
            .unwrap_or_default();
        for br in all {
            br.shutdown();
        }
    }

    pub fn list_shortcuts(&self, box_name: &str) -> Result<Vec<RemoteShortcutItem>, String> {
        let resp = self.call_with_retry(
            box_name,
            serde_json::json!({ "op": "shortcuts" }),
            Duration::from_secs(12),
        )?;
        if resp.get("ok").and_then(|v| v.as_bool()) != Some(true) {
            return Err(resp
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("Error al consultar rutas de la sandbox")
                .to_string());
        }
        let arr = resp
            .get("shortcuts")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let mut out = Vec::with_capacity(arr.len());
        for item in arr {
            let label = item
                .get("label")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let path = item
                .get("path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let kind = item
                .get("kind")
                .and_then(|v| v.as_str())
                .unwrap_or("dir")
                .to_string();
            if !label.is_empty() && !path.is_empty() {
                out.push(RemoteShortcutItem {
                    label,
                    uri: format_instabox_uri(box_name, &path),
                    path,
                    kind,
                });
            }
        }
        Ok(out)
    }

    pub fn resolve_target(
        &self,
        box_name: &str,
        remote_target: &str,
        want_tree: bool,
        watch: bool,
    ) -> Result<RemoteResolvedTarget, String> {
        let resp = self.call_with_retry(
            box_name,
            serde_json::json!({
                "op": "resolve_target",
                "target": remote_target,
                "want_tree": want_tree,
                "watch": watch,
            }),
            Duration::from_secs(15),
        )?;

        if resp.get("ok").and_then(|v| v.as_bool()) != Some(true) {
            return Err(resp
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("No se pudo abrir la ruta remota")
                .to_string());
        }

        let is_dir = resp.get("is_dir").and_then(|v| v.as_bool()).unwrap_or(false);
        let resolved_path = resp
            .get("path")
            .and_then(|v| v.as_str())
            .unwrap_or("/data/home");

        if is_dir {
            let ws_loc = FsLocation::instabox(box_name, resolved_path);
            let file_loc = resp
                .get("default_md")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|p| FsLocation::instabox(box_name, p));
            let active_uri = file_loc.as_ref().map(|f| f.to_uri_or_path());
            let tree_listing = resp
                .get("tree")
                .filter(|v| v.is_object())
                .map(|t| convert_remote_tree_json(box_name, t, active_uri.as_deref(), true));
            let doc_text = resp
                .get("doc_text")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            Ok(RemoteResolvedTarget {
                workspace_loc: ws_loc,
                file_loc,
                doc_text,
                tree_listing,
            })
        } else {
            let ws_posix = resp
                .get("workspace")
                .and_then(|v| v.as_str())
                .unwrap_or("/data/home");
            let ws_loc = FsLocation::instabox(box_name, ws_posix);
            let f_loc = FsLocation::instabox(box_name, resolved_path);
            let f_uri = f_loc.to_uri_or_path();
            let tree_listing = resp
                .get("tree")
                .filter(|v| v.is_object())
                .map(|t| convert_remote_tree_json(box_name, t, Some(&f_uri), true));
            let doc_text = resp
                .get("doc_text")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            Ok(RemoteResolvedTarget {
                workspace_loc: ws_loc,
                file_loc: Some(f_loc),
                doc_text,
                tree_listing,
            })
        }
    }

    pub fn list_directory_html(
        &self,
        box_name: &str,
        root_remote: &str,
        target_remote: &str,
        active_file: Option<&FsLocation>,
        expand_ancestors: bool,
        refresh: bool,
    ) -> Result<(String, String, DirectoryListing), String> {
        let active_posix = active_file.and_then(|f| match f {
            FsLocation::Instabox {
                box_name: b,
                remote_path,
            } if b == box_name => Some(remote_path.as_str()),
            _ => None,
        });
        let resp = self.call_with_retry(
            box_name,
            serde_json::json!({
                "op": "list_dir",
                "root": root_remote,
                "dir": target_remote,
                "active": active_posix,
                "expand_ancestors": expand_ancestors,
                "refresh": refresh,
            }),
            Duration::from_secs(12),
        )?;

        if resp.get("ok").and_then(|v| v.as_bool()) != Some(true) {
            return Err(resp
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("Error al listar directorio remoto")
                .to_string());
        }

        let dir_posix = resp
            .get("dir_path")
            .and_then(|v| v.as_str())
            .unwrap_or(target_remote);
        let rel_dir = resp
            .get("rel_dir")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let active_uri = active_file.map(|f| f.to_uri_or_path());
        let is_root = rel_dir.is_empty();
        let listing = resp
            .get("tree")
            .map(|t| convert_remote_tree_json(box_name, t, active_uri.as_deref(), is_root))
            .unwrap_or(DirectoryListing {
                dir_count: 0,
                file_count: 0,
                html: String::new(),
            });
        Ok((format_instabox_uri(box_name, dir_posix), rel_dir, listing))
    }

    pub fn search_markdown_files_html(
        &self,
        box_name: &str,
        root_remote: &str,
        query: &str,
        active_file_uri: &str,
        max_results: usize,
    ) -> Result<(usize, String), String> {
        let q_trim = query.trim();
        if q_trim.is_empty() {
            return Ok((0, String::new()));
        }
        let resp = self.call_with_retry(
            box_name,
            serde_json::json!({
                "op": "search_md",
                "root": root_remote,
                "query": q_trim,
                "max_results": max_results,
            }),
            Duration::from_secs(12),
        )?;
        if resp.get("ok").and_then(|v| v.as_bool()) != Some(true) {
            return Err(resp
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("Error al buscar archivos en sandbox")
                .to_string());
        }
        let arr = resp
            .get("files")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        if arr.is_empty() {
            return Ok((
                0,
                r#"<li class="mdv-tree-empty">Sin coincidencias .md</li>"#.to_string(),
            ));
        }
        let mut html = String::new();
        for item in &arr {
            let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let rel_path = item
                .get("rel_path")
                .and_then(|v| v.as_str())
                .unwrap_or(&name)
                .to_string();
            let full_posix = item.get("full_path").and_then(|v| v.as_str()).unwrap_or("/");
            let entry = FileEntry {
                name,
                rel_path,
                full_path: format_instabox_uri(box_name, full_posix),
            };
            html.push_str(&workspace::render_file_li(&entry, active_file_uri, true));
        }
        Ok((arr.len(), html))
    }

    pub fn read_doc(
        &self,
        box_name: &str,
        root_remote: &str,
        target_remote: Option<&str>,
        want_tree: bool,
    ) -> Result<RemoteDocResult, String> {
        let resp = self.call_with_retry(
            box_name,
            serde_json::json!({
                "op": "read_doc",
                "root": root_remote,
                "path": target_remote.unwrap_or(""),
                "want_tree": want_tree,
            }),
            Duration::from_secs(15),
        )?;

        if resp.get("ok").and_then(|v| v.as_bool()) != Some(true) {
            return Err(resp
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("Error al leer documento remoto")
                .to_string());
        }

        let found = resp.get("found").and_then(|v| v.as_bool()).unwrap_or(false);
        if !found {
            let tree_listing = resp
                .get("tree")
                .filter(|v| v.is_object())
                .map(|t| convert_remote_tree_json(box_name, t, None, true));
            return Ok(RemoteDocResult {
                found: false,
                file_loc: None,
                file_name: String::new(),
                rel_path: "Sin .md".to_string(),
                text: String::new(),
                tree_listing,
            });
        }

        let path_posix = resp.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let f_loc = FsLocation::instabox(box_name, path_posix);
        let f_uri = f_loc.to_uri_or_path();
        let file_name = resp
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let rel_raw = resp
            .get("rel_path")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let rel_path = if rel_raw.is_empty() {
            file_name.clone()
        } else {
            rel_raw.to_string()
        };
        let text = resp
            .get("text")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let tree_listing = resp
            .get("tree")
            .filter(|v| v.is_object())
            .map(|t| convert_remote_tree_json(box_name, t, Some(&f_uri), true));

        Ok(RemoteDocResult {
            found: true,
            file_loc: Some(f_loc),
            file_name,
            rel_path,
            text,
            tree_listing,
        })
    }

    pub fn read_bytes(&self, box_name: &str, remote_path: &str) -> Result<Vec<u8>, String> {
        let resp = self.call_with_retry(
            box_name,
            serde_json::json!({
                "op": "read_bytes",
                "path": remote_path,
            }),
            Duration::from_secs(15),
        )?;
        if resp.get("ok").and_then(|v| v.as_bool()) != Some(true) {
            return Err(resp
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("Not found")
                .to_string());
        }
        let b64 = resp
            .get("b64")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Respuesta sin contenido".to_string())?;
        B64.decode(b64.as_bytes()).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_normalizes_instabox_uris() {
        let loc = FsLocation::parse("instabox://debian/data/home/code/mdv/../corvex/README.md").unwrap();
        assert_eq!(
            loc,
            FsLocation::Instabox {
                box_name: "debian".to_string(),
                remote_path: "/data/home/code/corvex/README.md".to_string(),
            }
        );
        assert_eq!(
            loc.to_uri_or_path(),
            "instabox://debian/data/home/code/corvex/README.md"
        );
        assert_eq!(loc.leaf_name(), "README.md");

        let root = FsLocation::parse("instabox://debian/data/home/code").unwrap();
        assert!(root.is_within(&loc));
        assert_eq!(root.normalize_rel_path(&loc), "corvex/README.md");

        let other_box = FsLocation::parse("instabox://other/data/home/code/corvex").unwrap();
        assert!(!root.is_within(&other_box));

        let shorthand = FsLocation::parse("instabox:debian:~/code/mdv").unwrap();
        assert_eq!(
            shorthand,
            FsLocation::Instabox {
                box_name: "debian".to_string(),
                remote_path: "~/code/mdv".to_string(),
            }
        );
    }

    #[test]
    fn parses_instabox_ls_json_variants() {
        let arr_json = r#"[
            {"id":"m_1","name":"stopped-box","status":"stopped"},
            {"id":"m_2","name":"debian","status":"running","template":"agent-browser"}
        ]"#;
        let list = parse_instabox_ls_json(arr_json).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "debian");
        assert_eq!(list[0].status, "running");
        assert_eq!(list[1].name, "stopped-box");
    }

    #[test]
    fn inline_python_bridge_end_to_end_rpc_and_watcher() {
        // Integration test running INLINE_BRIDGE_PY directly via local python3 if available
        let Ok(py_check) = Command::new("python3").arg("--version").output() else {
            return;
        };
        if !py_check.status.success() {
            return;
        }

        let tmp_root = std::env::temp_dir().join(format!("mdv-ibx-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp_root);
        std::fs::create_dir_all(tmp_root.join("docs")).unwrap();
        std::fs::create_dir_all(tmp_root.join("empty_folder")).unwrap();
        std::fs::create_dir_all(tmp_root.join("node_modules/pkg")).unwrap();
        std::fs::write(tmp_root.join("README.md"), "# Hola Instabox\n").unwrap();
        std::fs::write(tmp_root.join("docs/guia.md"), "## Guía\n").unwrap();
        std::fs::write(tmp_root.join("node_modules/pkg/README.md"), "ignored").unwrap();

        // Test the exact remote shell bootstrap (`sh/zsh -c BRIDGE_REMOTE_SH_CMD` + base64 stdin line 1)
        // that `instabox ssh <box> -- ...` runs on the remote sandbox!
        let remote_shell = if Path::new("/usr/bin/zsh").is_file() {
            "/usr/bin/zsh"
        } else {
            "sh"
        };
        let mut child = Command::new(remote_shell)
            .args(["-c", BRIDGE_REMOTE_SH_CMD])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();

        let mut sin = child.stdin.take().unwrap();
        let py_b64 = B64.encode(INLINE_BRIDGE_PY.as_bytes());
        writeln!(sin, "{}", py_b64).unwrap();
        sin.flush().unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());

        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let ready: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(ready.get("ready").and_then(|v| v.as_bool()), Some(true));

        // 1. resolve_target + tree (must include docs/ and exclude empty_folder/ & node_modules/)
        let req = serde_json::json!({
            "id": 1,
            "op": "resolve_target",
            "target": tmp_root.to_string_lossy(),
            "want_tree": true,
            "watch": true
        });
        writeln!(sin, "{}", req).unwrap();
        sin.flush().unwrap();

        line.clear();
        reader.read_line(&mut line).unwrap();
        let resp: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(resp.get("ok").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(
            resp.get("doc_text").and_then(|v| v.as_str()),
            Some("# Hola Instabox\n")
        );
        let dirs = resp["tree"]["dirs"].as_array().unwrap();
        assert_eq!(dirs.len(), 1);
        assert_eq!(dirs[0]["name"].as_str(), Some("docs"));

        // 2. search_md
        let sreq = serde_json::json!({
            "id": 2,
            "op": "search_md",
            "root": tmp_root.to_string_lossy(),
            "query": "guia"
        });
        writeln!(sin, "{}", sreq).unwrap();
        sin.flush().unwrap();
        line.clear();
        reader.read_line(&mut line).unwrap();
        let sresp: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(sresp["files"].as_array().unwrap().len(), 1);

        // 3. Modify watched README.md and verify live-reload push event arrives
        std::fs::write(tmp_root.join("README.md"), "# Hola Actualizado\n").unwrap();
        line.clear();
        reader.read_line(&mut line).unwrap();
        let push: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(push.get("push").and_then(|v| v.as_str()), Some("reload"));
        assert_eq!(push.get("reason").and_then(|v| v.as_str()), Some("content"));

        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&tmp_root);
    }
}
