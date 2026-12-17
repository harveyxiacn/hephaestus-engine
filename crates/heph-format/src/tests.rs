use super::*;
use heph_schema::{ProjectManifest, SceneDoc};

fn j(s: &str) -> Json {
    Json::parse(s).unwrap()
}
const EXAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples");

#[test]
fn canonical_writer_layout() {
    let doc = j(
        r#"{"b":1.50,"a":[1,2,{"x":-0}],"components":{"z":{},"a":[]},"s":"é\n\"","n":1e2,"f":0.35}"#,
    );
    let text = doc.to_canonical_string();
    assert_eq!(
        text,
        "{\n  \"b\": 1.5,\n  \"a\": [\n    1,\n    2,\n    {\n      \"x\": 0\n    }\n  ],\n  \"components\": {\n    \"a\": [],\n    \"z\": {}\n  },\n  \"s\": \"é\\n\\\"\",\n  \"n\": 100,\n  \"f\": 0.35\n}\n"
    );
    assert!(is_canonical(&text));
    assert!(!text.contains('\r'));
    // Big integers keep every digit.
    assert_eq!(
        j("123456789012345678901234567890").to_compact_string(),
        "123456789012345678901234567890"
    );
    assert!(Json::parse(r#"{"a":1,"a":2}"#).is_err());
    assert!(Json::parse("[1,]").is_err());
    assert!(Json::parse("01").is_err());
    assert!(Json::parse("\u{feff}{}").is_ok());
}

#[test]
fn examples_roundtrip_bytes_and_types() {
    let mut count = 0;
    for project in ["kart-demo", "platformer-2d", "xr-spatial-lab"] {
        let root = std::path::Path::new(EXAMPLES).join(project);
        let mut stack = vec![root.clone()];
        while let Some(dir) = stack.pop() {
            for e in std::fs::read_dir(&dir).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "json") {
                    let text = std::fs::read_to_string(&p).unwrap();
                    let once = canonicalize(&text).unwrap();
                    let twice = canonicalize(&once).unwrap();
                    assert_eq!(once, twice, "byte drift in {}", p.display());
                    // Same data (only `components` member order may change).
                    assert_eq!(
                        Json::parse(&text).unwrap().to_value(),
                        Json::parse(&once).unwrap().to_value()
                    );
                    count += 1;
                }
            }
        }
        // Typed round trip: file → typed → canonical (registry order) → typed.
        let scene_text = std::fs::read_to_string(root.join("scenes/main.scene.json")).unwrap();
        let scene: SceneDoc = from_str(&scene_text).unwrap();
        let canon = to_canonical_string(&scene).unwrap();
        assert_eq!(from_str::<SceneDoc>(&canon).unwrap(), scene);
        assert_eq!(
            to_canonical_string(&from_str::<SceneDoc>(&canon).unwrap()).unwrap(),
            canon
        );
        let manifest: ProjectManifest =
            from_str(&std::fs::read_to_string(root.join("heph.project.json")).unwrap()).unwrap();
        let canon = to_canonical_string(&manifest).unwrap();
        assert_eq!(from_str::<ProjectManifest>(&canon).unwrap(), manifest);
    }
    assert!(count >= 20, "{count}");
}

