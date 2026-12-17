#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
mod xr;
pub use xr::*;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct EntityDocPrefab {
    #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
    pub ref_: Option<String>,
    #[serde(rename = "localUid", default, skip_serializing_if = "Option::is_none")]
    pub local_uid: Option<String>,
    #[serde(rename = "overrides", default, skip_serializing_if = "Option::is_none")]
    pub overrides: Option<BTreeMap<String, Value>>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(default)]
pub struct Transform {
    #[serde(rename = "pos")]
    pub pos: [f32; 3],
    #[serde(rename = "rot")]
    pub rot: [f32; 4],
    #[serde(rename = "scale")]
    pub scale: [f32; 3],
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ThreeJsMeta {
    #[serde(
        rename = "renderOrder",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub render_order: Option<i64>,
    #[serde(rename = "visible", default, skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
    #[serde(
        rename = "frustumCulled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub frustum_culled: Option<bool>,
    #[serde(rename = "userData", default, skip_serializing_if = "Option::is_none")]
    pub user_data: Option<BTreeMap<String, Value>>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sprite2D {
    #[serde(rename = "texture")]
    pub texture: String,
    #[serde(rename = "size", default, skip_serializing_if = "Option::is_none")]
    pub size: Option<[f32; 2]>,
    #[serde(rename = "pivot", default, skip_serializing_if = "Option::is_none")]
    pub pivot: Option<[f32; 2]>,
    #[serde(rename = "tint", default, skip_serializing_if = "Option::is_none")]
    pub tint: Option<String>,
    #[serde(rename = "flipX", default, skip_serializing_if = "Option::is_none")]
    pub flip_x: Option<bool>,
    #[serde(rename = "flipY", default, skip_serializing_if = "Option::is_none")]
    pub flip_y: Option<bool>,
    #[serde(rename = "order", default, skip_serializing_if = "Option::is_none")]
    pub order: Option<i64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tilemap2D {
    #[serde(rename = "file")]
    pub file: String,
    #[serde(rename = "tileSize", default, skip_serializing_if = "Option::is_none")]
    pub tile_size: Option<[f32; 2]>,
    #[serde(rename = "collision", default, skip_serializing_if = "Option::is_none")]
    pub collision: Option<bool>,
    #[serde(rename = "order", default, skip_serializing_if = "Option::is_none")]
    pub order: Option<i64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Camera2D {
    #[serde(
        rename = "orthoHeight",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub ortho_height: Option<f32>,
    #[serde(rename = "zoom", default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<f32>,
    #[serde(
        rename = "pixelPerfect",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub pixel_perfect: Option<bool>,
    #[serde(
        rename = "pixelsPerUnit",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub pixels_per_unit: Option<f32>,
    #[serde(rename = "priority", default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<i64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RigidBody2DKind {
    #[serde(rename = "dynamic")]
    Dynamic,
    #[serde(rename = "static")]
    Static,
    #[serde(rename = "kinematic")]
    Kinematic,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct RigidBody2D {
    #[serde(rename = "kind", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<RigidBody2DKind>,
    #[serde(rename = "mass", default, skip_serializing_if = "Option::is_none")]
    pub mass: Option<f32>,
    #[serde(
        rename = "gravityScale",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub gravity_scale: Option<f32>,
    #[serde(
        rename = "linearDamping",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub linear_damping: Option<f32>,
    #[serde(
        rename = "angularDamping",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub angular_damping: Option<f32>,
    #[serde(
        rename = "fixedRotation",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub fixed_rotation: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Collider2DShape {
    #[serde(rename = "circle")]
    Circle,
    #[serde(rename = "box")]
    Box,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ColliderMaterial {
    #[serde(rename = "friction", default, skip_serializing_if = "Option::is_none")]
    pub friction: Option<f32>,
    #[serde(
        rename = "restitution",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub restitution: Option<f32>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Collider2D {
    #[serde(rename = "shape")]
    pub shape: Collider2DShape,
    #[serde(rename = "size", default, skip_serializing_if = "Option::is_none")]
    pub size: Option<[f32; 2]>,
    #[serde(rename = "radius", default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f32>,
    #[serde(rename = "offset", default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<[f32; 2]>,
    #[serde(rename = "isTrigger", default, skip_serializing_if = "Option::is_none")]
    pub is_trigger: Option<bool>,
    #[serde(rename = "layers", default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<Vec<String>>,
    #[serde(rename = "mask", default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<Vec<String>>,
    #[serde(rename = "material", default, skip_serializing_if = "Option::is_none")]
    pub material: Option<ColliderMaterial>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrimitiveMeshShape {
    #[serde(rename = "box")]
    Box,
    #[serde(rename = "sphere")]
    Sphere,
    #[serde(rename = "plane")]
    Plane,
    #[serde(rename = "cylinder")]
    Cylinder,
    #[serde(rename = "capsule")]
    Capsule,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrimitiveMesh {
    #[serde(rename = "shape")]
    pub shape: PrimitiveMeshShape,
    #[serde(rename = "size", default, skip_serializing_if = "Option::is_none")]
    pub size: Option<[f32; 3]>,
    #[serde(rename = "color", default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(rename = "material", default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
    #[serde(
        rename = "castShadows",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub cast_shadows: Option<bool>,
    #[serde(
        rename = "receiveShadows",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub receive_shadows: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum XrRigSpace {
    #[serde(rename = "viewer")]
    Viewer,
    #[serde(rename = "local")]
    Local,
    #[serde(rename = "localFloor")]
    LocalFloor,
    #[serde(rename = "stage")]
    Stage,
    #[serde(rename = "unbounded")]
    Unbounded,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct XrRig {
    #[serde(rename = "head", default, skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
    #[serde(rename = "leftHand", default, skip_serializing_if = "Option::is_none")]
    pub left_hand: Option<String>,
    #[serde(rename = "rightHand", default, skip_serializing_if = "Option::is_none")]
    pub right_hand: Option<String>,
    #[serde(rename = "space", default, skip_serializing_if = "Option::is_none")]
    pub space: Option<XrRigSpace>,
    #[serde(
        rename = "heightOffset",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub height_offset: Option<f32>,
    #[serde(
        rename = "worldScale",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub world_scale: Option<f32>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum XrAnchorSpace {
    #[serde(rename = "world")]
    World,
    #[serde(rename = "head")]
    Head,
    #[serde(rename = "left-hand")]
    LeftHand,
    #[serde(rename = "right-hand")]
    RightHand,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct XrAnchor {
    #[serde(rename = "space")]
    pub space: XrAnchorSpace,
    #[serde(
        rename = "persistent",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub persistent: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum XrInteractableActionsItem {
    #[serde(rename = "select")]
    Select,
    #[serde(rename = "grab")]
    Grab,
    #[serde(rename = "activate")]
    Activate,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct XrInteractable {
    #[serde(rename = "actions", default, skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<XrInteractableActionsItem>>,
    #[serde(
        rename = "maxDistance",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub max_distance: Option<f32>,
    #[serde(rename = "enabled", default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PassthroughLayerPlacement {
    #[serde(rename = "underlay")]
    Underlay,
    #[serde(rename = "overlay")]
    Overlay,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PassthroughLayerBlend {
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "alphaBlend")]
    AlphaBlend,
    #[serde(rename = "additive")]
    Additive,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PassthroughLayerOcclusion {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "depth")]
    Depth,
    #[serde(rename = "planes")]
    Planes,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PassthroughLayer {
    #[serde(rename = "opacity", default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f32>,
    #[serde(rename = "placement", default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<PassthroughLayerPlacement>,
    #[serde(rename = "blend", default, skip_serializing_if = "Option::is_none")]
    pub blend: Option<PassthroughLayerBlend>,
    #[serde(rename = "occlusion", default, skip_serializing_if = "Option::is_none")]
    pub occlusion: Option<PassthroughLayerOcclusion>,
    #[serde(rename = "enabled", default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RigidBodyKind {
    #[serde(rename = "dynamic")]
    Dynamic,
    #[serde(rename = "static")]
    Static,
    #[serde(rename = "kinematic")]
    Kinematic,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RigidBodyPlanar {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "xy")]
    Xy,
    #[serde(rename = "xz")]
    Xz,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct RigidBody {
    #[serde(rename = "kind", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<RigidBodyKind>,
    #[serde(rename = "mass", default, skip_serializing_if = "Option::is_none")]
    pub mass: Option<f32>,
    #[serde(rename = "density", default, skip_serializing_if = "Option::is_none")]
    pub density: Option<f32>,
    #[serde(rename = "lockAxes", default, skip_serializing_if = "Option::is_none")]
    pub lock_axes: Option<[bool; 6]>,
    #[serde(rename = "lockRot", default, skip_serializing_if = "Option::is_none")]
    pub lock_rot: Option<[bool; 3]>,
    #[serde(rename = "planar", default, skip_serializing_if = "Option::is_none")]
    pub planar: Option<RigidBodyPlanar>,
    #[serde(
        rename = "gravityScale",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub gravity_scale: Option<f32>,
    #[serde(
        rename = "linearDamping",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub linear_damping: Option<f32>,
    #[serde(
        rename = "angularDamping",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub angular_damping: Option<f32>,
    #[serde(rename = "ccd", default, skip_serializing_if = "Option::is_none")]
    pub ccd: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColliderShape {
    #[serde(rename = "sphere")]
    Sphere,
    #[serde(rename = "capsule")]
    Capsule,
    #[serde(rename = "box")]
    Box,
    #[serde(rename = "convexHull")]
    ConvexHull,
    #[serde(rename = "trimesh")]
    Trimesh,
    #[serde(rename = "heightfield")]
    Heightfield,
    #[serde(rename = "compound")]
    Compound,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Collider {
    #[serde(rename = "shape", default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<ColliderShape>,
    #[serde(rename = "radius", default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f32>,
    #[serde(rename = "height", default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f32>,
    #[serde(rename = "size", default, skip_serializing_if = "Option::is_none")]
    pub size: Option<[f32; 3]>,
    #[serde(rename = "offset", default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<[f32; 3]>,
    #[serde(rename = "asset", default, skip_serializing_if = "Option::is_none")]
    pub asset: Option<String>,
    #[serde(rename = "isTrigger", default, skip_serializing_if = "Option::is_none")]
    pub is_trigger: Option<bool>,
    #[serde(rename = "layers", default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<Vec<String>>,
    #[serde(rename = "mask", default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<Vec<String>>,
    #[serde(rename = "material", default, skip_serializing_if = "Option::is_none")]
    pub material: Option<ColliderMaterial>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VehiclePreset {
    #[serde(rename = "kart_drift")]
    KartDrift,
    #[serde(rename = "kart_grip")]
    KartGrip,
    #[serde(rename = "sedan")]
    Sedan,
    #[serde(rename = "van")]
    Van,
    #[serde(rename = "truck")]
    Truck,
    #[serde(rename = "buggy")]
    Buggy,
    #[serde(rename = "custom")]
    Custom,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Assists {
    #[serde(rename = "abs", default, skip_serializing_if = "Option::is_none")]
    pub abs: Option<f32>,
    #[serde(rename = "traction", default, skip_serializing_if = "Option::is_none")]
    pub traction: Option<f32>,
    #[serde(rename = "stability", default, skip_serializing_if = "Option::is_none")]
    pub stability: Option<f32>,
    #[serde(rename = "steering", default, skip_serializing_if = "Option::is_none")]
    pub steering: Option<f32>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VehicleRecoveryTo {
    #[serde(rename = "road")]
    Road,
    #[serde(rename = "spawn")]
    Spawn,
    #[serde(rename = "none")]
    None,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct VehicleRecovery {
    #[serde(rename = "to", default, skip_serializing_if = "Option::is_none")]
    pub to: Option<VehicleRecoveryTo>,
    #[serde(rename = "afterS", default, skip_serializing_if = "Option::is_none")]
    pub after_s: Option<f32>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Vehicle {
    #[serde(rename = "preset", default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<VehiclePreset>,
    #[serde(rename = "engine", default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<BTreeMap<String, Value>>,
    #[serde(rename = "gearbox", default, skip_serializing_if = "Option::is_none")]
    pub gearbox: Option<BTreeMap<String, Value>>,
    #[serde(rename = "tyres", default, skip_serializing_if = "Option::is_none")]
    pub tyres: Option<BTreeMap<String, Value>>,
    #[serde(
        rename = "suspension",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub suspension: Option<BTreeMap<String, Value>>,
    #[serde(rename = "aero", default, skip_serializing_if = "Option::is_none")]
    pub aero: Option<BTreeMap<String, Value>>,
    #[serde(rename = "assists", default, skip_serializing_if = "Option::is_none")]
    pub assists: Option<Assists>,
    #[serde(rename = "recovery", default, skip_serializing_if = "Option::is_none")]
    pub recovery: Option<VehicleRecovery>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CharacterControllerInput {
    #[serde(rename = "script")]
    Script,
    #[serde(rename = "action_map")]
    ActionMap,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct CharacterController {
    #[serde(rename = "radius", default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f32>,
    #[serde(rename = "height", default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f32>,
    #[serde(
        rename = "stepHeight",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub step_height: Option<f32>,
    #[serde(
        rename = "maxSlopeDeg",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub max_slope_deg: Option<f32>,
    #[serde(
        rename = "snapDistance",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub snap_distance: Option<f32>,
    #[serde(rename = "input", default, skip_serializing_if = "Option::is_none")]
    pub input: Option<CharacterControllerInput>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Behaviour {
    #[serde(rename = "script", default, skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    #[serde(rename = "params", default, skip_serializing_if = "Option::is_none")]
    pub params: Option<BTreeMap<String, Value>>,
    #[serde(rename = "state", default, skip_serializing_if = "Option::is_none")]
    pub state: Option<BTreeMap<String, Value>>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Mesh {
    #[serde(rename = "asset", default, skip_serializing_if = "Option::is_none")]
    pub asset: Option<String>,
    #[serde(rename = "materials", default, skip_serializing_if = "Option::is_none")]
    pub materials: Option<Vec<String>>,
    #[serde(
        rename = "castShadows",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub cast_shadows: Option<bool>,
    #[serde(
        rename = "receiveShadows",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub receive_shadows: Option<bool>,
    #[serde(rename = "skinned", default, skip_serializing_if = "Option::is_none")]
    pub skinned: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LightType {
    #[serde(rename = "point")]
    Point,
    #[serde(rename = "spot")]
    Spot,
    #[serde(rename = "area")]
    Area,
    #[serde(rename = "directional")]
    Directional,
    #[serde(rename = "ambient")]
    Ambient,
    #[serde(rename = "hemisphere")]
    Hemisphere,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Light {
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub type_: Option<LightType>,
    #[serde(
        rename = "groundColor",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub ground_color: Option<String>,
    #[serde(rename = "color", default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(rename = "intensity", default, skip_serializing_if = "Option::is_none")]
    pub intensity: Option<f32>,
    #[serde(rename = "range", default, skip_serializing_if = "Option::is_none")]
    pub range: Option<f32>,
    #[serde(
        rename = "spotAngleDeg",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub spot_angle_deg: Option<f32>,
    #[serde(
        rename = "castsShadow",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub casts_shadow: Option<bool>,
    #[serde(
        rename = "temperatureK",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub temperature_k: Option<f32>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CameraProjection {
    #[serde(rename = "perspective")]
    Perspective,
    #[serde(rename = "orthographic")]
    Orthographic,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Camera {
    #[serde(
        rename = "projection",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub projection: Option<CameraProjection>,
    #[serde(rename = "active", default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(rename = "aspect", default, skip_serializing_if = "Option::is_none")]
    pub aspect: Option<f32>,
    #[serde(rename = "fovDeg", default, skip_serializing_if = "Option::is_none")]
    pub fov_deg: Option<f32>,
    #[serde(rename = "near", default, skip_serializing_if = "Option::is_none")]
    pub near: Option<f32>,
    #[serde(rename = "far", default, skip_serializing_if = "Option::is_none")]
    pub far: Option<f32>,
    #[serde(rename = "priority", default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<i64>,
    #[serde(
        rename = "orthoHeight",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub ortho_height: Option<f32>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct NavAgent {
    #[serde(rename = "radius", default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f32>,
    #[serde(rename = "height", default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f32>,
    #[serde(rename = "speed", default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f32>,
    #[serde(
        rename = "maxSlopeDeg",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub max_slope_deg: Option<f32>,
    #[serde(rename = "areaMask", default, skip_serializing_if = "Option::is_none")]
    pub area_mask: Option<Vec<String>>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Components {
    #[serde(rename = "sprite2d", default, skip_serializing_if = "Option::is_none")]
    pub sprite2d: Option<Sprite2D>,
    #[serde(rename = "tilemap2d", default, skip_serializing_if = "Option::is_none")]
    pub tilemap2d: Option<Tilemap2D>,
    #[serde(rename = "camera2d", default, skip_serializing_if = "Option::is_none")]
    pub camera2d: Option<Camera2D>,
    #[serde(
        rename = "rigidBody2d",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub rigid_body2d: Option<RigidBody2D>,
    #[serde(
        rename = "collider2d",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub collider2d: Option<Collider2D>,
    #[serde(
        rename = "primitiveMesh",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub primitive_mesh: Option<PrimitiveMesh>,
    #[serde(rename = "xrRig", default, skip_serializing_if = "Option::is_none")]
    pub xr_rig: Option<XrRig>,
    #[serde(rename = "xrAnchor", default, skip_serializing_if = "Option::is_none")]
    pub xr_anchor: Option<XrAnchor>,
    #[serde(
        rename = "xrInteractable",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub xr_interactable: Option<XrInteractable>,
    #[serde(
        rename = "passthroughLayer",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub passthrough_layer: Option<PassthroughLayer>,
    #[serde(rename = "rigidBody", default, skip_serializing_if = "Option::is_none")]
    pub rigid_body: Option<RigidBody>,
    #[serde(rename = "collider", default, skip_serializing_if = "Option::is_none")]
    pub collider: Option<Collider>,
    #[serde(rename = "vehicle", default, skip_serializing_if = "Option::is_none")]
    pub vehicle: Option<Vehicle>,
    #[serde(rename = "wheel", default, skip_serializing_if = "Option::is_none")]
    pub wheel: Option<Wheel>,
    #[serde(rename = "buoyancy", default, skip_serializing_if = "Option::is_none")]
    pub buoyancy: Option<BTreeMap<String, Value>>,
    #[serde(
        rename = "characterController",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub character_controller: Option<CharacterController>,
    #[serde(rename = "behaviour", default, skip_serializing_if = "Option::is_none")]
    pub behaviour: Option<Behaviour>,
    #[serde(rename = "mesh", default, skip_serializing_if = "Option::is_none")]
    pub mesh: Option<Mesh>,
    #[serde(rename = "light", default, skip_serializing_if = "Option::is_none")]
    pub light: Option<Light>,
    #[serde(rename = "camera", default, skip_serializing_if = "Option::is_none")]
    pub camera: Option<Camera>,
    #[serde(rename = "navAgent", default, skip_serializing_if = "Option::is_none")]
    pub nav_agent: Option<NavAgent>,
    #[serde(
        rename = "audioSource",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub audio_source: Option<BTreeMap<String, Value>>,
    #[serde(rename = "animator", default, skip_serializing_if = "Option::is_none")]
    pub animator: Option<BTreeMap<String, Value>>,
    #[serde(rename = "uiScreen", default, skip_serializing_if = "Option::is_none")]
    pub ui_screen: Option<BTreeMap<String, Value>>,
    #[serde(rename = "attach", default, skip_serializing_if = "Option::is_none")]
    pub attach: Option<BTreeMap<String, Value>>,
    #[serde(rename = "npc", default, skip_serializing_if = "Option::is_none")]
    pub npc: Option<BTreeMap<String, Value>>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityDoc {
    #[serde(rename = "uid")]
    #[serde(deserialize_with = "entity_uid")]
    pub uid: String,
    #[serde(rename = "name", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "parent", default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(rename = "tags", default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(rename = "prefab", default, skip_serializing_if = "Option::is_none")]
    pub prefab: Option<EntityDocPrefab>,
    #[serde(rename = "transform")]
    pub transform: Transform,
    #[serde(rename = "threejs", default, skip_serializing_if = "Option::is_none")]
    pub threejs: Option<ThreeJsMeta>,
    #[serde(rename = "components", default)]
    pub components: Components,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct EnvironmentSun {
    #[serde(
        rename = "azimuthDeg",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub azimuth_deg: Option<f32>,
    #[serde(
        rename = "elevationDeg",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub elevation_deg: Option<f32>,
    #[serde(rename = "color", default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(rename = "intensity", default, skip_serializing_if = "Option::is_none")]
    pub intensity: Option<f32>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct EnvironmentFog {
    #[serde(rename = "density", default, skip_serializing_if = "Option::is_none")]
    pub density: Option<f32>,
    #[serde(rename = "color", default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(
        rename = "heightFalloff",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub height_falloff: Option<f32>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct EnvironmentWind {
    #[serde(rename = "dirDeg", default, skip_serializing_if = "Option::is_none")]
    pub dir_deg: Option<f32>,
    #[serde(rename = "speedMs", default, skip_serializing_if = "Option::is_none")]
    pub speed_ms: Option<f32>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnvironmentWeather {
    #[serde(rename = "clear")]
    Clear,
    #[serde(rename = "cloudy")]
    Cloudy,
    #[serde(rename = "overcast")]
    Overcast,
    #[serde(rename = "rain")]
    Rain,
    #[serde(rename = "storm")]
    Storm,
    #[serde(rename = "fog")]
    Fog,
    #[serde(rename = "snow")]
    Snow,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnvironmentExposureMode {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "fixed")]
    Fixed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnvironmentExposureTonemap {
    #[serde(rename = "agx")]
    Agx,
    #[serde(rename = "aces")]
    Aces,
    #[serde(rename = "reinhard")]
    Reinhard,
    #[serde(rename = "neutral")]
    Neutral,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct EnvironmentExposure {
    #[serde(rename = "mode", default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<EnvironmentExposureMode>,
    #[serde(rename = "ev", default, skip_serializing_if = "Option::is_none")]
    pub ev: Option<f32>,
    #[serde(rename = "tonemap", default, skip_serializing_if = "Option::is_none")]
    pub tonemap: Option<EnvironmentExposureTonemap>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Environment {
    #[serde(rename = "preset", default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    #[serde(
        rename = "timeOfDayS",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub time_of_day_s: Option<f32>,
    #[serde(rename = "sun", default, skip_serializing_if = "Option::is_none")]
    pub sun: Option<EnvironmentSun>,
    #[serde(rename = "fog", default, skip_serializing_if = "Option::is_none")]
    pub fog: Option<EnvironmentFog>,
    #[serde(rename = "wind", default, skip_serializing_if = "Option::is_none")]
    pub wind: Option<EnvironmentWind>,
    #[serde(rename = "weather", default, skip_serializing_if = "Option::is_none")]
    pub weather: Option<EnvironmentWeather>,
    #[serde(rename = "exposure", default, skip_serializing_if = "Option::is_none")]
    pub exposure: Option<EnvironmentExposure>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Instance {
    #[serde(rename = "prefab")]
    pub prefab: String,
    #[serde(rename = "at")]
    pub at: Vec<[f32; 3]>,
    #[serde(rename = "rotY", default, skip_serializing_if = "Option::is_none")]
    pub rot_y: Option<Vec<f32>>,
    #[serde(rename = "scale", default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<Vec<f32>>,
    #[serde(rename = "collision", default, skip_serializing_if = "Option::is_none")]
    pub collision: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneDocScatterItem {
    #[serde(rename = "file")]
    pub file: String,
    #[serde(rename = "enabled", default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneDoc {
    #[serde(rename = "formatVersion")]
    #[serde(deserialize_with = "version_one")]
    pub format_version: u32,
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "tags", default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(rename = "entities")]
    pub entities: Vec<EntityDoc>,
    #[serde(
        rename = "environment",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub environment: Option<Environment>,
    #[serde(rename = "instances", default, skip_serializing_if = "Option::is_none")]
    pub instances: Option<Vec<Instance>>,
    #[serde(rename = "scatter", default, skip_serializing_if = "Option::is_none")]
    pub scatter: Option<Vec<SceneDocScatterItem>>,
    #[serde(rename = "world", default, skip_serializing_if = "Option::is_none")]
    pub world: Option<String>,
    #[serde(rename = "threejs", default, skip_serializing_if = "Option::is_none")]
    pub threejs: Option<ThreeJsMeta>,
    #[serde(rename = "meta", default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<BTreeMap<String, Value>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[serde(rename = "2d")]
    D2D,
    #[serde(rename = "3d")]
    D3D,
    #[serde(rename = "vr")]
    Vr,
    #[serde(rename = "ar")]
    Ar,
    #[serde(rename = "mr")]
    Mr,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectManifestXrRuntime {
    #[serde(rename = "openxr")]
    Openxr,
    #[serde(rename = "webxr")]
    Webxr,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectManifestXrReferenceSpace {
    #[serde(rename = "viewer")]
    Viewer,
    #[serde(rename = "local")]
    Local,
    #[serde(rename = "local-floor")]
    LocalFloor,
    #[serde(rename = "bounded-floor")]
    BoundedFloor,
    #[serde(rename = "unbounded")]
    Unbounded,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifestXr {
    #[serde(rename = "runtime", default, skip_serializing_if = "Option::is_none")]
    pub runtime: Option<ProjectManifestXrRuntime>,
    #[serde(
        rename = "referenceSpace",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub reference_space: Option<ProjectManifestXrReferenceSpace>,
    #[serde(
        rename = "passthrough",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub passthrough: Option<bool>,
    #[serde(
        rename = "handTracking",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub hand_tracking: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimConfigDeterminism {
    #[serde(rename = "strict")]
    Strict,
    #[serde(rename = "local")]
    Local,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimConfigPhysicsBroadphase {
    #[serde(rename = "bvh")]
    Bvh,
    #[serde(rename = "sweep-prune")]
    SweepPrune,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct SimConfigPhysics {
    #[serde(
        rename = "velocityIterations",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub velocity_iterations: Option<u64>,
    #[serde(
        rename = "positionIterations",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub position_iterations: Option<u64>,
    #[serde(
        rename = "broadphase",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub broadphase: Option<SimConfigPhysicsBroadphase>,
    #[serde(rename = "ccd", default, skip_serializing_if = "Option::is_none")]
    pub ccd: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimConfig {
    #[serde(rename = "fixedHz")]
    #[serde(deserialize_with = "fixed_rate")]
    pub fixed_hz: u32,
    #[serde(rename = "determinism")]
    pub determinism: SimConfigDeterminism,
    #[serde(rename = "simContract")]
    pub sim_contract: String,
    #[serde(
        rename = "maxTicksPerFrame",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub max_ticks_per_frame: Option<u64>,
    #[serde(rename = "physics", default, skip_serializing_if = "Option::is_none")]
    pub physics: Option<SimConfigPhysics>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectManifestRenderBackend {
    #[serde(rename = "wgpu")]
    Wgpu,
    #[serde(rename = "threejs")]
    Threejs,
    #[serde(rename = "refraster")]
    Refraster,
    #[serde(rename = "headless")]
    Headless,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectManifestRenderTier {
    #[serde(rename = "S")]
    S,
    #[serde(rename = "HD")]
    HD,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectManifestRenderAntiAliasing {
    #[serde(rename = "fxaa")]
    Fxaa,
    #[serde(rename = "msaa2")]
    Msaa2,
    #[serde(rename = "msaa4")]
    Msaa4,
    #[serde(rename = "none")]
    None,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectManifestRenderTonemap {
    #[serde(rename = "agx")]
    Agx,
    #[serde(rename = "aces")]
    Aces,
    #[serde(rename = "reinhard")]
    Reinhard,
    #[serde(rename = "neutral")]
    Neutral,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifestRender {
    #[serde(rename = "backend", default, skip_serializing_if = "Option::is_none")]
    pub backend: Option<ProjectManifestRenderBackend>,
    #[serde(rename = "tier", default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<ProjectManifestRenderTier>,
    #[serde(
        rename = "antiAliasing",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub anti_aliasing: Option<ProjectManifestRenderAntiAliasing>,
    #[serde(rename = "tonemap", default, skip_serializing_if = "Option::is_none")]
    pub tonemap: Option<ProjectManifestRenderTonemap>,
    #[serde(
        rename = "shadowCascades",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub shadow_cascades: Option<u64>,
    #[serde(rename = "maxLights", default, skip_serializing_if = "Option::is_none")]
    pub max_lights: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifestNetMessagesItem {
    #[serde(rename = "kind")]
    pub kind: String,
    #[serde(rename = "schema")]
    pub schema: BTreeMap<String, Value>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifestNet {
    #[serde(rename = "enabled", default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(rename = "tickRate", default, skip_serializing_if = "Option::is_none")]
    pub tick_rate: Option<Value>,
    #[serde(
        rename = "maxPlayers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub max_players: Option<u64>,
    #[serde(
        rename = "maxRollbackTicks",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub max_rollback_ticks: Option<u64>,
    #[serde(rename = "messages", default, skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<ProjectManifestNetMessagesItem>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectManifestPlayerController {
    #[serde(rename = "character")]
    Character,
    #[serde(rename = "vehicle")]
    Vehicle,
    #[serde(rename = "aircraft")]
    Aircraft,
    #[serde(rename = "camera_only")]
    CameraOnly,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifestPlayer {
    #[serde(rename = "prefab", default, skip_serializing_if = "Option::is_none")]
    pub prefab: Option<String>,
    #[serde(
        rename = "controller",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub controller: Option<ProjectManifestPlayerController>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifestLocales {
    #[serde(rename = "default", default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    #[serde(rename = "list", default, skip_serializing_if = "Option::is_none")]
    pub list: Option<Vec<String>>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifestAccessibilityAssistsItem {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "label")]
    pub label: String,
    #[serde(rename = "default", default, skip_serializing_if = "Option::is_none")]
    pub default: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifestAccessibility {
    #[serde(rename = "assists", default, skip_serializing_if = "Option::is_none")]
    pub assists: Option<Vec<ProjectManifestAccessibilityAssistsItem>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectManifestExportTargetsItem {
    #[serde(rename = "windows-x64")]
    WindowsX64,
    #[serde(rename = "web")]
    Web,
    #[serde(rename = "threejs")]
    Threejs,
    #[serde(rename = "linux-x64")]
    LinuxX64,
    #[serde(rename = "headless")]
    Headless,
    #[serde(rename = "macos-arm64")]
    MacosArm64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectManifestExportWebBackend {
    #[serde(rename = "wgpu")]
    Wgpu,
    #[serde(rename = "threejs")]
    Threejs,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifestExportWeb {
    #[serde(rename = "backend", default, skip_serializing_if = "Option::is_none")]
    pub backend: Option<ProjectManifestExportWebBackend>,
    #[serde(rename = "outDir", default, skip_serializing_if = "Option::is_none")]
    pub out_dir: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifestExportThreejs {
    #[serde(rename = "outDir", default, skip_serializing_if = "Option::is_none")]
    pub out_dir: Option<String>,
    #[serde(
        rename = "externalThree",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub external_three: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifestExportSmoke {
    #[serde(rename = "ticks", default, skip_serializing_if = "Option::is_none")]
    pub ticks: Option<u64>,
    #[serde(rename = "inputs", default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifestExport {
    #[serde(rename = "targets", default, skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<ProjectManifestExportTargetsItem>>,
    #[serde(rename = "web", default, skip_serializing_if = "Option::is_none")]
    pub web: Option<ProjectManifestExportWeb>,
    #[serde(rename = "threejs", default, skip_serializing_if = "Option::is_none")]
    pub threejs: Option<ProjectManifestExportThreejs>,
    #[serde(rename = "smoke", default, skip_serializing_if = "Option::is_none")]
    pub smoke: Option<ProjectManifestExportSmoke>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectManifestTelemetryCrashUpload {
    #[serde(rename = "off")]
    Off,
    #[serde(rename = "prompt")]
    Prompt,
    #[serde(rename = "auto")]
    Auto,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifestTelemetry {
    #[serde(
        rename = "crashUpload",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub crash_upload: Option<ProjectManifestTelemetryCrashUpload>,
    #[serde(
        rename = "crashEndpoint",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub crash_endpoint: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifest {
    #[serde(rename = "formatVersion")]
    #[serde(deserialize_with = "version_one")]
    pub format_version: u32,
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(
        rename = "displayName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(rename = "version")]
    pub version: String,
    #[serde(rename = "startScene")]
    pub start_scene: String,
    #[serde(rename = "mode", default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<Mode>,
    #[serde(
        rename = "dimensions",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub dimensions: Option<Vec<Mode>>,
    #[serde(rename = "xr", default, skip_serializing_if = "Option::is_none")]
    pub xr: Option<ProjectManifestXr>,
    #[serde(rename = "sim")]
    pub sim: SimConfig,
    #[serde(rename = "render", default, skip_serializing_if = "Option::is_none")]
    pub render: Option<ProjectManifestRender>,
    #[serde(rename = "net", default, skip_serializing_if = "Option::is_none")]
    pub net: Option<ProjectManifestNet>,
    #[serde(rename = "player", default, skip_serializing_if = "Option::is_none")]
    pub player: Option<ProjectManifestPlayer>,
    #[serde(rename = "layers", default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<BTreeMap<String, u64>>,
    #[serde(rename = "input", default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    #[serde(rename = "locales", default, skip_serializing_if = "Option::is_none")]
    pub locales: Option<ProjectManifestLocales>,
    #[serde(
        rename = "accessibility",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub accessibility: Option<ProjectManifestAccessibility>,
    #[serde(rename = "export", default, skip_serializing_if = "Option::is_none")]
    pub export: Option<ProjectManifestExport>,
    #[serde(rename = "telemetry", default, skip_serializing_if = "Option::is_none")]
    pub telemetry: Option<ProjectManifestTelemetry>,
    #[serde(rename = "plugins", default, skip_serializing_if = "Option::is_none")]
    pub plugins: Option<Vec<String>>,
    #[serde(
        rename = "contentHashAlgorithm",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub content_hash_algorithm: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HephSpecSetupAudio {
    #[serde(rename = "null")]
    Null,
    #[serde(rename = "device")]
    Device,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HephSpecSetupRender {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "refraster")]
    Refraster,
    #[serde(rename = "gpu")]
    Gpu,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    #[serde(rename = "uid")]
    pub uid: String,
    #[serde(rename = "component")]
    pub component: String,
    #[serde(rename = "path")]
    pub path: String,
    #[serde(rename = "value")]
    pub value: Value,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct HephSpecSetup {
    #[serde(rename = "seed", default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<i64>,
    #[serde(rename = "audio", default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<HephSpecSetupAudio>,
    #[serde(rename = "render", default, skip_serializing_if = "Option::is_none")]
    pub render: Option<HephSpecSetupRender>,
    #[serde(rename = "spawn", default, skip_serializing_if = "Option::is_none")]
    pub spawn: Option<String>,
    #[serde(rename = "patches", default, skip_serializing_if = "Option::is_none")]
    pub patches: Option<Vec<Patch>>,
    #[serde(rename = "startTick", default, skip_serializing_if = "Option::is_none")]
    pub start_tick: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "press")]
    Press,
    #[serde(rename = "release")]
    Release,
    #[serde(rename = "wait")]
    Wait,
    #[serde(rename = "waitUntil")]
    WaitUntil,
    #[serde(rename = "assert")]
    Assert,
    #[serde(rename = "set")]
    Set,
    #[serde(rename = "spawn")]
    Spawn,
    #[serde(rename = "despawn")]
    Despawn,
    #[serde(rename = "teleport")]
    Teleport,
    #[serde(rename = "emit")]
    Emit,
    #[serde(rename = "drive")]
    Drive,
    #[serde(rename = "navigate")]
    Navigate,
    #[serde(rename = "query")]
    Query,
    #[serde(rename = "capture")]
    Capture,
    #[serde(rename = "checkpoint")]
    Checkpoint,
    #[serde(rename = "xrPose")]
    XrPose,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepOnTimeout {
    #[serde(rename = "fail")]
    Fail,
    #[serde(rename = "continue")]
    Continue,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectEvent {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(
        rename = "withinTicks",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub within_ticks: Option<u64>,
    #[serde(rename = "where", default, skip_serializing_if = "Option::is_none")]
    pub where_: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectNoEvent {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(
        rename = "withinTicks",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub within_ticks: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectAudio {
    #[serde(rename = "event")]
    pub event: String,
    #[serde(rename = "minCount", default, skip_serializing_if = "Option::is_none")]
    pub min_count: Option<u64>,
    #[serde(rename = "count", default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
    #[serde(
        rename = "withinTicks",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub within_ticks: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectEntity {
    #[serde(rename = "uid")]
    pub uid: String,
    #[serde(rename = "exists")]
    pub exists: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectComponent {
    #[serde(rename = "uid")]
    pub uid: String,
    #[serde(rename = "component")]
    pub component: String,
    #[serde(rename = "path")]
    pub path: String,
    #[serde(rename = "equals", default, skip_serializing_if = "Option::is_none")]
    pub equals: Option<Value>,
    #[serde(rename = "approx", default, skip_serializing_if = "Option::is_none")]
    pub approx: Option<f32>,
    #[serde(rename = "value", default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectDigest {
    #[serde(rename = "tick")]
    pub tick: u64,
    #[serde(rename = "equals")]
    pub equals: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectScreenshot {
    #[serde(rename = "label")]
    pub label: String,
    #[serde(rename = "baseline", default, skip_serializing_if = "Option::is_none")]
    pub baseline: Option<String>,
    #[serde(
        rename = "maxDiffPct",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub max_diff_pct: Option<f32>,
    #[serde(rename = "region", default, skip_serializing_if = "Option::is_none")]
    pub region: Option<[f32; 4]>,
    #[serde(
        rename = "minCoverage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub min_coverage: Option<BTreeMap<String, f32>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExpectConsoleLevel {
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "warn")]
    Warn,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ExpectConsole {
    #[serde(rename = "level", default, skip_serializing_if = "Option::is_none")]
    pub level: Option<ExpectConsoleLevel>,
    #[serde(rename = "count", default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExpectNavReachableMode {
    #[serde(rename = "path")]
    Path,
    #[serde(rename = "walk")]
    Walk,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectNavReachable {
    #[serde(rename = "from")]
    pub from: String,
    #[serde(rename = "to")]
    pub to: String,
    #[serde(rename = "mode", default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<ExpectNavReachableMode>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Expect {
    #[serde(rename = "expr", default, skip_serializing_if = "Option::is_none")]
    pub expr: Option<String>,
    #[serde(rename = "and", default, skip_serializing_if = "Option::is_none")]
    pub and: Option<Vec<Expect>>,
    #[serde(rename = "event", default, skip_serializing_if = "Option::is_none")]
    pub event: Option<ExpectEvent>,
    #[serde(rename = "noEvent", default, skip_serializing_if = "Option::is_none")]
    pub no_event: Option<ExpectNoEvent>,
    #[serde(rename = "audio", default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<ExpectAudio>,
    #[serde(rename = "entity", default, skip_serializing_if = "Option::is_none")]
    pub entity: Option<ExpectEntity>,
    #[serde(rename = "component", default, skip_serializing_if = "Option::is_none")]
    pub component: Option<ExpectComponent>,
    #[serde(rename = "digest", default, skip_serializing_if = "Option::is_none")]
    pub digest: Option<ExpectDigest>,
    #[serde(
        rename = "screenshot",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub screenshot: Option<ExpectScreenshot>,
    #[serde(rename = "console", default, skip_serializing_if = "Option::is_none")]
    pub console: Option<ExpectConsole>,
    #[serde(
        rename = "navReachable",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub nav_reachable: Option<ExpectNavReachable>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepBot {
    #[serde(rename = "drive_along_road")]
    DriveAlongRoad,
    #[serde(rename = "chase")]
    Chase,
    #[serde(rename = "manual")]
    Manual,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InputValue {
    Button(bool),
    Axis(f32),
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "do", deny_unknown_fields)]
pub enum Step {
    #[serde(rename = "input")]
    Input {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "hold", default, skip_serializing_if = "Option::is_none")]
        hold: Option<BTreeMap<String, InputValue>>,
        #[serde(rename = "press", default, skip_serializing_if = "Option::is_none")]
        press: Option<BTreeMap<String, Value>>,
        #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
        key: Option<String>,
        #[serde(rename = "mouse", default, skip_serializing_if = "Option::is_none")]
        mouse: Option<BTreeMap<String, Value>>,
        #[serde(rename = "touch", default, skip_serializing_if = "Option::is_none")]
        touch: Option<BTreeMap<String, Value>>,
        #[serde(rename = "ticks")]
        ticks: u64,
    },
    #[serde(rename = "press")]
    Press {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "actions", default, skip_serializing_if = "Option::is_none")]
        actions: Option<Vec<String>>,
        #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
        key: Option<String>,
    },
    #[serde(rename = "release")]
    Release {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "actions", default, skip_serializing_if = "Option::is_none")]
        actions: Option<Vec<String>>,
        #[serde(rename = "key", default, skip_serializing_if = "Option::is_none")]
        key: Option<String>,
    },
    #[serde(rename = "wait")]
    Wait {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "ticks")]
        ticks: u64,
    },
    #[serde(rename = "waitUntil")]
    WaitUntil {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "expr")]
        expr: String,
        #[serde(rename = "maxTicks")]
        max_ticks: u64,
        #[serde(rename = "onTimeout", default, skip_serializing_if = "Option::is_none")]
        on_timeout: Option<StepOnTimeout>,
    },
    #[serde(rename = "assert")]
    Assert {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "expect")]
        expect: Box<Expect>,
    },
    #[serde(rename = "set")]
    Set {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "uid")]
        uid: String,
        #[serde(rename = "component")]
        component: String,
        #[serde(rename = "path")]
        path: String,
        #[serde(rename = "value")]
        value: Value,
    },
    #[serde(rename = "spawn")]
    Spawn {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "prefab")]
        prefab: String,
        #[serde(rename = "at")]
        at: [f32; 3],
        #[serde(rename = "save", default, skip_serializing_if = "Option::is_none")]
        save: Option<String>,
    },
    #[serde(rename = "despawn")]
    Despawn {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "uid")]
        uid: String,
        #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
        ref_: Option<String>,
    },
    #[serde(rename = "teleport")]
    Teleport {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "uid")]
        uid: String,
        #[serde(rename = "to")]
        to: [f32; 3],
    },
    #[serde(rename = "emit")]
    Emit {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "event")]
        event: String,
        #[serde(rename = "payload", default, skip_serializing_if = "Option::is_none")]
        payload: Option<BTreeMap<String, Value>>,
        #[serde(rename = "target", default, skip_serializing_if = "Option::is_none")]
        target: Option<String>,
    },
    #[serde(rename = "drive")]
    Drive {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "bot", default, skip_serializing_if = "Option::is_none")]
        bot: Option<StepBot>,
        #[serde(rename = "to")]
        to: String,
        #[serde(rename = "maxSeconds")]
        max_seconds: f32,
        #[serde(rename = "throttle", default, skip_serializing_if = "Option::is_none")]
        throttle: Option<f32>,
    },
    #[serde(rename = "navigate")]
    Navigate {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "to")]
        to: String,
        #[serde(rename = "maxSeconds")]
        max_seconds: f32,
    },
    #[serde(rename = "query")]
    Query {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "expr")]
        expr: String,
        #[serde(rename = "save")]
        save: String,
    },
    #[serde(rename = "capture")]
    Capture {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "camera", default, skip_serializing_if = "Option::is_none")]
        camera: Option<Value>,
        #[serde(rename = "label")]
        label: String,
        #[serde(rename = "overlays", default, skip_serializing_if = "Option::is_none")]
        overlays: Option<Vec<String>>,
    },
    #[serde(rename = "checkpoint")]
    Checkpoint {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "name")]
        name: String,
    },
    #[serde(rename = "xrPose")]
    XrPose {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(rename = "head", default, skip_serializing_if = "Option::is_none")]
        head: Option<BTreeMap<String, Value>>,
        #[serde(rename = "leftHand", default, skip_serializing_if = "Option::is_none")]
        left_hand: Option<BTreeMap<String, Value>>,
        #[serde(rename = "rightHand", default, skip_serializing_if = "Option::is_none")]
        right_hand: Option<BTreeMap<String, Value>>,
        #[serde(rename = "ticks", default, skip_serializing_if = "Option::is_none")]
        ticks: Option<u64>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssertSeverity {
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "warning")]
    Warning,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssertConsoleLevel {
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "warn")]
    Warn,
    #[serde(rename = "info")]
    Info,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct AssertConsole {
    #[serde(rename = "level", default, skip_serializing_if = "Option::is_none")]
    pub level: Option<AssertConsoleLevel>,
    #[serde(rename = "count", default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
    #[serde(rename = "max", default, skip_serializing_if = "Option::is_none")]
    pub max: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssertAudio {
    #[serde(rename = "event")]
    pub event: String,
    #[serde(rename = "minCount", default, skip_serializing_if = "Option::is_none")]
    pub min_count: Option<u64>,
    #[serde(rename = "maxCount", default, skip_serializing_if = "Option::is_none")]
    pub max_count: Option<u64>,
    #[serde(
        rename = "withinTicks",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub within_ticks: Option<u64>,
    #[serde(rename = "bus", default, skip_serializing_if = "Option::is_none")]
    pub bus: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssertFeelOp {
    #[serde(rename = "<")]
    Lt,
    #[serde(rename = "<=")]
    Le,
    #[serde(rename = ">")]
    Gt,
    #[serde(rename = ">=")]
    Ge,
    #[serde(rename = "==")]
    Eq,
    #[serde(rename = "!=")]
    Ne,
    #[serde(rename = "approx")]
    Approx,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssertFeel {
    #[serde(rename = "metric")]
    pub metric: String,
    #[serde(rename = "op")]
    pub op: AssertFeelOp,
    #[serde(rename = "value")]
    pub value: f32,
    #[serde(rename = "tolerance", default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<f32>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assert {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "message", default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(rename = "severity", default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<AssertSeverity>,
    #[serde(rename = "expr", default, skip_serializing_if = "Option::is_none")]
    pub expr: Option<String>,
    #[serde(rename = "console", default, skip_serializing_if = "Option::is_none")]
    pub console: Option<AssertConsole>,
    #[serde(rename = "audio", default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<AssertAudio>,
    #[serde(rename = "feel", default, skip_serializing_if = "Option::is_none")]
    pub feel: Option<AssertFeel>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct HephSpecBudget {
    #[serde(rename = "maxTicks", default, skip_serializing_if = "Option::is_none")]
    pub max_ticks: Option<u64>,
    #[serde(rename = "timeoutS", default, skip_serializing_if = "Option::is_none")]
    pub timeout_s: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HephSpec {
    #[serde(rename = "formatVersion")]
    #[serde(deserialize_with = "version_one")]
    pub format_version: u32,
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(
        rename = "description",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    #[serde(rename = "tags", default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(rename = "always", default, skip_serializing_if = "Option::is_none")]
    pub always: Option<bool>,
    #[serde(rename = "dependsOn", default, skip_serializing_if = "Option::is_none")]
    pub depends_on: Option<Vec<String>>,
    #[serde(rename = "scene")]
    pub scene: String,
    #[serde(rename = "setup", default, skip_serializing_if = "Option::is_none")]
    pub setup: Option<HephSpecSetup>,
    #[serde(rename = "steps")]
    pub steps: Vec<Step>,
    #[serde(rename = "asserts", default, skip_serializing_if = "Option::is_none")]
    pub asserts: Option<Vec<Assert>>,
    #[serde(rename = "artifacts", default, skip_serializing_if = "Option::is_none")]
    pub artifacts: Option<Vec<String>>,
    #[serde(rename = "budget", default, skip_serializing_if = "Option::is_none")]
    pub budget: Option<HephSpecBudget>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevisionKind {
    #[serde(rename = "change")]
    Change,
    #[serde(rename = "undo")]
    Undo,
    #[serde(rename = "revert")]
    Revert,
    #[serde(rename = "migrate")]
    Migrate,
    #[serde(rename = "external")]
    External,
    #[serde(rename = "import")]
    Import,
    #[serde(rename = "init")]
    Init,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct RevisionMergedFrom {
    #[serde(
        rename = "baseRevision",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub base_revision: Option<i64>,
    #[serde(
        rename = "headAtMerge",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub head_at_merge: Option<i64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RevisionOpsItem {
    #[serde(rename = "op")]
    pub op: String,
    #[serde(rename = "args", default, skip_serializing_if = "Option::is_none")]
    pub args: Option<Value>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RevisionInverseOpsItem {
    #[serde(rename = "op")]
    pub op: String,
    #[serde(rename = "args", default, skip_serializing_if = "Option::is_none")]
    pub args: Option<Value>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevisionChangedFilesItemOp {
    #[serde(rename = "add")]
    Add,
    #[serde(rename = "modify")]
    Modify,
    #[serde(rename = "delete")]
    Delete,
    #[serde(rename = "rename")]
    Rename,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevisionChangedFilesItem {
    #[serde(rename = "path")]
    pub path: String,
    #[serde(rename = "op")]
    pub op: RevisionChangedFilesItemOp,
    #[serde(
        rename = "beforeHash",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub before_hash: Option<String>,
    #[serde(rename = "afterHash", default, skip_serializing_if = "Option::is_none")]
    pub after_hash: Option<String>,
    #[serde(
        rename = "bytesBefore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub bytes_before: Option<u64>,
    #[serde(
        rename = "bytesAfter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub bytes_after: Option<u64>,
    #[serde(rename = "summary", default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevisionClaimsItemStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "verified")]
    Verified,
    #[serde(rename = "refuted")]
    Refuted,
    #[serde(rename = "stale")]
    Stale,
    #[serde(rename = "waived")]
    Waived,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct RevisionClaimsItemWaiver {
    #[serde(rename = "by", default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    #[serde(rename = "reason", default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(rename = "at", default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevisionClaimsItem {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String,
    #[serde(rename = "params", default, skip_serializing_if = "Option::is_none")]
    pub params: Option<BTreeMap<String, Value>>,
    #[serde(rename = "status")]
    pub status: RevisionClaimsItemStatus,
    #[serde(rename = "evidence", default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
    #[serde(
        rename = "inheritedFrom",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub inherited_from: Option<i64>,
    #[serde(rename = "waiver", default, skip_serializing_if = "Option::is_none")]
    pub waiver: Option<RevisionClaimsItemWaiver>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Revision {
    #[serde(rename = "formatVersion")]
    #[serde(deserialize_with = "version_one")]
    pub format_version: u32,
    #[serde(rename = "seq")]
    pub seq: u64,
    #[serde(rename = "parent")]
    pub parent: Option<i64>,
    #[serde(rename = "parentHash")]
    pub parent_hash: String,
    #[serde(rename = "ts")]
    pub ts: String,
    #[serde(rename = "actor")]
    pub actor: String,
    #[serde(rename = "session", default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(rename = "kind")]
    pub kind: RevisionKind,
    #[serde(rename = "intent", default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
    #[serde(rename = "note", default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(
        rename = "clientOpId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub client_op_id: Option<String>,
    #[serde(
        rename = "requestHash",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub request_hash: Option<String>,
    #[serde(
        rename = "baseRevision",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub base_revision: Option<i64>,
    #[serde(
        rename = "mergedFrom",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub merged_from: Option<RevisionMergedFrom>,
    #[serde(rename = "revertsTo", default, skip_serializing_if = "Option::is_none")]
    pub reverts_to: Option<i64>,
    #[serde(rename = "inverseOf", default, skip_serializing_if = "Option::is_none")]
    pub inverse_of: Option<i64>,
    #[serde(rename = "ops", default, skip_serializing_if = "Option::is_none")]
    pub ops: Option<Vec<RevisionOpsItem>>,
    #[serde(
        rename = "inverseOps",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub inverse_ops: Option<Vec<RevisionInverseOpsItem>>,
    #[serde(rename = "treeHash")]
    pub tree_hash: String,
    #[serde(rename = "changedFiles")]
    pub changed_files: Vec<RevisionChangedFilesItem>,
    #[serde(
        rename = "tombstones",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub tombstones: Option<Vec<String>>,
    #[serde(rename = "claims", default, skip_serializing_if = "Option::is_none")]
    pub claims: Option<Vec<RevisionClaimsItem>>,
    #[serde(rename = "evidence", default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<Vec<String>>,
    #[serde(rename = "tags", default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(
        rename = "revisionHash",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub revision_hash: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceKind {
    #[serde(rename = "check.run")]
    CheckRun,
    #[serde(rename = "spec.run")]
    SpecRun,
    #[serde(rename = "playagent")]
    Playagent,
    #[serde(rename = "feel.report")]
    FeelReport,
    #[serde(rename = "profile")]
    Profile,
    #[serde(rename = "visual")]
    Visual,
    #[serde(rename = "determinism")]
    Determinism,
    #[serde(rename = "replay")]
    Replay,
    #[serde(rename = "net.test")]
    NetTest,
    #[serde(rename = "audio.measure")]
    AudioMeasure,
    #[serde(rename = "ui.check")]
    UiCheck,
    #[serde(rename = "world.check")]
    WorldCheck,
    #[serde(rename = "asset.fidelity")]
    AssetFidelity,
    #[serde(rename = "export.smoke")]
    ExportSmoke,
    #[serde(rename = "editor.flow")]
    EditorFlow,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceRevision {
    #[serde(rename = "seq")]
    pub seq: Option<u64>,
    #[serde(rename = "treeHash")]
    pub tree_hash: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceEnvironmentArch {
    #[serde(rename = "x86_64")]
    X8664,
    #[serde(rename = "aarch64")]
    Aarch64,
    #[serde(rename = "wasm32")]
    Wasm32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceEnvironmentBackend {
    #[serde(rename = "gpu")]
    Gpu,
    #[serde(rename = "refraster")]
    Refraster,
    #[serde(rename = "none")]
    None,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EvidenceEnvironment {
    #[serde(rename = "os")]
    pub os: String,
    #[serde(rename = "osVersion", default, skip_serializing_if = "Option::is_none")]
    pub os_version: Option<String>,
    #[serde(rename = "arch")]
    pub arch: EvidenceEnvironmentArch,
    #[serde(rename = "cpu", default, skip_serializing_if = "Option::is_none")]
    pub cpu: Option<String>,
    #[serde(rename = "cpuCores", default, skip_serializing_if = "Option::is_none")]
    pub cpu_cores: Option<i64>,
    #[serde(rename = "gpu", default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<String>,
    #[serde(rename = "gpuDriver", default, skip_serializing_if = "Option::is_none")]
    pub gpu_driver: Option<String>,
    #[serde(rename = "backend")]
    pub backend: EvidenceEnvironmentBackend,
    #[serde(rename = "networked", default, skip_serializing_if = "Option::is_none")]
    pub networked: Option<bool>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceResultStatus {
    #[serde(rename = "passed")]
    Passed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "inconclusive")]
    Inconclusive,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceResultStepsItemStatus {
    #[serde(rename = "passed")]
    Passed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "skipped")]
    Skipped,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EvidenceResultStepsItem {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "status")]
    pub status: EvidenceResultStepsItemStatus,
    #[serde(rename = "ticks", default, skip_serializing_if = "Option::is_none")]
    pub ticks: Option<i64>,
    #[serde(rename = "detail", default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceResultAssertsItemStatus {
    #[serde(rename = "passed")]
    Passed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "warning")]
    Warning,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EvidenceResultAssertsItem {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "status")]
    pub status: EvidenceResultAssertsItemStatus,
    #[serde(rename = "expected", default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<Value>,
    #[serde(rename = "actual", default, skip_serializing_if = "Option::is_none")]
    pub actual: Option<Value>,
    #[serde(rename = "message", default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum IssueSeverity {
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "info")]
    Info,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Issue {
    #[serde(rename = "code")]
    pub code: String,
    #[serde(rename = "severity")]
    pub severity: IssueSeverity,
    #[serde(rename = "message")]
    pub message: String,
    #[serde(rename = "pointer", default, skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
    #[serde(rename = "hint", default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(rename = "docs", default, skip_serializing_if = "Option::is_none")]
    pub docs: Option<Vec<String>>,
    #[serde(rename = "tick", default, skip_serializing_if = "Option::is_none")]
    pub tick: Option<i64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EvidenceResult {
    #[serde(rename = "status")]
    pub status: EvidenceResultStatus,
    #[serde(rename = "steps", default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<EvidenceResultStepsItem>>,
    #[serde(rename = "asserts", default, skip_serializing_if = "Option::is_none")]
    pub asserts: Option<Vec<EvidenceResultAssertsItem>>,
    #[serde(rename = "issues", default, skip_serializing_if = "Option::is_none")]
    pub issues: Option<Vec<Issue>>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceAttachmentsItemRole {
    #[serde(rename = "screenshot")]
    Screenshot,
    #[serde(rename = "replay")]
    Replay,
    #[serde(rename = "recorder")]
    Recorder,
    #[serde(rename = "log")]
    Log,
    #[serde(rename = "profile")]
    Profile,
    #[serde(rename = "baseline")]
    Baseline,
    #[serde(rename = "diff-image")]
    DiffImage,
    #[serde(rename = "audio")]
    Audio,
    #[serde(rename = "other")]
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceAttachmentsItemBackend {
    #[serde(rename = "gpu")]
    Gpu,
    #[serde(rename = "refraster")]
    Refraster,
    #[serde(rename = "none")]
    None,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceAttachmentsItem {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String,
    #[serde(rename = "sha256")]
    pub sha256: String,
    #[serde(rename = "size")]
    pub size: u64,
    #[serde(rename = "role")]
    pub role: EvidenceAttachmentsItemRole,
    #[serde(rename = "label", default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(rename = "tick", default, skip_serializing_if = "Option::is_none")]
    pub tick: Option<i64>,
    #[serde(rename = "backend", default, skip_serializing_if = "Option::is_none")]
    pub backend: Option<EvidenceAttachmentsItemBackend>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct EvidenceSignature {
    #[serde(rename = "alg", default, skip_serializing_if = "Option::is_none")]
    pub alg: Option<String>,
    #[serde(rename = "keyId", default, skip_serializing_if = "Option::is_none")]
    pub key_id: Option<String>,
    #[serde(rename = "sig", default, skip_serializing_if = "Option::is_none")]
    pub sig: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "kind")]
    pub kind: EvidenceKind,
    #[serde(rename = "revision")]
    pub revision: EvidenceRevision,
    #[serde(rename = "scope")]
    pub scope: Vec<String>,
    #[serde(rename = "claimIds")]
    pub claim_ids: Vec<String>,
    #[serde(rename = "tool")]
    pub tool: String,
    #[serde(rename = "session", default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(rename = "actor")]
    pub actor: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "config")]
    pub config: BTreeMap<String, Value>,
    #[serde(rename = "environment")]
    pub environment: EvidenceEnvironment,
    #[serde(rename = "result")]
    pub result: EvidenceResult,
    #[serde(rename = "metrics", default, skip_serializing_if = "Option::is_none")]
    pub metrics: Option<BTreeMap<String, Value>>,
    #[serde(rename = "attachments")]
    pub attachments: Vec<EvidenceAttachmentsItem>,
    #[serde(
        rename = "limitations",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub limitations: Option<Vec<String>>,
    #[serde(rename = "parents", default, skip_serializing_if = "Option::is_none")]
    pub parents: Option<Vec<String>>,
    #[serde(
        rename = "pendingFarm",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub pending_farm: Option<bool>,
    #[serde(rename = "verifierVersion")]
    pub verifier_version: String,
    #[serde(rename = "signature", default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<EvidenceSignature>,
    #[serde(rename = "hash")]
    pub hash: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyPermissionsDefaultRole {
    #[serde(rename = "observer")]
    Observer,
    #[serde(rename = "playtester")]
    Playtester,
    #[serde(rename = "agent")]
    Agent,
    #[serde(rename = "maintainer")]
    Maintainer,
    #[serde(rename = "admin")]
    Admin,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyPermissionsRolesEntry {
    #[serde(rename = "observer")]
    Observer,
    #[serde(rename = "playtester")]
    Playtester,
    #[serde(rename = "agent")]
    Agent,
    #[serde(rename = "maintainer")]
    Maintainer,
    #[serde(rename = "admin")]
    Admin,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyPermissionsLeaseOverrideItem {
    #[serde(rename = "observer")]
    Observer,
    #[serde(rename = "playtester")]
    Playtester,
    #[serde(rename = "agent")]
    Agent,
    #[serde(rename = "maintainer")]
    Maintainer,
    #[serde(rename = "admin")]
    Admin,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PolicyPermissionsNetwork {
    #[serde(rename = "providers", default, skip_serializing_if = "Option::is_none")]
    pub providers: Option<Vec<String>>,
    #[serde(
        rename = "libraryRemote",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub library_remote: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PolicyPermissions {
    #[serde(
        rename = "defaultRole",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_role: Option<PolicyPermissionsDefaultRole>,
    #[serde(rename = "roles", default, skip_serializing_if = "Option::is_none")]
    pub roles: Option<BTreeMap<String, PolicyPermissionsRolesEntry>>,
    #[serde(rename = "allow", default, skip_serializing_if = "Option::is_none")]
    pub allow: Option<Vec<String>>,
    #[serde(rename = "deny", default, skip_serializing_if = "Option::is_none")]
    pub deny: Option<Vec<String>>,
    #[serde(
        rename = "leaseOverride",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub lease_override: Option<Vec<PolicyPermissionsLeaseOverrideItem>>,
    #[serde(rename = "network", default, skip_serializing_if = "Option::is_none")]
    pub network: Option<PolicyPermissionsNetwork>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PolicyVerificationRelease {
    #[serde(rename = "require", default, skip_serializing_if = "Option::is_none")]
    pub require: Option<Vec<String>>,
    #[serde(
        rename = "independentVerify",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub independent_verify: Option<bool>,
    #[serde(rename = "twoKey", default, skip_serializing_if = "Option::is_none")]
    pub two_key: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PolicyVerification {
    #[serde(rename = "require", default, skip_serializing_if = "Option::is_none")]
    pub require: Option<Vec<String>>,
    #[serde(
        rename = "requirePlayGoalFor",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub require_play_goal_for: Option<Vec<String>>,
    #[serde(
        rename = "forbidWeakeningTests",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub forbid_weakening_tests: Option<bool>,
    #[serde(
        rename = "minSpecsPerGameplayChange",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub min_specs_per_gameplay_change: Option<u64>,
    #[serde(
        rename = "independentVerify",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub independent_verify: Option<bool>,
    #[serde(rename = "release", default, skip_serializing_if = "Option::is_none")]
    pub release: Option<PolicyVerificationRelease>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PolicyBudgets {
    #[serde(rename = "frameMs", default, skip_serializing_if = "Option::is_none")]
    pub frame_ms: Option<f32>,
    #[serde(rename = "gpuMs", default, skip_serializing_if = "Option::is_none")]
    pub gpu_ms: Option<f32>,
    #[serde(rename = "tickMs", default, skip_serializing_if = "Option::is_none")]
    pub tick_ms: Option<f32>,
    #[serde(rename = "memoryMb", default, skip_serializing_if = "Option::is_none")]
    pub memory_mb: Option<u64>,
    #[serde(rename = "drawCalls", default, skip_serializing_if = "Option::is_none")]
    pub draw_calls: Option<u64>,
    #[serde(rename = "packageMb", default, skip_serializing_if = "Option::is_none")]
    pub package_mb: Option<BTreeMap<String, f32>>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PolicySpendProvidersEntry {
    #[serde(rename = "allowed", default, skip_serializing_if = "Option::is_none")]
    pub allowed: Option<bool>,
    #[serde(rename = "maxPerDay", default, skip_serializing_if = "Option::is_none")]
    pub max_per_day: Option<f32>,
    #[serde(
        rename = "maxPerCall",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub max_per_call: Option<f32>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PolicySpend {
    #[serde(rename = "currency", default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(
        rename = "perCallMax",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub per_call_max: Option<f32>,
    #[serde(rename = "perDayMax", default, skip_serializing_if = "Option::is_none")]
    pub per_day_max: Option<f32>,
    #[serde(
        rename = "perProjectMax",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub per_project_max: Option<f32>,
    #[serde(
        rename = "requireApprovalAbove",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub require_approval_above: Option<f32>,
    #[serde(rename = "providers", default, skip_serializing_if = "Option::is_none")]
    pub providers: Option<BTreeMap<String, PolicySpendProvidersEntry>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyExportAllowedTargetsItem {
    #[serde(rename = "windows-x64")]
    WindowsX64,
    #[serde(rename = "web")]
    Web,
    #[serde(rename = "linux-x64")]
    LinuxX64,
    #[serde(rename = "headless")]
    Headless,
    #[serde(rename = "macos-arm64")]
    MacosArm64,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PolicyExport {
    #[serde(
        rename = "allowedTargets",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub allowed_targets: Option<Vec<PolicyExportAllowedTargetsItem>>,
    #[serde(
        rename = "allowNetworkAtRuntime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub allow_network_at_runtime: Option<bool>,
    #[serde(
        rename = "includeSourceMaps",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub include_source_maps: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyRulesEntry {
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "info")]
    Info,
    #[serde(rename = "off")]
    Off,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PolicyRedact {
    #[serde(rename = "patterns", default, skip_serializing_if = "Option::is_none")]
    pub patterns: Option<Vec<String>>,
    #[serde(rename = "paths", default, skip_serializing_if = "Option::is_none")]
    pub paths: Option<Vec<String>>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PolicyContext {
    #[serde(
        rename = "budgetTokens",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub budget_tokens: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    #[serde(rename = "formatVersion")]
    #[serde(deserialize_with = "version_one")]
    pub format_version: u32,
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[serde(
        rename = "permissions",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub permissions: Option<PolicyPermissions>,
    #[serde(
        rename = "verification",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub verification: Option<PolicyVerification>,
    #[serde(rename = "budgets", default, skip_serializing_if = "Option::is_none")]
    pub budgets: Option<PolicyBudgets>,
    #[serde(rename = "spend", default, skip_serializing_if = "Option::is_none")]
    pub spend: Option<PolicySpend>,
    #[serde(rename = "export", default, skip_serializing_if = "Option::is_none")]
    pub export: Option<PolicyExport>,
    #[serde(rename = "rules", default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<BTreeMap<String, PolicyRulesEntry>>,
    #[serde(rename = "redact", default, skip_serializing_if = "Option::is_none")]
    pub redact: Option<PolicyRedact>,
    #[serde(rename = "context", default, skip_serializing_if = "Option::is_none")]
    pub context: Option<PolicyContext>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorCode {
    #[serde(rename = "HEPH-CONTRACT-SCHEMA-INVALID")]
    ContractSchemaInvalid,
    #[serde(rename = "HEPH-CONTRACT-UNKNOWN-FIELD")]
    ContractUnknownField,
    #[serde(rename = "HEPH-CONTRACT-MISSING-FIELD")]
    ContractMissingField,
    #[serde(rename = "HEPH-CONTRACT-TYPE-MISMATCH")]
    ContractTypeMismatch,
    #[serde(rename = "HEPH-CONTRACT-RANGE")]
    ContractRange,
    #[serde(rename = "HEPH-CONTRACT-UNKNOWN-COMPONENT")]
    ContractUnknownComponent,
    #[serde(rename = "HEPH-CONTRACT-UNKNOWN-ACTION")]
    ContractUnknownAction,
    #[serde(rename = "HEPH-CONTRACT-UNKNOWN-COMMAND")]
    ContractUnknownCommand,
    #[serde(rename = "HEPH-CONTRACT-UNKNOWN-TOPIC")]
    ContractUnknownTopic,
    #[serde(rename = "HEPH-CONTRACT-UNKNOWN-TOOL")]
    ContractUnknownTool,
    #[serde(rename = "HEPH-CONTRACT-PACK-UNKNOWN")]
    ContractPackUnknown,
    #[serde(rename = "HEPH-CONTRACT-BAD-UID")]
    ContractBadUid,
    #[serde(rename = "HEPH-CONTRACT-DUPLICATE-UID")]
    ContractDuplicateUid,
    #[serde(rename = "HEPH-CONTRACT-UID-TOMBSTONED")]
    ContractUidTombstoned,
    #[serde(rename = "HEPH-CONTRACT-MISSING-REF")]
    ContractMissingRef,
    #[serde(rename = "HEPH-CONTRACT-CYCLE")]
    ContractCycle,
    #[serde(rename = "HEPH-CONTRACT-OPID-REUSE")]
    ContractOpidReuse,
    #[serde(rename = "HEPH-CONTRACT-PATCH-FAILED")]
    ContractPatchFailed,
    #[serde(rename = "HEPH-CONTRACT-INVALID-POINTER")]
    ContractInvalidPointer,
    #[serde(rename = "HEPH-CONTRACT-BAD-SELECTOR")]
    ContractBadSelector,
    #[serde(rename = "HEPH-BUILD-SYNTAX")]
    BuildSyntax,
    #[serde(rename = "HEPH-BUILD-TYPECHECK")]
    BuildTypecheck,
    #[serde(rename = "HEPH-BUILD-DETERMINISM")]
    BuildDeterminism,
    #[serde(rename = "HEPH-BUILD-FORBIDDEN-API")]
    BuildForbiddenApi,
    #[serde(rename = "HEPH-BUILD-SCRIPT-OWNERSHIP")]
    BuildScriptOwnership,
    #[serde(rename = "HEPH-BUILD-SHADER-COMPILE")]
    BuildShaderCompile,
    #[serde(rename = "HEPH-BUILD-SHADER-UNSUPPORTED")]
    BuildShaderUnsupported,
    #[serde(rename = "HEPH-BUILD-MATERIAL-COMPILE")]
    BuildMaterialCompile,
    #[serde(rename = "HEPH-BUILD-WORLD-STALE")]
    BuildWorldStale,
    #[serde(rename = "HEPH-BUILD-NAV-UNBAKED")]
    BuildNavUnbaked,
    #[serde(rename = "HEPH-BUILD-BUDGET-EXCEEDED")]
    BuildBudgetExceeded,
    #[serde(rename = "HEPH-BUILD-EXPORT-PRECHECK")]
    BuildExportPrecheck,
    #[serde(rename = "HEPH-BUILD-EXPORT-FILENAME")]
    BuildExportFilename,
    #[serde(rename = "HEPH-BUILD-EXPORT-CASE-COLLISION")]
    BuildExportCaseCollision,
    #[serde(rename = "HEPH-BUILD-EXPORT-MISSING-REF")]
    BuildExportMissingRef,
    #[serde(rename = "HEPH-BUILD-EXPORT-UNSUPPORTED")]
    BuildExportUnsupported,
    #[serde(rename = "HEPH-BUILD-EXPORT-SECRET")]
    BuildExportSecret,
    #[serde(rename = "HEPH-BUILD-EXPORT-SMOKE-FAILED")]
    BuildExportSmokeFailed,
    #[serde(rename = "HEPH-PLAY-NO-SESSION")]
    PlayNoSession,
    #[serde(rename = "HEPH-PLAY-UNKNOWN-SESSION")]
    PlayUnknownSession,
    #[serde(rename = "HEPH-PLAY-SCENE-MISSING")]
    PlaySceneMissing,
    #[serde(rename = "HEPH-PLAY-LOAD-FAILED")]
    PlayLoadFailed,
    #[serde(rename = "HEPH-PLAY-EXPR")]
    PlayExpr,
    #[serde(rename = "HEPH-PLAY-ENTITY-NOT-FOUND")]
    PlayEntityNotFound,
    #[serde(rename = "HEPH-PLAY-SCRIPT-ERROR")]
    PlayScriptError,
    #[serde(rename = "HEPH-PLAY-SCRIPT-BUDGET")]
    PlayScriptBudget,
    #[serde(rename = "HEPH-PLAY-TICK-LIMIT")]
    PlayTickLimit,
    #[serde(rename = "HEPH-PLAY-SNAPSHOT-NOT-FOUND")]
    PlaySnapshotNotFound,
    #[serde(rename = "HEPH-PLAY-CAPTURE-FAILED")]
    PlayCaptureFailed,
    #[serde(rename = "HEPH-PLAY-REPLAY-FORMAT")]
    PlayReplayFormat,
    #[serde(rename = "HEPH-PLAY-DESYNC")]
    PlayDesync,
    #[serde(rename = "HEPH-PLAY-CONTRACT-MISMATCH")]
    PlayContractMismatch,
    #[serde(rename = "HEPH-POLICY-DENIED")]
    PolicyDenied,
    #[serde(rename = "HEPH-POLICY-UNAUTHENTICATED")]
    PolicyUnauthenticated,
    #[serde(rename = "HEPH-POLICY-ROLE")]
    PolicyRole,
    #[serde(rename = "HEPH-POLICY-READONLY")]
    PolicyReadonly,
    #[serde(rename = "HEPH-POLICY-SPEND-LIMIT")]
    PolicySpendLimit,
    #[serde(rename = "HEPH-POLICY-SPEND-APPROVAL")]
    PolicySpendApproval,
    #[serde(rename = "HEPH-POLICY-APPROVAL-INVALID")]
    PolicyApprovalInvalid,
    #[serde(rename = "HEPH-POLICY-SANDBOX")]
    PolicySandbox,
    #[serde(rename = "HEPH-POLICY-PLUGIN-PERMISSION")]
    PolicyPluginPermission,
    #[serde(rename = "HEPH-POLICY-LICENSE")]
    PolicyLicense,
    #[serde(rename = "HEPH-POLICY-AI-REVIEW")]
    PolicyAiReview,
    #[serde(rename = "HEPH-POLICY-CLAIMS-REQUIRED")]
    PolicyClaimsRequired,
    #[serde(rename = "HEPH-POLICY-TEST-WEAKENED")]
    PolicyTestWeakened,
    #[serde(rename = "HEPH-POLICY-RELEASE-BLOCKED")]
    PolicyReleaseBlocked,
    #[serde(rename = "HEPH-POLICY-BUDGET-CONTEXT")]
    PolicyBudgetContext,
    #[serde(rename = "HEPH-CONFLICT-LEASE-HELD")]
    ConflictLeaseHeld,
    #[serde(rename = "HEPH-CONFLICT-STALE")]
    ConflictStale,
    #[serde(rename = "HEPH-CONFLICT-VALUE")]
    ConflictValue,
    #[serde(rename = "HEPH-CONFLICT-AMBIGUOUS")]
    ConflictAmbiguous,
    #[serde(rename = "HEPH-CONFLICT-CURSOR-STALE")]
    ConflictCursorStale,
    #[serde(rename = "HEPH-IO-NOT-FOUND")]
    IoNotFound,
    #[serde(rename = "HEPH-IO-PERMISSION")]
    IoPermission,
    #[serde(rename = "HEPH-IO-LOCKED")]
    IoLocked,
    #[serde(rename = "HEPH-IO-DISK-FULL")]
    IoDiskFull,
    #[serde(rename = "HEPH-IO-DAEMON-DOWN")]
    IoDaemonDown,
    #[serde(rename = "HEPH-IO-PROTOCOL")]
    IoProtocol,
    #[serde(rename = "HEPH-INTERNAL-PANIC")]
    InternalPanic,
    #[serde(rename = "HEPH-INTERNAL-INVARIANT")]
    InternalInvariant,
    #[serde(rename = "HEPH-INTERNAL-NOT-IMPLEMENTED")]
    InternalNotImplemented,
    #[serde(rename = "HEPH-INTERNAL-RESOURCE")]
    InternalResource,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            pos: [0.; 3],
            rot: [0., 0., 0., 1.],
            scale: [1.; 3],
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Wheel {
    pub front_left: WheelSpec,
    pub front_right: WheelSpec,
    pub rear_left: WheelSpec,
    pub rear_right: WheelSpec,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WheelSpec {
    pub pos: [f32; 3],
    pub radius: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f32>,
    #[serde(default)]
    pub steered: bool,
    #[serde(default)]
    pub driven: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brake_bias: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspension_travel: Option<f32>,
}

fn version_one<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    match u32::deserialize(d)? {
        1 => Ok(1),
        _ => Err(serde::de::Error::custom("unsupported formatVersion")),
    }
}
fn fixed_rate<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    match u32::deserialize(d)? {
        hz @ (30 | 60 | 120) => Ok(hz),
        _ => Err(serde::de::Error::custom("fixedHz must be 30, 60 or 120")),
    }
}
pub fn valid_uid(s: &str) -> bool {
    s.len()==12&&s.starts_with("ent_")&&s.as_bytes()[4..].iter().all(|&b|matches!(b,b'0'..=b'9'|b'a'..=b'h'|b'j'..=b'k'|b'm'..=b'n'|b'p'..=b't'|b'v'..=b'z'))
}
fn entity_uid<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let s = String::deserialize(d)?;
    if valid_uid(&s) {
        Ok(s)
    } else {
        Err(serde::de::Error::custom("invalid entity UID"))
    }
}
#[test]
fn contract_negatives() {
    use serde_json::{from_value, json};
    assert!(
        from_value::<SceneDoc>(json!({"formatVersion":2,"id":"scene/x","entities":[]})).is_err()
    );
    assert!(from_value::<EntityDoc>(json!({"uid":"ent_0000000i","transform":{}})).is_err());
    assert!(from_value::<Components>(json!({"collider2D":{}})).is_err());
    assert!(from_value::<Camera>(json!({"camra":true})).is_err());
    assert_eq!(
        serde_json::to_string(&ErrorCode::PlayDesync).unwrap(),
        r#""HEPH-PLAY-DESYNC""#
    );
}

#[test]
fn typed_steps() {
    use serde_json::{from_value, json};
    assert!(matches!(
        from_value::<Step>(json!({"do":"wait","ticks":5})),
        Ok(Step::Wait { ticks: 5, .. })
    ));
    assert!(from_value::<Step>(json!({"do":"wait","expect":{}})).is_err());
    assert!(from_value::<Step>(json!({"do":"teleport","uid":"ent_00000001","to":[1,2,3]})).is_ok());
}
