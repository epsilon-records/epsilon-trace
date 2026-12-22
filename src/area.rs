//! Stratified rectangular emitters. No global mutable random state.
use super::*;

#[derive(Clone)]
pub enum Sampling {
    Center,
    Cycle(Vec<f64>),
    Jitter(u64),
}
#[derive(Clone)]
pub struct AreaLight {
    pub corner: V,
    pub step: [V; 2],
    cells: [usize; 2],
    pub intensity: V,
    pub sampling: Sampling,
}
impl AreaLight {
    pub fn new(corner: V, u: V, nu: usize, v: V, nv: usize, intensity: V) -> Self {
        assert!(nu > 0 && nv > 0 && nu.checked_mul(nv).is_some());
        Self {
            corner,
            step: [u / nu as f64, v / nv as f64],
            cells: [nu, nv],
            intensity,
            sampling: Sampling::Center,
        }
    }
    pub fn samples(&self) -> usize {
        self.cells[0] * self.cells[1]
    }
    pub fn center(&self) -> V {
        self.corner
            + (self.step[0] * self.cells[0] as f64 + self.step[1] * self.cells[1] as f64) * 0.5
    }
    pub fn points(&self, p: V) -> impl Iterator<Item = V> + '_ {
        if let Sampling::Cycle(seq) = &self.sampling {
            assert!(
                !seq.is_empty() && seq.iter().all(|x| (0.0..1.0).contains(x)),
                "cycle offsets must be nonempty and in [0,1)"
            );
        }
        let mut state =
            p.x.to_bits() ^ p.y.to_bits().rotate_left(21) ^ p.z.to_bits().rotate_left(42);
        if let Sampling::Jitter(seed) = self.sampling {
            state ^= seed
        }
        let mut offset = move |i: usize| match &self.sampling {
            Sampling::Center => 0.5,
            Sampling::Cycle(seq) => seq[i % seq.len()],
            Sampling::Jitter(_) => {
                state = state.wrapping_add(0x9e3779b97f4a7c15);
                let mut z = state;
                z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
                ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
            }
        };
        (0..self.samples()).map(move |i| {
            self.corner
                + self.step[0] * ((i % self.cells[0]) as f64 + offset(2 * i))
                + self.step[1] * ((i / self.cells[0]) as f64 + offset(2 * i + 1))
        })
    }
    pub fn intensity_at(&self, w: &World, p: V) -> f64 {
        self.points(p).map(|q| w.visibility(p, q)).sum::<f64>() / self.samples() as f64
    }
}
impl World {
    pub fn visibility(&self, p: V, q: V) -> f64 {
        let l = q - p;
        if l != V::ZERO
            && self.shadow(
                Ray {
                    o: p,
                    d: l.normalize(),
                },
                l.length(),
            )
        {
            0.
        } else {
            1.
        }
    }
}
