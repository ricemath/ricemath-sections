//! The Rust blocks of the documentation pages, one test per block.
//!
//! Tolerances are `k EPS` times the scale of the field, with k one of the route P eps factors
//! 4, 8, 16, 64 (SVERIF D7.3). The `*_block_N` tests are exempt: each is a copy of a block of
//! docs/guide (whitespace aside, checked by `guide_rust_blocks_match_their_executable_tests`),
//! so its absolute 1e-12 is the text of the guide page; see `guide_block_bounds_in_eps`.

/// The machine epsilon of f64.
const EPS: f64 = f64::EPSILON;

#[test]
fn readme_moment_of_inertia_of_an_i_beam_section() -> Result<(), ricemath_sections::Error> {
    use ricemath_sections::{IShape, Shape};
    // Depth 10, flange width 6, flange thickness 1, web thickness 0.5 (one length unit).
    let s = IShape::symmetric(10.0_f64, 6.0, 1.0, 0.5)?.section()?;
    assert!((s.area - 16.0).abs() <= 8.0 * EPS * 16.0); // L^2
    assert!((s.ixx - 3184.0 / 12.0).abs() <= 16.0 * EPS * s.ixx); // L^4
    assert!((s.zx_top - s.ixx / 5.0).abs() <= 16.0 * EPS * s.zx_top); // L^3
    assert!(s.zpx.is_some_and(|z| (z - 62.0).abs() <= 16.0 * EPS * 62.0)); // L^3
    Ok(())
}

#[test]
fn readme_handle_invalid_dimensions_and_other_errors() {
    use ricemath_sections::{Error, Rectangle, Shape, polygon};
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
    let source: String = std::fs::read_to_string(root.join("tests/doc_examples.rs"))?
        .split_whitespace()
        .collect();
    let mut pages = 0;
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        if path.file_name().is_some_and(|name| name == "index.md") {
            continue;
        }
        pages += 1;
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or("page name")?;
        let text = std::fs::read_to_string(&path)?;
        let mut blocks = 0;
        for block in text.split("```rust\n").skip(1) {
            blocks += 1;
            let (code, _) = block.split_once("```").ok_or("unclosed Rust block")?;
            let name = format!("fn {}_block_{blocks}()", stem.replace('-', "_"));
            let runnable = code.replace("fn main()", &name);
            let compact: String = runnable.split_whitespace().collect();
            assert!(source.contains(&compact), "unmatched example: {stem}");
        }
        assert!(blocks > 0, "guide needs a runnable example: {stem}");
    }
    assert!(pages > 0, "no task guides checked");
    Ok(())
}

// Reason for the absolute 1e-12 below: this body is the verbatim block of the guide page
// (the guide check needs an identical copy), and the page is not a file of this test. At the
// sizes here (1 to 100) 1e-12 is a wider limit than 64 eps; `guide_block_bounds_in_eps` checks
// the same values within route P eps factors.
#[test]
fn area_centroid_and_moment_of_inertia_of_standard_shapes_block_1()
-> Result<(), ricemath_sections::Error> {
    use ricemath_sections::{Rectangle, Shape};
    let (width, height) = (4.0_f64, 2.0); // mm
    let s = Rectangle::new(width, height)?.section()?;
    println!("A={} mm², centroid=({}, {}) mm", s.area, s.cx, s.cy);
    println!("Ixx={} mm⁴, Iyy={} mm⁴", s.ixx, s.iyy);
    assert!((s.ixx - width * height.powi(3) / 12.0).abs() < 1e-12);
    Ok(())
}

// Reason for the absolute 1e-12 below: this body is the verbatim block of the guide page
// (the guide check needs an identical copy), and the page is not a file of this test. At the
// sizes here (1 to 100) 1e-12 is a wider limit than 64 eps; `guide_block_bounds_in_eps` checks
// the same values within route P eps factors.
#[test]
fn moment_of_inertia_of_polygons_and_composite_sections_block_1()
-> Result<(), ricemath_sections::Error> {
    use ricemath_sections::{Composite, Rectangle, Shape, polygon};
    let outline = [[0.0_f64, 0.0], [6.0, 0.0], [6.0, 4.0], [0.0, 4.0]]; // mm
    let outer = polygon(&outline)?;
    let hole = Rectangle::new(2.0, 2.0)?.section()?; // mm
    let mut parts = Composite::new();
    parts.add(&outer, 0.0, 0.0, 0.0, 1.0)?;
    parts.add(&hole, 2.0, 1.0, 0.0, -1.0)?; // dx, dy in mm; angle in radians
    let s = parts.section()?;
    println!(
        "A={} mm², centroid=({}, {}) mm, Ixx={} mm⁴",
        s.area, s.cx, s.cy, s.ixx
    );
    assert!((s.area - (outer.area - hole.area)).abs() < 1e-12);
    assert!((s.ixx - (outer.ixx - hole.ixx)).abs() < 1e-12);
    Ok(())
}

