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
    match (x, y) {
        (Ok(x), Ok(y)) => assert_eq!(
            common::fields(x).map(|v| v.map(f64::to_bits)),
            common::fields(y).map(|v| v.map(f64::to_bits))
        ),
        (Err(x), Err(y)) => assert_eq!(x, y),
        _ => assert_eq!(x, y),
    }
}
fn polygons<T: Float>(lanes: &[Vec<[T; 2]>]) {
    let n = lanes.len();
    let mut x = Vec::new();
    let mut y = Vec::new();
    for i in 0..lanes.first().map_or(0, Vec::len) {
        for lane in lanes {
            let [a, b] = lane[i];
            x.push(a);
            y.push(b);
        }
    }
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
    let (mut w, mut h) = (Vec::new(), Vec::new());
    for row in common::rows_of::<T>("sections", &common::FIELDS, "rectangle") {
        w.push(T::from_f64(row.params[0]));
        h.push(T::from_f64(row.params[1]));
    }
    rectangles(&w, &h);
}
#[test]
fn polygon_fixture_lanes_f64() {
    polygon_fixtures::<f64>();
}
#[test]
fn polygon_fixture_lanes_f32() {
    polygon_fixtures::<f32>();
}
#[test]
fn rectangle_fixture_lanes_f64() {
    rectangle_fixtures::<f64>();
}
#[test]
fn rectangle_fixture_lanes_f32() {
    rectangle_fixtures::<f32>();
}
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
        .map(|&[x, y]| [x * f64::MAX, y * f64::MAX])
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
    for (x, y, n, error) in [
        (
            vec![1.0],
            vec![],
            1,
            BatchError::LengthMismatch {
                argument: "y",
                expected: 1,
                found: 0,
            },
        ),
        (
            vec![],
            vec![],
            2,
            BatchError::LengthMismatch {
                argument: "out",
                expected: 2,
                found: 1,
            },
        ),
        (
            vec![1.0],
            vec![1.0],
            0,
            BatchError::VertexLayout {
                len: 1,
                polygons: 0,
            },
        ),
        (
            vec![1.0; 3],
            vec![1.0; 3],
            2,
            BatchError::VertexLayout {
                len: 3,
                polygons: 2,
            },
        ),
    ] {
        let mut out = vec![
            sentinel;
            if n == 0 {
                0
            } else if n == 2 && x.len() == 3 {
                2
            } else {
                1
            }
        ];
        assert_eq!(polygon_batch(&x, &y, n, &mut out), Err(error));
        for s in &out {
            same(s, &sentinel);
        }
        assert!(!error.to_string().is_empty());
        let e: &dyn core::error::Error = &error;
        assert!(e.source().is_none());
    }
    for (h, count, error) in [
        (
            vec![],
            1,
            BatchError::LengthMismatch {
                argument: "height",
                expected: 1,
                found: 0,
            },
        ),
        (
            vec![1.0],
            2,
            BatchError::LengthMismatch {
                argument: "out",
                expected: 1,
                found: 2,
            },
        ),
    ] {
        let mut out = vec![sentinel; count];
        assert_eq!(rectangle_batch(&[1.0], &h, &mut out), Err(error));
        for s in &out {
            same(s, &sentinel);
        }
    }
}
#[test]
fn kernel_name() {
    assert_eq!(batch_kernel(), "scalar");
}
