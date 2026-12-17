//! Policy gate over `heph.policy.json`: roles, deny-first permissions,
//! lease override, export targets and required claims.
use crate::WorkspaceError;
use heph_schema::{
    ErrorCode, Policy, PolicyExportAllowedTargetsItem, PolicyPermissionsDefaultRole,
    PolicyPermissionsLeaseOverrideItem, PolicyPermissionsRolesEntry, ProjectManifest,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Role {
    Observer,
    Playtester,
    Agent,
    Maintainer,
    Admin,
}
impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Observer => "observer",
            Role::Playtester => "playtester",
            Role::Agent => "agent",
            Role::Maintainer => "maintainer",
            Role::Admin => "admin",
        }
    }
}
impl From<PolicyPermissionsRolesEntry> for Role {
    fn from(r: PolicyPermissionsRolesEntry) -> Self {
        match r {
            PolicyPermissionsRolesEntry::Observer => Role::Observer,
            PolicyPermissionsRolesEntry::Playtester => Role::Playtester,
            PolicyPermissionsRolesEntry::Agent => Role::Agent,
            PolicyPermissionsRolesEntry::Maintainer => Role::Maintainer,
            PolicyPermissionsRolesEntry::Admin => Role::Admin,
        }
    }
}
impl From<PolicyPermissionsDefaultRole> for Role {
    fn from(r: PolicyPermissionsDefaultRole) -> Self {
        match r {
            PolicyPermissionsDefaultRole::Observer => Role::Observer,
            PolicyPermissionsDefaultRole::Playtester => Role::Playtester,
            PolicyPermissionsDefaultRole::Agent => Role::Agent,
            PolicyPermissionsDefaultRole::Maintainer => Role::Maintainer,
            PolicyPermissionsDefaultRole::Admin => Role::Admin,
        }
    }
}
impl From<PolicyPermissionsLeaseOverrideItem> for Role {
    fn from(r: PolicyPermissionsLeaseOverrideItem) -> Self {
        match r {
            PolicyPermissionsLeaseOverrideItem::Observer => Role::Observer,
            PolicyPermissionsLeaseOverrideItem::Playtester => Role::Playtester,
            PolicyPermissionsLeaseOverrideItem::Agent => Role::Agent,
            PolicyPermissionsLeaseOverrideItem::Maintainer => Role::Maintainer,
            PolicyPermissionsLeaseOverrideItem::Admin => Role::Admin,
        }
    }
}

/// Minimum role for an action (§10 role template).
pub fn required_role(action: &str) -> Role {
    let (base, qualifier) = match action.split_once(':') {
        Some((b, q)) => (b, Some(q)),
        None => (action, None),
    };
    let verb = base.rsplit('.').next().unwrap_or(base);
    match base {
        "export.run" if qualifier == Some("release") => Role::Maintainer,
        "export.run" => Role::Agent,
        "check.run" | "changes.log" | "lease.list" | "project.status" | "evidence.get" => {
            Role::Observer
        }
        "play.start" | "play.step" | "play.stop" | "test.run" | "replay.verify"
        | "evidence.put" => Role::Playtester,
        "lease.force" | "policy.write" => Role::Maintainer,
        _ if base.starts_with("plugin") => Role::Maintainer,
        _ if base.starts_with("spend") || base.starts_with("approval") => Role::Admin,
        _ if matches!(
            verb,
            "read" | "get" | "list" | "status" | "query" | "describe"
        ) =>
        {
            Role::Observer
        }
        _ if base.starts_with("play.") => Role::Playtester,
        _ => Role::Agent,
    }
}
fn matches_entry(entry: &str, action: &str) -> bool {
    action == entry
        || action.starts_with(&format!("{entry}."))
        || action.starts_with(&format!("{entry}:"))
        || (entry.ends_with('*') && action.starts_with(entry.trim_end_matches('*')))
}

