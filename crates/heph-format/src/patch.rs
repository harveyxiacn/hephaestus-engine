//! RFC 6902 JSON Patch (add/remove/replace/move/copy/test) applied atomically
//! with generation of the exact inverse patch.
use crate::pointer::{Step, get_steps, get_steps_mut, resolve, uid_pointer};
use crate::{FormatError, Json};
use heph_schema::ErrorCode;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
pub enum PatchOp {
    Add { path: String, value: Json },
    Remove { path: String },
    Replace { path: String, value: Json },
    Move { from: String, path: String },
    Copy { from: String, path: String },
    Test { path: String, value: Json },
}
impl PatchOp {
    pub fn path(&self) -> &str {
        match self {
            PatchOp::Add { path, .. }
            | PatchOp::Remove { path }
            | PatchOp::Replace { path, .. }
            | PatchOp::Move { path, .. }
            | PatchOp::Copy { path, .. }
            | PatchOp::Test { path, .. } => path,
        }
    }
    pub fn from_path(&self) -> Option<&str> {
        match self {
            PatchOp::Move { from, .. } | PatchOp::Copy { from, .. } => Some(from),
            _ => None,
        }
    }
    pub fn value(&self) -> Option<&Json> {
        match self {
            PatchOp::Add { value, .. }
            | PatchOp::Replace { value, .. }
            | PatchOp::Test { value, .. } => Some(value),
            _ => None,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            PatchOp::Add { .. } => "add",
            PatchOp::Remove { .. } => "remove",
            PatchOp::Replace { .. } => "replace",
            PatchOp::Move { .. } => "move",
            PatchOp::Copy { .. } => "copy",
            PatchOp::Test { .. } => "test",
        }
    }
    pub fn is_test(&self) -> bool {
        matches!(self, PatchOp::Test { .. })
    }
}

/// Domain rules layered on plain RFC 6902.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchOptions {
    /// Reject edits of `uid` members of UID-carrying objects.
    pub protect_uid: bool,
    /// Removing `/entities/<x>` also removes every descendant entity (by `parent`).
    pub cascade_entities: bool,
}
impl PatchOptions {
    /// Rules for scene and prefab documents.
    pub fn scene() -> Self {
        Self {
            protect_uid: true,
            cascade_entities: true,
        }
    }
}

/// Result of a successful patch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Applied {
    pub doc: Json,
    /// Applying `inverse` to `doc` restores the input document exactly.
    pub inverse: Vec<PatchOp>,
    /// UIDs of entities removed (including cascaded descendants).
    pub removed_uids: Vec<String>,
    /// UIDs of entities added.
    pub added_uids: Vec<String>,
}

fn fail(code: ErrorCode, ptr: &str, msg: impl Into<String>) -> FormatError {
    FormatError::new(code, msg).at(ptr)
}
fn pointer_of(steps: &[Step]) -> String {
    let mut out = String::new();
    for s in steps {
        out.push('/');
        match s {
            Step::Key(k) => out.push_str(&crate::pointer::escape_token(k)),
            Step::Index(i) => out.push_str(&i.to_string()),
            Step::Append => out.push('-'),
        }
    }
    out
}

