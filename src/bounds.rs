//! Chapter-style spatial subdivision, independent of the flat median BVH.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub lo: V,
    pub hi: V,
}
impl Default for Bounds {
    fn default() -> Self {
        Self {
            lo: V::INFINITY,
            hi: V::NEG_INFINITY,
        }
    }
}
impl Bounds {
    pub fn add(&mut self, p: V) {
        self.lo = self.lo.min(p);
        self.hi = self.hi.max(p)
    }
    pub fn union(self, b: Self) -> Self {
        Self {
            lo: self.lo.min(b.lo),
            hi: self.hi.max(b.hi),
        }
    }
    pub fn contains(self, p: V) -> bool {
        self.lo.cmple(p).all() && self.hi.cmpge(p).all()
    }
    pub fn encloses(self, b: Self) -> bool {
        self.contains(b.lo) && self.contains(b.hi)
    }
    pub fn transform(self, m: M) -> Self {
        if self.lo.cmpgt(self.hi).any() {
            return Self::default();
        }
        let mut lo = m.w_axis.truncate();
        let mut hi = lo;
        // Interval arithmetic avoids zero times infinity for planes.
        for i in 0..3 {
            for j in 0..3 {
                let k = m.col(i)[j];
                if k != 0. {
                    let (a, b) = (k * self.lo[i], k * self.hi[i]);
                    lo[j] += a.min(b);
                    hi[j] += a.max(b)
                }
            }
        }
        Self { lo, hi }
    }
    pub fn intersects(self, r: Ray) -> bool {
        self.lo.cmple(self.hi).all() && slab(r.o, r.d, self.lo, self.hi).is_some()
    }
    pub fn split(self) -> Option<[Self; 2]> {
        let d = self.hi - self.lo;
        let axis = if d.x >= d.y && d.x >= d.z {
            0
        } else if d.y >= d.z {
            1
        } else {
            2
        };
        let mid = self.lo[axis] + d[axis] / 2.;
        if !(mid > self.lo[axis] && mid < self.hi[axis]) {
            return None;
        }
        let (mut l, mut r) = (self, self);
        l.hi[axis] = mid;
        r.lo[axis] = mid;
        Some([l, r])
    }
}
impl Shape {
    pub fn bounds(self) -> Bounds {
        match self {
            Shape::Plane => Bounds {
                lo: v(f64::NEG_INFINITY, 0., f64::NEG_INFINITY),
                hi: v(f64::INFINITY, 0., f64::INFINITY),
            },
            Shape::Face(t) => {
                let mut b = Bounds::default();
                for p in [t.a, t.a + t.e, t.a + t.f] {
                    b.add(p)
                }
                b
            }
            Shape::Axial { cone, min, max, .. } => {
                let r = if cone { min.abs().max(max.abs()) } else { 1. };
                Bounds {
                    lo: v(-r, min, -r),
                    hi: v(r, max, r),
                }
            }
            _ => Bounds {
                lo: -V::ONE,
                hi: V::ONE,
            },
        }
    }
}
impl Object {
    pub fn parent_bounds(&self) -> Bounds {
        self.shape.bounds().transform(self.inv.inverse())
    }
}
#[derive(Clone, Copy)]
pub enum Op {
    Union,
    Intersection,
    Difference,
}
pub enum Node {
    Leaf(Box<Object>),
    Group(Vec<Node>),
    Csg(Op, Box<[Node; 2]>),
}
impl Node {
    pub fn leaf(shape: Shape, m: M, mat: Material) -> Self {
        Self::Leaf(Box::new(Object::new(shape, m, mat)))
    }
    pub fn bounds(&self) -> Bounds {
        match self {
            Self::Leaf(o) => o.parent_bounds(),
            Self::Group(nodes) => nodes
                .iter()
                .fold(Bounds::default(), |b, n| b.union(n.bounds())),
            Self::Csg(_, pair) => pair[0].bounds().union(pair[1].bounds()),
        }
    }
    pub fn partition(&mut self) -> [Vec<Self>; 2] {
        let mut sides = [vec![], vec![]];
        let Some(boxes) = self.bounds().split() else {
            return sides;
        };
        if let Self::Group(nodes) = self {
            for n in std::mem::take(nodes) {
                let b = n.bounds();
                if let Some(i) = boxes.iter().position(|x| x.encloses(b)) {
                    sides[i].push(n)
                } else {
                    nodes.push(n)
                }
            }
        }
        sides
    }
    pub fn divide(&mut self, threshold: usize) {
        if matches!(self,Self::Group(nodes) if nodes.len()>=threshold && nodes.len()>1) {
            let sides = self.partition();
            if let Self::Group(nodes) = self {
                for side in sides {
                    if !side.is_empty() {
                        nodes.push(Self::Group(side))
                    }
                }
            }
        }
        match self {
            Self::Group(nodes) => nodes.iter_mut().for_each(|n| n.divide(threshold)),
            Self::Csg(_, pair) => pair.iter_mut().for_each(|n| n.divide(threshold)),
            _ => (),
        }
    }
    fn compile(self, w: &mut World) -> Branch {
        let bounds = self.bounds();
        let kind = match self {
            Self::Leaf(mut o) => {
                o.managed = true;
                let id = w.objects.len();
                w.objects.push(*o);
                Kind::Id(id)
            }
            Self::Group(nodes) => Kind::Group(nodes.into_iter().map(|n| n.compile(w)).collect()),
            Self::Csg(op, pair) => {
                let [a, b] = *pair;
                let left = a.compile(w);
                let split = w.objects.len();
                Kind::Csg(op, split, Box::new([left, b.compile(w)]))
            }
        };
        Branch { bounds, kind }
    }
}
enum Kind {
    Id(usize),
    Group(Vec<Branch>),
    Csg(Op, usize, Box<[Branch; 2]>),
}
pub(super) struct Branch {
    bounds: Bounds,
    kind: Kind,
}
impl Branch {
    pub(super) fn hits(&self, w: &World, r: Ray, out: &mut Vec<Hit>) {
        if !self.bounds.intersects(r) {
            return;
        }
        match &self.kind {
            Kind::Id(id) => w.objects[*id].hits(*id, r, out),
            Kind::Group(nodes) => nodes.iter().for_each(|n| n.hits(w, r, out)),
            Kind::Csg(op, split, pair) => {
                let mut xs = vec![];
                for n in pair.iter() {
                    n.hits(w, r, &mut xs)
                }
                xs.sort_by(|a, b| a.t.total_cmp(&b.t));
                let (mut l, mut right) = (false, false);
                for mut h in xs {
                    let left = h.id < *split;
                    let keep = match op {
                        Op::Union => {
                            if left {
                                !right
                            } else {
                                !l
                            }
                        }
                        Op::Intersection => {
                            if left {
                                right
                            } else {
                                l
                            }
                        }
                        Op::Difference => {
                            if left {
                                !right
                            } else {
                                l
                            }
                        }
                    };
                    if keep {
                        if !left && matches!(op, Op::Difference) {
                            h.n = -h.n;
                            h.geo = -h.geo
                        }
                        out.push(h)
                    }
                    if left { l = !l } else { right = !right }
                }
            }
        }
    }
}
impl World {
    pub fn insert(&mut self, node: Node) {
        if self.roots.is_empty() {
            self.standalone.extend(0..self.objects.len())
        }
        let branch = node.compile(self);
        self.roots.push(branch)
    }
}

impl Group {
    /// Retain the group topology while composing parent transforms into the leaves.
    pub fn hierarchy(&self, parent: M) -> Node {
        let transform = parent * self.transform;
        let leaves = self
            .shapes
            .iter()
            .map(|&(s, m, mat)| Node::leaf(s, transform * m, mat));
        Node::Group(
            leaves
                .chain(self.children.iter().map(|g| g.hierarchy(transform)))
                .collect(),
        )
    }
    pub fn bounds(&self) -> Bounds {
        self.hierarchy(M::IDENTITY).bounds()
    }
}
