//! The Rust blocks of the documentation pages, one test per block.
//!
//! Tolerances are `k EPS` times the scale of the field, with k one of the route P eps factors
//! 4, 8, 16, 64 (SVERIF D7.3). The `*_block_N` tests are exempt: each is a copy of a block of
//! docs/guide (whitespace aside, checked by `guide_rust_blocks_match_their_executable_tests`),
//! so its absolute 1e-12 is the text of the guide page; see `guide_block_bounds_in_eps`.

/// The start of each repository link in README.md.
const BASE: &str = "https://github.com/ricemath/ricemath-sections/blob/main/";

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
        .split_once("### What you can calculate\n")
        .ok_or("missing computation groups")?
        .1
        .split("\n## ")
        .next()
        .ok_or("missing groups")?;
    let mut count = 0;
    for link in groups
        .split("](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/")
        .skip(1)
    {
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
            // README links are absolute: a repository link is resolved from the root.
            let is_readme = page.file_name().is_some_and(|n| n == "README.md");
            if is_readme && target.starts_with("https://") && !target.starts_with(BASE) {
                continue;
            }
            assert!(
                is_readme || !target.contains("://"),
                "non-repository link: {target}"
            );
            let local = target.strip_prefix(BASE).unwrap_or(target);
            let (file, fragment) = local.split_once('#').unwrap_or((local, ""));
            let path = if file.is_empty() {
                page.clone()
            } else if target.starts_with(BASE) {
                root.join(file)
            } else {
                page.parent().ok_or("page directory")?.join(file)
            };
            assert!(path.is_file(), "{}: missing {target}", page.display());
            // The fixed Languages line links to anchors of a page that the page check owns.
            if !fragment.is_empty() && !(is_readme && !file.is_empty()) {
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

// ---- README function examples (generated from the blocks of README.md) ----

/// Compare the printed result of an example with the text block that README.md shows for it.
fn check_example(name: &str, printed: &str) -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md"))?;
    let heading = format!("\n### `{name}`\n");
    let section = readme.split_once(&heading).ok_or("no section")?.1;
    let section = section.split("\n### ").next().ok_or("no end")?;
    let after = section
        .split_once("```rust\n")
        .ok_or("no example")?
        .1
        .split_once("```text\n")
        .ok_or("no printed result")?
        .1;
    let shown: Vec<&str> = after
        .split("```")
        .next()
        .ok_or("no end of result")?
        .trim_end()
        .lines()
        .map(str::trim_start)
        .collect();
    let got: Vec<&str> = printed.lines().collect();
    assert_eq!(shown, got, "printed result of {name}");
    Ok(())
}

#[test]
fn readme_function_examples_are_tested_copies() -> Result<(), Box<dyn std::error::Error>> {
    // Given the README function examples, when the test source is read, then each has a copy.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md"))?;
    let source: String = std::fs::read_to_string(root.join("tests/doc_examples.rs"))?
        .split_whitespace()
        .collect();
    let functions = readme
        .split_once("\n## Functions\n")
        .ok_or("no Functions section")?
        .1
        .split("\n## Errors\n")
        .next()
        .ok_or("no end")?;
    let mut count = 0;
    for part in functions.split("- **Example:**").skip(1) {
        let code = part
            .split_once("```rust\n")
            .ok_or("no example block")?
            .1
            .split("```")
            .next()
            .ok_or("unclosed block")?;
        let compact: String = code.split_whitespace().collect();
        assert!(source.contains(&compact), "no tested copy of: {code}");
        count += 1;
    }
    assert_eq!(
        count,
        source.matches(concat!("fnreadme_", "example_")).count()
    );
    assert!(count > 70, "too few examples: {count}");
    Ok(())
}

#[test]
fn readme_example_shape_section() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Rectangle, Shape};

    let s = Rectangle::new(4.0_f64, 2.0)?.section()?;
    println!(
        "area {:.4}, ixx {:.4}, zx_top {:.4}",
        s.area, s.ixx, s.zx_top
    );
    check_example("Shape::section", &printed)
}

#[test]
fn readme_example_rectangle_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Rectangle, Shape};

    let s = Rectangle::new(4.0_f64, 2.0)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("Rectangle::new", &printed)
}

#[test]
fn readme_example_rectangle_width() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Rectangle;

    let shape = Rectangle::new(4.0_f64, 2.0)?;
    println!("{:?}", shape.width());
    check_example("Rectangle::width", &printed)
}

