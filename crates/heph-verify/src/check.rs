//! Static contract checks and the basic Critic (2D and XR comfort rules).
use crate::project::{LoadedProject, mk_issue};
use heph_schema::{ErrorCode, Issue, IssueSeverity, Mode, PolicyRulesEntry, SceneDoc, Step};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Result of `check.run`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckReport {
    pub issues: Vec<Issue>,
    pub errors: usize,
    pub warnings: usize,
    pub infos: usize,
    /// Rules evaluated (for coverage reporting).
    pub rules_checked: usize,
}
impl CheckReport {
    /// `check.clean`: no error-level issue.
    pub fn clean(&self) -> bool {
        self.errors == 0
    }
    /// CLI contract: 0 when clean, 3 on check errors.
    pub fn exit_code(&self) -> i32 {
        if self.clean() { 0 } else { 3 }
    }
    pub fn by_rule(&self, rule: &str) -> Vec<&Issue> {
        self.issues
            .iter()
            .filter(|i| i.extra.get("rule").and_then(|r| r.as_str()) == Some(rule))
            .collect()
    }
}

fn enum_str<T: Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

struct Ctx<'a> {
    p: &'a LoadedProject,
    out: Vec<Issue>,
    rules: BTreeSet<&'static str>,
}
impl Ctx<'_> {
    fn push(
        &mut self,
        code: ErrorCode,
        sev: IssueSeverity,
        rule: &'static str,
        msg: String,
        ptr: Option<String>,
    ) {
        self.rules.insert(rule);
        self.out.push(mk_issue(code, sev, rule, msg, ptr));
    }
    fn hint(&mut self, hint: &str) {
        if let Some(last) = self.out.last_mut() {
            last.hint = Some(hint.into());
        }
    }
}

/// Run every static rule over a loaded project. Severities may be overridden
/// (or switched off) by `heph.policy.json` `rules`.
pub fn check_project(p: &LoadedProject) -> CheckReport {
    let mut c = Ctx {
        p,
        out: p.load_issues.clone(),
        rules: BTreeSet::new(),
    };
    check_manifest(&mut c);
    for (path, scene) in &p.scenes {
        check_scene(&mut c, path, scene);
    }
    for (path, spec) in &p.specs {
        check_spec(&mut c, path, spec);
    }
    critic(&mut c);
    // Policy rule overrides.
    let overrides: BTreeMap<String, PolicyRulesEntry> = p
        .policy
        .as_ref()
        .and_then(|x| x.rules.clone())
        .unwrap_or_default();
    let mut issues = vec![];
    for mut i in c.out {
        let rule = i
            .extra
            .get("rule")
            .and_then(|r| r.as_str())
            .unwrap_or_default()
            .to_string();
        match overrides.get(&rule) {
            Some(PolicyRulesEntry::Off) => continue,
            Some(PolicyRulesEntry::Error) => i.severity = IssueSeverity::Error,
            Some(PolicyRulesEntry::Warning) => i.severity = IssueSeverity::Warning,
            Some(PolicyRulesEntry::Info) => i.severity = IssueSeverity::Info,
            None => {}
        }
        issues.push(i);
    }
    issues.sort_by_key(|i| match i.severity {
        IssueSeverity::Error => 0,
        IssueSeverity::Warning => 1,
        IssueSeverity::Info => 2,
    });
    let count = |s: IssueSeverity| issues.iter().filter(|i| i.severity == s).count();
    CheckReport {
        errors: count(IssueSeverity::Error),
        warnings: count(IssueSeverity::Warning),
        infos: count(IssueSeverity::Info),
        rules_checked: c.rules.len().max(1),
        issues,
    }
}

fn is_xr_mode(m: Mode) -> bool {
    matches!(m, Mode::Vr | Mode::Ar | Mode::Mr)
}
fn project_mode(p: &LoadedProject) -> Mode {
    p.manifest.mode.unwrap_or(Mode::D3D)
}
fn dimensions(p: &LoadedProject) -> Vec<Mode> {
    p.manifest
        .dimensions
        .clone()
        .unwrap_or_else(|| vec![project_mode(p)])
}

