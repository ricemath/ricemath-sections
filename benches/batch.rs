//! Standalone measurements of scalar sections and both batch kernels.
use core::hint::black_box;
use ricemath_sections::batch::{batch_kernel, polygon_batch, rectangle_batch};
use ricemath_sections::{Error, Float, Rectangle, Section, Shape, polygon};
use std::io::Write;
use std::process::Command;
use std::time::Instant;

type Failure = Box<dyn core::error::Error>;
type Lane<T> = Result<Section<T>, Error>;
const KERNEL_ENV: &str = "RICEMATH_SECTIONS_BATCH_KERNEL";
const RERUN: &str = "cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"";
const HEADER: &str = "| batch | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |";

struct Data<T> {
    polygons: Vec<[[T; 2]; 16]>,
    x: Vec<T>,
    y: Vec<T>,
    width: Vec<T>,
    height: Vec<T>,
}
impl<T: Float> Data<T> {
    fn new(lanes: u32) -> Self {
        let radii: Vec<_> = (0..lanes)
            .map(|k| 1.0 + f64::from(k) / f64::from(lanes))
            .collect();
        let polygons: Vec<_> = radii
            .iter()
            .map(|&r| {
                core::array::from_fn(|i| {
                    let angle =
                        2.0 * core::f64::consts::PI * f64::from(u32::try_from(i).unwrap_or(0))
                            / 16.0;
                    [
                        T::from_f64(r * <f64 as Float>::cos(angle)),
                        T::from_f64(r * <f64 as Float>::sin(angle)),
                    ]
                })
            })
            .collect();
        let (x, y) = (0..16)
            .flat_map(|i| polygons.iter().filter_map(move |p| p.get(i)))
            .map(|&[x, y]| (x, y))
            .unzip();
        Self {
            polygons,
            x,
            y,
            width: radii.iter().map(|&r| T::from_f64(r)).collect(),
            height: (0..lanes)
                .map(|k| T::from_f64(2.0 + f64::from(k) / f64::from(lanes)))
                .collect(),
        }
    }
    fn scalar(&self, batch: &str, out: &mut [Lane<T>]) {
        if batch == "polygon" {
            for (dest, vertices) in out.iter_mut().zip(&self.polygons) {
                *dest = polygon(black_box(vertices));
            }
        } else {
            for ((dest, &w), &h) in out.iter_mut().zip(&self.width).zip(&self.height) {
                *dest = Rectangle::new(black_box(w), black_box(h)).and_then(|r| r.section());
            }
        }
    }
    fn batch(&self, batch: &str, out: &mut [Lane<T>]) -> Result<(), Failure> {
        if batch == "polygon" {
            polygon_batch(
                black_box(&self.x),
                black_box(&self.y),
                self.width.len(),
                out,
            )?;
        } else {
            rectangle_batch(black_box(&self.width), black_box(&self.height), out)?;
        }
        Ok(())
    }
}
fn bits<T: Float>(s: &Section<T>) -> [Option<u64>; 24] {
    [
        Some(s.area),
        Some(s.cx),
        Some(s.cy),
        Some(s.ixx),
        Some(s.iyy),
        Some(s.ixy),
        Some(s.polar),
        Some(s.i1),
        Some(s.i2),
        Some(s.theta),
        Some(s.rx),
        Some(s.ry),
        Some(s.r1),
        Some(s.r2),
        Some(s.c_left),
        Some(s.c_right),
        Some(s.c_bottom),
        Some(s.c_top),
        Some(s.zx_bottom),
        Some(s.zx_top),
        Some(s.zy_left),
        Some(s.zy_right),
        s.zpx,
        s.zpy,
    ]
    .map(|v| v.map(|x| x.to_f64().to_bits()))
}
fn median(
    lanes: u32,
    runs: usize,
    mut run: impl FnMut() -> Result<(), Failure>,
) -> Result<f64, Failure> {
    let mut times = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        run()?;
        times.push(start.elapsed().as_secs_f64() * 1e9 / f64::from(lanes));
    }
    times.sort_by(f64::total_cmp);
    times.get(runs / 2).copied().ok_or_else(|| "no runs".into())
}
fn measure<T: Float>(ty: &str, lanes: u32, runs: usize) -> Result<(), Failure> {
    let data = Data::<T>::new(lanes);
    let mut reference = vec![Err(Error::ZeroArea); usize::try_from(lanes)?];
    let mut out = reference.clone();
    for batch in ["polygon", "rectangle"] {
        data.scalar(batch, &mut reference);
        // Check both ways before either timing, including signed zeros and optional fields.
        data.scalar(batch, &mut out);
        verify(batch, ty, &reference, &out)?;
        data.batch(batch, &mut out)?;
        verify(batch, ty, &reference, &out)?;
        let scalar = median(lanes, runs, || {
            data.scalar(batch, &mut out);
            black_box(&out);
            Ok(())
        })?;
        let batch_time = median(lanes, runs, || {
            data.batch(batch, &mut out)?;
            black_box(&out);
            Ok(())
        })?;
        writeln!(
            std::io::stdout().lock(),
            "{batch}\t{ty}\t{lanes}\t{scalar}\t{batch_time}"
        )?;
    }
    Ok(())
}
fn verify<T: Float>(
    batch: &str,
    ty: &str,
    reference: &[Lane<T>],
    out: &[Lane<T>],
) -> Result<(), Failure> {
    for (lane, (a, b)) in reference.iter().zip(out).enumerate() {
        if a.is_err() || a.as_ref().map(bits) != b.as_ref().map(bits) {
            return Err(format!("{batch} {ty}: result differs at lane {lane}").into());
        }
    }
    Ok(())
}
fn features() -> String {
    let mut features = Vec::new();
    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") {
            features.push("avx2");
        }
        if std::is_x86_feature_detected!("fma") {
            features.push("fma");
        }
    }
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("neon") {
        features.push("neon");
    }
    if features.is_empty() {
        features.push("none");
    }
    features.join(", ")
}
fn child(mode: &str, quick: bool) -> Result<String, Failure> {
    let mut command = Command::new(std::env::current_exe()?);
    command.arg("--child");
    if quick {
        command.arg("--quick");
    }
    if mode == "scalar" {
        command.env(KERNEL_ENV, "scalar");
    } else {
        command.env_remove(KERNEL_ENV);
    }
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!(
            "{mode} child failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?)
}
fn report(scalar: &str, simd: &str, note: &str, quick: bool) -> Result<String, Failure> {
    use core::fmt::Write;
    let mut doc = String::from("# Benchmarks of the batch API\n\nRerun with:\n\n```sh\n");
    writeln!(doc, "{RERUN}\n```\n")?;
    writeln!(
        doc,
        "Regular 16-gons have vertices r_k * (cos, sin)(2 * pi * i / 16), r_k = 1 + k / lanes, in vertex-major layout. Rectangles have width = 1 + k / lanes and height = 2 + k / lanes. Inputs are computed once before timing. Both batches use f64 and f32 at 1 000 and 100 000 lanes (100 and 1 000 with --quick)."
    )?;
    writeln!(
        doc,
        "\nEach way reports the median of {} runs in nanoseconds per lane: scalar loop (polygon or Rectangle::new(..)?.section() per lane), batch, scalar kernel, and batch, SIMD kernel. Separate child processes force the scalar kernel or select SIMD automatically because dispatch is cached per process. Allocation and correctness checks are outside timing; scalar and batch ways write preallocated outputs. SIMD speed-up is batch scalar time divided by batch SIMD time.\n",
        if quick { 3 } else { 7 }
    )?;
    let kernel = simd.lines().next().ok_or("missing kernel")?;
    writeln!(
        doc,
        "Machine: {}, {} logical CPUs, features: {}, kernel: {}, {}\n",
        std::env::consts::ARCH,
        std::thread::available_parallelism()?,
        features(),
        kernel,
        note.replace(['\n', '\r'], " ")
    )?;
    writeln!(doc, "{HEADER}\n|---|---|---|---|---|---|---|")?;
    let mut slower = Vec::new();
    let mut count = 0;
    for (a, b) in scalar.lines().skip(1).zip(simd.lines().skip(1)) {
        let a: Vec<_> = a.split('\t').collect();
        let b: Vec<_> = b.split('\t').collect();
        let [batch, ty, lanes, loop_time, scalar_time] = a.as_slice() else {
            return Err("invalid scalar child row".into());
        };
        let [other_batch, other_ty, other_lanes, _, simd_time] = b.as_slice() else {
            return Err("invalid SIMD child row".into());
        };
        if (batch, ty, lanes) != (other_batch, other_ty, other_lanes) {
            return Err("child rows differ".into());
        }
        let loop_time: f64 = loop_time.parse()?;
        let scalar_time: f64 = scalar_time.parse()?;
        let simd_time: f64 = simd_time.parse()?;
        writeln!(
            doc,
            "| {batch} | {ty} | {lanes} | {loop_time:.3} | {scalar_time:.3} | {simd_time:.3} | {:.3} |",
            scalar_time / simd_time
        )?;
        if simd_time > scalar_time {
            slower.push(format!("{batch} {ty}, {lanes} lanes"));
        }
        count += 1;
    }
    if count != 8 {
        return Err("expected eight child rows".into());
    }
    writeln!(
        doc,
        "\nNumbers vary per machine; the gate does not compare them. Every batch result equals the scalar function bit for bit on every target."
    )?;
    if !slower.is_empty() {
        writeln!(
            doc,
            "\nThe SIMD kernel was slower than the scalar kernel for: {}. The scalar finish step per lane bounds the gain.",
            slower.join("; ")
        )?;
    }
    if kernel == "scalar" {
        writeln!(
            doc,
            "\nNo SIMD kernel was available; the SIMD column measures the automatic scalar fallback."
        )?;
    }
    Ok(doc)
}
fn main() -> Result<(), Failure> {
    let mut quick = false;
    let mut is_child = false;
    let mut path = None;
    let mut note = String::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--quick" => quick = true,
            "--child" => is_child = true,
            "--write" => path = Some(args.next().ok_or("--write needs a path")?),
            "--note" => note = args.next().ok_or("--note needs text")?,
            "--bench" => (), // Cargo supplies this for harness-free benches.
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    if is_child {
        writeln!(std::io::stdout().lock(), "{}", batch_kernel())?;
        for lanes in if quick { [100, 1000] } else { [1000, 100_000] } {
            measure::<f64>("f64", lanes, if quick { 3 } else { 7 })?;
            measure::<f32>("f32", lanes, if quick { 3 } else { 7 })?;
        }
        return Ok(());
    }
    let scalar = child("scalar", quick)?;
    let simd = child("simd", quick)?;
    let doc = report(&scalar, &simd, &note, quick)?;
    std::io::stdout().lock().write_all(doc.as_bytes())?;
    if let Some(path) = path {
        std::fs::write(path, doc)?;
    }
    Ok(())
}
