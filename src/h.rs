use std::f32::consts::PI;

#[derive(Debug, Clone, Copy)]
pub struct H {
    pub b0: f32,
    pub b1: f32,
    pub b2: f32,
    pub a1: f32,
    pub a2: f32,
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum Hk {
    Off,
    X,
    Y,
    Z,
}

impl H {
    pub fn d(k: Hk, fc: f32, q: f32, sr: f32) -> Self {
        match k {
            Hk::Off => Self::pt(),
            Hk::X => Self::lp(fc, q, sr),
            Hk::Y => Self::hp(fc, q, sr),
            Hk::Z => Self::bp(fc, q, sr),
        }
    }

    pub fn pt() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
        }
    }

    fn lp(fc: f32, q: f32, sr: f32) -> Self {
        let (_, cw, al) = Self::im(fc, q, sr);
        let b1 = 1.0 - cw;
        Self::nr(b1 * 0.5, b1, b1 * 0.5, 1.0 + al, -2.0 * cw, 1.0 - al)
    }

    fn hp(fc: f32, q: f32, sr: f32) -> Self {
        let (_, cw, al) = Self::im(fc, q, sr);
        let v = (1.0 + cw) * 0.5;
        Self::nr(v, -(1.0 + cw), v, 1.0 + al, -2.0 * cw, 1.0 - al)
    }

    fn bp(fc: f32, q: f32, sr: f32) -> Self {
        let (sw, cw, al) = Self::im(fc, q, sr);
        let v = sw * 0.5;
        Self::nr(v, 0.0, -v, 1.0 + al, -2.0 * cw, 1.0 - al)
    }

    fn im(fc: f32, q: f32, sr: f32) -> (f32, f32, f32) {
        let w = 2.0 * PI * fc / sr;
        (w.sin(), w.cos(), w.sin() / (2.0 * q))
    }

    fn nr(b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) -> Self {
        let r = 1.0 / a0;
        Self {
            b0: b0 * r,
            b1: b1 * r,
            b2: b2 * r,
            a1: a1 * r,
            a2: a2 * r,
        }
    }
}
