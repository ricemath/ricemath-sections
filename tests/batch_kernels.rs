//! The selected lane kernel gives the scalar bits for fixtures, every tail length and special values.
#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    dead_code,
    unreachable_pub,
    reason = "shared fixture helpers also serve other test modules"
)]
mod common;
use ricemath_sections::batch::{batch_kernel, polygon_batch, rectangle_batch};
use ricemath_sections::{Error, Float, Rectangle, Section, Shape, polygon};
fn same<T: Float>(x: &Result<Section<T>, Error>, y: &Result<Section<T>, Error>) {
    let bits = |s: &Section<T>| common::fields(s).map(|v| v.map(f64::to_bits));
    assert_eq!(x.as_ref().map(bits), y.as_ref().map(bits));
    #[cfg(feature = "simd")]
    if std::env::var_os("RICEMATH_TEST_KERNEL_BITS").is_some() {
        println!("bits: {:?}", x.as_ref().map(bits));
    }
}
fn polygons<T: Float>(lanes: &[Vec<[T; 2]>]) {
    let n = lanes.len();
    let vertices = 0..lanes.first().map_or(0, Vec::len);
    let (x, y): (Vec<_>, Vec<_>) = vertices
        .flat_map(|i| lanes.iter().map(move |lane| lane[i]))
        .map(|[x, y]| (x, y))
        .unzip();
    let mut out = vec![Err(Error::ZeroArea); n];
    assert_eq!(polygon_batch(&x, &y, n, &mut out), Ok(()));
    for (s, lane) in out.iter().zip(lanes) {
        same(s, &polygon(lane));
    }
}
fn rectangles<T: Float>(width: &[T], height: &[T]) {
    let mut out = vec![Err(Error::ZeroArea); width.len()];
    assert_eq!(rectangle_batch(width, height, &mut out), Ok(()));
    for ((s, &w), &h) in out.iter().zip(width).zip(height) {
        same(s, &Rectangle::new(w, h).and_then(|r| r.section()));
    }
}
fn fixtures<T: Float>() {
    println!("batch_kernel = {}", batch_kernel());
    let mut groups = std::collections::BTreeMap::<usize, Vec<Vec<[T; 2]>>>::new();
    for row in common::rows_of::<T>("sections", &common::FIELDS, "polygon") {
        let p: Vec<T> = row.params.into_iter().map(T::from_f64).collect();
        let v = common::pairs(&p);
        groups.entry(v.len()).or_default().push(v);
    }
    for lanes in groups.values() {
        polygons(lanes);
    }
    let rows = common::rows_of::<T>("sections", &common::FIELDS, "rectangle");
    let (w, h): (Vec<_>, Vec<_>) = rows
        .iter()
        .map(|r| (T::from_f64(r.params[0]), T::from_f64(r.params[1])))
        .unzip();
    rectangles(&w, &h);
}
#[test]
fn dispatch_matches_scalar_functions() {
    fixtures::<f64>();
    fixtures::<f32>();
}
fn odd<T: Float>() {
    for n in 1..=17_u32 {
        let w: Vec<T> = (1..=n).map(|i| T::from_f64(f64::from(i) * 0.75)).collect();
        let h: Vec<T> = (1..=n)
            .map(|i| T::from_f64(f64::from(i % 5) + 0.5))
            .collect();
        let lanes: Vec<_> = w
            .iter()
            .zip(&h)
            .map(|(&a, &b)| {
                vec![
                    [T::ZERO, T::ZERO],
                    [a, T::ZERO],
                    [a, b],
                    [T::ZERO, b],
                    [T::ZERO, b * T::HALF],
                ]
            })
            .collect();
        polygons(&lanes);
        rectangles(&w, &h);
    }
}
#[test]
fn odd_lane_counts() {
    odd::<f64>();
    odd::<f32>();
}
fn special<T: Float>() {
    let v = |a: f64, b: f64| [T::from_f64(a), T::from_f64(b)];
    let big = T::MAX.to_f64();
    let tiny = (T::MIN_POSITIVE / T::TWO).to_f64();
    let square = vec![v(0.0, 0.0), v(2.0, 0.0), v(2.0, 1.0), v(0.0, 1.0)];
    let mut cw = square.clone();
    cw.reverse();
    let negzero = vec![v(-0.0, -0.0), v(2.0, -0.0), v(2.0, 1.0), v(-0.0, 1.0)];
    let sub = vec![v(0.0, 0.0), v(tiny, 0.0), v(tiny, tiny), v(0.0, tiny)];
    let q = big / 4.0;
    let near = vec![v(0.0, 0.0), v(q, 0.0), v(q, q), v(0.0, q)];
    let neg = vec![v(-3.0, -2.0), v(-1.0, -2.0), v(-1.0, -1.0), v(-3.0, -1.0)];
    let mut cw_neg = neg.clone();
    cw_neg.reverse();
    let lanes = [square, cw, negzero, sub, near, neg, cw_neg];
    for n in 1..=lanes.len() {
        polygons(&lanes[..n]);
    }
    let w = [0.0, -0.0, tiny, big, big / 2.0, 1.0, 2.5].map(T::from_f64);
    let h = [1.0, 1.0, tiny, 2.0, big / 2.0, -0.0, 0.5].map(T::from_f64);
    rectangles(&w, &h);
}
#[test]
fn special_values() {
    special::<f64>();
    special::<f32>();
}

#[cfg(not(feature = "simd"))]
#[test]
fn default_dispatch_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}

// Separate processes preserve the cached dispatch policy without changing this process's environment.
#[cfg(feature = "simd")]
#[test]
fn simd_and_forced_scalar_bits_match() -> Result<(), Box<dyn core::error::Error>> {
    if std::env::var_os("RICEMATH_TEST_KERNEL_BITS").is_some() {
        fixtures::<f64>();
        fixtures::<f32>();
        odd::<f64>();
        odd::<f32>();
        special::<f64>();
        special::<f32>();
        return Ok(());
    }
    let run = |forced: bool| -> Result<Vec<String>, Box<dyn core::error::Error>> {
        let executable = std::env::current_exe()?;
        let mut command = std::process::Command::new(&executable);
        // The gate's cross-target runner must also run the comparison's child processes.
        #[cfg(target_arch = "aarch64")]
        if let Ok(runner) = std::env::var("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER") {
            let mut parts = runner.split_whitespace();
            if let Some(program) = parts.next() {
                command = std::process::Command::new(program);
                command.args(parts).arg(&executable);
            }
        }
        command.args([
            "--exact",
            "simd_and_forced_scalar_bits_match",
            "--nocapture",
        ]);
        command.env("RICEMATH_TEST_KERNEL_BITS", "1");
        if forced {
            command.env("RICEMATH_SECTIONS_BATCH_KERNEL", "scalar");
        } else {
            command.env_remove("RICEMATH_SECTIONS_BATCH_KERNEL");
        }
        let output = command.output()?;
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        Ok(String::from_utf8(output.stdout)?
            .lines()
            .filter(|line| line.starts_with("bits: "))
            .map(str::to_owned)
            .collect())
    };
    let automatic = run(false)?;
    assert_ne!(automatic, Vec::<String>::new());
    assert_eq!(automatic, run(true)?);
    Ok(())
}
