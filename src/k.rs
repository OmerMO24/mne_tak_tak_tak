use crate::g::G;
use crate::h::H;

#[repr(C, align(32))]
struct J {
    t: *const f32,
    tl: u32,
    tlf: f32,
    _p: [u8; 16],
    ph: [f32; 8],
    fi: [f32; 8],
    am: [f32; 8],
    pl: [f32; 8],
    pr: [f32; 8],
    c0: [f32; 8],
    c1: [f32; 8],
    c2: [f32; 8],
    c3: [f32; 8],
    c4: [f32; 8],
    s0: [f32; 8],
    s1: [f32; 8],
}

unsafe extern "C" {
    fn _z0(o: *mut f32, n: u32, s: *mut J);
}

#[derive(Debug, Clone, Copy)]
pub struct V {
    pub a: f32,
    pub b: f32,
    pub c: f32,
}

impl V {
    pub fn n(a: f32, b: f32, c: f32) -> Self {
        Self {
            a,
            b,
            c: c.clamp(-1.0, 1.0),
        }
    }

    fn z() -> Self {
        Self {
            a: 0.0,
            b: 0.0,
            c: 0.0,
        }
    }
}

pub struct K<'a> {
    j: Vec<J>,
    _r: &'a G,
}

impl<'a> K<'a> {
    pub fn n(r: &'a G, vs: &[V], sr: u32, h: H) -> Self {
        assert!(!vs.is_empty());
        let j = vs
            .chunks(8)
            .map(|ch| {
                let mut pd = [V::z(); 8];
                pd[..ch.len()].copy_from_slice(ch);
                Self::bk(r, &pd, sr, &h)
            })
            .collect();
        Self { j, _r: r }
    }

    fn bk(r: &G, vs: &[V; 8], sr: u32, h: &H) -> J {
        let tl = r.l();
        let iv = 1.0 / sr as f32;
        let mut ph = [0.0f32; 8];
        let mut fi = [0.0f32; 8];
        let mut am = [0.0f32; 8];
        let mut pl = [0.0f32; 8];
        let mut pr = [0.0f32; 8];
        for (i, v) in vs.iter().enumerate() {
            fi[i] = v.a * tl as f32 * iv;
            am[i] = v.b;
            ph[i] = 0.0;
            pl[i] = (1.0 - v.c) * 0.5 * v.b;
            pr[i] = (1.0 + v.c) * 0.5 * v.b;
        }
        J {
            t: r.p(),
            tl: tl as u32,
            tlf: tl as f32,
            _p: [0u8; 16],
            ph,
            fi,
            am,
            pl,
            pr,
            c0: [h.b0; 8],
            c1: [h.b1; 8],
            c2: [h.b2; 8],
            c3: [h.a1; 8],
            c4: [h.a2; 8],
            s0: [0.0; 8],
            s1: [0.0; 8],
        }
    }

    pub fn gc(&self) -> usize {
        self.j.len()
    }
}

pub fn xr(o: &mut [f32], n: usize, k: &mut K) {
    assert!(o.len() >= n * 2);
    for (i, j) in k.j.iter_mut().enumerate() {
        if i == 0 {
            unsafe {
                _z0(o.as_mut_ptr(), n as u32, j);
            }
        } else {
            let mut sc = vec![0.0f32; n * 2];
            unsafe {
                _z0(sc.as_mut_ptr(), n as u32, j);
            }
            for (a, b) in o.iter_mut().zip(sc.iter()) {
                *a += b;
            }
        }
    }
}
