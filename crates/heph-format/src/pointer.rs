//! RFC 6901 JSON Pointer with UID addressing: on arrays a token that is not
//! an index selects the element object whose `uid` equals the token, so
//! `/entities/ent_7k3m9q2a/components/vehicle` is independent of entity order.
use crate::{FormatError, Json};
use heph_schema::ErrorCode;

/// One resolved pointer step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Key(String),
    Index(usize),
    /// `-` (or index == len) on an array: append position, only valid for insertion.
    Append,
}

fn bad(ptr: &str, msg: impl std::fmt::Display) -> FormatError {
    FormatError::new(ErrorCode::ContractInvalidPointer, format!("{msg}")).at(ptr)
}

/// Split a pointer into unescaped reference tokens.
pub fn parse_pointer(ptr: &str) -> Result<Vec<String>, FormatError> {
    if ptr.is_empty() {
        return Ok(vec![]);
    }
    let Some(rest) = ptr.strip_prefix('/') else {
        return Err(bad(ptr, "JSON Pointer must be empty or start with '/'"));
    };
    rest.split('/')
        .map(|t| {
            let mut out = String::with_capacity(t.len());
            let mut chars = t.chars();
            while let Some(c) = chars.next() {
                if c == '~' {
                    match chars.next() {
                        Some('0') => out.push('~'),
                        Some('1') => out.push('/'),
                        _ => return Err(bad(ptr, "invalid '~' escape")),
                    }
                } else {
                    out.push(c)
                }
            }
            Ok(out)
        })
        .collect()
}
pub fn escape_token(t: &str) -> String {
    t.replace('~', "~0").replace('/', "~1")
}
pub fn format_pointer<S: AsRef<str>>(tokens: &[S]) -> String {
    tokens
        .iter()
        .map(|t| format!("/{}", escape_token(t.as_ref())))
        .collect()
}
fn steps_to_pointer(steps: &[Step], len_hint: Option<usize>) -> String {
    let mut out = String::new();
    for s in steps {
        out.push('/');
        match s {
            Step::Key(k) => out.push_str(&escape_token(k)),
            Step::Index(i) => out.push_str(&i.to_string()),
            Step::Append => match len_hint {
                Some(n) => out.push_str(&n.to_string()),
                None => out.push('-'),
            },
        }
    }
    out
}

fn array_index(arr: &[Json], token: &str, ptr: &str, insert: bool) -> Result<Step, FormatError> {
    if token == "-" {
        return if insert {
            Ok(Step::Append)
        } else {
            Err(bad(ptr, "'-' only valid as the last token of add"))
        };
    }
    if !token.is_empty() && token.bytes().all(|b| b.is_ascii_digit()) {
        if token.len() > 1 && token.starts_with('0') {
            return Err(bad(ptr, format!("array index '{token}' has leading zeros")));
        }
        let i: usize = token
            .parse()
            .map_err(|_| bad(ptr, format!("array index '{token}' out of range")))?;
        return if i < arr.len() {
            Ok(Step::Index(i))
        } else if insert && i == arr.len() {
            Ok(Step::Append)
        } else {
            Err(FormatError::new(
                ErrorCode::ContractInvalidPointer,
                format!("array index {i} out of bounds (len {})", arr.len()),
            )
            .at(ptr))
        };
    }
    arr.iter()
        .position(|e| e.uid() == Some(token))
        .map(Step::Index)
        .ok_or_else(|| {
            FormatError::new(
                ErrorCode::PlayEntityNotFound,
                format!("no element with uid '{token}'"),
            )
            .at(ptr)
        })
}

/// Resolve `ptr` against `doc`. When `insert` is set the final token may name
/// a missing object key, `-`, or the array length (insertion position).
pub fn resolve(doc: &Json, ptr: &str, insert: bool) -> Result<Vec<Step>, FormatError> {
    let tokens = parse_pointer(ptr)?;
    let mut cur = Some(doc);
    let mut steps = Vec::with_capacity(tokens.len());
    for (n, token) in tokens.iter().enumerate() {
        let last = n + 1 == tokens.len();
        let node = cur.ok_or_else(|| bad(ptr, "path continues past a missing member"))?;
        match node {
            Json::Object(members) => {
                let found = members.iter().find(|(k, _)| k == token).map(|(_, v)| v);
                if found.is_none() && !(insert && last) {
                    return Err(bad(ptr, format!("member '{token}' not found")));
                }
                steps.push(Step::Key(token.clone()));
                cur = found;
            }
            Json::Array(items) => {
                let step = array_index(items, token, ptr, insert && last)?;
                cur = match step {
                    Step::Index(i) => items.get(i),
                    _ => None,
                };
                steps.push(step);
            }
            _ => return Err(bad(ptr, format!("cannot index a scalar with '{token}'"))),
        }
    }
    Ok(steps)
}

