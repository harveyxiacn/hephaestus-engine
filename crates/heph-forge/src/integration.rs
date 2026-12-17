//! Shared preset selection and LOD export for the engine front ends.
use crate::{
    AssetStats, ForgeError, ForgeRecipe, LOD_COUNT, Result, assets, blake3_hex, build_asset,
};
use serde::{Deserialize, Serialize};
use std::time::Instant;

#[derive(Serialize)]
pub struct Preset {
    pub name: String,
    pub recipe: ForgeRecipe,
}

pub fn presets() -> Vec<Preset> {
    assets::builtin_recipes()
        .expect("validated built-in recipes")
        .into_iter()
        .map(|recipe| Preset {
            name: recipe.name.clone(),
            recipe,
        })
        .collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildRequest {
    pub preset: Option<String>,
    pub recipe: Option<ForgeRecipe>,
    #[serde(default)]
    pub lod: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    pub name: String,
    pub content_hash: String,
    pub glb_hash: String,
    pub build_ms: f64,
    pub lod: usize,
    pub stats: AssetStats,
}

pub struct BuildOutput {
    pub metadata: Metadata,
    pub glb: Vec<u8>,
}

impl BuildRequest {
    pub fn build(self) -> Result<BuildOutput> {
        let lod = self.lod;
        if lod >= LOD_COUNT {
            return Err(ForgeError::InvalidLod(lod));
        }
        let recipe = match (self.preset, self.recipe) {
            (Some(name), None) => assets::builtin_recipe(&name)?,
            (None, Some(recipe)) => recipe,
            _ => {
                return Err(ForgeError::InvalidRecipe(
                    "supply exactly one of preset or recipe".into(),
                ));
            }
        };
        let start = Instant::now();
        let asset = build_asset(&recipe)?;
        let (glb, glb_hash) = if lod == 0 {
            (asset.glb, asset.glb_hash)
        } else {
            let bytes = asset.export_glb(lod)?;
            let hash = blake3_hex(&bytes);
            (bytes, hash)
        };
        Ok(BuildOutput {
            metadata: Metadata {
                name: asset.recipe_name,
                content_hash: asset.content_hash,
                glb_hash,
                build_ms: start.elapsed().as_secs_f64() * 1000.0,
                lod,
                stats: asset.stats,
            },
            glb,
        })
    }
}
