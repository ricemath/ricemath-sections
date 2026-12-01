//! Checks the benchmark report structure without running timings.
use std::fs;

#[test]
fn benchmark_report_has_all_measurements() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc = fs::read_to_string(root.join("docs/benchmarks.md"))?;
    assert!(doc.starts_with("# Benchmarks of the batch API\n"));
    assert!(doc.contains("cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\""));
    assert!(doc.lines().any(|line| line.starts_with("Machine: ")));
    assert!(doc.contains("| batch | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |"));
    let mut found = std::collections::BTreeSet::new();
    for line in doc
        .lines()
        .filter(|line| line.starts_with("| polygon |") || line.starts_with("| rectangle |"))
    {
        let cells: Vec<_> = line
            .split('|')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        assert_eq!(cells.len(), 7);
        let mut cells = cells.into_iter();
        let key = (
            cells.next().ok_or("batch")?,
            cells.next().ok_or("type")?,
            cells.next().ok_or("lanes")?,
        );
        assert!(found.insert(key), "duplicate benchmark row");
        for number in cells {
            let value: f64 = number.parse()?;
            assert!(value.is_finite() && value > 0.0);
        }
    }
    let mut expected = std::collections::BTreeSet::new();
    for batch in ["polygon", "rectangle"] {
        for ty in ["f64", "f32"] {
            for lanes in ["1000", "100000"] {
                expected.insert((batch, ty, lanes));
            }
        }
    }
    assert_eq!(found, expected);
    let harness = fs::read_to_string(root.join("benches/batch.rs"))?;
    for name in [
        "polygon_batch",
        "rectangle_batch",
        "RICEMATH_SECTIONS_BATCH_KERNEL",
    ] {
        assert!(harness.contains(name));
    }
    Ok(())
}
