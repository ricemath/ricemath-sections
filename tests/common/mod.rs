//! The fixture reader and the replay helpers, shared by every test file (`mod common;`).
//!
//! A shape test calls [`replay_sections`] once per float type with the item name of the
//! fixture and a closure `|p| Shape::new(p[0], p[1])?.section()` (the inputs of the row, in the
//! order of the signature, converted to `T`). The helper replays every row of that item in
//! `tests/fixtures/sections.tsv` (f64) or `sections_f32.tsv` (f32). [`replay_torsion`] and
//! [`replay_plastic`] do the same for `torsion*.tsv` and `plastic*.tsv` (the closure of
//! [`replay_plastic`] returns `[zpx, zpy, x_pna, y_pna]`). The checks (the rules
//! are in the fixture headers; `y` is the computed value, `o` the fixture value, `eps` the
//! machine epsilon of the type, `k` the tolerance factor of the row):
//!
//! - Route O: every field within its tolerance: area, ixx, iyy, polar, i1, rx, ry, r1, the
//!   distances `c_*`, the moduli `zx_*`, `zy_*`, `zpx`, `zpy`: `|y - o| <= k eps |o|`; `cx`:
//!   `k eps (|o| + c_left + c_right)`; `cy`: `k eps (|o| + c_bottom + c_top)`; `ixy`:
//!   `k eps polar`; `i2`: `k eps i1`; `r2`: `|y^2 - o^2| <= k eps r1^2`; `theta`: the difference
//!   reduced to `(-pi/2, pi/2]` is at most `k eps (1 + (i1 + i2) / (i1 - i2))`, and not
//!   compared when the fixture has `*` (equal principal moments). A plastic modulus `-` must
//!   be `None`.
//! - Error rows: the call returns exactly the error of the row (`InvalidInput:<name>`,
//!   `TooFewVertices`, `ZeroArea`, `OutOfRange`).
//! - Route P (properties of the result): `polar = ixx + iyy` and `i1 + i2 = ixx + iyy` within
//!   `k eps polar`, `i1 >= i2`, `theta` in `(-pi/2, pi/2]`, `rx^2 area = ixx`,
//!   `zx_top c_top = ixx` and the other moduli likewise within `k eps`; and the scale check:
//!   the same call with every length input times 2 (an area input times 4) gives every field
//!   times `2^p` (p = 2 for the area, 1 for positions, radii and distances, 4 for second
//!   moments, 3 for moduli, 0 for the angle) within `4 eps` of the scale of the field.
//!
//! The helper panics at the end with the list of every failed row.
//!
//! Consumers expose this support module so helpers shared with other test crates remain reachable.

use std::fs;
use std::path::PathBuf;

use ricemath_sections::{Error, Float, Section};

/// The fields of [`Section`], in the column order of the fixture.
pub const FIELDS: [&str; 24] = [
    "area",
    "cx",
    "cy",
    "ixx",
    "iyy",
    "ixy",
    "polar",
    "i1",
    "i2",
    "theta",
    "rx",
    "ry",
    "r1",
    "r2",
    "c_left",
    "c_right",
    "c_bottom",
    "c_top",
    "zx_bottom",
    "zx_top",
    "zy_left",
    "zy_right",
    "zpx",
    "zpy",
];

const POWER: [i32; 24] = [
    2, 1, 1, 4, 4, 4, 4, 4, 4, 0, 1, 1, 1, 1, 1, 1, 1, 1, 3, 3, 3, 3, 3, 3,
];

/// One data row of a fixture file: the shared columns and the value columns by name.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Shape or function name.
    pub item: String,
    /// Generator case name.
    pub case: String,
    /// Input values in signature order.
    pub params: Vec<f64>,
    /// Scaling rule for each input.
    pub mask: String,
    /// `None`: the call gives a value; else the expected error text.
    pub error: Option<String>,
    /// The value columns (`None` for `-` or `*`).
    pub values: Vec<Option<f64>>,
    /// True where the column is `*` (theta not compared).
    pub star: Vec<bool>,
    /// Fixture tolerance factor.
    pub k: f64,
}

fn required<T: Default>(value: Option<T>, context: &str) -> T {
    assert!(value.is_some(), "{context}");
    value.unwrap_or_default()
}

fn entry<T: Copy + Default>(values: &[T], index: usize) -> T {
    required(values.get(index).copied(), "fixture index out of bounds")
}

fn num(field: &str, line: &str) -> f64 {
    let value = field.parse();
    assert!(value.is_ok(), "bad number {field:?} in {line:?}: {value:?}");
    value.unwrap_or_default()
}

