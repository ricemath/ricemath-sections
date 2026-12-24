//! The user pages for numbers with an uncertainty: order, examples and the function pages.

use ricemath_sections::torsion::{
    torsion_hollow_circle_u, torsion_rectangle_propagate, torsion_rectangle_u,
};
use ricemath_sections::torsion_rectangle;
use ricemath_sections::uncertain::Measured;
use std::path::Path;

type TestResult = Result<(), Box<dyn core::error::Error>>;

fn read(path: &str) -> Result<String, Box<dyn core::error::Error>> {
    Ok(std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(path),
    )?)
}

const GUIDE: &str = "docs/guide/numbers-with-an-uncertainty.md";

/// The text of each `text output` block of the guide, in order.
fn output_blocks(guide: &str) -> Vec<String> {
    guide
        .split("```text output\n")
        .skip(1)
        .filter_map(|b| b.split_once("```").map(|(t, _)| t.to_string()))
        .collect()
}

#[test]
fn guide_output_blocks_equal_the_output_of_the_calls() -> TestResult {
    // Given each example of the guide, when the same call runs, then the printed text is equal.
    let blocks = output_blocks(&read(GUIDE)?);
    assert_eq!(blocks.len(), 4);
    let plain = torsion_rectangle(6.0_f64, 4.0)?;
    let j = torsion_rectangle_u(Measured::new(6.0_f64, 0.1)?, Measured::new(4.0, 0.1)?)?;
    assert_eq!(blocks[0], format!("plain J={plain} mm⁴\nJ={j} mm⁴\n"));
    let h = torsion_hollow_circle_u(Measured::new(10.0_f64, 0.1)?, Measured::new(4.9, 0.1)?)?;
    assert_eq!(blocks[1], format!("{h}\n"));
    let s = torsion_rectangle_u(Measured::new(5.0_f64, 0.1)?, Measured::new(5.0, 0.1)?)?;
    assert_eq!(blocks[2], format!("{s}\n"));
    let r = [[1.0_f64, 0.8], [0.8, 1.0]];
    let linked = torsion_rectangle_propagate([6.0_f64, 4.0], [0.1, 0.1], Some(&r))?;
    let free = torsion_rectangle_propagate([6.0_f64, 4.0], [0.1, 0.1], None)?;
    assert_eq!(
        blocks[3],
        format!(
            "linked: {}\nindependent: {}\ngradient: {:?}\n",
            linked.output, free.output, linked.gradient
        )
    );
    Ok(())
}

#[test]
fn guide_second_section_says_nothing_changes() -> TestResult {
    // Given the guide, when its sections are listed, then the second one is the plain call.
    let guide = read(GUIDE)?;
    let sections: Vec<&str> = guide
        .lines()
        .filter_map(|l| l.strip_prefix("## "))
        .collect();
    assert_eq!(
        sections.get(1),
        Some(&"Without uncertainty nothing changes")
    );
    let index = read("docs/guide/index.md")?;
    assert!(index.contains("](numbers-with-an-uncertainty.md)"));
    Ok(())
}

#[test]
fn readme_gives_the_plain_call_before_the_uncertain_section() -> TestResult {
    // Given README.md, when a reader looks for the plain call, then the uncertain section is later.
    let readme = read("README.md")?;
    let plain = readme.find("## Quick start").ok_or("no Quick start")?;
    let later = readme
        .find("\n## Numbers with an uncertainty\n")
        .ok_or("no uncertainty section")?;
    assert!(plain < later);
    let before = readme.get(..later).ok_or("slice")?.to_lowercase();
    assert!(
        !before.contains("measured::new"),
        "uncertain type before the section"
    );
    assert!(
        !before.contains("uncertain"),
        "uncertainty named before the section"
    );
    let section = readme
        .get(later + 1..)
        .and_then(|s| s.split("\n## ").next())
        .ok_or("section")?;
    assert!(section.contains("numbers-with-an-uncertainty.md"));
    let lines = section.lines().filter(|l| !l.is_empty()).count();
    assert!((5..=12).contains(&lines), "section has {lines} lines");
    Ok(())
}

#[test]
fn functions_page_names_the_uncertain_form_for_each_function_in_scope() -> TestResult {
    // Given each function in scope, when functions.md is read, then its section has the line.
    let scope = read("docs/uncertainty-scope.md")?;
    let page = read("docs/pages/functions.md")?;
    let mut checked = 0;
    for row in scope.lines() {
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let (Some(name), Some(state)) = (cells.get(1), cells.get(3)) else {
            continue;
        };
        let name = name.trim_matches('`');
        if *state != "in scope" || name.ends_with("_u") || name == "Measured::new" {
            continue;
        }
        let head = format!("\n### {name}\n");
        let Some((_, rest)) = page.split_once(&head) else {
            continue;
        };
        let body = rest.split("\n### ").next().ok_or("section")?;
        assert!(
            body.contains("**With an uncertainty:**"),
            "no line for {name}"
        );
        checked += 1;
    }
    assert!(checked > 20, "only {checked} functions checked");
    for (name, form) in [
        ("torsion_circle", "torsion_circle_u"),
        ("torsion_hollow_circle", "torsion_hollow_circle_u"),
        ("torsion_ellipse", "torsion_ellipse_u"),
        (
            "torsion_equilateral_triangle",
            "torsion_equilateral_triangle_u",
        ),
        ("torsion_rectangle", "torsion_rectangle_u"),
        ("shift", "shift_u"),
        ("rotate", "rotate_u"),
    ] {
        let head = format!("\n### {name}\n");
        let (_, rest) = page.split_once(&head).ok_or("no section")?;
        let body = rest.split("\n### ").next().ok_or("section")?;
        assert!(body.contains(&format!("`{form}`")), "{name}: no {form}");
        assert!(
            body.contains("corner") && body.contains("jump"),
            "{name}: no corner or jump"
        );
    }
    Ok(())
}
