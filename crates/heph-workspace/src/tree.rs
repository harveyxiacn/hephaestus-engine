//! Source trees: path rules, exclusion of derived/secret content, the BLAKE3
//! Merkle `treeHash`, and the write-once content-addressed object store.
use crate::{WorkspaceError, io_err};
use heph_format::{blake3, blake3_tag, hex, parse_blake3_tag};
use heph_schema::ErrorCode;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// One file of a tree.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    /// `blake3:<hex>` of the content.
    pub hash: String,
    pub size: u64,
}
/// Relative path (forward slashes) → content entry.
pub type Tree = BTreeMap<String, FileEntry>;

/// Validate and normalize a project-relative path. Absolute paths, `..`,
/// empty segments, backslashes, drive prefixes and control characters are
/// rejected so a resolved path always stays inside the root.
pub fn normalize_path(path: &str) -> Result<String, WorkspaceError> {
    let bad = |why: &str| {
        WorkspaceError::new(
            ErrorCode::IoPermission,
            format!("illegal project path '{path}': {why}"),
        )
        .at(path)
    };
    if path.is_empty() {
        return Err(bad("empty"));
    }
    if path.contains('\\') || path.contains(':') || path.chars().any(char::is_control) {
        return Err(bad("backslash, drive or control character"));
    }
    if path.starts_with('/') {
        return Err(bad("absolute"));
    }
    let mut parts = vec![];
    for seg in path.split('/') {
        match seg {
            "" | "." => return Err(bad("empty or '.' segment")),
            ".." => return Err(bad("parent traversal")),
            s => parts.push(s),
        }
    }
    Ok(parts.join("/"))
}

/// Which relative paths belong to the source tree.
#[derive(Clone, Debug, Default)]
pub struct TreeFilter {
    patterns: Vec<String>,
}
const ALWAYS_EXCLUDED_DIRS: &[&str] = &[
    ".heph/",
    ".git/",
    "target/",
    "node_modules/",
    "dist/",
    "build/",
];
const SECRET_PATTERNS: &[&str] = &[
    ".env",
    ".env.*",
    "*.pem",
    "*.key",
    "*.p12",
    "id_rsa*",
    "id_ed25519*",
    "daemon.json",
];
impl TreeFilter {
    /// Built-in exclusions plus `.hephignore` and the manifest's export outDirs.
    pub fn load(root: &Path) -> Self {
        let mut patterns: Vec<String> = vec![];
        if let Ok(text) = std::fs::read_to_string(root.join(".hephignore")) {
            for line in text.lines() {
                let l = line.trim();
                if !l.is_empty() && !l.starts_with('#') {
                    patterns.push(l.trim_start_matches('/').to_string());
                }
            }
        }
        if let Ok(text) = std::fs::read_to_string(root.join("heph.project.json"))
            && let Ok(j) = heph_format::Json::parse(&text)
            && let Some(export) = j.get("export")
        {
            for target in [
                "web",
                "threejs",
                "windows-x64",
                "linux-x64",
                "macos-arm64",
                "headless",
            ] {
                if let Some(dir) = export
                    .get(target)
                    .and_then(|t| t.get("outDir"))
                    .and_then(|d| d.as_str())
                    && let Ok(d) = normalize_path(dir.trim_end_matches('/'))
                {
                    patterns.push(format!("{d}/"));
                }
            }
        }
        Self { patterns }
    }
    pub fn excluded(&self, rel: &str) -> bool {
        let base = rel.rsplit('/').next().unwrap_or(rel);
        ALWAYS_EXCLUDED_DIRS
            .iter()
            .any(|d| rel.starts_with(d) || rel.contains(&format!("/{d}")))
            || SECRET_PATTERNS.iter().any(|p| glob(p, base))
            || self.patterns.iter().any(|p| {
                if let Some(dir) = p.strip_suffix('/') {
                    rel == dir || rel.starts_with(p.as_str())
                } else if p.contains('/') {
                    glob(p, rel)
                } else {
                    glob(p, base) || rel.split('/').any(|seg| glob(p, seg))
                }
            })
    }
}
/// `*` matches within a segment, `**` across segments.
pub fn glob(pattern: &str, text: &str) -> bool {
    fn go(p: &[u8], t: &[u8]) -> bool {
        match p.first() {
            None => t.is_empty(),
            Some(b'*') if p.get(1) == Some(&b'*') => (0..=t.len()).any(|i| go(&p[2..], &t[i..])),
            Some(b'*') => (0..=t.len())
                .take_while(|&i| i == 0 || t[i - 1] != b'/')
                .any(|i| go(&p[1..], &t[i..])),
            Some(&c) => t.first() == Some(&c) && go(&p[1..], &t[1..]),
        }
    }
    go(pattern.as_bytes(), text.as_bytes())
}