fn check_manifest(c: &mut Ctx) {
    let p = c.p;
    let m = &p.manifest;
    use ErrorCode as E;
    use IssueSeverity::{Error, Info, Warning};
    let mp = Some("heph.project.json".to_string());
    c.rules.extend([
        "manifest.start-scene",
        "manifest.dimensions",
        "manifest.refs",
        "manifest.export-policy",
    ]);
    if p.scene_path(&m.start_scene).is_none() {
        c.push(
            E::ContractMissingRef,
            Error,
            "manifest.start-scene",
            format!(
                "startScene '{}' does not exist or failed to parse",
                m.start_scene
            ),
            Some("heph.project.json#/startScene".into()),
        );
    }
    let dims = dimensions(p);
    if !dims.contains(&project_mode(p)) {
        c.push(
            E::ContractRange,
            Error,
            "manifest.dimensions",
            format!(
                "dimensions {:?} must contain the start mode '{}'",
                dims.iter().map(enum_str).collect::<Vec<_>>(),
                enum_str(&project_mode(p))
            ),
            Some("heph.project.json#/dimensions".into()),
        );
    }
    if m.xr.is_some() && !dims.iter().any(|d| is_xr_mode(*d)) {
        c.push(
            E::ContractRange,
            Warning,
            "manifest.xr-without-xr-mode",
            "xr settings present but no vr/ar/mr dimension".into(),
            mp.clone(),
        );
    }
    if let Some(input) = &m.input
        && !p.has_file(input)
    {
        c.push(
            E::ContractMissingRef,
            Error,
            "manifest.refs",
            format!("input map '{input}' not found"),
            Some("heph.project.json#/input".into()),
        );
    }
    if let Some(prefab) = m.player.as_ref().and_then(|x| x.prefab.as_ref())
        && !p.has_file(prefab)
    {
        c.push(
            E::ContractMissingRef,
            Error,
            "manifest.refs",
            format!("player prefab '{prefab}' not found"),
            Some("heph.project.json#/player/prefab".into()),
        );
    }
    if let Some(inputs) = m
        .export
        .as_ref()
        .and_then(|e| e.smoke.as_ref())
        .and_then(|s| s.inputs.as_ref())
        && !p.has_file(inputs)
    {
        c.push(
            E::ContractMissingRef,
            Warning,
            "manifest.refs",
            format!("export smoke inputs '{inputs}' not found"),
            Some("heph.project.json#/export/smoke/inputs".into()),
        );
    }
    if m.sim.physics.as_ref().and_then(|x| x.ccd) == Some(true) {
        c.push(E::InternalNotImplemented, Warning, "manifest.ccd-unsupported",
            "sim.physics.ccd=true: the simContract 1 kernel uses discrete collision; the runner disables CCD and records a limitation".into(),
            Some("heph.project.json#/sim/physics/ccd".into()));
    }
    let backend = m
        .render
        .as_ref()
        .and_then(|r| r.backend.as_ref())
        .map(enum_str)
        .unwrap_or_else(|| "wgpu".into());
    if !matches!(backend.as_str(), "threejs" | "headless") {
        c.push(E::BuildExportUnsupported, Info, "manifest.render-backend",
            format!("render backend '{backend}' is registered but not implemented in the MVP; headless verification still runs"),
            Some("heph.project.json#/render/backend".into()));
    }
    // Export targets must be allowed by policy (threejs evaluated as web).
    let allowed: Option<Vec<String>> = p
        .policy
        .as_ref()
        .and_then(|x| x.export.as_ref())
        .and_then(|e| e.allowed_targets.as_ref())
        .map(|v| v.iter().map(enum_str).collect());
    if let (Some(allowed), Some(targets)) =
        (allowed, m.export.as_ref().and_then(|e| e.targets.as_ref()))
    {
        for t in targets.iter().map(enum_str) {
            let platform = if t == "threejs" {
                "web".to_string()
            } else {
                t.clone()
            };
            if !allowed.contains(&platform) {
                c.push(E::PolicyDenied, Error, "manifest.export-policy",
                    format!("export target '{t}' (platform '{platform}') is not in policy allowedTargets {allowed:?}"),
                    Some("heph.project.json#/export/targets".into()));
            }
        }
    }
}