/// Explicit registry from policy selectors to internal claim types
/// (`claims.type` forbids dots).
pub fn claim_type(selector: &str) -> Option<String> {
    let known = [
        ("spec.passes", "spec-passes"),
        ("check.clean", "check-clean"),
        ("no.console-errors", "no-console-errors"),
        ("play.goal", "play-goal"),
        ("feel.metric", "feel-metric"),
        ("perf.budget", "perf-budget"),
        ("digest.stable", "digest-stable"),
        ("replay.same", "replay-same"),
        ("visual.same", "visual-same"),
        ("reachable", "reachable"),
        ("world.valid", "world-valid"),
        ("ui.clean", "ui-clean"),
        ("manual.approval", "manual-approval"),
        ("xr.comfort", "xr-comfort"),
        ("test.run(all)", "test-run-all"),
    ];
    if let Some((_, t)) = known.iter().find(|(s, t)| *s == selector || *t == selector) {
        return Some(t.to_string());
    }
    let name = selector
        .strip_prefix("custom.")
        .or_else(|| selector.strip_prefix("custom-"))?;
    (!name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
    .then(|| format!("custom-{name}"))
}

/// Normalized export decision.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDecision {
    /// Requested artifact type (e.g. `threejs`).
    pub target: String,
    /// Platform the policy is evaluated against (`threejs` → `web`).
    pub platform: String,
    pub release: bool,
    pub role: Role,
    pub allow_network_at_runtime: bool,
    pub include_source_maps: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PolicyGate {
    pub policy: Option<Policy>,
}
impl PolicyGate {
    pub fn new(policy: Option<Policy>) -> Self {
        Self { policy }
    }
    /// Parse policy text (strict schema).
    pub fn parse(text: &str) -> Result<Self, WorkspaceError> {
        let p: Policy = heph_format::from_str(text).map_err(WorkspaceError::from)?;
        Ok(Self::new(Some(p)))
    }
    pub fn role(&self, actor: &str) -> Role {
        let perms = self.policy.as_ref().and_then(|p| p.permissions.as_ref());
        perms
            .and_then(|p| p.roles.as_ref())
            .and_then(|r| r.get(actor))
            .map(|r| Role::from(*r))
            .or_else(|| perms.and_then(|p| p.default_role).map(Role::from))
            .unwrap_or(Role::Agent)
    }
    /// Deny wins, then explicit allow, then the role template.
    pub fn authorize(&self, actor: &str, action: &str) -> Result<Role, WorkspaceError> {
        if !valid_actor(actor) {
            return Err(WorkspaceError::new(
                ErrorCode::PolicyUnauthenticated,
                format!("actor '{actor}' must be human:|agent:|plugin:|system:<name>"),
            ));
        }
        let role = self.role(actor);
        let perms = self.policy.as_ref().and_then(|p| p.permissions.as_ref());
        if let Some(entry) = perms
            .and_then(|p| p.deny.as_ref())
            .and_then(|d| d.iter().find(|e| matches_entry(e, action)))
        {
            return Err(WorkspaceError::new(
                ErrorCode::PolicyDenied,
                format!("'{action}' denied by policy entry '{entry}'"),
            ));
        }
        if perms
            .and_then(|p| p.allow.as_ref())
            .is_some_and(|a| a.iter().any(|e| matches_entry(e, action)))
        {
            return Ok(role);
        }
        let need = required_role(action);
        if role < need {
            return Err(WorkspaceError::new(
                ErrorCode::PolicyRole,
                format!(
                    "'{action}' requires role {} but {actor} is {}",
                    need.as_str(),
                    role.as_str()
                ),
            ));
        }
        Ok(role)
    }
    pub fn can_override_lease(&self, role: Role) -> bool {
        match self
            .policy
            .as_ref()
            .and_then(|p| p.permissions.as_ref())
            .and_then(|p| p.lease_override.as_ref())
        {
            Some(list) => list.iter().any(|r| Role::from(*r) == role),
            None => role >= Role::Maintainer,
        }
    }
    /// Validate an export: authorization (release needs `export.run:release`),
    /// declared targets, then `allowedTargets` after normalizing `threejs` to `web`.
    pub fn check_export(
        &self,
        actor: &str,
        project: &ProjectManifest,
        target: &str,
        release: bool,
    ) -> Result<ExportDecision, WorkspaceError> {
        let action = if release {
            "export.run:release"
        } else {
            "export.run"
        };
        let role = self.authorize(actor, action)?;
        let declared = project
            .export
            .as_ref()
            .and_then(|e| e.targets.as_ref())
            .and_then(|t| serde_json::to_value(t).ok())
            .and_then(|v| serde_json::from_value::<Vec<String>>(v).ok())
            .unwrap_or_default();
        if !declared.iter().any(|t| t == target) {
            return Err(WorkspaceError::new(
                ErrorCode::BuildExportPrecheck,
                format!(
                    "export target '{target}' is not declared in heph.project.json export.targets {declared:?}"
                ),
            ));
        }
        let platform = if target == "threejs" { "web" } else { target };
        let export = self.policy.as_ref().and_then(|p| p.export.as_ref());
        if let Some(allowed) = export.and_then(|e| e.allowed_targets.as_ref()) {
            let names: Vec<String> = allowed
                .iter()
                .map(|t: &PolicyExportAllowedTargetsItem| {
                    serde_json::to_value(t)
                        .ok()
                        .and_then(|v| v.as_str().map(str::to_string))
                        .unwrap_or_default()
                })
                .collect();
            if !names.iter().any(|n| n == platform) {
                return Err(WorkspaceError::new(
                    ErrorCode::PolicyDenied,
                    format!(
                        "export platform '{platform}' (target '{target}') not in allowedTargets {names:?}"
                    ),
                ));
            }
        }
        Ok(ExportDecision {
            target: target.into(),
            platform: platform.into(),
            release,
            role,
            allow_network_at_runtime: export
                .and_then(|e| e.allow_network_at_runtime)
                .unwrap_or(false),
            include_source_maps: export.and_then(|e| e.include_source_maps).unwrap_or(false),
        })
    }
    /// `verification.require` selectors.
    pub fn required_claims(&self) -> Vec<String> {
        self.policy
            .as_ref()
            .and_then(|p| p.verification.as_ref())
            .and_then(|v| v.require.clone())
            .unwrap_or_default()
    }
    pub fn release_claims(&self) -> Vec<String> {
        self.policy
            .as_ref()
            .and_then(|p| p.verification.as_ref())
            .and_then(|v| v.release.as_ref())
            .and_then(|r| r.require.clone())
            .unwrap_or_default()
    }
}
pub fn valid_actor(actor: &str) -> bool {
    actor.split_once(':').is_some_and(|(kind, name)| {
        matches!(kind, "human" | "agent" | "plugin" | "system")
            && !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
    })
}
