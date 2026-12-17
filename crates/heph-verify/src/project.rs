//! Project loading for verification: manifest, policy, scenes, specs, input
//! actions and host-side tilemap collision resolution.
use heph_format::{FormatError, Json};
use heph_schema::{ErrorCode, HephSpec, Issue, IssueSeverity, Policy, ProjectManifest, SceneDoc};
use heph_sim::TileCollisions;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(crate) fn mk_issue(
    code: ErrorCode,
    severity: IssueSeverity,
    rule: &str,
    message: impl Into<String>,
    pointer: Option<String>,
) -> Issue {
    let mut extra = BTreeMap::new();
    extra.insert("rule".to_string(), serde_json::Value::String(rule.into()));
    Issue {
        code: heph_format::code_str(&code),
        severity,
        message: message.into(),
        pointer,
        hint: None,
        docs: None,
        tick: None,
        extra,
    }
}

/// Action id → input slot. Axis actions use `axes[index]`, buttons use bit `index`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActionMap {
    pub actions: Vec<(String, ActionKind)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    Axis,
    Button,
}
impl ActionMap {
    pub fn parse(doc: &Json) -> Self {
        let actions = doc
            .get("actions")
            .and_then(Json::as_array)
            .into_iter()
            .flatten()
            .filter_map(|a| {
                let id = a.get("id")?.as_str()?.to_string();
                let kind = match a.get("kind").and_then(Json::as_str) {
                    Some("button") => ActionKind::Button,
                    _ => ActionKind::Axis,
                };
                Some((id, kind))
            })
            .collect();
        Self { actions }
    }
    pub fn slot(&self, id: &str) -> Option<(usize, ActionKind)> {
        self.actions
            .iter()
            .position(|(a, _)| a == id)
            .map(|i| (i, self.actions[i].1))
    }
}

/// A project read fully into memory (from a directory or an isolated tree copy).
#[derive(Clone, Debug)]
pub struct LoadedProject {
    pub root: Option<PathBuf>,
    pub files: BTreeMap<String, Vec<u8>>,
    pub manifest: ProjectManifest,
    pub policy: Option<Policy>,
    pub scenes: BTreeMap<String, SceneDoc>,
    pub specs: BTreeMap<String, HephSpec>,
    pub actions: ActionMap,
    /// Parse/schema problems found while loading (reported by `check`).
    pub load_issues: Vec<Issue>,
}

const SKIP_DIRS: &[&str] = &[".heph", ".git", "target", "node_modules", "dist", "build"];