fn fixture_text(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path);
    assert!(text.is_ok(), "{}: {text:?}", path.display());
    text.unwrap_or_default()
}

/// The fixture file `base` (`sections`, `torsion` or `plastic`) of the type `T`.
#[must_use]
pub fn file_of<T: Float>(base: &str) -> String {
    if T::MANTISSA_DIGITS == 53 {
        format!("{base}.tsv")
    } else {
        format!("{base}_f32.tsv")
    }
}

/// Reads a fixture file of `tests/fixtures/` (lines starting with `#` are the header).
///
/// # Panics
/// Panics if fixture data is malformed or a replay check fails.
#[must_use]
pub fn read_rows(name: &str, columns: &[&str]) -> Vec<Row> {
    let text = fixture_text(name);
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head: Vec<&str> = required(lines.next(), "column line").split('\t').collect();
    assert_eq!(
        required(head.get(..5), "header columns"),
        ["item", "case", "params", "mask", "error"],
        "{name}"
    );
    assert_eq!(
        required(head.get(5..head.len() - 1), "value columns"),
        columns,
        "{name}: value columns"
    );
    assert_eq!(entry(&head, head.len() - 1), "k", "{name}");
    lines
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), head.len(), "{name}: bad row {line:?}");
            let params = if entry(&f, 2) == "-" {
                Vec::new()
            } else {
                entry(&f, 2).split(',').map(|p| num(p, line)).collect()
            };
            let vals = required(f.get(5..f.len() - 1), "row values");
            Row {
                item: entry(&f, 0).to_string(),
                case: entry(&f, 1).to_string(),
                params,
                mask: entry(&f, 3).to_string(),
                error: (entry(&f, 4) != "-").then(|| entry(&f, 4).to_string()),
                values: vals
                    .iter()
                    .map(|v| (*v != "-" && *v != "*").then(|| num(v, line)))
                    .collect(),
                star: vals.iter().map(|v| *v == "*").collect(),
                k: if entry(&f, f.len() - 1) == "-" {
                    0.0
                } else {
                    num(entry(&f, f.len() - 1), line)
                },
            }
        })
        .collect()
}

/// The rows of `item` in the fixture file `base` of the type `T`.
///
/// # Panics
/// Panics if fixture data is malformed or a replay check fails.
#[must_use]
pub fn rows_of<T: Float>(base: &str, columns: &[&str], item: &str) -> Vec<Row> {
    let file = file_of::<T>(base);
    let rows: Vec<Row> = read_rows(&file, columns)
        .into_iter()
        .filter(|r| r.item == item)
        .collect();
    assert!(!rows.is_empty(), "{file}: no rows for {item}");
    rows
}

/// The text of an error, as the fixture writes it.
#[must_use]
pub fn error_text(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::TooFewVertices { .. } => "TooFewVertices".to_string(),
        Error::ZeroArea => "ZeroArea".to_string(),
        Error::OutOfRange { .. } => "OutOfRange".to_string(),
        other => format!("{other:?}"),
    }
}

/// The result of a replay.
#[derive(Debug, Default)]
pub struct Report {
    /// Rows replayed.
    pub rows: usize,
    /// Rows that must give an error.
    pub error_rows: usize,
    /// The largest route O error, in units of `k eps scale` (at most 1 when the rows pass).
    pub max_ratio: f64,
}

fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// True when an error ratio is over its tolerance, or is not a number.
fn over(ratio: f64) -> bool {
    ratio.is_nan() || ratio > 1.0
}

/// The inputs of a row as `T`, each length times `s` (an area times `s^2`).
#[must_use]
pub fn params<T: Float>(row: &Row, s: f64) -> Vec<T> {
    row.params
        .iter()
        .zip(row.mask.chars().chain(core::iter::repeat('-')))
        .map(|(v, m)| match m {
            'L' => T::from_f64(v * s),
            'Q' => T::from_f64(v * s * s),
            _ => T::from_f64(*v),
        })
        .collect()
}

/// The fields of a section as `f64`, in the order of [`FIELDS`].
#[must_use]
pub fn fields<T: Float>(s: &Section<T>) -> [Option<f64>; 24] {
    let v = |x: T| Some(x.to_f64());
    [
        v(s.area),
        v(s.cx),
        v(s.cy),
        v(s.ixx),
        v(s.iyy),
        v(s.ixy),
        v(s.polar),
        v(s.i1),
        v(s.i2),
        v(s.theta),
        v(s.rx),
        v(s.ry),
        v(s.r1),
        v(s.r2),
        v(s.c_left),
        v(s.c_right),
        v(s.c_bottom),
        v(s.c_top),
        v(s.zx_bottom),
        v(s.zx_top),
        v(s.zy_left),
        v(s.zy_right),
        s.zpx.map(T::to_f64),
        s.zpy.map(T::to_f64),
    ]
}

