//! Three-way semantic merge of JSON documents.
//!
//! `base` is the common ancestor, `ours` the request applied to the base and
//! `theirs` the current head. Objects merge member-wise, arrays of UID
//! objects merge element-wise by `uid` (head order, new elements of ours
//! appended), any other array is an atomic value. Changes on disjoint paths
//! merge; the same path changed differently on both sides is a value
//! conflict; delete against modify is a delete conflict; concurrent edits of
//! an atomic array are an array conflict. Merges never silently overwrite.
use crate::Json;
use crate::pointer::escape_token;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConflictKind {
    /// Same field changed to different values.
    Value,
    /// One side deleted what the other side modified.
    Delete,
    /// An atomic array (or whole value) replaced on one side while the other changed it.
    Array,
}

/// Three-way summary at one pointer (values are `None` when absent).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Conflict {
    pub pointer: String,
    pub kind: ConflictKind,
    pub base: Option<Json>,
    pub ours: Option<Json>,
    pub theirs: Option<Json>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergeOutcome {
    /// Merged document; at conflicting pointers it keeps the head (`theirs`) value.
    pub merged: Json,
    pub conflicts: Vec<Conflict>,
}
impl MergeOutcome {
    pub fn is_clean(&self) -> bool {
        self.conflicts.is_empty()
    }
}

pub fn merge3(base: &Json, ours: &Json, theirs: &Json) -> MergeOutcome {
    let mut conflicts = vec![];
    let merged = merge(
        Some(base),
        Some(ours),
        Some(theirs),
        String::new(),
        &mut conflicts,
    )
    .unwrap_or(Json::Null);
    MergeOutcome { merged, conflicts }
}

fn uid_array(a: &Json) -> bool {
    a.as_array()
        .is_some_and(|v| !v.is_empty() && v.iter().all(|e| e.uid().is_some()))
}
fn keyed(v: Option<&Json>) -> bool {
    v.is_none_or(|v| uid_array(v) || v.as_array().is_some_and(Vec::is_empty))
}

fn merge(
    b: Option<&Json>,
    o: Option<&Json>,
    t: Option<&Json>,
    ptr: String,
    conflicts: &mut Vec<Conflict>,
) -> Option<Json> {
    if o == t {
        return o.cloned();
    }
    if o == b {
        return t.cloned();
    }
    if t == b {
        return o.cloned();
    }
    let conflict = |kind, conflicts: &mut Vec<Conflict>| {
        conflicts.push(Conflict {
            pointer: ptr.clone(),
            kind,
            base: b.cloned(),
            ours: o.cloned(),
            theirs: t.cloned(),
        });
        t.cloned()
    };
    match (o, t) {
        (Some(Json::Object(om)), Some(Json::Object(tm)))
            if b.is_none_or(|b| matches!(b, Json::Object(_))) =>
        {
            let empty = Json::object();
            let b = b.unwrap_or(&empty);
            let mut out: Vec<(String, Json)> = vec![];
            // Head order first, then members only ours introduced.
            let mut keys: Vec<&str> = tm.iter().map(|(k, _)| k.as_str()).collect();
            for (k, _) in om {
                if !keys.contains(&k.as_str()) && b.get(k).is_none() {
                    keys.push(k);
                }
            }
            for (k, _) in om.iter().chain(b.as_object().into_iter().flatten()) {
                if !keys.contains(&k.as_str()) {
                    keys.push(k);
                }
            }
            for k in keys {
                let p = format!("{ptr}/{}", escape_token(k));
                if let Some(v) = merge(
                    b.get(k),
                    o.and_then(|x| x.get(k)),
                    t.and_then(|x| x.get(k)),
                    p,
                    conflicts,
                ) {
                    out.push((k.to_string(), v));
                }
            }
            Some(Json::Object(out))
        }
        (Some(Json::Array(oa)), Some(Json::Array(ta)))
            if keyed(b) && keyed(o) && keyed(t) && (!oa.is_empty() || !ta.is_empty()) =>
        {
            let find = |arr: Option<&Json>, uid: &str| -> Option<Json> {
                arr.and_then(Json::as_array)?
                    .iter()
                    .find(|e| e.uid() == Some(uid))
                    .cloned()
            };
            let mut order: Vec<String> = ta
                .iter()
                .filter_map(|e| e.uid().map(str::to_string))
                .collect();
            for e in oa {
                let u = e.uid().unwrap_or_default();
                if !order.iter().any(|x| x == u) {
                    order.push(u.to_string());
                }
            }
            for e in b.and_then(Json::as_array).into_iter().flatten() {
                let u = e.uid().unwrap_or_default();
                if !order.iter().any(|x| x == u) {
                    order.push(u.to_string());
                }
            }
            let mut out = vec![];
            for uid in order {
                let (eb, eo, et) = (find(b, &uid), find(o, &uid), find(t, &uid));
                let p = format!("{ptr}/{}", escape_token(&uid));
                if let Some(v) = merge(eb.as_ref(), eo.as_ref(), et.as_ref(), p, conflicts) {
                    out.push(v);
                }
            }
            Some(Json::Array(out))
        }
        (None, _) | (_, None) => conflict(ConflictKind::Delete, conflicts),
        (Some(Json::Array(_)), _) | (_, Some(Json::Array(_))) => {
            conflict(ConflictKind::Array, conflicts)
        }
        _ => conflict(ConflictKind::Value, conflicts),
    }
}