#[test]
fn uid_pointer_independent_of_order() {
    let a = j(r#"{"entities":[{"uid":"ent_00000001","v":1},{"uid":"ent_00000002","v":2}]}"#);
    let b = j(r#"{"entities":[{"uid":"ent_00000002","v":2},{"uid":"ent_00000001","v":1}]}"#);
    for doc in [&a, &b] {
        assert_eq!(
            pointer::get(doc, "/entities/ent_00000002/v"),
            Some(&Json::int(2))
        );
    }
    assert_eq!(
        index_pointer(&b, "/entities/ent_00000001/v", false).unwrap(),
        "/entities/1/v"
    );
    assert_eq!(
        uid_pointer(&b, "/entities/1/v", false).unwrap(),
        "/entities/ent_00000001/v"
    );
    assert_eq!(
        index_pointer(&a, "/entities/-", true).unwrap(),
        "/entities/2"
    );
    assert_eq!(parse_pointer("/a~1b/~0c").unwrap(), ["a/b", "~c"]);
    assert_eq!(
        pointer::resolve(&a, "/entities/ent_zzzzzzzz", false)
            .unwrap_err()
            .code,
        heph_schema::ErrorCode::PlayEntityNotFound
    );
    assert_eq!(
        pointer::resolve(&a, "/entities/01", false)
            .unwrap_err()
            .code,
        heph_schema::ErrorCode::ContractInvalidPointer
    );
}

#[test]
fn patch_inverse_restores_exactly() {
    let doc = j(r#"{"entities":[
        {"uid":"ent_00000001","parent":null,"components":{"light":{"intensity":1}}},
        {"uid":"ent_00000002","parent":"ent_00000001","components":{}},
        {"uid":"ent_00000003","parent":"ent_00000002","components":{}},
        {"uid":"ent_00000004","parent":null,"components":{"a":[1,2,3]}}],"meta":{"k":"v"}}"#);
    let ops: Vec<PatchOp> = serde_json::from_str(
        r#"[
        {"op":"replace","path":"/entities/ent_00000001/components/light/intensity","value":5},
        {"op":"add","path":"/entities/ent_00000004/components/a/1","value":9},
        {"op":"add","path":"/meta/new","value":{"x":[1]}},
        {"op":"add","path":"/meta/k","value":"w"},
        {"op":"move","from":"/meta/new","path":"/entities/ent_00000004/components/moved"},
        {"op":"copy","from":"/meta/k","path":"/meta/k2"},
        {"op":"test","path":"/meta/k2","value":"w"},
        {"op":"remove","path":"/entities/ent_00000001"},
        {"op":"add","path":"/entities/-","value":{"uid":"ent_00000005","components":{}}}
    ]"#,
    )
    .unwrap();
    let out = apply_patch(&doc, &ops, &PatchOptions::scene()).unwrap();
    // Cascading delete removed the whole subtree.
    assert_eq!(out.removed_uids.len(), 3);
    assert_eq!(out.added_uids, ["ent_00000005"]);
    assert_eq!(
        out.doc.get("entities").unwrap().as_array().unwrap().len(),
        2
    );
    let back = apply_patch(&out.doc, &out.inverse, &PatchOptions::default()).unwrap();
    assert_eq!(back.doc, doc);
    assert_eq!(back.doc.canonical_hash(), doc.canonical_hash());
    // Inverse of the inverse re-applies the change.
    let again = apply_patch(&back.doc, &back.inverse, &PatchOptions::default()).unwrap();
    assert_eq!(again.doc, out.doc);
}