fn wrap(d: f64) -> f64 {
    let pi = core::f64::consts::PI;
    d - pi * (d / pi).round()
}

/// The check scale of each field (route O), from the fixture values `o`.
fn scales(o: &[Option<f64>]) -> [f64; 24] {
    let g = |i: usize| entry(o, i).unwrap_or(0.0);
    let mut s = [0.0; 24];
    for (scale, v) in s.iter_mut().zip(o) {
        *scale = v.unwrap_or(0.0).abs();
    }
    s[1] = g(1).abs() + g(14) + g(15);
    s[2] = g(2).abs() + g(16) + g(17);
    s[5] = g(6);
    s[8] = g(7);
    s
}

fn theta_scale(o: &[Option<f64>]) -> f64 {
    let (i1, i2) = (entry(o, 7).unwrap_or(0.0), entry(o, 8).unwrap_or(0.0));
    1.0 + (i1 + i2) / (i1 - i2)
}

fn check_section(
    at: &str,
    row: &Row,
    y: &[Option<f64>; 24],
    e: f64,
    failures: &mut Vec<String>,
) -> f64 {
    let o = &row.values;
    let sc = scales(o);
    let k = row.k;
    let mut worst = 0.0_f64;
    for (i, name) in FIELDS.iter().enumerate() {
        let (yv, ov) = (entry(y, i), entry(o, i));
        if i == 9 {
            if entry(&row.star, i) {
                continue;
            }
            let (Some(yv), Some(ov)) = (yv, ov) else {
                failures.push(format!("{at}: theta missing"));
                continue;
            };
            let r = wrap(yv - ov).abs() / (k * e * theta_scale(o));
            worst = worst.max(r);
            if over(r) {
                failures.push(format!("{at}: O: theta {yv:e} vs {ov:e}"));
            }
            continue;
        }
        if i == 13 {
            let (yv, ov) = (yv.unwrap_or(f64::NAN), ov.unwrap_or(0.0));
            let r1 = entry(o, 12).unwrap_or(0.0);
            let r = (yv * yv - ov * ov).abs() / (k * e * r1 * r1);
            worst = worst.max(r);
            if over(r) {
                failures.push(format!("{at}: O: r2 {yv:e} vs {ov:e}"));
            }
            continue;
        }
        match (yv, ov) {
            (None, None) => {}
            (Some(yv), Some(ov)) => {
                let tol = k * e * entry(&sc, i);
                let r = if tol > 0.0 {
                    (yv - ov).abs() / tol
                } else if yv.partial_cmp(&ov) == Some(core::cmp::Ordering::Equal) {
                    0.0
                } else {
                    f64::INFINITY
                };
                worst = worst.max(r);
                if over(r) {
                    failures.push(format!(
                        "{at}: O: {name} = {yv:e}, fixture {ov:e} ({r:.1} times the tolerance, k = {k})"
                    ));
                }
            }
            (yv, ov) => failures.push(format!("{at}: O: {name} is {yv:?}, fixture {ov:?}")),
        }
    }
    worst
}

fn get(y: &[Option<f64>; 24], i: usize) -> f64 {
    entry(y, i).unwrap_or(f64::NAN)
}