#[test]
fn readme_example_rectangle_height() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Rectangle;

    let shape = Rectangle::new(4.0_f64, 2.0)?;
    println!("{:?}", shape.height());
    check_example("Rectangle::height", &printed)
}

#[test]
fn readme_example_circle_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Circle, Shape};

    let s = Circle::new(10.0_f64)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("Circle::new", &printed)
}

#[test]
fn readme_example_circle_diameter() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Circle;

    let shape = Circle::new(10.0_f64)?;
    println!("{:?}", shape.diameter());
    check_example("Circle::diameter", &printed)
}

#[test]
fn readme_example_hollowcircle_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{HollowCircle, Shape};

    let s = HollowCircle::new(10.0_f64, 1.0)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("HollowCircle::new", &printed)
}

#[test]
fn readme_example_hollowcircle_diameter() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::HollowCircle;

    let shape = HollowCircle::new(10.0_f64, 1.0)?;
    println!("{:?}", shape.diameter());
    check_example("HollowCircle::diameter", &printed)
}

#[test]
fn readme_example_hollowcircle_thickness() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::HollowCircle;

    let shape = HollowCircle::new(10.0_f64, 1.0)?;
    println!("{:?}", shape.thickness());
    check_example("HollowCircle::thickness", &printed)
}

#[test]
fn readme_example_hollowrectangle_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{HollowRectangle, Shape};

    let s = HollowRectangle::new(10.0_f64, 6.0, 1.0)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("HollowRectangle::new", &printed)
}

#[test]
fn readme_example_hollowrectangle_rounded() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{HollowRectangle, Shape};

    let s = HollowRectangle::rounded(10.0_f64, 6.0, 1.0, 2.0)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("HollowRectangle::rounded", &printed)
}

#[test]
fn readme_example_ellipse_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Ellipse, Shape};

    let s = Ellipse::new(8.0_f64, 4.0)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("Ellipse::new", &printed)
}

#[test]
fn readme_example_hollowellipse_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{HollowEllipse, Shape};

    let s = HollowEllipse::new(8.0_f64, 4.0, 6.0, 2.0)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("HollowEllipse::new", &printed)
}

#[test]
fn readme_example_triangle_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Shape, Triangle};

    let s = Triangle::new(6.0_f64, 4.0, 1.0)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("Triangle::new", &printed)
}

#[test]
fn readme_example_trapezoid_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Shape, Trapezoid};

    let s = Trapezoid::new(8.0_f64, 4.0, 3.0)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("Trapezoid::new", &printed)
}

#[test]
fn readme_example_regularpolygon_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{RegularPolygon, Shape};

    let s = RegularPolygon::new(6, 2.0_f64)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("RegularPolygon::new", &printed)
}

#[test]
fn readme_example_circularsector_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{CircularSector, Shape};

    let s = CircularSector::new(5.0_f64, 1.0)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("CircularSector::new", &printed)
}

#[test]
fn readme_example_circularsector_annular() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{CircularSector, Shape};

    let s = CircularSector::annular(5.0_f64, 3.0, 1.0)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("CircularSector::annular", &printed)
}

#[test]
fn readme_example_circularsector_inner_radius() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::CircularSector;

    let shape = CircularSector::annular(5.0_f64, 3.0, 1.0)?;
    println!("{:?}", shape.inner_radius());
    check_example("CircularSector::inner_radius", &printed)
}

#[test]
fn readme_example_circularsector_radius() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::CircularSector;

    let shape = CircularSector::new(5.0_f64, 1.0)?;
    println!("{:?}", shape.radius());
    check_example("CircularSector::radius", &printed)
}

#[test]
fn readme_example_circularsector_half_angle() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::CircularSector;

    let shape = CircularSector::new(5.0_f64, 1.0)?;
    println!("{:?}", shape.half_angle());
    check_example("CircularSector::half_angle", &printed)
}

#[test]
fn readme_example_semicircle_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Semicircle, Shape};

    let s = Semicircle::new(10.0_f64)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("Semicircle::new", &printed)
}

#[test]
fn readme_example_semicircle_diameter() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Semicircle;

    let shape = Semicircle::new(10.0_f64)?;
    println!("{:?}", shape.diameter());
    check_example("Semicircle::diameter", &printed)
}

#[test]
fn readme_example_circularsegment_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{CircularSegment, Shape};

    let s = CircularSegment::new(5.0_f64, 1.0)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("CircularSegment::new", &printed)
}