// Reason for the absolute 1e-12 below: this body is the verbatim block of the guide page
// (the guide check needs an identical copy), and the page is not a file of this test. At the
// sizes here (1 to 100) 1e-12 is a wider limit than 64 eps; `guide_block_bounds_in_eps` checks
// the same values within route P eps factors.
#[test]
fn principal_axes_and_parallel_axis_theorem_block_1() -> Result<(), ricemath_sections::Error> {
    use ricemath_sections::{Moments, Rectangle, Shape, principal, rotate, shift};
    let s = Rectangle::new(4.0_f64, 2.0)?.section()?; // mm
    let m = Moments {
        ixx: s.ixx,
        iyy: s.iyy,
        ixy: s.ixy,
    };
    let moved = shift(m, s.area, 0.0, 3.0); // centroid 3 mm above new x axis
    let p = principal(m);
    let aligned = rotate(m, p.theta);
    println!(
        "Shifted Ixx={} mm⁴; I1={}, I2={} mm⁴; angle={} rad",
        moved.ixx, p.i1, p.i2, p.theta
    );
    assert!((moved.ixx - (m.ixx + s.area * 3.0 * 3.0)).abs() < 1e-12);
    assert!(aligned.ixy.abs() < 1e-12);
    Ok(())
}

// Reason for the absolute 1e-12 below: this body is the verbatim block of the guide page
// (the guide check needs an identical copy), and the page is not a file of this test. At the
// sizes here (1 to 100) 1e-12 is a wider limit than 64 eps; `guide_block_bounds_in_eps` checks
// the same values within route P eps factors.
#[test]
fn section_modulus_and_plastic_section_modulus_block_1() -> Result<(), ricemath_sections::Error> {
    use ricemath_sections::{Rectangle, Shape, polygon_plastic};
    let s = Rectangle::new(4.0_f64, 2.0)?.section()?; // mm
    let vertices = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]];
    let p = polygon_plastic(&vertices)?;
    println!("Elastic top={} mm³, plastic x={:?} mm³", s.zx_top, s.zpx);
    println!("PNA=({}, {}) mm, Zpx={} mm³", p.x_pna, p.y_pna, p.zpx);
    assert!(s.zpx.is_some_and(|z| (z - p.zpx).abs() < 1e-12));
    assert!((p.y_pna - s.cy).abs() < 1e-12);
    Ok(())
}

// Reason for the absolute 1e-12 below: this body is the verbatim block of the guide page
// (the guide check needs an identical copy), and the page is not a file of this test. At the
// sizes here (1 to 100) 1e-12 is a wider limit than 64 eps; `guide_block_bounds_in_eps` checks
// the same values within route P eps factors.
#[test]
fn st_venant_torsion_constant_block_1() -> Result<(), ricemath_sections::Error> {
    use ricemath_sections::{torsion_rectangle, torsion_thin_wall_closed};
    let j = torsion_rectangle(4.0_f64, 2.0)?; // solid rectangle, mm
    let segments = [[4.0_f64, 0.01], [2.0, 0.01], [4.0, 0.01], [2.0, 0.01]];
    let tube = torsion_thin_wall_closed(4.0 * 2.0, &segments)?; // mid-line area, mm²
    println!("Rectangle J={j} mm⁴; thin tube J={tube} mm⁴");
    assert!(j > 0.0);
    assert!((j - torsion_rectangle(2.0, 4.0)?).abs() < 1e-12);
    assert!((tube - 4.0 * 8.0 * 8.0 / (12.0 / 0.01)).abs() < 1e-12);
    Ok(())
}