pub fn get_steps<'a>(doc: &'a Json, steps: &[Step]) -> Option<&'a Json> {
    let mut cur = doc;
    for s in steps {
        cur = match (s, cur) {
            (Step::Key(k), Json::Object(_)) => cur.get(k)?,
            (Step::Index(i), Json::Array(a)) => a.get(*i)?,
            _ => return None,
        };
    }
    Some(cur)
}
pub fn get_steps_mut<'a>(doc: &'a mut Json, steps: &[Step]) -> Option<&'a mut Json> {
    let mut cur = doc;
    for s in steps {
        cur = match (s, cur) {
            (Step::Key(k), node @ Json::Object(_)) => node.get_mut(k)?,
            (Step::Index(i), Json::Array(a)) => a.get_mut(*i)?,
            _ => return None,
        };
    }
    Some(cur)
}

/// Read through a pointer (UID tokens allowed).
pub fn get<'a>(doc: &'a Json, ptr: &str) -> Option<&'a Json> {
    let steps = resolve(doc, ptr, false).ok()?;
    get_steps(doc, &steps)
}
/// Mutable access through a pointer (UID tokens allowed).
pub fn get_mut<'a>(doc: &'a mut Json, ptr: &str) -> Option<&'a mut Json> {
    let steps = resolve(doc, ptr, false).ok()?;
    get_steps_mut(doc, &steps)
}
/// Replace the value at an existing pointer; returns the previous value.
pub fn set(doc: &mut Json, ptr: &str, value: Json) -> Result<Json, FormatError> {
    let slot = get_mut(doc, ptr).ok_or_else(|| bad(ptr, "target does not exist"))?;
    Ok(std::mem::replace(slot, value))
}

/// Rewrite UID tokens as array indices (positional pointer).
pub fn index_pointer(doc: &Json, ptr: &str, insert: bool) -> Result<String, FormatError> {
    let steps = resolve(doc, ptr, insert)?;
    let len = if matches!(steps.last(), Some(Step::Append)) {
        get_steps(doc, &steps[..steps.len() - 1])
            .and_then(Json::as_array)
            .map(Vec::len)
    } else {
        None
    };
    Ok(steps_to_pointer(&steps, len))
}

/// Rewrite array indices as UID tokens wherever the element has a `uid`.
/// With `keep_last_index` the final array token stays positional (needed for
/// insertion targets such as the inverse of a remove).
pub fn uid_pointer(doc: &Json, ptr: &str, keep_last_index: bool) -> Result<String, FormatError> {
    let steps = resolve(doc, ptr, keep_last_index)?;
    let mut out = String::new();
    let mut cur = Some(doc);
    for (n, s) in steps.iter().enumerate() {
        let last = n + 1 == steps.len();
        out.push('/');
        match s {
            Step::Key(k) => {
                out.push_str(&escape_token(k));
                cur = cur.and_then(|c| c.get(k));
            }
            Step::Index(i) => {
                let elem = cur.and_then(Json::as_array).and_then(|a| a.get(*i));
                match elem.and_then(Json::uid) {
                    Some(uid) if !(last && keep_last_index) => out.push_str(&escape_token(uid)),
                    _ => out.push_str(&i.to_string()),
                }
                cur = elem;
            }
            Step::Append => {
                let n = cur.and_then(Json::as_array).map_or(0, Vec::len);
                out.push_str(&n.to_string());
                cur = None;
            }
        }
    }
    Ok(out)
}

/// For pointers into an entity array (`/entities/<uid|index>/...`) return the
/// entity UID and the remaining tokens. Used to derive lease write sets.
pub fn entity_target(doc: &Json, ptr: &str) -> Option<(String, Vec<String>)> {
    let tokens = parse_pointer(ptr).ok()?;
    if tokens.first().map(String::as_str) != Some("entities") || tokens.len() < 2 {
        return None;
    }
    let arr = doc.get("entities")?.as_array()?;
    let uid = match array_index(arr, &tokens[1], ptr, false).ok()? {
        Step::Index(i) => arr[i].uid()?.to_string(),
        _ => return None,
    };
    Some((uid, tokens[2..].to_vec()))
}
