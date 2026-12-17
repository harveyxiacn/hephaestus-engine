use super::*;
use std::collections::BTreeMap;
/// Host-resolved solid cells keyed by tilemap file. Coordinates are
/// (layer, row, column); (0,0) is centered on the tilemap origin.
pub type TileCollisions = BTreeMap<String, BTreeSet<(u32, i32, i32)>>;
/// Expand collision layers in a derived scene. No asset I/O in the kernel.
pub fn expand_tiles(scene: &SceneDoc, solids: &TileCollisions) -> Result<SceneDoc, SimError> {
    let mut expanded = scene.clone();
    let mut tiles = vec![];
    let mut used: BTreeSet<_> = scene.entities.iter().map(|e| e.uid.clone()).collect();
    for entity in &mut expanded.entities {
        let Some(map) = entity
            .components
            .tilemap2d
            .as_mut()
            .filter(|m| m.collision == Some(true))
        else {
            continue;
        };
        let cells = solids
            .get(&map.file)
            .ok_or_else(|| SimError::Invalid(map.file.clone()))?;
        let [w, h] = map.tile_size.unwrap_or([1., 1.]);
        let transform = &entity.transform;
        let [x, y, z, a] = transform.rot;
        let rotation = Quat {
            xyz: Vec3::new(x, y, z),
            w: d(a),
        }
        .normalized();
        for &(layer, row, col) in cells {
            let local = heph_math::Vector([
                D::from_i64(col.into()) * d(w) * d(transform.scale[0]),
                D::from_i64(row.into()) * d(h) * d(transform.scale[1]),
                Z,
            ]);
            let position = Vec3::from(transform.pos) + rotation.rotate(local);
            let mut salt = 0u64;
            let uid = loop {
                let hash = Encoder::hash(&("tile", &entity.uid, layer, row, col, salt));
                let mut uid = String::from("ent_");
                for byte in &hash[..8] {
                    uid.push(b"0123456789abcdefghjkmnpqrstvwxyz"[(byte & 31) as usize] as char)
                }
                if used.insert(uid.clone()) {
                    break uid;
                }
                salt += 1;
            };
            tiles.push(EntityDoc {
                uid,
                name: None,
                parent: None,
                tags: None,
                prefab: None,
                threejs: None,
                transform: Transform {
                    pos: position.to_array(),
                    ..transform.clone()
                },
                components: Components {
                    collider2d: Some(Collider2D {
                        shape: Collider2DShape::Box,
                        size: Some([w, h]),
                        radius: None,
                        offset: None,
                        is_trigger: Some(false),
                        layers: None,
                        mask: None,
                        material: None,
                    }),
                    ..Default::default()
                },
            });
        }
        map.collision = Some(false);
    }
    expanded.entities.extend(tiles);
    Ok(expanded)
}