#[test]
fn readme_example_circularsegment_radius() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::CircularSegment;

    let shape = CircularSegment::new(5.0_f64, 1.0)?;
    println!("{:?}", shape.radius());
    check_example("CircularSegment::radius", &printed)
}

#[test]
fn readme_example_circularsegment_half_angle() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::CircularSegment;

    let shape = CircularSegment::new(5.0_f64, 1.0)?;
    println!("{:?}", shape.half_angle());
    check_example("CircularSegment::half_angle", &printed)
}

#[test]
fn readme_example_ishape_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{IShape, Shape};

    let s = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("IShape::new", &printed)
}

#[test]
fn readme_example_ishape_symmetric() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{IShape, Shape};

    let s = IShape::symmetric(10.0_f64, 6.0, 1.0, 0.5)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("IShape::symmetric", &printed)
}

#[test]
fn readme_example_ishape_symmetric_filleted() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{IShape, Shape};

    let s = IShape::symmetric_filleted(10.0_f64, 6.0, 1.0, 0.5, 0.4)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("IShape::symmetric_filleted", &printed)
}

#[test]
fn readme_example_ishape_root_radius() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::IShape;

    let shape = IShape::symmetric_filleted(10.0_f64, 6.0, 1.0, 0.5, 0.4)?;
    println!("{:?}", shape.root_radius());
    check_example("IShape::root_radius", &printed)
}

#[test]
fn readme_example_ishape_depth() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::IShape;

    let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
    println!("{:?}", shape.depth());
    check_example("IShape::depth", &printed)
}

#[test]
fn readme_example_ishape_top_width() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::IShape;

    let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
    println!("{:?}", shape.top_width());
    check_example("IShape::top_width", &printed)
}

#[test]
fn readme_example_ishape_top_thickness() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::IShape;

    let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
    println!("{:?}", shape.top_thickness());
    check_example("IShape::top_thickness", &printed)
}

#[test]
fn readme_example_ishape_bottom_width() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::IShape;

    let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
    println!("{:?}", shape.bottom_width());
    check_example("IShape::bottom_width", &printed)
}

#[test]
fn readme_example_ishape_bottom_thickness() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::IShape;

    let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
    println!("{:?}", shape.bottom_thickness());
    check_example("IShape::bottom_thickness", &printed)
}

#[test]
fn readme_example_ishape_web_thickness() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::IShape;

    let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
    println!("{:?}", shape.web_thickness());
    check_example("IShape::web_thickness", &printed)
}

#[test]
fn readme_example_ishape_shear_centre_y() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::IShape;

    let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
    println!("{:?}", shape.shear_centre_y());
    check_example("IShape::shear_centre_y", &printed)
}

#[test]
fn readme_example_ishape_warping_constant() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::IShape;

    let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 1.0, 0.5)?;
    println!("{:?}", shape.warping_constant());
    check_example("IShape::warping_constant", &printed)
}

#[test]
fn readme_example_channel_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Channel, Shape};

    let s = Channel::new(10.0_f64, 4.0, 0.6, 0.4)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("Channel::new", &printed)
}

#[test]
fn readme_example_channel_shear_centre_x() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Channel;

    let shape = Channel::new(10.0_f64, 4.0, 0.6, 0.4)?;
    println!("{:?}", shape.shear_centre_x());
    check_example("Channel::shear_centre_x", &printed)
}

#[test]
fn readme_example_channel_warping_constant() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Channel;

    let shape = Channel::new(10.0_f64, 4.0, 0.6, 0.4)?;
    println!("{:?}", shape.warping_constant());
    check_example("Channel::warping_constant", &printed)
}

#[test]
fn readme_example_tee_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Shape, Tee};

    let s = Tee::new(8.0_f64, 6.0, 1.0, 0.5)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("Tee::new", &printed)
}

#[test]
fn readme_example_tee_shear_centre_y() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Tee;

    let shape = Tee::new(8.0_f64, 6.0, 1.0, 0.5)?;
    println!("{:?}", shape.shear_centre_y());
    check_example("Tee::shear_centre_y", &printed)
}

#[test]
fn readme_example_angle_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Angle, Shape};

    let s = Angle::new(6.0_f64, 4.0, 0.5)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("Angle::new", &printed)
}

#[test]
fn readme_example_angle_equal() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Angle, Shape};

    let s = Angle::equal(4.0_f64, 0.5)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("Angle::equal", &printed)
}

