use super::*;
type Entry = (usize, V, V);
pub(super) struct Node {
    lo: V,
    hi: V,
    children: Option<Box<[Node; 2]>>,
    ids: Vec<usize>,
}
impl Node {
    fn build(items: &mut [Entry]) -> Self {
        let lo = items.iter().fold(V::INFINITY, |p, x| p.min(x.1));
        let hi = items.iter().fold(V::NEG_INFINITY, |p, x| p.max(x.2));
        let mut node = Self {
            lo,
            hi,
            children: None,
            ids: vec![],
        };
        if items.len() <= 4 {
            node.ids.extend(items.iter().map(|x| x.0))
        } else {
            let axis = (hi - lo).max_position();
            let mid = items.len() / 2;
            let key = |x: &Entry| x.1[axis] + x.2[axis];
            items.select_nth_unstable_by(mid, |a, b| key(a).total_cmp(&key(b)));
            let (a, b) = items.split_at_mut(mid);
            node.children = Some(Box::new([Self::build(a), Self::build(b)]))
        }
        node
    }
    pub(super) fn visit(&self, r: Ray, limit: f64, f: &mut impl FnMut(usize) -> bool) -> bool {
        if !slab(r.o, r.d, self.lo, self.hi)
            .is_some_and(|(a, b)| a <= limit && (limit.is_infinite() || b >= 0.))
        {
            return false;
        }
        if let Some(children) = &self.children {
            children.iter().any(|c| c.visit(r, limit, f))
        } else {
            self.ids.iter().copied().any(f)
        }
    }
}
impl World {
    /// Rebuild immutable world-space bounds after assembling the scene.
    pub fn accelerate(&mut self) {
        self.infinite.clear();
        let mut items = vec![];
        for (i, o) in self.objects.iter().enumerate() {
            if o.managed {
                continue;
            }
            let m = o.inv.inverse();
            let (lo, hi) = match o.shape {
                Shape::Plane => {
                    self.infinite.push(i);
                    continue;
                }
                Shape::Axial { min, max, cone, .. } => {
                    if !min.is_finite() || !max.is_finite() {
                        self.infinite.push(i);
                        continue;
                    }
                    let r = if cone { min.abs().max(max.abs()) } else { 1. };
                    (v(-r, min, -r), v(r, max, r))
                }
                Shape::Face(q) => {
                    let [a, b, c] = [q.a, q.a + q.e, q.a + q.f].map(|p| m.transform_point3(p));
                    items.push((
                        i,
                        a.min(b).min(c) - V::splat(1e-9),
                        a.max(b).max(c) + V::splat(1e-9),
                    ));
                    continue;
                }
                _ => (-V::ONE, V::ONE),
            };
            let center = m.transform_point3((hi + lo) * 0.5);
            let e = (hi - lo) * 0.5;
            let extent = m.x_axis.truncate().abs() * e.x
                + m.y_axis.truncate().abs() * e.y
                + m.z_axis.truncate().abs() * e.z
                + V::splat(1e-9);
            items.push((i, center - extent, center + extent))
        }
        self.tree = (!items.is_empty()).then(|| Node::build(&mut items))
    }
    pub(super) fn visit(&self, r: Ray, limit: f64, mut f: impl FnMut(usize) -> bool) -> bool {
        if let Some(root) = &self.tree {
            self.infinite.iter().copied().any(&mut f) || root.visit(r, limit, &mut f)
        } else if self.roots.is_empty() {
            (0..self.objects.len()).any(f)
        } else {
            self.standalone.iter().copied().any(f)
        }
    }
    pub(super) fn shadow(&self, r: Ray, limit: f64) -> bool {
        let mut xs = vec![];
        for root in &self.roots {
            xs.clear();
            root.hits(self, r, &mut xs);
            if xs
                .iter()
                .any(|h| h.t >= 0. && h.t < limit && self.objects[h.id].casts_shadow)
            {
                return true;
            }
        }
        self.visit(r, limit, |i| {
            xs.clear();
            self.objects[i].hits(i, r, &mut xs);
            xs.iter()
                .any(|h| h.t >= 0. && h.t < limit && self.objects[h.id].casts_shadow)
        })
    }
}