#[test]
fn readme_task_groups_have_indexed_guides() -> Result<(), Box<dyn core::error::Error>> {
    // Given README task groups, when the index is read, then every group has a linked guide.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md"))?;
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let groups = readme
        .split_once("## What you can calculate\n")
        .ok_or("missing computation groups")?
        .1
        .split("\n## ")
        .next()
        .ok_or("missing groups")?;
    let mut count = 0;
    for link in groups.split("](docs/guide/").skip(1) {
        let (page, _) = link.split_once(')').ok_or("unclosed guide link")?;
        assert!(root.join("docs/guide").join(page).is_file(), "{page}");
        assert!(index.contains(&format!("]({page})")), "unindexed: {page}");
        count += 1;
    }
    assert!(count > 0, "no README task groups checked");
    let questions = index
        .split_once("## Which function do I need?\n")
        .ok_or("missing question map")?
        .1;
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md")
            && path.file_name().is_some_and(|name| name != "index.md")
        {
            let name = path
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or("page name")?;
            assert!(
                questions.contains(&format!("]({name})")),
                "unmapped: {name}"
            );
        }
    }
    Ok(())
}

#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    // Given README and guide links, when resolved relative to each page, then targets exist.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        for link in text.split("](").skip(1) {
            let (target, _) = link.split_once(')').ok_or("unclosed Markdown link")?;
            assert!(!target.contains("://"), "non-repository link: {target}");
            let (file, fragment) = target.split_once('#').unwrap_or((target, ""));
            let path = if file.is_empty() {
                page.clone()
            } else {
                page.parent().ok_or("page directory")?.join(file)
            };
            assert!(path.is_file(), "{}: missing {target}", page.display());
            if !fragment.is_empty() {
                let linked = std::fs::read_to_string(path)?;
                let found = linked
                    .lines()
                    .filter(|line| line.starts_with('#'))
                    .any(|line| {
                        let anchor: String = line
                            .trim_start_matches('#')
                            .trim()
                            .to_lowercase()
                            .chars()
                            .filter_map(|c| {
                                if c == ' ' {
                                    Some('-')
                                } else if c.is_alphanumeric() || c == '-' || c == '_' {
                                    Some(c)
                                } else {
                                    None
                                }
                            })
                            .collect();
                        anchor == fragment
                    });
                assert!(found, "{}: missing anchor {target}", page.display());
            }
        }
    }
    Ok(())
}

/// D7.3: the values of the guide blocks above, within route P eps factors (4, 8, 16) times
/// the scale of the field.
#[test]
fn guide_block_bounds_in_eps() -> Result<(), ricemath_sections::Error> {
    use ricemath_sections::{
        Composite, Moments, Rectangle, Shape, polygon, polygon_plastic, principal, rotate, shift,
        torsion_rectangle, torsion_thin_wall_closed,
    };
    let s = Rectangle::new(4.0_f64, 2.0)?.section()?;
    assert!((s.ixx - 4.0 * 2.0_f64.powi(3) / 12.0).abs() <= 4.0 * EPS * s.ixx);
    let outer = polygon(&[[0.0_f64, 0.0], [6.0, 0.0], [6.0, 4.0], [0.0, 4.0]])?;
    let hole = Rectangle::new(2.0, 2.0)?.section()?;
    let mut parts = Composite::new();
    parts.add(&outer, 0.0, 0.0, 0.0, 1.0)?;
    parts.add(&hole, 2.0, 1.0, 0.0, -1.0)?;
    let c = parts.section()?;
    assert!((c.area - (outer.area - hole.area)).abs() <= 16.0 * EPS * outer.area);
    assert!((c.ixx - (outer.ixx - hole.ixx)).abs() <= 16.0 * EPS * outer.ixx);
    let m = Moments {
        ixx: s.ixx,
        iyy: s.iyy,
        ixy: s.ixy,
    };
    let moved = shift(m, s.area, 0.0, 3.0);
    assert!((moved.ixx - (m.ixx + s.area * 9.0)).abs() <= 8.0 * EPS * moved.ixx);
    assert!(rotate(m, principal(m).theta).ixy.abs() <= 16.0 * EPS * (m.ixx + m.iyy));
    let p = polygon_plastic(&[[0.0_f64, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]])?;
    assert!(
        s.zpx
            .is_some_and(|z| (z - p.zpx).abs() <= 16.0 * EPS * p.zpx)
    );
    assert!((p.y_pna - s.cy).abs() <= 16.0 * EPS * s.c_top);
    let j = torsion_rectangle(4.0_f64, 2.0)?;
    assert!((j - torsion_rectangle(2.0, 4.0)?).abs() <= 16.0 * EPS * j);
    let segments = [[4.0_f64, 0.01], [2.0, 0.01], [4.0, 0.01], [2.0, 0.01]];
    let tube = torsion_thin_wall_closed(8.0, &segments)?;
    assert!((tube - 4.0 * 8.0 * 8.0 / (12.0 / 0.01)).abs() <= 16.0 * EPS * tube);
    Ok(())
}