fn check_scene(c: &mut Ctx, path: &str, s: &SceneDoc) {
    use ErrorCode as E;
    use IssueSeverity::{Error, Warning};
    let p = c.p;
    c.rules.extend([
        "scene.uid",
        "scene.parent",
        "scene.camera",
        "scene.physics",
        "scene.refs",
        "scene.components",
    ]);
    let ptr = |uid: &str, rest: &str| Some(format!("{path}#/entities/{uid}{rest}"));
    let mut seen = BTreeSet::new();
    for e in &s.entities {
        if !seen.insert(e.uid.as_str()) {
            c.push(
                E::ContractDuplicateUid,
                Error,
                "scene.uid",
                format!("duplicate uid {}", e.uid),
                ptr(&e.uid, ""),
            );
        }
    }
    let parents: BTreeMap<&str, &str> = s
        .entities
        .iter()
        .filter_map(|e| Some((e.uid.as_str(), e.parent.as_deref()?)))
        .collect();
    for (uid, parent) in &parents {
        if !seen.contains(parent) {
            c.push(
                E::ContractMissingRef,
                Error,
                "scene.parent",
                format!("{uid} references missing parent {parent}"),
                ptr(uid, "/parent"),
            );
            continue;
        }
        let mut cur = *parent;
        let mut hops = 0;
        while let Some(next) = parents.get(cur) {
            hops += 1;
            if next == uid || hops > parents.len() {
                c.push(
                    E::ContractCycle,
                    Error,
                    "scene.parent",
                    format!("parent chain of {uid} forms a cycle"),
                    ptr(uid, "/parent"),
                );
                break;
            }
            cur = next;
        }
    }
    if let Some(world) = &s.world {
        if !p.has_file(world) {
            c.push(
                E::ContractMissingRef,
                Warning,
                "scene.refs",
                format!("world recipe '{world}' not found"),
                Some(format!("{path}#/world")),
            );
        } else if s.entities.iter().any(|e| {
            e.components
                .rigid_body
                .as_ref()
                .is_some_and(|r| r.kind.is_none_or(|k| enum_str(&k) == "dynamic"))
        }) {
            c.push(E::BuildWorldStale, Warning, "scene.world-not-simulated",
                format!("world recipe '{world}' (terrain/road/collision layers) is not expanded by the simContract 1 kernel; dynamic bodies need explicit ground colliders"),
                Some(format!("{path}#/world")));
            c.hint("add a static ground collider entity or expand the recipe before verification");
        }
    }
    for inst in s.instances.iter().flatten() {
        let file = inst
            .prefab
            .strip_prefix("prefab/")
            .map(|n| format!("prefabs/{n}.prefab.json"))
            .unwrap_or(inst.prefab.clone());
        if !p.has_file(&file) && !p.has_file(&inst.prefab) {
            c.push(
                E::ContractMissingRef,
                Error,
                "scene.refs",
                format!("instance prefab '{}' not found", inst.prefab),
                Some(format!("{path}#/instances")),
            );
        }
    }
    for e in &s.entities {
        let comp = &e.components;
        if let Some(cam) = &comp.camera {
            let (near, far) = (cam.near.unwrap_or(0.01), cam.far.unwrap_or(1000.));
            if !(near > 0. && near < far) {
                c.push(
                    E::ContractRange,
                    Error,
                    "scene.camera",
                    format!(
                        "camera on {} needs 0 < near < far (near={near}, far={far})",
                        e.uid
                    ),
                    ptr(&e.uid, "/components/camera"),
                );
                c.hint("set near to a small positive value below far, e.g. 0.05 / 200");
            }
        }
        let two_d = comp.rigid_body2d.is_some() || comp.collider2d.is_some();
        let three_d =
            comp.rigid_body.is_some() || comp.collider.is_some() || comp.vehicle.is_some();
        if two_d && three_d {
            c.push(
                E::ContractSchemaInvalid,
                Error,
                "scene.physics",
                format!(
                    "{} mixes 2D and 3D physics bodies; an entity may have only one physics body",
                    e.uid
                ),
                ptr(&e.uid, "/components"),
            );
        }
        if let Some(rb) = &comp.rigid_body
            && rb.ccd == Some(true)
        {
            c.push(
                E::InternalNotImplemented,
                Warning,
                "scene.ccd-unsupported",
                format!("{} requests CCD; the kernel uses discrete collision", e.uid),
                ptr(&e.uid, "/components/rigidBody/ccd"),
            );
        }
        if let Some(col) = &comp.collider {
            let ok = match col.shape.map(|s| enum_str(&s)).as_deref().unwrap_or("box") {
                "sphere" => col.radius.is_some_and(|r| r > 0.),
                "box" => col.size.is_some_and(|s| s.iter().all(|x| *x > 0.)),
                other => {
                    c.push(
                        E::InternalNotImplemented,
                        Error,
                        "scene.physics",
                        format!(
                            "collider shape '{other}' on {} is not implemented by the kernel",
                            e.uid
                        ),
                        ptr(&e.uid, "/components/collider/shape"),
                    );
                    true
                }
            };
            if !ok {
                c.push(
                    E::ContractRange,
                    Error,
                    "scene.physics",
                    format!("collider on {} needs positive size/radius", e.uid),
                    ptr(&e.uid, "/components/collider"),
                );
            }
        }
        if let Some(col) = &comp.collider2d {
            let ok = match (enum_str(&col.shape).as_str(), col.size, col.radius) {
                ("circle", None, Some(r)) => r > 0.,
                ("box", Some(s), None) => s.iter().all(|x| *x > 0.),
                _ => false,
            };
            if !ok {
                c.push(
                    E::ContractRange,
                    Error,
                    "scene.physics",
                    format!(
                        "collider2d on {} needs either box size or circle radius (positive)",
                        e.uid
                    ),
                    ptr(&e.uid, "/components/collider2d"),
                );
            }
        }
        if two_d && (e.transform.rot[0] != 0. || e.transform.rot[1] != 0.) {
            c.push(
                E::ContractRange,
                Error,
                "scene.physics",
                format!("2D body {} may only rotate about Z", e.uid),
                ptr(&e.uid, "/transform/rot"),
            );
        }
        if comp.vehicle.is_some() {
            let dynamic = comp
                .rigid_body
                .as_ref()
                .is_some_and(|r| r.kind.is_none_or(|k| enum_str(&k) == "dynamic"));
            if comp.wheel.is_none() || !dynamic {
                c.push(
                    E::ContractMissingField,
                    Error,
                    "scene.physics",
                    format!(
                        "vehicle {} needs a dynamic rigidBody and four wheels",
                        e.uid
                    ),
                    ptr(&e.uid, "/components/vehicle"),
                );
            }
        }
        if let Some(rig) = &comp.xr_rig {
            for (field, uid) in [
                ("head", &rig.head),
                ("leftHand", &rig.left_hand),
                ("rightHand", &rig.right_hand),
            ] {
                if let Some(u) = uid
                    && !seen.contains(u.as_str())
                {
                    c.push(
                        E::ContractMissingRef,
                        Error,
                        "scene.refs",
                        format!("xrRig.{field} references missing entity {u}"),
                        ptr(&e.uid, &format!("/components/xrRig/{field}")),
                    );
                }
            }
        }
        if let Some(script) = comp.behaviour.as_ref().and_then(|b| b.script.as_ref()) {
            let file = script
                .strip_prefix("behaviour/")
                .map(|n| format!("behaviours/{n}.ts"));
            if file.as_ref().is_none_or(|f| !p.has_file(f)) {
                c.push(
                    E::ContractMissingRef,
                    Error,
                    "scene.refs",
                    format!(
                        "behaviour script '{script}' not found (expected behaviours/<name>.ts)"
                    ),
                    ptr(&e.uid, "/components/behaviour/script"),
                );
            }
        }
        if let Some(map) = &comp.tilemap2d
            && !p.has_file(&map.file)
        {
            c.push(
                E::ContractMissingRef,
                Error,
                "scene.refs",
                format!("tilemap '{}' not found", map.file),
                ptr(&e.uid, "/components/tilemap2d/file"),
            );
        }
        for (name, present) in [
            ("buoyancy", comp.buoyancy.is_some()),
            ("characterController", comp.character_controller.is_some()),
            ("navAgent", comp.nav_agent.is_some()),
            ("animator", comp.animator.is_some()),
            ("npc", comp.npc.is_some()),
        ] {
            if present {
                c.push(E::InternalNotImplemented, Error, "scene.components", format!("{} declares '{name}', which simContract 1 does not implement (load would be refused)", e.uid), ptr(&e.uid, &format!("/components/{name}")));
            }
        }
    }
}