#[test]
fn readme_example_angle_leg_x() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Angle;

    let shape = Angle::new(6.0_f64, 4.0, 0.5)?;
    println!("{:?}", shape.leg_x());
    check_example("Angle::leg_x", &printed)
}

#[test]
fn readme_example_angle_leg_y() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Angle;

    let shape = Angle::new(6.0_f64, 4.0, 0.5)?;
    println!("{:?}", shape.leg_y());
    check_example("Angle::leg_y", &printed)
}

#[test]
fn readme_example_angle_thickness() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Angle;

    let shape = Angle::new(6.0_f64, 4.0, 0.5)?;
    println!("{:?}", shape.thickness());
    check_example("Angle::thickness", &printed)
}

#[test]
fn readme_example_angle_shear_centre() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Angle;

    let shape = Angle::new(6.0_f64, 4.0, 0.5)?;
    println!("{:?}", shape.shear_centre());
    check_example("Angle::shear_centre", &printed)
}

#[test]
fn readme_example_zshape_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Shape, ZShape};

    let s = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?.section()?;
    println!("area {:.4}, ixx {:.4}", s.area, s.ixx);
    check_example("ZShape::new", &printed)
}

#[test]
fn readme_example_zshape_depth() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::ZShape;

    let shape = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?;
    println!("{:?}", shape.depth());
    check_example("ZShape::depth", &printed)
}

#[test]
fn readme_example_zshape_flange_width() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::ZShape;

    let shape = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?;
    println!("{:?}", shape.flange_width());
    check_example("ZShape::flange_width", &printed)
}

#[test]
fn readme_example_zshape_flange_thickness() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::ZShape;

    let shape = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?;
    println!("{:?}", shape.flange_thickness());
    check_example("ZShape::flange_thickness", &printed)
}

#[test]
fn readme_example_zshape_web_thickness() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::ZShape;

    let shape = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?;
    println!("{:?}", shape.web_thickness());
    check_example("ZShape::web_thickness", &printed)
}

#[test]
fn readme_example_zshape_shear_centre() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::ZShape;

    let shape = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?;
    println!("{:?}", shape.shear_centre());
    check_example("ZShape::shear_centre", &printed)
}

#[test]
fn readme_example_zshape_warping_constant() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::ZShape;

    let shape = ZShape::new(10.0_f64, 4.0, 0.6, 0.4)?;
    println!("{:?}", shape.warping_constant());
    check_example("ZShape::warping_constant", &printed)
}

#[test]
fn readme_example_polygon() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::polygon;

    let s = polygon(&[[0.0_f64, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]])?;
    println!(
        "area {:.4}, cx {:.4}, cy {:.4}, ixx {:.4}",
        s.area, s.cx, s.cy, s.ixx
    );
    check_example("polygon", &printed)
}

#[test]
fn readme_example_polygon_plastic() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::polygon_plastic;

    let p = polygon_plastic(&[[0.0_f64, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]])?;
    println!(
        "zpx {:.4}, zpy {:.4}, x_pna {:.4}, y_pna {:.4}",
        p.zpx, p.zpy, p.x_pna, p.y_pna
    );
    check_example("polygon_plastic", &printed)
}

#[test]
fn readme_example_composite_new() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Composite;

    let c = Composite::<f64>::new();
    println!("{:?}", c.section().err());
    check_example("Composite::new", &printed)
}

#[test]
fn readme_example_composite_add() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Circle, Composite, Rectangle, Shape};

    let plate = Rectangle::new(10.0_f64, 2.0)?.section()?;
    let hole = Circle::new(1.0_f64)?.section()?;
    let mut c = Composite::new();
    c.add(&plate, 0.0, 0.0, 0.0, 1.0)?;
    c.add(&hole, 4.0, 0.5, 0.0, -1.0)?;
    let s = c.section()?;
    println!("area {:.4}", s.area);
    check_example("Composite::add", &printed)
}

#[test]
fn readme_example_composite_section() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Circle, Composite, Rectangle, Shape};

    let plate = Rectangle::new(10.0_f64, 2.0)?.section()?;
    let hole = Circle::new(1.0_f64)?.section()?;
    let mut c = Composite::new();
    c.add(&plate, 0.0, 0.0, 0.0, 1.0)?;
    c.add(&hole, 4.0, 0.5, 0.0, -1.0)?;
    let s = c.section()?;
    println!("cx {:.4}, cy {:.4}", s.cx, s.cy);
    check_example("Composite::section", &printed)
}

