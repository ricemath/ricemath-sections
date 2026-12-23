//! Time per call of the three most used scalar functions: `Rectangle::new(..)?.section()`,
//! `IShape::symmetric(..)?.section()` and `polygon(..)`. Run:
//! `cargo bench --offline --locked --bench plain_calls`
use core::hint::black_box;
use ricemath_sections::{IShape, Rectangle, Shape, polygon};
use std::io::Write;
use std::time::Instant;

const CALLS: u32 = 200_000;
const RUNS: usize = 7;

fn median_ns<F: FnMut() -> f64>(mut call: F) -> f64 {
    let mut runs = Vec::new();
    for _ in 0..RUNS {
        let start = Instant::now();
        let mut sink = 0.0;
        for _ in 0..CALLS {
            sink += call();
        }
        black_box(sink);
        runs.push(start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS));
    }
    runs.sort_by(f64::total_cmp);
    runs.get(RUNS / 2).copied().unwrap_or(0.0)
}

fn main() -> std::io::Result<()> {
    let mut out = std::io::stdout();
    let pentagon = [[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [1.0, 3.5], [0.0, 2.0]];
    let rect = median_ns(|| {
        Rectangle::new(black_box(2.0), black_box(3.0))
            .and_then(|r| r.section())
            .map_or(0.0, |s| s.area)
    });
    let ishape = median_ns(|| {
        IShape::symmetric(
            black_box(10.0),
            black_box(5.0),
            black_box(0.8),
            black_box(0.5),
        )
        .and_then(|r| r.section())
        .map_or(0.0, |s| s.area)
    });
    let poly = median_ns(|| polygon(black_box(&pentagon)).map_or(0.0, |s| s.area));
    writeln!(out, "| function | median ns/call |")?;
    writeln!(out, "|---|---|")?;
    writeln!(out, "| Rectangle::new + section (f64) | {rect:.1} |")?;
    writeln!(out, "| IShape::symmetric + section (f64) | {ishape:.1} |")?;
    writeln!(out, "| polygon, 5 vertices (f64) | {poly:.1} |")?;
    Ok(())
}
