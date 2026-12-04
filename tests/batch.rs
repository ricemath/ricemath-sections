//! Batch lanes preserve scalar results and reject malformed layouts before writing.
#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    dead_code,
    unreachable_pub,
    reason = "shared fixture helpers also serve other test modules"
)]
mod common;
use ricemath_sections::batch::{BatchError, batch_kernel, polygon_batch, rectangle_batch};
use ricemath_sections::{Error, Float, Rectangle, Section, Shape, polygon};
fn same<T: Float>(x: &Result<Section<T>, Error>, y: &Result<Section<T>, Error>) {
    let bits = |s: &Section<T>| common::fields(s).map(|v| v.map(f64::to_bits));
    assert_eq!(x.as_ref().map(bits), y.as_ref().map(bits));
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
fn polygon_fixtures<T: Float>() {
    let mut groups = std::collections::BTreeMap::<usize, Vec<Vec<[T; 2]>>>::new();
    for row in common::rows_of::<T>("sections", &common::FIELDS, "polygon") {
        let p: Vec<T> = row.params.into_iter().map(T::from_f64).collect();
        let v = common::pairs(&p);
        groups.entry(v.len()).or_default().push(v);
    }
    for lanes in groups.values() {
        polygons(lanes);
    }
}
fn rectangle_fixtures<T: Float>() {
    let rows = common::rows_of::<T>("sections", &common::FIELDS, "rectangle");
    let (w, h): (Vec<_>, Vec<_>) = rows
        .iter()
        .map(|r| (T::from_f64(r.params[0]), T::from_f64(r.params[1])))
        .unzip();
    rectangles(&w, &h);
}
macro_rules! fixtures {
    ($($name:ident: $runner:ident<$ty:ty>),*) => { $(#[test] fn $name() { $runner::<$ty>(); })* };
}
fixtures!(polygon_fixture_lanes_f64: polygon_fixtures<f64>, polygon_fixture_lanes_f32: polygon_fixtures<f32>, rectangle_fixture_lanes_f64: rectangle_fixtures<f64>, rectangle_fixture_lanes_f32: rectangle_fixtures<f32>);
#[test]
fn chunk_edges() {
    for n in [0, 1, 63, 64, 65, 200] {
        let w: Vec<f64> = (1..=n).map(f64::from).collect();
        let lanes: Vec<_> = w
            .iter()
            .map(|&s| vec![[0.0, 0.0], [s, 0.0], [s, s], [0.0, s]])
            .collect();
        polygons(&lanes);
        rectangles(&w, &w);
    }
}
#[test]
fn edge_lanes() {
    let square = vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]];
    let mut clockwise = square.clone();
    clockwise.reverse();
    let far = square.iter().map(|&[x, y]| [x + 1e6, y + 1e6]).collect();
    let mut invalid = square.clone();
    invalid[2][0] = f64::NAN;
    let huge = square
        .iter()
        .map(|&[x, y]| [x * (f64::MAX / 2.0), y * f64::MAX])
        .collect();
    polygons(&[clockwise, far, invalid, vec![[0.0, 0.0]; 4], huge]);
    for n in [0, 1, 2] {
        polygons(&[vec![[f64::NAN, 0.0]; n]]);
    }
    rectangles(
        &[0.0, -1.0, f64::NAN, f64::INFINITY, 2.0, f64::MAX],
        &[1.0, f64::NAN, 1.0, 1.0, 0.0, f64::MAX],
    );
}
#[test]
fn layout_errors() {
    let sentinel = Rectangle::new(2.0, 3.0).and_then(|r| r.section());
    let mismatch = |argument, expected, found| BatchError::LengthMismatch {
        argument,
        expected,
        found,
    };
    let layout = |len, polygons| BatchError::VertexLayout { len, polygons };
    for (nx, ny, n, no, error) in [
        (1, 0, 1, 1, mismatch("y", 1, 0)),
        (0, 0, 2, 1, mismatch("out", 2, 1)),
        (1, 1, 0, 0, layout(1, 0)),
        (3, 3, 2, 2, layout(3, 2)),
    ] {
        let mut out = vec![sentinel; no];
        assert_eq!(
            polygon_batch(&vec![1.0; nx], &vec![1.0; ny], n, &mut out),
            Err(error)
        );
        for s in &out {
            same(s, &sentinel);
        }
        assert_ne!(error.to_string(), "");
        let e: &dyn core::error::Error = &error;
        assert!(e.source().is_none());
    }
    for (nh, no, error) in [
        (0, 1, mismatch("height", 1, 0)),
        (1, 2, mismatch("out", 1, 2)),
    ] {
        let mut out = vec![sentinel; no];
        assert_eq!(
            rectangle_batch(&[1.0], &vec![1.0; nh], &mut out),
            Err(error)
        );
        for s in &out {
            same(s, &sentinel);
        }
    }
}
#[test]
fn kernel_name() {
    let expected = "scalar";
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    let expected = if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma")
    {
        "x86-64-v3 avx2"
    } else {
        expected
    };
    #[cfg(all(
        feature = "simd",
        feature = "std",
        target_arch = "aarch64",
        target_feature = "neon"
    ))]
    let expected = if cfg!(target_feature = "neon") {
        "aarch64 neon"
    } else {
        expected
    };
    let expected =
        if std::env::var("RICEMATH_SECTIONS_BATCH_KERNEL").is_ok_and(|value| value == "scalar") {
            "scalar"
        } else {
            expected
        };
    assert_eq!(batch_kernel(), expected);
}

#[cfg(not(feature = "simd"))]
#[test]
fn default_kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}
