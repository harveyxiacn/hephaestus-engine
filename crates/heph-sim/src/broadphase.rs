use super::*;
use std::cmp::Ordering;
#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub lo: Vec3,
    pub hi: Vec3,
    pub id: usize,
}
impl Bounds {
    fn overlaps(self, b: Self) -> bool {
        (0..3).all(|i| self.lo[i] <= b.hi[i] && b.lo[i] <= self.hi[i])
    }
    fn merge(mut self, b: Self) -> Self {
        for i in 0..3 {
            self.lo[i] = self.lo[i].min(b.lo[i]);
            self.hi[i] = self.hi[i].max(b.hi[i]);
        }
        self
    }
}
struct Node {
    bounds: Bounds,
    children: Option<Box<[Node; 2]>>,
}
impl Node {
    fn build(items: &mut [Bounds]) -> Self {
        let bounds = items.iter().copied().reduce(Bounds::merge).unwrap();
        let children = if items.len() == 1 {
            None
        } else {
            let size = bounds.hi - bounds.lo;
            let axis = (1..3).fold(0, |a, i| if size[i] > size[a] { i } else { a });
            let key = |b: &Bounds| b.lo[axis] + b.hi[axis];
            let mid = items.len() / 2;
            items.select_nth_unstable_by(mid, |a, b| {
                key(a)
                    .partial_cmp(&key(b))
                    .unwrap_or(Ordering::Equal)
                    .then(a.id.cmp(&b.id))
            });
            let (left, right) = items.split_at_mut(mid);
            Some(Box::new([Self::build(left), Self::build(right)]))
        };
        Self { bounds, children }
    }
    fn query(&self, b: Bounds, result: &mut Vec<(usize, usize)>) {
        if !self.bounds.overlaps(b) {
            return;
        }
        if let Some(children) = &self.children {
            for node in children.iter() {
                node.query(b, result)
            }
        } else if b.id < self.bounds.id {
            result.push((b.id, self.bounds.id))
        }
    }
}
pub(super) fn pairs(
    mut items: Vec<Bounds>,
    mode: SimConfigPhysicsBroadphase,
) -> Vec<(usize, usize)> {
    let mut result = vec![];
    if items.len() < 2 {
        return result;
    }
    match mode {
        SimConfigPhysicsBroadphase::Bvh => {
            let root = Node::build(&mut items);
            for b in items {
                root.query(b, &mut result)
            }
        }
        SimConfigPhysicsBroadphase::SweepPrune => {
            items.sort_by(|a, b| {
                a.lo[0]
                    .partial_cmp(&b.lo[0])
                    .unwrap_or(Ordering::Equal)
                    .then(a.id.cmp(&b.id))
            });
            for (k, &a) in items.iter().enumerate() {
                for &b in &items[k + 1..] {
                    if b.lo[0] > a.hi[0] {
                        break;
                    }
                    if a.overlaps(b) {
                        result.push((a.id.min(b.id), a.id.max(b.id)))
                    }
                }
            }
        }
    }
    result.sort_unstable();
    result
}
