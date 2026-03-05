mod g;
mod h;
mod k;

use clap::Parser;
use g::G;
use h::{H, Hk};
use k::V;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "qz")]
struct Cli {
    #[arg(short, long, default_value = "a")]
    mode: Gk,

    #[arg(short, long, default_value_t = 3.0)]
    length: f32,

    #[arg(short, long, default_value_t = 44_100)]
    rate: u32,

    #[arg(long, default_value_t = 256)]
    resolution: usize,

    #[arg(short, long, default_value = "output.wav")]
    output: PathBuf,

    #[arg(short, long, default_value = "off")]
    transform: Hk,

    #[arg(long, default_value_t = 1000.0)]
    threshold: f32,

    #[arg(long, default_value_t = 0.707)]
    intensity: f32,

    #[arg(short, long = "channel", value_parser = pv)]
    channels: Vec<V>,
}

#[derive(Clone, clap::ValueEnum)]
enum Gk {
    A,
    B,
    C,
}

fn pv(s: &str) -> Result<V, String> {
    let p: Vec<&str> = s.split(':').collect();
    match p.as_slice() {
        [a, b, c] => {
            let a = a.parse::<f32>().map_err(|e| format!("{e}"))?;
            let b = b.parse::<f32>().map_err(|e| format!("{e}"))?;
            let c = c.parse::<f32>().map_err(|e| format!("{e}"))?;
            Ok(V::n(a, b, c))
        }
        _ => Err("expected a:b:c".into()),
    }
}

fn dv() -> Vec<V> {
    vec![
        V::n(261.63, 0.25, -0.75),
        V::n(329.63, 0.25, -0.25),
        V::n(392.00, 0.25, 0.25),
        V::n(523.25, 0.25, 0.75),
    ]
}

fn wr(p: &std::path::Path, d: &[f32], r: u32) -> Result<(), hound::Error> {
    let s = hound::WavSpec {
        channels: 2,
        sample_rate: r,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut w = hound::WavWriter::create(p, s)?;
    for &v in d {
        w.write_sample(v)?;
    }
    w.finalize()
}

fn main() {
    let cli = Cli::parse();
    let r = match cli.mode {
        Gk::A => G::qa(cli.resolution),
        Gk::B => G::qb(cli.resolution),
        Gk::C => G::qc(cli.resolution),
    };
    let vs = if cli.channels.is_empty() {
        dv()
    } else {
        cli.channels
    };
    let h = H::d(cli.transform, cli.threshold, cli.intensity, cli.rate as f32);
    let mut st = k::K::n(&r, &vs, cli.rate, h);
    let nf = (cli.rate as f32 * cli.length) as usize;
    let mut o = vec![0.0f32; nf * 2];
    k::xr(&mut o, nf, &mut st);
    wr(&cli.output, &o, cli.rate).expect("write failed");
    eprintln!(
        "{} -> {} ({} x {}) -> {}",
        vs.len(),
        st.gc(),
        nf,
        2,
        cli.output.display()
    );
}