fn spec_uids(step: &Step) -> Vec<&str> {
    match step {
        Step::Set { uid, .. } | Step::Teleport { uid, .. } | Step::Despawn { uid, .. } => {
            vec![uid.as_str()]
        }
        Step::Drive { to, .. } | Step::Navigate { to, .. } if heph_schema::valid_uid(to) => {
            vec![to.as_str()]
        }
        Step::Assert { expect, .. } => {
            let mut out = vec![];
            let mut stack = vec![expect.as_ref()];
            while let Some(e) = stack.pop() {
                if let Some(c) = &e.component {
                    out.push(c.uid.as_str());
                }
                if let Some(en) = &e.entity
                    && en.exists
                {
                    out.push(en.uid.as_str());
                }
                stack.extend(e.and.iter().flatten());
            }
            out
        }
        _ => vec![],
    }
}

fn check_spec(c: &mut Ctx, path: &str, spec: &heph_schema::HephSpec) {
    use ErrorCode as E;
    use IssueSeverity::{Error, Warning};
    c.rules.extend(["spec.scene", "spec.refs", "spec.actions"]);
    let Some(scene_path) = c.p.scene_path(&spec.scene) else {
        c.push(
            E::PlaySceneMissing,
            Error,
            "spec.scene",
            format!("spec scene '{}' not found", spec.scene),
            Some(format!("{path}#/scene")),
        );
        return;
    };
    let scene = &c.p.scenes[&scene_path];
    let uids: BTreeSet<&str> = scene.entities.iter().map(|e| e.uid.as_str()).collect();
    for (i, step) in spec.steps.iter().enumerate() {
        for uid in spec_uids(step) {
            if !uids.contains(uid) {
                c.push(
                    E::ContractMissingRef,
                    Error,
                    "spec.refs",
                    format!("step {i} references unknown entity {uid}"),
                    Some(format!("{path}#/steps/{i}")),
                );
            }
        }
        if let Step::Input {
            hold: Some(hold), ..
        } = step
        {
            for name in hold.keys() {
                if c.p.actions.slot(name).is_none() {
                    c.push(
                        E::ContractUnknownAction,
                        Warning,
                        "spec.actions",
                        format!("step {i} holds unknown action '{name}'"),
                        Some(format!("{path}#/steps/{i}/hold/{name}")),
                    );
                }
            }
        }
    }
}