struct Ctx<'a> {
    doc: Json,
    inverse: Vec<PatchOp>,
    removed: Vec<String>,
    added: Vec<String>,
    opts: &'a PatchOptions,
}
impl Ctx<'_> {
    fn uidify(&self, ptr: &str, keep_last: bool) -> String {
        uid_pointer(&self.doc, ptr, keep_last).unwrap_or_else(|_| ptr.to_string())
    }
    fn check_uid_edit(
        &self,
        steps: &[Step],
        ptr: &str,
        new: Option<&Json>,
    ) -> Result<(), FormatError> {
        if !self.opts.protect_uid {
            return Ok(());
        }
        if let Some(Step::Key(k)) = steps.last()
            && k == "uid"
            && get_steps(&self.doc, &steps[..steps.len() - 1]).is_some_and(|p| p.uid().is_some())
        {
            return Err(fail(
                ErrorCode::ContractBadUid,
                ptr,
                "entity uid is immutable",
            ));
        }
        if let (Some(Step::Index(_)), Some(new)) = (steps.last(), new)
            && let Some(old) = get_steps(&self.doc, steps).and_then(Json::uid)
            && new.uid() != Some(old)
        {
            return Err(fail(
                ErrorCode::ContractBadUid,
                ptr,
                format!("replacing element '{old}' must keep its uid"),
            ));
        }
        Ok(())
    }
    /// Insert at resolved steps; records the inverse.
    fn insert(&mut self, steps: &[Step], ptr: &str, value: Json) -> Result<(), FormatError> {
        let Some((last, parent_steps)) = steps.split_last() else {
            // Whole-document add == replace.
            let old = std::mem::replace(&mut self.doc, value);
            self.inverse.push(PatchOp::Replace {
                path: String::new(),
                value: old,
            });
            return Ok(());
        };
        self.check_uid_edit(steps, ptr, None)?;
        let added_uid = value.uid().map(str::to_string);
        let parent = get_steps_mut(&mut self.doc, parent_steps).ok_or_else(|| {
            fail(
                ErrorCode::ContractInvalidPointer,
                ptr,
                "parent does not exist",
            )
        })?;
        let inv = match (last, parent) {
            (Step::Key(k), node @ Json::Object(_)) => {
                let old = node.set(k, value);
                let p = pointer_of(steps);
                match old {
                    Some(old) => PatchOp::Replace {
                        path: p,
                        value: old,
                    },
                    None => PatchOp::Remove { path: p },
                }
            }
            (Step::Index(i), Json::Array(a)) => {
                a.insert(*i, value);
                PatchOp::Remove {
                    path: pointer_of(steps),
                }
            }
            (Step::Append, Json::Array(a)) => {
                a.push(value);
                let mut s = parent_steps.to_vec();
                s.push(Step::Index(a.len() - 1));
                PatchOp::Remove {
                    path: pointer_of(&s),
                }
            }
            _ => {
                return Err(fail(
                    ErrorCode::ContractInvalidPointer,
                    ptr,
                    "target container type mismatch",
                ));
            }
        };
        if let Some(uid) = added_uid
            && is_entity_slot(steps)
        {
            self.added.push(uid);
        }
        let inv = self.uidify_op(inv);
        self.inverse.push(inv);
        Ok(())
    }
    fn uidify_op(&self, op: PatchOp) -> PatchOp {
        match op {
            PatchOp::Remove { path } => PatchOp::Remove {
                path: self.uidify(&path, false),
            },
            PatchOp::Replace { path, value } => PatchOp::Replace {
                path: self.uidify(&path, false),
                value,
            },
            PatchOp::Add { path, value } => PatchOp::Add {
                path: self.uidify(&path, true),
                value,
            },
            other => other,
        }
    }
    /// Remove at resolved steps; records the inverse and returns the value.
    fn take(&mut self, steps: &[Step], ptr: &str) -> Result<Json, FormatError> {
        let Some((last, parent_steps)) = steps.split_last() else {
            return Err(fail(
                ErrorCode::ContractPatchFailed,
                ptr,
                "cannot remove the document root",
            ));
        };
        self.check_uid_edit(steps, ptr, None)?;
        if self.opts.cascade_entities
            && is_entity_slot(steps)
            && let Step::Index(i) = last
        {
            return self.take_entity(*i, ptr);
        }
        let parent = get_steps_mut(&mut self.doc, parent_steps).ok_or_else(|| {
            fail(
                ErrorCode::ContractInvalidPointer,
                ptr,
                "parent does not exist",
            )
        })?;
        let old = match (last, parent) {
            (Step::Key(k), node @ Json::Object(_)) => node
                .remove(k)
                .ok_or_else(|| fail(ErrorCode::ContractInvalidPointer, ptr, "member not found"))?,
            (Step::Index(i), Json::Array(a)) if *i < a.len() => a.remove(*i),
            _ => {
                return Err(fail(
                    ErrorCode::ContractInvalidPointer,
                    ptr,
                    "target does not exist",
                ));
            }
        };
        let inv = self.uidify_op(PatchOp::Add {
            path: pointer_of(steps),
            value: old.clone(),
        });
        self.inverse.push(inv);
        Ok(old)
    }
    fn take_entity(&mut self, index: usize, ptr: &str) -> Result<Json, FormatError> {
        let arr = self
            .doc
            .get("entities")
            .and_then(Json::as_array)
            .ok_or_else(|| fail(ErrorCode::ContractInvalidPointer, ptr, "no entities array"))?;
        let root = arr.get(index).ok_or_else(|| {
            fail(
                ErrorCode::ContractInvalidPointer,
                ptr,
                "entity index out of range",
            )
        })?;
        let mut doomed = vec![index];
        if let Some(uid) = root.uid() {
            let mut frontier = vec![uid.to_string()];
            while let Some(p) = frontier.pop() {
                for (j, e) in arr.iter().enumerate() {
                    if e.get("parent").and_then(Json::as_str) == Some(p.as_str())
                        && !doomed.contains(&j)
                    {
                        doomed.push(j);
                        if let Some(u) = e.uid() {
                            frontier.push(u.to_string());
                        }
                    }
                }
            }
        }
        doomed.sort_unstable_by(|a, b| b.cmp(a));
        let mut root_value = Json::Null;
        for j in doomed {
            let arr = self
                .doc
                .get_mut("entities")
                .and_then(Json::as_array_mut)
                .expect("entities array checked above");
            let old = arr.remove(j);
            if let Some(u) = old.uid() {
                self.removed.push(u.to_string());
            }
            if j == index {
                root_value = old.clone();
            }
            self.inverse.push(PatchOp::Add {
                path: format!("/entities/{j}"),
                value: old,
            });
        }
        Ok(root_value)
    }
    fn apply(&mut self, op: &PatchOp) -> Result<(), FormatError> {
        match op {
            PatchOp::Add { path, value } => {
                let steps = resolve(&self.doc, path, true)?;
                self.insert(&steps, path, value.clone())
            }
            PatchOp::Remove { path } => {
                let steps = resolve(&self.doc, path, false)?;
                self.take(&steps, path).map(drop)
            }
            PatchOp::Replace { path, value } => {
                let steps = resolve(&self.doc, path, false)?;
                self.check_uid_edit(&steps, path, Some(value))?;
                let slot = get_steps_mut(&mut self.doc, &steps).ok_or_else(|| {
                    fail(
                        ErrorCode::ContractInvalidPointer,
                        path,
                        "replace target does not exist",
                    )
                })?;
                let old = std::mem::replace(slot, value.clone());
                let inv = self.uidify_op(PatchOp::Replace {
                    path: pointer_of(&steps),
                    value: old,
                });
                self.inverse.push(inv);
                Ok(())
            }
            PatchOp::Move { from, path } => {
                let from_steps = resolve(&self.doc, from, false)?;
                let to_steps = resolve(&self.doc, path, true)?;
                if to_steps.len() > from_steps.len()
                    && to_steps[..from_steps.len()] == from_steps[..]
                {
                    return Err(fail(
                        ErrorCode::ContractPatchFailed,
                        path,
                        "cannot move a value into its own child",
                    ));
                }
                if from_steps == to_steps {
                    return Ok(());
                }
                let opts = PatchOptions {
                    cascade_entities: false,
                    ..*self.opts
                };
                let mut sub = Ctx {
                    doc: std::mem::take(&mut self.doc),
                    inverse: std::mem::take(&mut self.inverse),
                    removed: vec![],
                    added: vec![],
                    opts: &opts,
                };
                let v = sub.take(&from_steps, from)?;
                let to = resolve(&sub.doc, path, true)?;
                sub.insert(&to, path, v)?;
                self.doc = sub.doc;
                self.inverse = sub.inverse;
                Ok(())
            }
            PatchOp::Copy { from, path } => {
                let v = crate::pointer::get(&self.doc, from)
                    .cloned()
                    .ok_or_else(|| {
                        fail(
                            ErrorCode::ContractInvalidPointer,
                            from,
                            "copy source missing",
                        )
                    })?;
                let steps = resolve(&self.doc, path, true)?;
                self.insert(&steps, path, v)
            }
            PatchOp::Test { path, value } => {
                let actual = crate::pointer::get(&self.doc, path);
                if actual != Some(value) {
                    return Err(fail(
                        ErrorCode::ConflictValue,
                        path,
                        format!(
                            "test failed: expected {}, found {}",
                            value.to_compact_string(),
                            actual.map_or_else(|| "<missing>".into(), Json::to_compact_string)
                        ),
                    ));
                }
                Ok(())
            }
        }
    }
}
fn is_entity_slot(steps: &[Step]) -> bool {
    steps.len() == 2
        && steps[0] == Step::Key("entities".into())
        && !matches!(steps[1], Step::Key(_))
}

