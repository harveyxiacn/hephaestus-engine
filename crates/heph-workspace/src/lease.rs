//! Leases: advisory-but-enforced write locks on canonical scopes.
use crate::{WorkspaceError, tree::normalize_path};
use heph_schema::ErrorCode;
use serde::{Deserialize, Serialize};

pub const DEFAULT_TTL_S: u64 = 300;
pub const MAX_TTL_S: u64 = 3600;

/// Canonical scope.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Scope {
    /// Whole project; blocks every other write lease.
    Project,
    /// The play controller of a running world.
    Play,
    /// A file, optionally narrowed to an entity subtree and a component.
    File {
        path: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        entity: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        component: Option<String>,
    },
    /// Directory prefix (always ends with `/`).
    Tree { prefix: String },
    /// World layer such as `terrain.valley`.
    World { layer: String },
}

/// Pseudo-component used for structural edits (adding/reparenting children)
/// of an entity: intersects subtree leases but not component leases.
pub const CHILDREN: &str = "#children";

/// `scene:main` → `scenes/main.scene.json`.
pub fn scene_path(id: &str) -> String {
    let id = id.strip_prefix("scene/").unwrap_or(id);
    if id.ends_with(".json") || id.contains('/') {
        id.to_string()
    } else {
        format!("scenes/{id}.scene.json")
    }
}

