use serde::{Deserialize, Serialize};
pub const XRF_VERSION: &str = "xrf/1";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum XrSessionState {
    Idle,
    Visible,
    #[default]
    Focused,
    Hidden,
    Ending,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum XrSpaceKind {
    Viewer,
    Local,
    #[default]
    LocalFloor,
    Stage,
    Unbounded,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum XrSourceKind {
    #[default]
    None,
    Controller,
    Hand,
    Both,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum XrMode {
    #[default]
    Vr,
    Ar,
    Mr,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QQuat {
    pub idx: u8,
    pub v: [i16; 3],
}
impl Default for QQuat {
    fn default() -> Self {
        Self { idx: 3, v: [0; 3] }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Copy)]
pub struct QPose {
    pub p: [i32; 3],
    pub q: QQuat,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Copy)]
pub struct QJoint {
    pub p: [i32; 3],
    pub q: QQuat,
    pub radius: u16,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Copy)]
pub struct QRay {
    pub origin: [i32; 3],
    pub dir: [i16; 3],
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct XrTransientPointer {
    pub id: u32,
    pub ray: QRay,
    pub pressed: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct XrHandSample {
    pub source: XrSourceKind,
    pub grip: Option<QPose>,
    pub aim: Option<QPose>,
    pub buttons: u32,
    pub touches: u32,
    pub axes: [i16; 6],
    pub joints: Option<Box<[QJoint; 26]>>,
    pub gestures: u16,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct XRInputFrame {
    pub seq: u32,
    pub session: XrSessionState,
    pub granted_caps: u32,
    pub origin_epoch: u16,
    pub space: XrSpaceKind,
    pub head: Option<QPose>,
    pub tracking: u8,
    pub hands: [XrHandSample; 2],
    pub gaze: Option<QRay>,
    pub pointers: Vec<XrTransientPointer>,
    pub events: Vec<XrEvent>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum XrEvent {
    AnchorUpdate { uid: String, pose: QPose },
    Reset,
    Capabilities(u32),
}