#[test]
fn patch_is_atomic_and_guards_uid() {
    let doc = j(r#"{"entities":[{"uid":"ent_00000001","x":1}]}"#);
    let ops: Vec<PatchOp> = serde_json::from_str(
        r#"[{"op":"replace","path":"/entities/0/x","value":2},{"op":"test","path":"/entities/0/x","value":3}]"#,
    )
    .unwrap();
    let err = apply_patch(&doc, &ops, &PatchOptions::scene()).unwrap_err();
    assert_eq!(err.code, heph_schema::ErrorCode::ConflictValue);
    assert_eq!(err.op, Some(1));
    let uid: Vec<PatchOp> = serde_json::from_str(
        r#"[{"op":"replace","path":"/entities/0/uid","value":"ent_00000002"}]"#,
    )
    .unwrap();
    assert_eq!(
        apply_patch(&doc, &uid, &PatchOptions::scene())
            .unwrap_err()
            .code,
        heph_schema::ErrorCode::ContractBadUid
    );
    let missing: Vec<PatchOp> =
        serde_json::from_str(r#"[{"op":"replace","path":"/nope","value":1}]"#).unwrap();
    assert!(apply_patch(&doc, &missing, &PatchOptions::scene()).is_err());
    assert!(
        serde_json::from_str::<PatchOp>(r#"{"op":"add","path":"/a","value":1,"extra":2}"#).is_err()
    );
}

#[test]
fn three_way_merge_cases() {
    let base = j(
        r#"{"entities":[{"uid":"ent_00000001","mass":1,"color":"red"},{"uid":"ent_00000002","i":1}],"tags":["a"]}"#,
    );
    // Disjoint fields merge cleanly.
    let ours = j(
        r#"{"entities":[{"uid":"ent_00000001","mass":2,"color":"red"},{"uid":"ent_00000002","i":1}],"tags":["a"]}"#,
    );
    let theirs = j(
        r#"{"entities":[{"uid":"ent_00000001","mass":1,"color":"blue"},{"uid":"ent_00000002","i":3}],"tags":["a"]}"#,
    );
    let m = merge3(&base, &ours, &theirs);
    assert!(m.is_clean());
    assert_eq!(
        pointer::get(&m.merged, "/entities/ent_00000001/mass"),
        Some(&Json::int(2))
    );
    assert_eq!(
        pointer::get(&m.merged, "/entities/ent_00000001/color"),
        Some(&Json::str("blue"))
    );
    assert_eq!(
        pointer::get(&m.merged, "/entities/ent_00000002/i"),
        Some(&Json::int(3))
    );
    // Same field, different values.
    let theirs2 = j(
        r#"{"entities":[{"uid":"ent_00000001","mass":3,"color":"red"},{"uid":"ent_00000002","i":1}],"tags":["a"]}"#,
    );
    let m = merge3(&base, &ours, &theirs2);
    assert_eq!(m.conflicts.len(), 1);
    assert_eq!(m.conflicts[0].kind, ConflictKind::Value);
    assert_eq!(m.conflicts[0].pointer, "/entities/ent_00000001/mass");
    // Delete vs modify.
    let theirs3 = j(r#"{"entities":[{"uid":"ent_00000002","i":1}],"tags":["a"]}"#);
    let m = merge3(&base, &ours, &theirs3);
    assert_eq!(m.conflicts[0].kind, ConflictKind::Delete);
    // Atomic array edited on both sides.
    let o = j(
        r#"{"entities":[{"uid":"ent_00000001","mass":1,"color":"red"},{"uid":"ent_00000002","i":1}],"tags":["a","b"]}"#,
    );
    let t = j(
        r#"{"entities":[{"uid":"ent_00000001","mass":1,"color":"red"},{"uid":"ent_00000002","i":1}],"tags":["c"]}"#,
    );
    let m = merge3(&base, &o, &t);
    assert_eq!(m.conflicts[0].kind, ConflictKind::Array);
    // Both sides add different entities: both kept.
    let o = j(
        r#"{"entities":[{"uid":"ent_00000001","mass":1,"color":"red"},{"uid":"ent_00000002","i":1},{"uid":"ent_00000003"}],"tags":["a"]}"#,
    );
    let t = j(
        r#"{"entities":[{"uid":"ent_00000001","mass":1,"color":"red"},{"uid":"ent_00000002","i":1},{"uid":"ent_00000004"}],"tags":["a"]}"#,
    );
    let m = merge3(&base, &o, &t);
    assert!(m.is_clean());
    assert_eq!(
        m.merged.get("entities").unwrap().as_array().unwrap().len(),
        4
    );
}

#[test]
fn diff_then_patch_reaches_target() {
    let a = j(r#"{"entities":[{"uid":"ent_00000001","x":1,"y":[1]}],"m":{"a":1}}"#);
    let b = j(r#"{"entities":[{"uid":"ent_00000001","x":2,"y":[1,2]}],"m":{"b":1}}"#);
    let ops = diff(&a, &b);
    assert_eq!(
        apply_patch(&a, &ops, &PatchOptions::scene()).unwrap().doc,
        b
    );
}

#[test]
fn hex_and_tags() {
    let d = blake3(b"abc");
    assert_eq!(parse_blake3_tag(&blake3_tag(&d)), Some(d));
    assert_eq!(unhex::<2>("0aff"), Some([10, 255]));
    assert_eq!(
        code_str(&heph_schema::ErrorCode::ConflictLeaseHeld),
        "HEPH-CONFLICT-LEASE-HELD"
    );
}