impl Scope {
    /// Parse `project`, `play`, `scene:<id>[#uid[/component]]`, `file:<path>[#uid[/component]]`,
    /// `tree:<dir>/`, `asset:<path>` or `world:<layer>`.
    pub fn parse(s: &str) -> Result<Self, WorkspaceError> {
        let bad = |why: &str| {
            WorkspaceError::new(
                ErrorCode::ContractBadSelector,
                format!("invalid lease scope '{s}': {why}"),
            )
        };
        match s {
            "project" => return Ok(Scope::Project),
            "play" => return Ok(Scope::Play),
            _ => {}
        }
        let (kind, rest) = s.split_once(':').ok_or_else(|| bad("missing kind"))?;
        let split_entity =
            |rest: &str| -> Result<(String, Option<String>, Option<String>), WorkspaceError> {
                let (file, sel) = match rest.split_once('#') {
                    Some((f, sel)) => (f, Some(sel)),
                    None => (rest, None),
                };
                let (entity, component) = match sel {
                    None => (None, None),
                    Some(sel) => {
                        let (uid, comp) = match sel.split_once('/') {
                            Some((u, c)) => (u, Some(c.to_string())),
                            None => (sel, None),
                        };
                        if !heph_schema::valid_uid(uid) {
                            return Err(bad("entity selector must be a valid uid"));
                        }
                        if comp.as_deref().is_some_and(str::is_empty) {
                            return Err(bad("empty component"));
                        }
                        (Some(uid.to_string()), comp)
                    }
                };
                Ok((file.to_string(), entity, component))
            };
        match kind {
            "scene" => {
                let (id, entity, component) = split_entity(rest)?;
                if id.is_empty() {
                    return Err(bad("empty scene id"));
                }
                Ok(Scope::File {
                    path: normalize_path(&scene_path(&id)).map_err(|_| bad("bad scene id"))?,
                    entity,
                    component,
                })
            }
            "file" | "asset" => {
                let (p, entity, component) = split_entity(rest)?;
                Ok(Scope::File {
                    path: normalize_path(&p).map_err(|_| bad("bad path"))?,
                    entity,
                    component,
                })
            }
            "tree" => {
                let p = rest.trim_end_matches('/');
                Ok(Scope::Tree {
                    prefix: format!("{}/", normalize_path(p).map_err(|_| bad("bad dir"))?),
                })
            }
            "world" if !rest.is_empty() => Ok(Scope::World {
                layer: rest.to_string(),
            }),
            _ => Err(bad("unknown kind")),
        }
    }
    /// Canonical text form.
    pub fn canonical(&self) -> String {
        match self {
            Scope::Project => "project".into(),
            Scope::Play => "play".into(),
            Scope::File {
                path,
                entity,
                component,
            } => {
                let mut s = format!("file:{path}");
                if let Some(e) = entity {
                    s.push('#');
                    s.push_str(e);
                    if let Some(c) = component {
                        s.push('/');
                        s.push_str(c);
                    }
                }
                s
            }
            Scope::Tree { prefix } => format!("tree:{prefix}"),
            Scope::World { layer } => format!("world:{layer}"),
        }
    }
    /// Whether two scopes overlap. `ancestors(path, uid)` returns the entity
    /// and all its ancestors in that scene (for subtree semantics).
    pub fn intersects(&self, other: &Scope, ancestors: &dyn Fn(&str, &str) -> Vec<String>) -> bool {
        use Scope::*;
        match (self, other) {
            (Play, Play) => true,
            (Play, _) | (_, Play) => false,
            (Project, _) | (_, Project) => true,
            (Tree { prefix: a }, Tree { prefix: b }) => {
                a.starts_with(b.as_str()) || b.starts_with(a.as_str())
            }
            (Tree { prefix }, File { path, .. }) | (File { path, .. }, Tree { prefix }) => {
                path.starts_with(prefix.as_str())
            }
            (World { layer: a }, World { layer: b }) => {
                a == b || a.starts_with(&format!("{b}.")) || b.starts_with(&format!("{a}."))
            }
            (World { .. }, Tree { prefix }) | (Tree { prefix }, World { .. }) => prefix == "world/",
            (World { .. }, File { path, .. }) | (File { path, .. }, World { .. }) => {
                path.starts_with("world/")
            }
            (
                File {
                    path: pa,
                    entity: ea,
                    component: ca,
                },
                File {
                    path: pb,
                    entity: eb,
                    component: cb,
                },
            ) => {
                if pa != pb {
                    return false;
                }
                let (Some(ea), Some(eb)) = (ea, eb) else {
                    return true;
                };
                if ea == eb {
                    return ca.is_none() || cb.is_none() || ca == cb;
                }
                (ca.is_none() && ancestors(pa, eb).iter().any(|x| x == ea))
                    || (cb.is_none() && ancestors(pa, ea).iter().any(|x| x == eb))
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lease {
    pub id: String,
    pub session: String,
    pub actor: String,
    pub scopes: Vec<Scope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub acquired_ms: u64,
    pub expires_ms: u64,
}
impl Lease {
    pub fn scope_strings(&self) -> Vec<String> {
        self.scopes.iter().map(Scope::canonical).collect()
    }
}

/// Details for `conflict.lease-held`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseConflict {
    pub holder_session: String,
    pub holder_actor: String,
    pub lease_id: String,
    pub note: Option<String>,
    pub expires_ms: u64,
    pub held_scope: String,
    pub requested_scope: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LeaseTable {
    pub leases: Vec<Lease>,
    pub counter: u64,
}
impl LeaseTable {
    pub fn purge(&mut self, now_ms: u64) -> bool {
        let before = self.leases.len();
        self.leases
            .retain(|l| l.expires_ms > now_ms && !l.scopes.is_empty());
        before != self.leases.len()
    }
    pub fn active(&self, now_ms: u64) -> impl Iterator<Item = &Lease> {
        self.leases.iter().filter(move |l| l.expires_ms > now_ms)
    }
    /// First lease of another session that intersects any of `scopes`.
    pub fn conflict(
        &self,
        session: &str,
        scopes: &[Scope],
        now_ms: u64,
        ancestors: &dyn Fn(&str, &str) -> Vec<String>,
    ) -> Option<LeaseConflict> {
        for lease in self.active(now_ms).filter(|l| l.session != session) {
            for held in &lease.scopes {
                for want in scopes {
                    if held.intersects(want, ancestors) {
                        return Some(LeaseConflict {
                            holder_session: lease.session.clone(),
                            holder_actor: lease.actor.clone(),
                            lease_id: lease.id.clone(),
                            note: lease.note.clone(),
                            expires_ms: lease.expires_ms,
                            held_scope: held.canonical(),
                            requested_scope: want.canonical(),
                        });
                    }
                }
            }
        }
        None
    }
}

pub fn validate_ttl(ttl_s: Option<u64>) -> Result<u64, WorkspaceError> {
    let ttl = ttl_s.unwrap_or(DEFAULT_TTL_S);
    if ttl == 0 || ttl > MAX_TTL_S {
        return Err(WorkspaceError::new(
            ErrorCode::ContractRange,
            format!("lease ttlS must be within 1..={MAX_TTL_S}, got {ttl}"),
        ));
    }
    Ok(ttl)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn no_parents(_: &str, uid: &str) -> Vec<String> {
        vec![uid.to_string()]
    }
    #[test]
    fn scope_parsing_and_intersection() {
        let s = Scope::parse("scene:main#ent_7k3m9q2a/vehicle").unwrap();
        assert_eq!(
            s.canonical(),
            "file:scenes/main.scene.json#ent_7k3m9q2a/vehicle"
        );
        let whole = Scope::parse("scene:main").unwrap();
        let light = Scope::parse("scene:main#ent_7k3m9q2a/light").unwrap();
        let other = Scope::parse("scene:main#ent_g4t7w2m1").unwrap();
        assert!(s.intersects(&whole, &no_parents));
        assert!(!s.intersects(&light, &no_parents));
        assert!(!s.intersects(&other, &no_parents));
        let child_of = |_: &str, uid: &str| -> Vec<String> {
            if uid == "ent_g4t7w2m1" {
                vec![uid.into(), "ent_7k3m9q2a".into()]
            } else {
                vec![uid.into()]
            }
        };
        let subtree = Scope::parse("scene:main#ent_7k3m9q2a").unwrap();
        assert!(subtree.intersects(&other, &child_of));
        assert!(
            !s.intersects(&other, &child_of),
            "component lease does not cover children"
        );
        assert!(
            Scope::parse("tree:world/")
                .unwrap()
                .intersects(&Scope::parse("file:world/a.json").unwrap(), &no_parents)
        );
        assert!(
            Scope::parse("project")
                .unwrap()
                .intersects(&whole, &no_parents)
        );
        assert!(
            !Scope::parse("play")
                .unwrap()
                .intersects(&whole, &no_parents)
        );
        assert!(
            Scope::parse("world:terrain")
                .unwrap()
                .intersects(&Scope::parse("world:terrain.valley").unwrap(), &no_parents)
        );
        for bad in [
            "scene:",
            "nope:x",
            "file:../x",
            "scene:main#bad",
            "file:/abs",
            "tree:a/../b",
        ] {
            assert!(Scope::parse(bad).is_err(), "{bad}");
        }
        assert!(validate_ttl(Some(3601)).is_err());
        assert_eq!(validate_ttl(None).unwrap(), 300);
    }
}
