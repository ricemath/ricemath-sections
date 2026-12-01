//! The Rust blocks of the documentation pages, one test per block.

use ricemath_sections::{Error, IShape, Rectangle, Shape, polygon};

#[test]
fn readme_moment_of_inertia_of_an_i_beam_section() -> Result<(), Error> {
    // Depth 10, flange width 6, flange thickness 1, web thickness 0.5 (one length unit).
    let s = IShape::symmetric(10.0_f64, 6.0, 1.0, 0.5)?.section()?;
    assert!((s.area - 16.0).abs() < 1e-12); // L^2
    assert!((s.ixx - 3184.0 / 12.0).abs() < 1e-9); // L^4
    assert!((s.zx_top - s.ixx / 5.0).abs() < 1e-9); // L^3
    assert!(s.zpx.is_some_and(|z| (z - 62.0).abs() < 1e-9)); // L^3
    Ok(())
}

#[test]
fn readme_handle_invalid_dimensions_and_other_errors() {
    let bad = Rectangle::new(-1.0_f64, 2.0);
    assert!(matches!(
        bad,
        Err(Error::InvalidInput { name: "width", .. })
    ));
    let two = polygon(&[[0.0_f64, 0.0], [1.0, 0.0]]);
    assert!(matches!(two, Err(Error::TooFewVertices { count: 2 })));
    let line = polygon(&[[0.0_f64, 0.0], [1.0, 0.0], [2.0, 0.0]]);
    assert!(matches!(line, Err(Error::ZeroArea)));
    let huge = Rectangle::new(1e30_f32, 1e30).and_then(|r| r.section());
    assert!(matches!(huge, Err(Error::OutOfRange { .. })));
}

#[test]
fn guide_rust_blocks_match_their_executable_tests() -> Result<(), Box<dyn core::error::Error>> {
    // Given the guide pages, when Rust blocks are read, then each has an identical test.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = std::fs::read_to_string(root.join("tests/doc_examples.rs"))?;
    let mut pages = 0;
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        pages += 1;
        let stem = path.file_stem().and_then(|s| s.to_str()).ok_or("page name")?;
        let text = std::fs::read_to_string(&path)?;
        let mut blocks = 0;
        for block in text.split("```rust\n").skip(1) {
            blocks += 1;
            let (code, _) = block.split_once("```").ok_or("unclosed Rust block")?;
            let name = format!("fn {}_block_{blocks}()", stem.replace('-', "_"));
            let test = code.replace("fn main()", &name);
            assert!(source.contains(test.trim()), "unmatched example: {stem}");
        }
        assert!(blocks > 0, "guide needs a runnable example: {stem}");
    }
    assert!((4..=6).contains(&pages));
    Ok(())
}
