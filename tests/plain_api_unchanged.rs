//! Pins the plain (no uncertainty) API: each public Rust signature, each function of the C header, and
//! the result bits (f64 and f32) of each public scalar function at 3 points. A new function is allowed.
//! The data is `tests/data/plain_api.txt`. This test never writes it. To write it again, run:
//! `cargo test --offline --locked --test plain_api_write -- --ignored --nocapture`
mod plain_api;
use std::collections::BTreeMap;

fn pinned() -> Result<String, Box<dyn core::error::Error>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/plain_api.txt");
    Ok(std::fs::read_to_string(path)?)
}

#[test]
fn plain_signatures_and_results_are_unchanged() -> Result<(), Box<dyn core::error::Error>> {
    assert!(plain_api::line_count() > 200);
    let now: BTreeMap<String, String> = plain_api::render()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let (k, v) = plain_api::key_of(l);
            (k.to_string(), v.to_string())
        })
        .collect();
    let mut failures = Vec::new();
    let mut count = 0;
    for line in pinned()?.lines().filter(|l| !l.starts_with('#')) {
        count += 1;
        let (k, v) = plain_api::key_of(line);
        match now.get(k) {
            None => failures.push(format!("missing: {}", k.replace('\t', " "))),
            Some(w) if w != v => failures.push(format!("changed: {}", k.replace('\t', " "))),
            Some(_) => {}
        }
    }
    assert!(count > 200, "pinned data too short: {count}");
    assert!(
        failures.is_empty(),
        "plain API changed:\n{}",
        failures.join("\n")
    );
    Ok(())
}

#[test]
fn every_scalar_result_has_three_points_per_type() -> Result<(), Box<dyn core::error::Error>> {
    let mut seen: BTreeMap<(String, String), usize> = BTreeMap::new();
    for line in pinned()?.lines().filter(|l| l.starts_with("res\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        *seen
            .entry((f[1].to_string(), f[2].to_string()))
            .or_default() += 1;
    }
    assert!(!seen.is_empty());
    for (k, n) in seen {
        assert!(n >= 3, "{k:?} has {n} points");
    }
    Ok(())
}

/// All ricemath libraries use one version of libm; another one makes two libraries unusable together.
#[test]
fn libm_version_is_exact() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let text = std::fs::read_to_string(path)?;
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .ok_or("no libm line in Cargo.toml")?;
    assert!(
        line.contains("\"=0.2.16\""),
        "libm must be exactly =0.2.16: {line}"
    );
    assert!(!line.contains("force-soft-floats"));
    Ok(())
}