impl LoadedProject {
    /// Read a project directory (derived directories are skipped).
    pub fn load(dir: impl AsRef<Path>) -> Result<Self, FormatError> {
        let dir = dir.as_ref();
        let mut files = BTreeMap::new();
        let mut stack = vec![(dir.to_path_buf(), String::new())];
        while let Some((d, prefix)) = stack.pop() {
            let entries = std::fs::read_dir(&d).map_err(|e| {
                FormatError::new(ErrorCode::IoNotFound, format!("{}: {e}", d.display()))
            })?;
            for e in entries.flatten() {
                let Some(name) = e.file_name().to_str().map(str::to_string) else {
                    continue;
                };
                let Ok(ft) = e.file_type() else { continue };
                if ft.is_symlink() {
                    continue;
                }
                if ft.is_dir() {
                    if !SKIP_DIRS.contains(&name.as_str()) {
                        stack.push((e.path(), format!("{prefix}{name}/")));
                    }
                } else if let Ok(bytes) = std::fs::read(e.path()) {
                    files.insert(format!("{prefix}{name}"), bytes);
                }
            }
        }
        let mut p = Self::from_files(files)?;
        p.root = Some(dir.to_path_buf());
        Ok(p)
    }
    /// Build from an in-memory file map (e.g. a fixed workspace revision).
    pub fn from_files(files: BTreeMap<String, Vec<u8>>) -> Result<Self, FormatError> {
        let text = |p: &str| -> Result<String, FormatError> {
            let b = files.get(p).ok_or_else(|| {
                FormatError::new(ErrorCode::IoNotFound, format!("{p} not found")).at(p)
            })?;
            String::from_utf8(b.clone())
                .map_err(|_| FormatError::new(ErrorCode::ContractSchemaInvalid, "not UTF-8").at(p))
        };
        let manifest: ProjectManifest = heph_format::from_str(&text("heph.project.json")?)
            .map_err(|e| e.at("heph.project.json"))?;
        let mut load_issues = vec![];
        let policy = if files.contains_key("heph.policy.json") {
            match heph_format::from_str::<Policy>(&text("heph.policy.json")?) {
                Ok(p) => Some(p),
                Err(e) => {
                    load_issues.push(mk_issue(
                        e.code,
                        IssueSeverity::Error,
                        "policy.schema",
                        e.message,
                        Some("heph.policy.json".into()),
                    ));
                    None
                }
            }
        } else {
            None
        };
        let mut scenes = BTreeMap::new();
        let mut specs = BTreeMap::new();
        for path in files.keys() {
            if path.ends_with(".scene.json") {
                match text(path).and_then(|t| heph_format::from_str::<SceneDoc>(&t)) {
                    Ok(s) => {
                        scenes.insert(path.clone(), s);
                    }
                    Err(e) => load_issues.push(mk_issue(
                        e.code,
                        IssueSeverity::Error,
                        "scene.schema",
                        e.message,
                        Some(path.clone()),
                    )),
                }
            } else if path.ends_with(".hephspec.json") {
                match text(path).and_then(|t| heph_format::from_str::<HephSpec>(&t)) {
                    Ok(s) => {
                        specs.insert(path.clone(), s);
                    }
                    Err(e) => load_issues.push(mk_issue(
                        e.code,
                        IssueSeverity::Error,
                        "spec.schema",
                        e.message,
                        Some(path.clone()),
                    )),
                }
            }
        }
        let actions = manifest
            .input
            .as_ref()
            .and_then(|p| files.get(p))
            .and_then(|b| Json::parse_bytes(b).ok())
            .map(|j| ActionMap::parse(&j))
            .unwrap_or_default();
        Ok(Self {
            root: None,
            files,
            manifest,
            policy,
            scenes,
            specs,
            actions,
            load_issues,
        })
    }
    pub fn has_file(&self, path: &str) -> bool {
        self.files.contains_key(path)
    }
    pub fn json(&self, path: &str) -> Option<Json> {
        Json::parse_bytes(self.files.get(path)?).ok()
    }
    pub fn start_scene(&self) -> &str {
        &self.manifest.start_scene
    }
    /// Resolve a spec/scene reference (`scenes/main.scene.json`, `main`, `scene/main`).
    pub fn scene_path(&self, reference: &str) -> Option<String> {
        if self.scenes.contains_key(reference) {
            return Some(reference.to_string());
        }
        let id = reference.strip_prefix("scene/").unwrap_or(reference);
        let candidate = format!("scenes/{id}.scene.json");
        if self.scenes.contains_key(&candidate) {
            return Some(candidate);
        }
        self.scenes
            .iter()
            .find(|(_, s)| s.id == reference || s.id == format!("scene/{id}"))
            .map(|(p, _)| p.clone())
    }
    /// Host-side tilemap resolution: solid cells of collision layers.
    /// Cell `[x, y, tile]` lands at row `offset.y + y`, column `offset.x + x`.
    pub fn tile_collisions(&self, scene: &SceneDoc) -> (TileCollisions, Vec<String>) {
        let mut out = TileCollisions::new();
        let mut problems = vec![];
        for e in &scene.entities {
            let Some(map) = e
                .components
                .tilemap2d
                .as_ref()
                .filter(|m| m.collision == Some(true))
            else {
                continue;
            };
            let Some(doc) = self.json(&map.file) else {
                problems.push(format!("tilemap {} not found", map.file));
                continue;
            };
            let mut solid_ids = BTreeSet::new();
            for ts in doc
                .get("tilesets")
                .and_then(Json::as_array)
                .into_iter()
                .flatten()
            {
                for (id, _) in ts
                    .get("collision")
                    .and_then(|c| c.get("tiles"))
                    .and_then(Json::as_object)
                    .into_iter()
                    .flatten()
                {
                    if let Ok(n) = id.parse::<i64>() {
                        solid_ids.insert(n);
                    }
                }
            }
            let cells = out.entry(map.file.clone()).or_default();
            for (li, layer) in doc
                .get("layers")
                .and_then(Json::as_array)
                .into_iter()
                .flatten()
                .enumerate()
            {
                if layer.get("collision").and_then(Json::as_bool) != Some(true) {
                    continue;
                }
                let off = layer.get("offset").and_then(Json::as_array);
                let ox = off
                    .and_then(|o| o.first())
                    .and_then(Json::as_i64)
                    .unwrap_or(0);
                let oy = off
                    .and_then(|o| o.get(1))
                    .and_then(Json::as_i64)
                    .unwrap_or(0);
                for cell in layer
                    .get("cells")
                    .and_then(Json::as_array)
                    .into_iter()
                    .flatten()
                {
                    let c = cell.as_array();
                    let get = |i: usize| c.and_then(|c| c.get(i)).and_then(Json::as_i64);
                    if let (Some(x), Some(y), Some(t)) = (get(0), get(1), get(2))
                        && solid_ids.contains(&t)
                    {
                        cells.insert((li as u32, (oy + y) as i32, (ox + x) as i32));
                    }
                }
            }
        }
        (out, problems)
    }
}