fn critic(c: &mut Ctx) {
    use ErrorCode as E;
    use IssueSeverity::{Error, Info, Warning};
    let p = c.p;
    let mode = project_mode(p);
    let dims = dimensions(p);
    let Some(start) = p.scene_path(p.start_scene()) else {
        return;
    };
    let scene = &p.scenes[&start];
    let sp = |uid: &str, rest: &str| Some(format!("{start}#/entities/{uid}{rest}"));
    c.rules.extend([
        "critic.camera",
        "twod-pixel-camera-non-integer-scale",
        "twod-mixed-physics",
        "xr-rig-missing",
        "xr-world-scale",
        "xr-height-offset",
        "xr-interact-out-of-reach",
        "xr-passthrough",
        "xr-reference-space",
        "xr-comfort-vignette",
    ]);
    let has_camera = scene.entities.iter().any(|e| {
        e.components.camera.is_some()
            || e.components.camera2d.is_some()
            || e.components.xr_rig.is_some()
    });
    if !has_camera {
        c.push(
            E::ContractMissingRef,
            Warning,
            "critic.camera",
            format!("start scene {start} has no camera, camera2d or xrRig"),
            Some(start.clone()),
        );
    }
    // 2D rules.
    if dims.contains(&Mode::D2D) {
        for e in &scene.entities {
            if let Some(cam) = &e.components.camera2d
                && cam.pixel_perfect == Some(true)
                && cam.zoom.is_some_and(|z| z.fract() != 0.)
            {
                c.push(
                    E::ContractRange,
                    Warning,
                    "twod-pixel-camera-non-integer-scale",
                    format!(
                        "pixel-perfect camera {} uses non-integer zoom {:?}",
                        e.uid, cam.zoom
                    ),
                    sp(&e.uid, "/components/camera2d/zoom"),
                );
            }
            if mode == Mode::D2D
                && (e.components.rigid_body.is_some() || e.components.collider.is_some())
            {
                c.push(
                    E::ContractSchemaInvalid,
                    Warning,
                    "twod-mixed-physics",
                    format!("2D project entity {} uses 3D physics", e.uid),
                    sp(&e.uid, "/components"),
                );
            }
        }
        if mode == Mode::D2D
            && !scene
                .entities
                .iter()
                .any(|e| e.components.camera2d.is_some())
        {
            c.push(
                E::ContractMissingRef,
                Warning,
                "critic.camera",
                "2D start scene has no camera2d".into(),
                Some(start.clone()),
            );
        }
    }
    // XR comfort rules.
    if dims.iter().any(|d| is_xr_mode(*d)) {
        let rig = scene
            .entities
            .iter()
            .find(|e| e.components.xr_rig.is_some());
        let Some(rig_e) = rig else {
            c.push(
                E::ContractMissingRef,
                if is_xr_mode(mode) { Error } else { Warning },
                "xr-rig-missing",
                "XR dimensions declared but the start scene has no xrRig".into(),
                Some(start.clone()),
            );
            return;
        };
        let r = rig_e.components.xr_rig.as_ref().expect("filtered");
        let scale = r.world_scale.unwrap_or(1.);
        if !(0.5..=2.).contains(&scale) {
            c.push(
                E::ContractRange,
                Warning,
                "xr-world-scale",
                format!("xrRig.worldScale {scale} outside the comfortable 0.5–2 range"),
                sp(&rig_e.uid, "/components/xrRig/worldScale"),
            );
        }
        let h = r.height_offset.unwrap_or(0.);
        if h.abs() > 0.5 {
            c.push(
                E::ContractRange,
                Warning,
                "xr-height-offset",
                format!("xrRig.heightOffset {h} m shifts the floor noticeably"),
                sp(&rig_e.uid, "/components/xrRig/heightOffset"),
            );
        }
        let want =
            p.manifest
                .xr
                .as_ref()
                .and_then(|x| x.reference_space)
                .map(|s| match enum_str(&s).as_str() {
                    "local-floor" => "localFloor".to_string(),
                    "bounded-floor" => "stage".to_string(),
                    other => other.to_string(),
                });
        if let (Some(want), Some(have)) = (want, r.space.map(|s| enum_str(&s)))
            && want != have
        {
            c.push(
                E::ContractRange,
                Error,
                "xr-reference-space",
                format!("manifest referenceSpace maps to '{want}' but xrRig.space is '{have}'"),
                sp(&rig_e.uid, "/components/xrRig/space"),
            );
        }
        // Default head position in world space (rig translation + head local).
        let by_uid: BTreeMap<&str, &heph_schema::EntityDoc> =
            scene.entities.iter().map(|e| (e.uid.as_str(), e)).collect();
        let head_local = r
            .head
            .as_deref()
            .and_then(|u| by_uid.get(u))
            .map_or([0., 1.6, 0.], |e| e.transform.pos);
        let head = [0, 1, 2]
            .map(|i| rig_e.transform.pos[i] + head_local[i] * scale + if i == 1 { h } else { 0. });
        for e in &scene.entities {
            if let Some(x) = &e.components.xr_interactable {
                let reach = x.max_distance.unwrap_or(5.) * scale + 0.8;
                let d = (0..3)
                    .map(|i| (e.transform.pos[i] - head[i]).powi(2))
                    .sum::<f32>()
                    .sqrt();
                if d > reach {
                    c.push(E::ContractRange, Warning, "xr-interact-out-of-reach",
                        format!("interactable {} is {d:.2} m from the default head pose (reach {reach:.2} m)", e.uid), sp(&e.uid, "/components/xrInteractable"));
                }
            }
            if let Some(cam) = &e.components.camera
                && cam.fov_deg.is_some()
                && is_xr_mode(mode)
            {
                c.push(
                    E::ContractRange,
                    Info,
                    "xr-comfort-camera-fov",
                    format!(
                        "camera {} sets fovDeg; XR runtimes override the field of view per eye",
                        e.uid
                    ),
                    sp(&e.uid, "/components/camera/fovDeg"),
                );
            }
            if e.components
                .passthrough_layer
                .as_ref()
                .is_some_and(|l| l.enabled != Some(false))
            {
                let allowed = p.manifest.xr.as_ref().and_then(|x| x.passthrough) == Some(true);
                let mixed = dims.iter().any(|d| matches!(d, Mode::Ar | Mode::Mr));
                if !allowed || !mixed {
                    c.push(E::PolicySandbox, Warning, "xr-passthrough",
                        format!("passthroughLayer on {} needs xr.passthrough=true and an ar/mr dimension", e.uid), sp(&e.uid, "/components/passthroughLayer"));
                }
            }
        }
        let vignette = p
            .manifest
            .accessibility
            .as_ref()
            .and_then(|a| a.assists.as_ref())
            .is_some_and(|a| a.iter().any(|x| x.id.contains("vignette")));
        if !vignette {
            c.push(
                E::ContractMissingField,
                Info,
                "xr-comfort-vignette",
                "XR project offers no comfort vignette assist".into(),
                Some("heph.project.json#/accessibility".into()),
            );
        }
    }
}
