use std::f32::consts::TAU;

pub struct G {
    d: Vec<f32>,
    n: usize,
}

impl G {
    pub fn p(&self) -> *const f32 {
        self.d.as_ptr()
    }
    pub fn l(&self) -> usize {
        self.n
    }

    pub fn qa(sz: usize) -> Self {
        Self::qz(sz, |t| (TAU * t).sin())
    }

    pub fn qb(sz: usize) -> Self {
        Self::qz(sz, |t| 2.0 * t - 1.0)
    }

    pub fn qc(sz: usize) -> Self {
        Self::qz(sz, |t| if t < 0.5 { 1.0 } else { -1.0 })
    }

    fn qz(sz: usize, f: impl Fn(f32) -> f32) -> Self {
        assert!(sz >= 2);
        let inv = 1.0 / sz as f32;
        let mut d = Vec::with_capacity(sz + 1);
        for i in 0..sz {
            d.push(f(i as f32 * inv));
        }
        d.push(d[0]);
        Self { d, n: sz }
    }
}