/// Scan the working directory. Symlinks are never followed.
pub fn scan(root: &Path, filter: &TreeFilter) -> Result<BTreeMap<String, Vec<u8>>, WorkspaceError> {
    let mut out = BTreeMap::new();
    let mut stack = vec![(root.to_path_buf(), String::new())];
    while let Some((dir, prefix)) = stack.pop() {
        let entries = std::fs::read_dir(&dir).map_err(|e| io_err(&dir, e))?;
        for entry in entries {
            let entry = entry.map_err(|e| io_err(&dir, e))?;
            let ft = entry.file_type().map_err(|e| io_err(&entry.path(), e))?;
            if ft.is_symlink() {
                continue;
            }
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            let rel = format!("{prefix}{name}");
            if ft.is_dir() {
                if !filter.excluded(&format!("{rel}/")) {
                    stack.push((entry.path(), format!("{rel}/")));
                }
            } else if ft.is_file() && !filter.excluded(&rel) && normalize_path(&rel).is_ok() {
                let bytes = std::fs::read(entry.path()).map_err(|e| io_err(&entry.path(), e))?;
                out.insert(rel, bytes);
            }
        }
    }
    Ok(out)
}
pub fn entry_for(bytes: &[u8]) -> FileEntry {
    FileEntry {
        hash: blake3_tag(&blake3(bytes)),
        size: bytes.len() as u64,
    }
}

/// Merkle root over the directory structure: a file contributes its content
/// digest; a directory hashes its children sorted by name, each as
/// kind byte, length-prefixed name and child digest.
pub fn tree_hash(tree: &Tree) -> String {
    #[derive(Default)]
    struct Dir<'a> {
        files: BTreeMap<&'a str, [u8; 32]>,
        dirs: BTreeMap<&'a str, Dir<'a>>,
    }
    fn digest(d: &Dir) -> [u8; 32] {
        let mut names: Vec<(&str, u8, [u8; 32])> = d
            .files
            .iter()
            .map(|(n, h)| (*n, b'f', *h))
            .chain(d.dirs.iter().map(|(n, sub)| (*n, b'd', digest(sub))))
            .collect();
        names.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        let mut h = blake3::Hasher::new();
        h.update(b"heph-tree/1\0");
        for (name, kind, child) in names {
            h.update(&[kind]);
            h.update(&(name.len() as u64).to_le_bytes());
            h.update(name.as_bytes());
            h.update(&child);
        }
        *h.finalize().as_bytes()
    }
    let mut root = Dir::default();
    for (path, entry) in tree {
        let mut parts: Vec<&str> = path.split('/').collect();
        let file = parts.pop().unwrap_or_default();
        let mut cur = &mut root;
        for p in parts {
            cur = cur.dirs.entry(p).or_default();
        }
        cur.files
            .insert(file, parse_blake3_tag(&entry.hash).unwrap_or([0; 32]));
    }
    blake3_tag(&digest(&root))
}

/// Write-once content-addressed objects under `.heph/objects/aa/bbbb…`.
#[derive(Clone, Debug)]
pub struct ObjectStore {
    dir: PathBuf,
}
impl ObjectStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }
    fn path(&self, tag: &str) -> Option<PathBuf> {
        let d = parse_blake3_tag(tag)?;
        let h = hex(&d);
        Some(self.dir.join(&h[..2]).join(&h[2..]))
    }
    pub fn contains(&self, tag: &str) -> bool {
        self.path(tag).is_some_and(|p| p.is_file())
    }
    /// Store bytes; returns the tag. Existing objects are never rewritten.
    pub fn put(&self, bytes: &[u8]) -> Result<String, WorkspaceError> {
        let tag = blake3_tag(&blake3(bytes));
        let path = self.path(&tag).expect("own tag");
        if !path.is_file() {
            write_atomic(&path, bytes, true)?;
        }
        Ok(tag)
    }
    /// Read and verify an object.
    pub fn get(&self, tag: &str) -> Result<Vec<u8>, WorkspaceError> {
        let path = self.path(tag).ok_or_else(|| {
            WorkspaceError::new(
                ErrorCode::InternalInvariant,
                format!("bad object tag {tag}"),
            )
        })?;
        let bytes = std::fs::read(&path).map_err(|e| io_err(&path, e))?;
        if blake3_tag(&blake3(&bytes)) != tag {
            return Err(WorkspaceError::new(
                ErrorCode::InternalInvariant,
                format!("object {tag} is corrupt"),
            ));
        }
        Ok(bytes)
    }
}

/// Write via temp file + rename; optionally fsync the data first.
pub fn write_atomic(path: &Path, bytes: &[u8], sync: bool) -> Result<(), WorkspaceError> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
    }
    let tmp = path.with_extension(format!(
        "{}tmp-{}",
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| format!("{e}."))
            .unwrap_or_default(),
        std::process::id()
    ));
    {
        let mut f = std::fs::File::create(&tmp).map_err(|e| io_err(&tmp, e))?;
        f.write_all(bytes).map_err(|e| io_err(&tmp, e))?;
        if sync {
            f.sync_all().map_err(|e| io_err(&tmp, e))?;
        }
    }
    std::fs::rename(&tmp, path).map_err(|e| io_err(path, e))
}