fn check_relations(at: &str, row: &Row, y: &[Option<f64>; 24], e: f64, f: &mut Vec<String>) {
    let tol = row.k * e;
    let (area, ixx, iyy, polar) = (get(y, 0), get(y, 3), get(y, 4), get(y, 6));
    let (i1, i2, theta) = (get(y, 7), get(y, 8), get(y, 9));
    let half_pi = core::f64::consts::FRAC_PI_2;
    let mut rel = |what: &str, a: f64, b: f64, scale: f64| {
        if over((a - b).abs() / (tol * scale)) {
            f.push(format!("{at}: P: {what}: {a:e} vs {b:e}"));
        }
    };
    rel("polar = ixx + iyy", polar, ixx + iyy, polar);
    rel("i1 + i2 = ixx + iyy", i1 + i2, ixx + iyy, polar);
    rel("rx^2 area = ixx", get(y, 10).powi(2) * area, ixx, ixx);
    rel("ry^2 area = iyy", get(y, 11).powi(2) * area, iyy, iyy);
    rel("zx_top c_top = ixx", get(y, 19) * get(y, 17), ixx, ixx);
    rel(
        "zx_bottom c_bottom = ixx",
        get(y, 18) * get(y, 16),
        ixx,
        ixx,
    );
    rel("zy_left c_left = iyy", get(y, 20) * get(y, 14), iyy, iyy);
    rel("zy_right c_right = iyy", get(y, 21) * get(y, 15), iyy, iyy);
    if i1.is_nan() || i2.is_nan() || i1 < i2 {
        f.push(format!("{at}: P: i1 {i1:e} < i2 {i2:e}"));
    }
    if theta.is_nan() || theta <= -half_pi - 4.0 * e || theta > half_pi + 4.0 * e {
        f.push(format!("{at}: P: theta {theta} outside (-pi/2, pi/2]"));
    }
}

fn check_scaled(
    at: &str,
    row: &Row,
    y: &[Option<f64>; 24],
    y2: &[Option<f64>; 24],
    e: f64,
    failures: &mut Vec<String>,
) {
    let sc = scales(&row.values);
    for (i, name) in FIELDS.iter().enumerate() {
        if i == 9 && entry(&row.star, i) {
            continue;
        }
        let factor = 2.0_f64.powi(entry(&POWER, i));
        match (entry(y, i), entry(y2, i)) {
            (None, None) => {}
            (Some(a), Some(b)) => {
                let scale = if i == 9 {
                    theta_scale(&row.values)
                } else if i == 13 {
                    entry(&row.values, 12).unwrap_or(0.0)
                } else {
                    entry(&sc, i)
                };
                if over((b - factor * a).abs() / (4.0 * e * factor * scale)) {
                    failures.push(format!(
                        "{at}: P: scale check of {name}: {b:e} vs 2^{} * {a:e}",
                        entry(&POWER, i)
                    ));
                }
            }
            (a, b) => failures.push(format!("{at}: P: scale check of {name}: {a:?} vs {b:?}")),
        }
    }
}

fn check_error<V: core::fmt::Debug>(
    at: &str,
    row: &Row,
    result: &Result<V, Error>,
    f: &mut Vec<String>,
) -> bool {
    let Some(want) = &row.error else {
        return false;
    };
    match result {
        Err(err) if &error_text(err) == want => {}
        other => f.push(format!("{at}: expected {want}, got {other:?}")),
    }
    true
}

fn finish_report(file: &str, failures: &[String], report: Report) -> Report {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}

/// Replays every row of `item` in the sections fixture file of `T` through `f`.
///
/// # Panics
/// Panics if fixture data is malformed or a replay check fails.
pub fn replay_sections<T: Float, F: Fn(&[T]) -> Result<Section<T>, Error>>(
    item: &str,
    f: F,
) -> Report {
    let file = file_of::<T>("sections");
    let rows = rows_of::<T>("sections", &FIELDS, item);
    let e = eps::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for row in &rows {
        report.rows += 1;
        let at = format!("{} {:?}", row.case, row.params);
        let result = f(&params::<T>(row, 1.0));
        if check_error(&at, row, &result, &mut failures) {
            report.error_rows += 1;
            continue;
        }
        let s = match result {
            Ok(s) => s,
            Err(err) => {
                failures.push(format!("{at}: error {err}"));
                continue;
            }
        };
        let y = fields(&s);
        let r = check_section(&at, row, &y, e, &mut failures);
        report.max_ratio = report.max_ratio.max(r);
        check_relations(&at, row, &y, e, &mut failures);
        match f(&params::<T>(row, 2.0)) {
            Ok(s2) => check_scaled(&at, row, &y, &fields(&s2), e, &mut failures),
            Err(err) => failures.push(format!("{at}: P: scaled inputs give {err}")),
        }
    }
    finish_report(&file, &failures, report)
}

/// The value columns of the torsion files.
pub const TORSION: [&str; 1] = ["j"];