/// Apply all ops or none. On failure the error carries the failing op index.
pub fn apply_patch(
    doc: &Json,
    ops: &[PatchOp],
    opts: &PatchOptions,
) -> Result<Applied, FormatError> {
    let mut ctx = Ctx {
        doc: doc.clone(),
        inverse: vec![],
        removed: vec![],
        added: vec![],
        opts,
    };
    for (i, op) in ops.iter().enumerate() {
        ctx.apply(op).map_err(|e| e.with_op(i))?;
    }
    let mut inverse = ctx.inverse;
    inverse.reverse();
    Ok(Applied {
        doc: ctx.doc,
        inverse,
        removed_uids: ctx.removed,
        added_uids: ctx.added,
    })
}

/// Compute a minimal-ish patch turning `from` into `to` (objects member-wise,
/// arrays of UID objects element-wise by uid when order is unchanged,
/// otherwise whole-value replacement).
pub fn diff(from: &Json, to: &Json) -> Vec<PatchOp> {
    let mut out = vec![];
    diff_into(from, to, String::new(), &mut out);
    out
}
fn diff_into(a: &Json, b: &Json, ptr: String, out: &mut Vec<PatchOp>) {
    if a == b {
        return;
    }
    match (a, b) {
        (Json::Object(x), Json::Object(y)) => {
            for (k, v) in x {
                let p = format!("{ptr}/{}", crate::pointer::escape_token(k));
                match b.get(k) {
                    Some(w) => diff_into(v, w, p, out),
                    None => out.push(PatchOp::Remove { path: p }),
                }
            }
            for (k, w) in y {
                if a.get(k).is_none() {
                    out.push(PatchOp::Add {
                        path: format!("{ptr}/{}", crate::pointer::escape_token(k)),
                        value: w.clone(),
                    });
                }
            }
        }
        (Json::Array(x), Json::Array(y))
            if x.len() == y.len()
                && x.iter()
                    .zip(y)
                    .all(|(l, r)| l.uid().is_some() && l.uid() == r.uid()) =>
        {
            for (l, r) in x.iter().zip(y) {
                let uid = l.uid().unwrap_or_default();
                diff_into(
                    l,
                    r,
                    format!("{ptr}/{}", crate::pointer::escape_token(uid)),
                    out,
                );
            }
        }
        _ => out.push(PatchOp::Replace {
            path: ptr,
            value: b.clone(),
        }),
    }
}