#[test]
fn readme_example_shift() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Moments, shift};

    let m = Moments {
        ixx: 10.0_f64,
        iyy: 4.0,
        ixy: 2.0,
    };
    let n = shift(m, 5.0, 2.0, 1.0);
    println!("{:?}", n);
    check_example("shift", &printed)
}

#[test]
fn readme_example_rotate() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Moments, rotate};

    let m = Moments {
        ixx: 10.0_f64,
        iyy: 4.0,
        ixy: 2.0,
    };
    let n = rotate(m, 0.5);
    println!("{:?}", n);
    check_example("rotate", &printed)
}

#[test]
fn readme_example_principal() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::{Moments, principal};

    let m = Moments {
        ixx: 10.0_f64,
        iyy: 4.0,
        ixy: 2.0,
    };
    let p = principal(m);
    println!("{:?}", p);
    check_example("principal", &printed)
}

#[test]
fn readme_example_torsion_circle() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::torsion_circle;

    let j = torsion_circle(10.0_f64)?;
    println!("J = {:.4}", j);
    check_example("torsion_circle", &printed)
}

#[test]
fn readme_example_torsion_hollow_circle() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::torsion_hollow_circle;

    let j = torsion_hollow_circle(10.0_f64, 1.0)?;
    println!("J = {:.4}", j);
    check_example("torsion_hollow_circle", &printed)
}

#[test]
fn readme_example_torsion_ellipse() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::torsion_ellipse;

    let j = torsion_ellipse(8.0_f64, 4.0)?;
    println!("J = {:.4}", j);
    check_example("torsion_ellipse", &printed)
}

#[test]
fn readme_example_torsion_equilateral_triangle() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::torsion_equilateral_triangle;

    let j = torsion_equilateral_triangle(6.0_f64)?;
    println!("J = {:.4}", j);
    check_example("torsion_equilateral_triangle", &printed)
}

#[test]
fn readme_example_torsion_rectangle() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::torsion_rectangle;

    let j = torsion_rectangle(4.0_f64, 2.0)?;
    println!("J = {:.4}", j);
    check_example("torsion_rectangle", &printed)
}

#[test]
fn readme_example_torsion_thin_wall_closed() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::torsion_thin_wall_closed;

    let j = torsion_thin_wall_closed(
        100.0_f64,
        &[[10.0, 0.5], [10.0, 0.5], [10.0, 0.5], [10.0, 0.5]],
    )?;
    println!("J = {:.4}", j);
    check_example("torsion_thin_wall_closed", &printed)
}

#[test]
fn readme_example_torsion_thin_wall_open_approx() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::torsion_thin_wall_open_approx;

    let j = torsion_thin_wall_open_approx(&[[10.0_f64, 1.0], [8.0, 0.5]])?;
    println!("J = {:.4}", j);
    check_example("torsion_thin_wall_open_approx", &printed)
}

#[test]
fn readme_example_polygon_batch() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Error;
    use ricemath_sections::batch::polygon_batch;

    let x = [0.0_f64, 0.0, 4.0, 8.0, 4.0, 8.0, 0.0, 0.0];
    let y = [0.0_f64, 0.0, 0.0, 0.0, 2.0, 4.0, 2.0, 4.0];
    let mut out = [Err(Error::ZeroArea), Err(Error::ZeroArea)];
    polygon_batch(&x, &y, 2, &mut out)?;
    for s in out.iter().flatten() {
        println!("area {:.4}", s.area);
    }
    check_example("polygon_batch", &printed)
}

#[test]
fn readme_example_rectangle_batch() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::Error;
    use ricemath_sections::batch::rectangle_batch;

    let mut out = [Err(Error::ZeroArea), Err(Error::ZeroArea)];
    rectangle_batch(&[4.0_f64, 6.0], &[2.0, 3.0], &mut out)?;
    for s in out.iter().flatten() {
        println!("area {:.4}", s.area);
    }
    check_example("rectangle_batch", &printed)
}

#[cfg(not(feature = "simd"))]
#[test]
fn readme_example_batch_kernel() -> Result<(), Box<dyn std::error::Error>> {
    let mut printed = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            use std::fmt::Write as _;
            let _ = writeln!(printed, $($arg)*);
        }};
    }
    use ricemath_sections::batch::batch_kernel;

    println!("{}", batch_kernel());
    check_example("batch_kernel", &printed)
}
