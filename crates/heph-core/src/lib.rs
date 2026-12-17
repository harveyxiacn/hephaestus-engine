#![forbid(unsafe_code)]
use heph_math::{DF32, Fix32};
pub use heph_schema::XRInputFrame;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EntityId(pub u64);
impl EntityId {
    pub fn new(index: u32, generation: u32) -> Self {
        Self((generation as u64) << 32 | index as u64)
    }
    pub fn index(self) -> usize {
        self.0 as u32 as usize
    }
    pub fn generation(self) -> u32 {
        (self.0 >> 32) as u32
    }
}
#[derive(Clone, Default, Debug, Serialize)]
pub struct UidMap {
    forward: BTreeMap<String, EntityId>,
    reverse: Vec<(u32, Option<String>)>,
    free: Vec<u32>,
}
impl UidMap {
    pub fn insert(&mut self, uid: &str) -> Option<EntityId> {
        if self.forward.contains_key(uid) {
            return None;
        }
        let i = if let Some(i) = self.free.pop() {
            i
        } else {
            let i = self.reverse.len().try_into().ok()?;
            self.reverse.push((1, None));
            i
        };
        let slot = &mut self.reverse[i as usize];
        slot.1 = Some(uid.into());
        let id = EntityId::new(i, slot.0);
        self.forward.insert(uid.into(), id);
        Some(id)
    }
    pub fn remove(&mut self, uid: &str) -> Option<EntityId> {
        let id = self.forward.remove(uid)?;
        let slot = &mut self.reverse[id.index()];
        slot.1 = None;
        if let Some(g) = slot.0.checked_add(1) {
            slot.0 = g;
            self.free.push(id.index() as u32)
        }
        Some(id)
    }
    pub fn id(&self, uid: &str) -> Option<EntityId> {
        self.forward.get(uid).copied()
    }
    pub fn uid(&self, id: EntityId) -> Option<&str> {
        let (g, s) = self.reverse.get(id.index())?;
        if *g == id.generation() {
            s.as_deref()
        } else {
            None
        }
    }
}
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputFrame {
    pub tick: u64,
    pub actions: u64,
    pub axes: [Fix32; 8],
    pub xr: Option<XRInputFrame>,
}
impl InputFrame {
    pub fn new(tick: u64) -> Self {
        Self {
            tick,
            ..Self::default()
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    TriggerEnter(EntityId, EntityId),
    TriggerExit(EntityId, EntityId),
    Grab(u8, EntityId),
    Release(u8, EntityId),
    Select(u8, EntityId),
}
#[derive(Clone, Default, Debug, Serialize)]
pub struct EventBus(Vec<Event>);
impl EventBus {
    pub fn emit(&mut self, e: Event) {
        self.0.push(e)
    }
    pub fn events(&self) -> &[Event] {
        &self.0
    }
    pub fn clear(&mut self) {
        self.0.clear()
    }
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Clock {
    pub tick: u64,
    pub fixed_hz: u32,
    pub dt: DF32,
}
impl Clock {
    pub fn new(hz: u32) -> Option<Self> {
        (hz != 0).then(|| Self {
            tick: 0,
            fixed_hz: hz,
            dt: DF32::ONE / DF32::from_i64(hz as i64),
        })
    }
}
pub type Digest = [u8; 32];
#[derive(Default)]
pub struct Encoder(blake3::Hasher);
impl Encoder {
    pub fn raw(&mut self, data: &[u8]) -> &mut Self {
        self.0.update(data);
        self
    }
    pub fn u64(&mut self, v: u64) -> &mut Self {
        self.raw(&v.to_le_bytes())
    }
    pub fn bytes(&mut self, v: &[u8]) -> &mut Self {
        self.u64(v.len() as u64).raw(v)
    }
    pub fn finish(&self) -> Digest {
        *self.0.finalize().as_bytes()
    }
    /// Fixed-width little-endian bincode 1. Use ordered collections and stable field order.
    pub fn hash<T: Serialize + ?Sized>(value: &T) -> Digest {
        let mut h = Self::default();
        bincode::serialize_into(&mut h.0, value).expect("infallible state encoding");
        h.finish()
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TickReceipt {
    pub tick: u64,
    pub digest: Digest,
    pub systems: Vec<Digest>,
}
impl TickReceipt {
    pub fn chain(previous: Digest, tick: u64, systems: &[(&str, Digest)]) -> Self {
        let mut enc = Encoder::default();
        enc.raw(&previous).u64(tick);
        for (name, digest) in systems {
            enc.bytes(name.as_bytes()).raw(digest);
        }
        Self {
            tick,
            digest: enc.finish(),
            systems: systems.iter().map(|s| s.1).collect(),
        }
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Snapshot<T>(Arc<T>);
impl<T> Snapshot<T> {
    pub fn new(v: T) -> Self {
        Self(Arc::new(v))
    }
    pub fn make_mut(&mut self) -> &mut T
    where
        T: Clone,
    {
        Arc::make_mut(&mut self.0)
    }
}
impl<T> std::ops::Deref for Snapshot<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
#[test]
fn stale_ids_and_snapshot_isolation() {
    let mut m = UidMap::default();
    let id = m.insert("a").unwrap();
    let mut page = Snapshot::new(m);
    let original = page.clone();
    page.make_mut().remove("a");
    let new = page.make_mut().insert("b").unwrap();
    assert_ne!(id, new);
    assert_eq!(original.uid(id), Some("a"));
    assert_eq!(page.uid(id), None);
}
