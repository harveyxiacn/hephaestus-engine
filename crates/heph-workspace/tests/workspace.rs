#![forbid(unsafe_code)]
use heph_format::{Json, PatchOp};
use heph_schema::{ErrorCode, RevisionKind};
use heph_workspace::*;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const KART: &str = "ent_7k3m9q2a";
const FINISH: &str = "ent_f1n2s3h4";
const SCENE: &str = "scenes/main.scene.json";
const A: &str = "ses_0000000a";
const B: &str = "ses_0000000b";

fn example(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
}
fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).unwrap();
        }
    }
}
fn temp_project(name: &str, tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("heph-ws-{tag}-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&example(name), &dir);
    dir
}
fn clock() -> ManualClock {
    ManualClock::new(1_797_465_600_000)
}
fn open(dir: &Path, clock: &ManualClock) -> Workspace {
    Workspace::open_with(
        dir,
        OpenOptions {
            clock: Arc::new(clock.clone()),
            ..Default::default()
        },
    )
    .unwrap()
}
fn ops(v: serde_json::Value) -> Vec<PatchOp> {
    serde_json::from_value(v).unwrap()
}
fn patch(session: &str, op_id: Option<&str>, base: Option<u64>, p: Vec<PatchOp>) -> WriteRequest {
    WriteRequest {
        actor: format!("agent:{session}"),
        session: session.into(),
        client_op_id: op_id.map(str::to_string),
        if_revision: base,
        intent: Some("test edit".into()),
        ops: vec![WriteOp::Patch {
            path: SCENE.into(),
            ops: p,
        }],
        ..Default::default()
    }
}
fn scene_value(ws: &Workspace, ptr: &str) -> Option<Json> {
    heph_format::pointer::get(&ws.read_json(SCENE).unwrap(), ptr).cloned()
}

#[test]
fn init_tree_hash_excludes_derived_content() {
    let dir = temp_project("kart-demo", "init");
    let c = clock();
    let ws = open(&dir, &c);
    assert!(ws.recovery_report().initialized);
    assert_eq!(ws.head_seq(), 1);
    let head = ws.head();
    assert_eq!(head.kind, RevisionKind::Init);
    assert_eq!(head.parent, None);
    assert_eq!(head.parent_hash, heph_format::zero_hash());
    assert_eq!(tree_hash(ws.tree()), head.tree_hash);
    assert!(ws.tree().contains_key(SCENE) && ws.tree().contains_key("heph.project.json"));
    assert!(!ws.tree().keys().any(|k| k.starts_with(".heph")));
    // Build outputs, secrets and .heph never change the tree hash.
    std::fs::create_dir_all(dir.join("dist/web")).unwrap();
    std::fs::write(dir.join("dist/web/index.html"), "x").unwrap();
    std::fs::write(dir.join(".env"), "TOKEN=1").unwrap();
    std::fs::write(dir.join("server.key"), "k").unwrap();
    assert_eq!(tree_hash(&ws.scan_disk().unwrap()), head.tree_hash);
    // Second writer is refused while the first holds the lock.
    assert_eq!(
        Workspace::open(&dir).err().map(|e| e.code),
        Some(ErrorCode::IoLocked)
    );
    // Path guard.
    for bad in ["../x.json", "/abs.json", "a\\b.json", "C:/x", "a//b"] {
        assert!(normalize_path(bad).is_err(), "{bad}");
    }
    drop(ws);
    // Reopen: chain verifies, no new revision.
    let ws = open(&dir, &c);
    assert_eq!(ws.head_seq(), 1);
    assert!(!ws.recovery_report().initialized);
    assert_eq!(ws.recovery_report().external_revision, None);
}

#[test]
fn two_sessions_leases_merge_and_conflict() {
    let dir = temp_project("kart-demo", "sessions");
    let c = clock();
    let mut ws = open(&dir, &c);
    let r = ws.head_seq();
    // A leases the kart subtree.
    let lease = ws
        .acquire_lease(
            "agent:a",
            A,
            &[&format!("scene:main#{KART}")],
            None,
            Some("tuning kart mass"),
            false,
        )
        .unwrap();
    assert_eq!(lease.expires_ms - lease.acquired_ms, 300_000);
    // B cannot write inside A's scope.
    let b_mass = patch(
        B,
        Some("op_b0000001"),
        Some(r),
        ops(json!([
            {"op":"replace","path":format!("/entities/{KART}/components/rigidBody/mass"),"value":150}
        ])),
    );
    let err = ws.commit(&b_mass).unwrap_err();
    assert_eq!(err.code, ErrorCode::ConflictLeaseHeld);
    assert_eq!(err.rule(), "conflict.lease-held");
    let held = err.lease.as_ref().unwrap();
    assert_eq!(held.holder_session, A);
    assert_eq!(held.note.as_deref(), Some("tuning kart mass"));
    // B also cannot lease an intersecting scope, but can lease another entity.
    assert_eq!(
        ws.acquire_lease(
            "agent:b",
            B,
            &[&format!("scene:main#{KART}/collider")],
            None,
            None,
            false
        )
        .unwrap_err()
        .code,
        ErrorCode::ConflictLeaseHeld
    );
    ws.acquire_lease(
        "agent:b",
        B,
        &[&format!("scene:main#{FINISH}")],
        Some(60),
        None,
        false,
    )
    .unwrap();
    // A previews, then commits with a fresh clientOpId.
    let a_ops = ops(json!([
        {"op":"test","path":format!("/entities/{KART}/components/rigidBody/mass"),"value":180},
        {"op":"replace","path":format!("/entities/{KART}/components/rigidBody/mass"),"value":200}
    ]));
    let preview = ws
        .commit(&WriteRequest {
            dry_run: true,
            ..patch(A, Some("op_a0000001"), Some(r), a_ops.clone())
        })
        .unwrap();
    assert_eq!(preview.status, WriteStatus::DryRun);
    assert_eq!(preview.revision, r, "dryRun allocates no seq");
    assert_eq!(ws.head_seq(), r);
    let applied = ws
        .commit(&patch(A, Some("op_a0000002"), Some(r), a_ops))
        .unwrap();
    assert_eq!(applied.status, WriteStatus::Applied);
    assert_eq!(applied.revision, r + 1);
    assert_eq!(
        scene_value(&ws, &format!("/entities/{KART}/components/rigidBody/mass")),
        Some(Json::int(200))
    );
    // The working tree is canonical JSON of the new revision.
    let disk = std::fs::read_to_string(dir.join(SCENE)).unwrap();
    assert!(heph_format::is_canonical(&disk));
    ws.release_lease(A, None).unwrap();
    ws.release_lease(B, None).unwrap();
    // B, still based on r, edits a disjoint field: automatic three-way merge.
    let b_gate = patch(
        B,
        Some("op_b0000002"),
        Some(r),
        ops(json!([
            {"op":"replace","path":format!("/entities/{FINISH}/components/collider/size"),"value":[10,4,1]}
        ])),
    );
    let merged = ws.commit(&b_gate).unwrap();
    assert!(merged.merged);
    let mf = merged.merged_from.clone().unwrap();
    assert_eq!(
        (mf.base_revision, mf.head_at_merge),
        (Some(r as i64), Some(r as i64 + 1))
    );
    assert_eq!(
        scene_value(&ws, &format!("/entities/{KART}/components/rigidBody/mass")),
        Some(Json::int(200))
    );
    assert_eq!(
        scene_value(&ws, &format!("/entities/{FINISH}/components/collider/size")),
        Some(Json::parse("[10,4,1]").unwrap())
    );
    // B, based on r, edits the field A changed: conflict with a three-way summary.
    let err = ws.commit(&b_mass).unwrap_err();
    assert_eq!(err.code, ErrorCode::ConflictAmbiguous);
    let cf = &err.conflicts[0];
    assert_eq!(cf.kind, heph_format::ConflictKind::Value);
    assert!(
        cf.pointer
            .ends_with(&format!("/entities/{KART}/components/rigidBody/mass")),
        "{}",
        cf.pointer
    );
    assert_eq!(cf.base, Some(Json::int(180)));
    assert_eq!(cf.ours, Some(Json::int(150)));
    assert_eq!(cf.theirs, Some(Json::int(200)));
    // Nothing was overwritten.
    assert_eq!(
        scene_value(&ws, &format!("/entities/{KART}/components/rigidBody/mass")),
        Some(Json::int(200))
    );
    // Delete against modify.
    let del = ws
        .commit(&patch(
            A,
            Some("op_a0000003"),
            None,
            ops(json!([{"op":"remove","path":format!("/entities/{FINISH}")}])),
        ))
        .unwrap();
    assert_eq!(del.tombstones, [FINISH]);
    let stale = patch(
        B,
        Some("op_b0000003"),
        Some(r),
        ops(json!([
            {"op":"replace","path":format!("/entities/{FINISH}/components/collider/isTrigger"),"value":false}
        ])),
    );
    assert_eq!(
        ws.commit(&stale).unwrap_err().code,
        ErrorCode::ConflictStale
    );
    // Tombstoned uid may never be reused.
    let finish_doc = ws.read_json_at_for_test(r, FINISH);
    let readd = patch(
        A,
        Some("op_a0000004"),
        None,
        ops(json!([{"op":"add","path":"/entities/-","value":finish_doc}])),
    );
    assert_eq!(
        ws.commit(&readd).unwrap_err().code,
        ErrorCode::ContractUidTombstoned
    );
    // Lease expiry is host-driven.
    ws.acquire_lease("agent:a", A, &["scene:main"], Some(10), None, false)
        .unwrap();
    assert_eq!(
        ws.commit(&patch(
            B,
            None,
            None,
            ops(json!([{"op":"add","path":"/name","value":"x"}]))
        ))
        .unwrap_err()
        .code,
        ErrorCode::ConflictLeaseHeld
    );
    c.advance_secs(11);
    assert!(ws.leases().is_empty());
    ws.commit(&patch(
        B,
        None,
        None,
        ops(json!([{"op":"add","path":"/name","value":"x"}])),
    ))
    .unwrap();
    assert!(
        ws.acquire_lease("agent:a", A, &["scene:main"], Some(3601), None, false)
            .is_err()
    );
}

trait ReadAt {
    fn read_json_at_for_test(&self, seq: u64, uid: &str) -> serde_json::Value;
}
impl ReadAt for Workspace {
    fn read_json_at_for_test(&self, seq: u64, uid: &str) -> serde_json::Value {
        let bytes = self.read_file_at(seq, SCENE).unwrap().unwrap();
        let doc = Json::parse_bytes(&bytes).unwrap();
        heph_format::pointer::get(&doc, &format!("/entities/{uid}"))
            .unwrap()
            .to_value()
    }
}

#[test]
fn idempotent_retry_and_opid_reuse() {
    let dir = temp_project("kart-demo", "idem");
    let c = clock();
    let mut ws = open(&dir, &c);
    let req = patch(
        A,
        Some("op_retry0001"),
        None,
        ops(json!([
            {"op":"replace","path":format!("/entities/{KART}/components/vehicle/assists/abs"),"value":0.9}
        ])),
    );
    let first = ws.commit(&req).unwrap();
    assert!(!first.replayed);
    let head = ws.head_seq();
    // Retry with identical parameters returns the original receipt without a new revision.
    let again = ws.commit(&req).unwrap();
    assert!(again.replayed);
    assert_eq!(again.revision, first.revision);
    assert_eq!(again.tree_hash, first.tree_hash);
    assert_eq!(ws.head_seq(), head);
    // dryRun flag does not change the request identity.
    let dry_retry = ws
        .commit(&WriteRequest {
            dry_run: true,
            ..req.clone()
        })
        .unwrap();
    assert!(dry_retry.replayed);
    // Same key, different parameters.
    let mut other = req.clone();
    other.ops = vec![WriteOp::Patch {
        path: SCENE.into(),
        ops: ops(
            json!([{"op":"replace","path":format!("/entities/{KART}/components/vehicle/assists/abs"),"value":0.1}]),
        ),
    }];
    let err = ws.commit(&other).unwrap_err();
    assert_eq!(err.code, ErrorCode::ContractOpidReuse);
    // Keys are per session.
    let mut b = other.clone();
    b.session = B.into();
    assert!(ws.commit(&b).is_ok());
    // A no-op write is `unchanged` and allocates nothing.
    let head = ws.head_seq();
    let same = ws
        .commit(&patch(A, None, None, ops(json!([{"op":"replace","path":format!("/entities/{KART}/components/vehicle/assists/abs"),"value":0.1}]))))
        .unwrap();
    assert_eq!(same.status, WriteStatus::Unchanged);
    assert_eq!(ws.head_seq(), head);
    // The receipt index survives a restart.
    drop(ws);
    let mut ws = open(&dir, &c);
    let replay = ws.commit(&req).unwrap();
    assert!(replay.replayed);
    assert_eq!(replay.revision, first.revision);
    assert_eq!(
        ws.commit(&other).unwrap_err().code,
        ErrorCode::ContractOpidReuse
    );
}

#[test]
fn revert_restores_original_tree_hash_and_bytes() {
    let dir = temp_project("platformer-2d", "revert");
    let original = std::fs::read(dir.join(SCENE)).unwrap();
    let c = clock();
    let mut ws = open(&dir, &c);
    let rev1 = ws.head().tree_hash.clone();
    ws.commit(&patch(
        A,
        Some("op_rev00001"),
        None,
        ops(json!([
            {"op":"replace","path":"/entities/ent_p2a4y7d1/transform/pos","value":[1,2,0]},
            {"op":"remove","path":"/entities/ent_c0n5m3a3"}
        ])),
    ))
    .unwrap();
    ws.commit(&WriteRequest {
        actor: "agent:a".into(),
        session: A.into(),
        ops: vec![WriteOp::Put {
            path: "notes/todo.md".into(),
            content: "- tune coins\n".into(),
        }],
        ..Default::default()
    })
    .unwrap();
    assert_ne!(ws.tree_hash(), rev1);
    let r = ws
        .revert(&RevertRequest {
            actor: "agent:a".into(),
            session: A.into(),
            client_op_id: Some("op_revert001".into()),
            to_seq: 1,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(r.revision_kind, RevisionKind::Revert);
    assert_eq!(r.tree_hash, rev1);
    assert_eq!(ws.tree_hash(), rev1);
    assert_eq!(ws.head().reverts_to, Some(1));
    assert_eq!(ws.head_seq(), 4, "revert appends, never rewrites");
    assert_eq!(std::fs::read(dir.join(SCENE)).unwrap(), original);
    assert!(!dir.join("notes/todo.md").exists());
    assert_eq!(tree_hash(&ws.scan_disk().unwrap()), rev1);
    // Inverse ops record how to undo the revert itself.
    assert!(!r.inverse_ops.is_empty());
    // Restart verifies the full chain.
    drop(ws);
    let ws = open(&dir, &c);
    assert_eq!(ws.head_seq(), 4);
    assert_eq!(ws.recovery_report().external_revision, None);
}

#[test]
fn crash_recovery_points() {
    let dir = temp_project("kart-demo", "crash");
    let c = clock();
    let edit = |n: u32| {
        patch(
            A,
            Some(&format!("op_crash{n:04}")),
            None,
            ops(json!([
                {"op":"replace","path":format!("/entities/{KART}/components/rigidBody/mass"),"value":100 + n}
            ])),
        )
    };
    // Crash after the revision object, before the index: rolled back and quarantined.
    let mut ws = open(&dir, &c);
    ws.set_crash_point(CrashPoint::BeforeIndex);
    assert!(ws.commit(&edit(1)).is_err());
    drop(ws);
    let mut ws = open(&dir, &c);
    assert_eq!(ws.head_seq(), 1);
    assert_eq!(ws.recovery_report().quarantined.len(), 1);
    assert_eq!(
        scene_value(&ws, &format!("/entities/{KART}/components/rigidBody/mass")),
        Some(Json::int(180))
    );
    // Torn index line: truncated.
    ws.set_crash_point(CrashPoint::TornIndex);
    assert!(ws.commit(&edit(2)).is_err());
    drop(ws);
    let mut ws = open(&dir, &c);
    assert_eq!(ws.head_seq(), 1);
    assert_eq!(ws.recovery_report().truncated_lines, 1);
    // Committed but not materialized: the revision survives and the tree is finished.
    ws.set_crash_point(CrashPoint::BeforeMaterialize);
    assert!(ws.commit(&edit(3)).is_err());
    drop(ws);
    let mut ws = open(&dir, &c);
    assert_eq!(ws.head_seq(), 2);
    assert_eq!(ws.recovery_report().rematerialized, [SCENE]);
    assert_eq!(ws.recovery_report().external_revision, None);
    assert_eq!(tree_hash(&ws.scan_disk().unwrap()), ws.tree_hash());
    // The committed op is idempotent after recovery.
    assert!(ws.commit(&edit(3)).unwrap().replayed);
    // Edits outside the protocol are preserved as an `external` revision.
    drop(ws);
    std::fs::write(dir.join("behaviours/new_rule.ts"), "export {}\n").unwrap();
    let ws = open(&dir, &c);
    let ext = ws.recovery_report().external_revision.unwrap();
    assert_eq!(ws.revision(ext).unwrap().kind, RevisionKind::External);
    assert!(ws.tree().contains_key("behaviours/new_rule.ts"));
    // Tampering with a published revision breaks the chain from there.
    drop(ws);
    let rev2 = dir.join(".heph/history/rev-000002.json");
    let text = std::fs::read_to_string(&rev2)
        .unwrap()
        .replace("\"agent:ses_0000000a\"", "\"agent:mallory\"");
    std::fs::write(&rev2, text).unwrap();
    let ws = open(&dir, &c);
    assert_eq!(ws.recovery_report().truncated_lines, 2);
    assert!(ws.head_seq() >= 2, "disk state re-recorded instead of lost");
    assert_eq!(ws.revision(2).unwrap().kind, RevisionKind::External);
}

#[test]
fn policy_gate_roles_deny_and_exports() {
    let dir = temp_project("kart-demo", "policy");
    let c = clock();
    let mut ws = open(&dir, &c);
    let p = ws.policy().clone();
    assert_eq!(p.role("agent:ci-bot"), Role::Playtester);
    assert_eq!(p.role("human:mei"), Role::Admin);
    assert_eq!(p.role("agent:unknown"), Role::Agent);
    // Playtester cannot write.
    let mut req = patch(
        A,
        None,
        None,
        ops(json!([{"op":"add","path":"/name","value":"y"}])),
    );
    req.actor = "agent:ci-bot".into();
    assert_eq!(ws.commit(&req).unwrap_err().code, ErrorCode::PolicyRole);
    assert!(p.authorize("agent:ci-bot", "test.run").is_ok());
    assert_eq!(
        p.authorize("nobody", "scene.read").unwrap_err().code,
        ErrorCode::PolicyUnauthenticated
    );
    // Agents may not change the policy (no self-escalation).
    let policy_put = WriteRequest {
        actor: "agent:a".into(),
        session: A.into(),
        ops: vec![WriteOp::Patch {
            path: "heph.policy.json".into(),
            ops: ops(json!([{"op":"replace","path":"/permissions/defaultRole","value":"admin"}])),
        }],
        ..Default::default()
    };
    assert_eq!(
        ws.commit(&policy_put).unwrap_err().code,
        ErrorCode::PolicyRole
    );
    // Derived and secret paths are not writable.
    let secret = WriteRequest {
        actor: "agent:a".into(),
        session: A.into(),
        ops: vec![WriteOp::Put {
            path: ".heph/HEAD".into(),
            content: "9".into(),
        }],
        ..Default::default()
    };
    assert_eq!(
        ws.commit(&secret).unwrap_err().code,
        ErrorCode::IoPermission
    );
    // Deny beats every role: release export is denied even for admin.
    let project: heph_schema::ProjectManifest =
        heph_format::from_str(&std::fs::read_to_string(dir.join("heph.project.json")).unwrap())
            .unwrap();
    assert_eq!(
        p.check_export("human:mei", &project, "web", true)
            .unwrap_err()
            .code,
        ErrorCode::PolicyDenied
    );
    let ok = p
        .check_export("agent:a", &project, "windows-x64", false)
        .unwrap();
    assert_eq!(ok.platform, "windows-x64");
    assert_eq!(
        p.check_export("agent:a", &project, "linux-x64", false)
            .unwrap_err()
            .code,
        ErrorCode::BuildExportPrecheck
    );
    // Maintainers may write policy; schema errors are rejected.
    let mut admin = policy_put.clone();
    admin.actor = "human:mei".into();
    admin.ops = vec![WriteOp::Patch {
        path: "heph.policy.json".into(),
        ops: ops(
            json!([{"op":"add","path":"/permissions/roles/agent:helper","value":"maintainer"}]),
        ),
    }];
    ws.commit(&admin).unwrap();
    assert_eq!(ws.policy().role("agent:helper"), Role::Maintainer);
    let mut broken = admin.clone();
    broken.ops = vec![WriteOp::Patch {
        path: "heph.policy.json".into(),
        ops: ops(json!([{"op":"add","path":"/permissions/bogus","value":1}])),
    }];
    let err = ws.commit(&broken).unwrap_err();
    assert_eq!(err.code, ErrorCode::ContractUnknownField);
    assert!(!err.diagnostics.is_empty());
    // Forced lease takeover needs an override-capable role and is audited.
    ws.acquire_lease("agent:a", A, &["scene:main"], None, None, false)
        .unwrap();
    assert_eq!(
        ws.acquire_lease("agent:b", B, &["scene:main"], None, None, true)
            .unwrap_err()
            .code,
        ErrorCode::PolicyRole
    );
    ws.acquire_lease("agent:helper", B, &["scene:main"], None, None, true)
        .unwrap();
    assert!(ws.leases().iter().all(|l| l.session == B));
    assert!(dir.join(".heph/audit/leases.jsonl").is_file());

    // threejs is evaluated as the web platform.
    for (name, target, allowed) in [
        ("platformer-2d", "threejs", true),
        ("xr-spatial-lab", "threejs", true),
        ("xr-spatial-lab", "headless", true),
    ] {
        let root = example(name);
        let gate =
            PolicyGate::parse(&std::fs::read_to_string(root.join("heph.policy.json")).unwrap())
                .unwrap();
        let project: heph_schema::ProjectManifest = heph_format::from_str(
            &std::fs::read_to_string(root.join("heph.project.json")).unwrap(),
        )
        .unwrap();
        let d = gate.check_export("agent:a", &project, target, false);
        assert_eq!(d.is_ok(), allowed, "{name} {target}");
        if target == "threejs" {
            assert_eq!(d.unwrap().platform, "web");
        }
    }
    // A policy that rejects web rejects threejs too.
    let deny_web =
        PolicyGate::parse(r#"{"formatVersion":1,"export":{"allowedTargets":["headless"]}}"#)
            .unwrap();
    let project: heph_schema::ProjectManifest = heph_format::from_str(
        &std::fs::read_to_string(example("platformer-2d").join("heph.project.json")).unwrap(),
    )
    .unwrap();
    assert!(
        deny_web
            .check_export("agent:a", &project, "web", false)
            .is_err()
    );
    assert!(
        deny_web
            .check_export("agent:a", &project, "threejs", false)
            .is_err()
    );
    assert_eq!(claim_type("spec.passes").as_deref(), Some("spec-passes"));
    assert_eq!(claim_type("weird.thing"), None);
}

#[test]
fn claims_and_evidence_store() {
    let dir = temp_project("kart-demo", "claims");
    let c = clock();
    let mut ws = open(&dir, &c);
    let mut req = patch(
        A,
        Some("op_claim0001"),
        None,
        ops(json!([
            {"op":"replace","path":format!("/entities/{KART}/components/rigidBody/mass"),"value":190}
        ])),
    );
    req.claims = vec![ClaimRequest {
        id: "c1".into(),
        type_: "spec.passes".into(),
        params: [("spec".to_string(), json!("tests/smoke.hephspec.json"))].into(),
    }];
    let r = ws.commit(&req).unwrap();
    assert_eq!(r.claims[0].type_, "spec-passes");
    assert_eq!(
        ws.claim_state(r.revision, "c1").unwrap().status,
        heph_schema::RevisionClaimsItemStatus::Pending
    );
    let gate = ws.gate(r.revision, false).unwrap();
    assert_eq!(gate.missing, ["check.clean", "spec.passes"]);
    // Evidence with a forged id is rejected.
    let ev: heph_schema::Evidence = serde_json::from_value(json!({
        "id": format!("ev_{}", "0".repeat(64)), "kind": "spec.run",
        "revision": {"seq": r.revision, "treeHash": r.tree_hash}, "scope": [SCENE], "claimIds": ["c1"],
        "tool": "test.run", "actor": "agent:a", "createdAt": "2026-12-17T00:00:00Z", "config": {},
        "environment": {"os": "windows", "arch": "x86_64", "backend": "none"},
        "result": {"status": "passed"}, "attachments": [], "verifierVersion": "test", "hash": format!("blake3:{}", "0".repeat(64))
    }))
    .unwrap();
    assert!(ws.attach_evidence(&ev).is_err());
    let mut good = ev.clone();
    let (id, hash) = heph_format::evidence_ids(&good).unwrap();
    good.id = id.clone();
    good.hash = hash;
    assert_eq!(ws.attach_evidence(&good).unwrap(), id);
    assert_eq!(
        ws.claim_state(r.revision, "c1").unwrap().status,
        heph_schema::RevisionClaimsItemStatus::Verified
    );
    assert_eq!(ws.gate(r.revision, false).unwrap().missing, ["check.clean"]);
    assert_eq!(
        ws.evidence()
            .query(Some(r.revision), None, Some("c1"))
            .len(),
        1
    );
    // Unrelated change: evidence is inherited by scope.
    let other = ws
        .commit(&WriteRequest {
            actor: "agent:a".into(),
            session: A.into(),
            ops: vec![WriteOp::Put {
                path: "notes.md".into(),
                content: "n".into(),
            }],
            ..Default::default()
        })
        .unwrap();
    let st = ws.claim_state(other.revision, "c1").unwrap();
    assert_eq!(
        (st.status, st.inherited_from),
        (
            heph_schema::RevisionClaimsItemStatus::Verified,
            Some(r.revision)
        )
    );
    // Change inside the scope: stale.
    let touched = ws
        .commit(&patch(A, None, None, ops(json!([{"op":"replace","path":format!("/entities/{KART}/components/rigidBody/mass"),"value":191}]))))
        .unwrap();
    assert_eq!(
        ws.claim_state(touched.revision, "c1").unwrap().status,
        heph_schema::RevisionClaimsItemStatus::Stale
    );
    // On-disk tampering is detected on read.
    let path = dir.join(format!(".heph/evidence/{id}.json"));
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\"passed\"", "\"failed\"");
    std::fs::write(&path, text).unwrap();
    assert!(ws.evidence().get(&id).is_err());
    // Mismatched tree hash is refused.
    let mut wrong = good.clone();
    wrong.revision.seq = Some(1);
    let (id2, h2) = heph_format::evidence_ids(&wrong).unwrap();
    wrong.id = id2;
    wrong.hash = h2;
    assert_eq!(
        ws.attach_evidence(&wrong).unwrap_err().code,
        ErrorCode::ConflictStale
    );
}

#[test]
fn write_validation_rejects_bad_scene() {
    let dir = temp_project("kart-demo", "validate");
    let c = clock();
    let mut ws = open(&dir, &c);
    let cases = [
        (
            json!([{"op":"replace","path":format!("/entities/{KART}/parent"),"value":"ent_zzzzzzzz"}]),
            ErrorCode::ContractMissingRef,
        ),
        (
            json!([{"op":"add","path":"/entities/-","value":{"uid":KART,"transform":{}}}]),
            ErrorCode::ContractDuplicateUid,
        ),
        (
            json!([{"op":"add","path":format!("/entities/{KART}/components/vehcle"),"value":{}}]),
            ErrorCode::ContractUnknownField,
        ),
        (
            json!([{"op":"replace","path":format!("/entities/{KART}/uid"),"value":"ent_00000001"}]),
            ErrorCode::ContractBadUid,
        ),
        (
            json!([{"op":"replace","path":format!("/entities/{KART}/parent"),"value":FINISH},
                {"op":"replace","path":format!("/entities/{FINISH}/parent"),"value":KART}]),
            ErrorCode::ContractCycle,
        ),
    ];
    for (p, code) in cases {
        let err = ws.commit(&patch(A, None, None, ops(p))).unwrap_err();
        assert_eq!(err.code, code, "{err}");
    }
    assert_eq!(ws.head_seq(), 1, "rejected writes leave no revision");
}