/// Replays every row of `item` in the torsion fixture file of `T` through `f`
/// (`|y - j| <= k eps j`, the error rows, and the scale check: `j` times 16).
///
/// # Panics
/// Panics if fixture data is malformed or a replay check fails.
pub fn replay_torsion<T: Float, F: Fn(&[T]) -> Result<T, Error>>(item: &str, f: F) -> Report {
    let file = file_of::<T>("torsion");
    let rows = rows_of::<T>("torsion", &TORSION, item);
    let e = eps::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for row in &rows {
        report.rows += 1;
        let at = format!("{} {:?}", row.case, row.params);
        let result = f(&params::<T>(row, 1.0));
        if check_error(&at, row, &result, &mut failures) {
            report.error_rows += 1;
            continue;
        }
        let o = required(entry(&row.values, 0), "value");
        match result {
            Ok(y) => {
                let y = y.to_f64();
                let r = (y - o).abs() / (row.k * e * o);
                report.max_ratio = report.max_ratio.max(r);
                if over(r) {
                    failures.push(format!("{at}: O: j = {y:e}, fixture {o:e} (k = {})", row.k));
                }
                match f(&params::<T>(row, 2.0)) {
                    Ok(y2) if (y2.to_f64() - 16.0 * y).abs() <= 4.0 * e * 16.0 * o => {}
                    other => failures.push(format!("{at}: P: scale check gives {other:?}")),
                }
            }
            Err(err) => failures.push(format!("{at}: error {err}")),
        }
    }
    finish_report(&file, &failures, report)
}

/// The value columns of the plastic files.
pub const PLASTIC: [&str; 6] = ["zpx", "zpy", "x_pna", "y_pna", "x_scale", "y_scale"];

/// Replays every row of `item` in the plastic fixture file of `T` through `f`, which returns
/// `[zpx, zpy, x_pna, y_pna]` (`zpx`, `zpy`: `|y - o| <= k eps |o|`; `x_pna`, `y_pna`:
/// `|y - o| <= k eps scale`; the error rows; the scale check: moduli times 8, axes times 2).
///
/// # Panics
/// Panics if fixture data is malformed or a replay check fails.
pub fn replay_plastic<T: Float, F: Fn(&[T]) -> Result<[T; 4], Error>>(item: &str, f: F) -> Report {
    let file = file_of::<T>("plastic");
    let rows = rows_of::<T>("plastic", &PLASTIC, item);
    let e = eps::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for row in &rows {
        report.rows += 1;
        let at = format!("{} {:?}", row.case, row.params);
        let result = f(&params::<T>(row, 1.0));
        if check_error(&at, row, &result, &mut failures) {
            report.error_rows += 1;
            continue;
        }
        let o: Vec<f64> = row.values.iter().map(|v| required(*v, "value")).collect();
        let scale = [
            entry(&o, 0).abs(),
            entry(&o, 1).abs(),
            entry(&o, 4),
            entry(&o, 5),
        ];
        let y = match result {
            Ok(p) => p.map(T::to_f64),
            Err(err) => {
                failures.push(format!("{at}: error {err}"));
                continue;
            }
        };
        for (i, name) in PLASTIC.iter().take(4).enumerate() {
            let r = (entry(&y, i) - entry(&o, i)).abs() / (row.k * e * entry(&scale, i));
            report.max_ratio = report.max_ratio.max(r);
            if over(r) {
                failures.push(format!(
                    "{at}: O: {name} = {:e}, fixture {:e} ({r:.1} times the tolerance, k = {})",
                    entry(&y, i),
                    entry(&o, i),
                    row.k
                ));
            }
        }
        match f(&params::<T>(row, 2.0)) {
            Ok(p2) => {
                let y2 = p2.map(T::to_f64);
                for (i, name) in PLASTIC.iter().take(4).enumerate() {
                    let factor = if i < 2 { 8.0 } else { 2.0 };
                    if over(
                        (entry(&y2, i) - factor * entry(&y, i)).abs()
                            / (4.0 * row.k * e * factor * entry(&scale, i)),
                    ) {
                        failures.push(format!("{at}: P: scale check of {name}"));
                    }
                }
            }
            Err(err) => failures.push(format!("{at}: P: scaled inputs give {err}")),
        }
    }
    finish_report(&file, &failures, report)
}

/// Pairs of a flat slice: `[x0, y0, x1, y1, ...]` to `[[x0, y0], [x1, y1], ...]` (vertices or
/// `[length, thickness]` segments).
///
/// # Panics
/// Panics if fixture data is malformed or a replay check fails.
#[must_use]
pub fn pairs<T: Float>(p: &[T]) -> Vec<[T; 2]> {
    p.chunks(2)
        .map(|c| {
            assert_eq!(c.len(), 2, "incomplete fixture pair");
            [
                *c.first().unwrap_or(&T::ZERO),
                *c.get(1).unwrap_or(&T::ZERO),
            ]
        })
        .collect()
}
