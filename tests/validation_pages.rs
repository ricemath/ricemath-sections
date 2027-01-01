//! Keep validation pages consistent with specs, the report and generated fixtures.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const TABLE: &str = "| item | type | rows | error rows | largest error / tolerance |";
const SEPARATOR: &str = "| --- | --- | --- | --- | --- |";
const ALL: &str = "Checked on every value row through route P; no separate measurement table.";

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(path))
        .unwrap_or_else(|e| panic!("{path}: missing readable file: {e}"))
}

fn scalar(text: &str, key: &str) -> String {
    let prefix = format!("{key}:");
    text.lines()
        .find_map(|line| line.trim().strip_prefix(&prefix))
        .unwrap_or_else(|| panic!("missing field {key}: {text}"))
        .trim()
        .trim_matches('"')
        .to_owned()
}

// Specs use single-line scalars and lists of single-line mapping records.
fn records(text: &str, section: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut active = false;
    for line in text.lines() {
        if line == format!("{section}:") {
            active = true;
        } else if active {
            if !line.starts_with(' ') {
                break;
            }
            if let Some(first) = line.strip_prefix("  - ") {
                result.push(first.to_owned());
            } else {
                let record = result.last_mut().expect("mapping record before its fields");
                record.push('\n');
                record.push_str(line.trim());
            }
        }
    }
    assert!(!result.is_empty(), "missing {section} records: {text}");
    result
}

struct Spec {
    stem: String,
    text: String,
}

impl Spec {
    fn path(&self) -> String {
        format!("docs/validation/{}.md", self.stem)
    }
    fn page(&self) -> String {
        read(&self.path())
    }
    fn fixtures(&self) -> Vec<String> {
        scalar(&self.text, "fixture")
            .split(',')
            .map(|s| s.trim().to_owned())
            .collect()
    }
}

fn specs() -> Vec<Spec> {
    let mut result: Vec<_> = fs::read_dir(Path::new(ROOT).join("spec"))
        .expect("spec directory")
        .map(|entry| entry.expect("spec entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yaml"))
        .map(|path| Spec {
            stem: path.file_stem().unwrap().to_str().unwrap().to_owned(),
            text: fs::read_to_string(path).expect("read spec"),
        })
        .collect();
    result.sort_by(|a, b| a.stem.cmp(&b.stem));
    assert_eq!(
        result.len(),
        30,
        "docs/validation/README.md: expected 30 specs"
    );
    result
}

fn contains(path: &str, text: &str, line: &str) {
    assert!(text.contains(line), "{path}: missing line {line}");
}

fn has_line(path: &str, text: &str, line: &str) {
    assert!(
        text.lines().any(|s| s == line),
        "{path}: missing line {line}"
    );
}

#[test]
fn every_item_has_a_page() {
    let specs = specs();
    let index = read("docs/validation/README.md");
    let mut names = BTreeSet::new();
    for spec in specs {
        let path = spec.path();
        let page = spec.page();
        let name = scalar(&spec.text, "name");
        let headings = [
            format!("# {name}"),
            "## Where this comes from".into(),
            "## How we know it is right".into(),
            "## Measured".into(),
        ];
        let actual: Vec<_> = page.lines().filter(|line| line.starts_with('#')).collect();
        assert_eq!(
            actual, headings,
            "{path}: missing lines in order: {headings:?}"
        );
        contains(
            "docs/validation/README.md",
            &index,
            &format!("[{name}]({}.md)", spec.stem),
        );
        for key in ["summary", "signature", "frame", "formulas", "plastic"] {
            contains(&path, &page, &scalar(&spec.text, key));
        }
        for method in spec
            .text
            .lines()
            .filter_map(|s| s.strip_prefix("  - \"pub "))
        {
            contains(&path, &page, method.trim_end_matches('"'));
        }
        contains(&path, &page, "```text\n");
        assert!(names.insert(name), "{path}: duplicate spec name");
    }
    let lib = read("src/lib.rs");
    let mut exports = BTreeSet::new();
    let excluded = [
        "Float",
        "Error",
        "Plastic",
        "Section",
        "Shape",
        "Moments",
        "Principal",
        "ExactNumber",
        "Fraction",
    ];
    // The number forms that src/generated/ declares follow their plain function and have no spec.
    let mut forms = BTreeSet::new();
    if let Ok(dir) = fs::read_dir(format!("{ROOT}/src/generated")) {
        for file in dir.flatten() {
            let text = fs::read_to_string(file.path()).unwrap_or_default();
            for line in text.lines() {
                if let Some(rest) = line.strip_prefix("pub fn ") {
                    forms.insert(rest.split('(').next().unwrap_or("").to_owned());
                }
            }
        }
    }
    for part in lib.split("\npub use ").skip(1) {
        let statement = part.split_once(';').expect("pub use terminator").0;
        let (_, items) = statement.split_once("::").expect("pub use path");
        for name in items.trim_matches(['{', '}']).split(',').map(str::trim) {
            if !name.is_empty() && !excluded.contains(&name) && !forms.contains(name) {
                exports.insert(name.to_owned());
            }
        }
    }
    assert_eq!(
        names, exports,
        "docs/validation/README.md: spec names differ from public re-exports"
    );
}

#[test]
fn citations_are_copied() {
    for spec in specs() {
        let path = spec.path();
        let page = spec.page();
        for citation in records(&spec.text, "citations") {
            contains(&path, &page, &scalar(&citation, "source"));
            for key in ["locator", "read"] {
                has_line(
                    &path,
                    &page,
                    &format!("- {key}: {}", scalar(&citation, key)),
                );
            }
        }
    }
}

#[test]
fn routes_are_listed() {
    for spec in specs() {
        let path = spec.path();
        let page = spec.page();
        for route in records(&spec.text, "validation") {
            let letter = scalar(&route, "route");
            let description = match letter.as_str() {
                "O" => "high-precision oracle",
                "S" => {
                    "second independent mpmath calculation; the generator compares S with O to 1e-40"
                }
                "P" => "properties of the result",
                _ => panic!("{path}: unknown route {letter}"),
            };
            let test = scalar(&route, "test");
            let line = format!(
                "- {letter} = {description}. {} Test: `{test}`.",
                scalar(&route, "what")
            );
            has_line(&path, &page, &line);
            assert!(
                Path::new(ROOT).join(&test).is_file(),
                "{path}: missing line test file {test}"
            );
        }
    }
}

// Preserve numeric JSON tokens, especially scientific notation, without float conversion.
fn reports() -> Vec<BTreeMap<String, String>> {
    let text = read("docs/validation-report.json");
    let entries: Vec<_> = text
        .lines()
        .filter(|s| s.trim_start().starts_with('{'))
        .map(|line| {
            line.trim()
                .trim_end_matches(',')
                .trim_matches(['{', '}'])
                .split(',')
                .map(|field| {
                    let (key, value) = field.split_once(':').expect("report key/value");
                    (
                        key.trim().trim_matches('"').to_owned(),
                        value.trim().trim_matches('"').to_owned(),
                    )
                })
                .collect::<BTreeMap<_, _>>()
        })
        .collect();
    assert!(
        !entries.is_empty(),
        "docs/validation/README.md: missing report entries"
    );
    entries
}

fn owner<'a>(specs: &'a [Spec], item: &str) -> &'a Spec {
    let matches: Vec<_> = specs
        .iter()
        .filter(|s| s.fixtures().iter().any(|f| f == item))
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "docs/validation/README.md: missing unique page for {item}"
    );
    matches[0]
}

fn report_line(entry: &BTreeMap<String, String>) -> String {
    format!(
        "| {} | {} | {} | {} | {} |",
        entry["item"], entry["type"], entry["rows"], entry["error_rows"], entry["max_ratio"]
    )
}

#[test]
fn report_lines_match() {
    let specs = specs();
    let entries = reports();
    let mut expected = BTreeMap::<String, BTreeSet<String>>::new();
    for entry in &entries {
        let spec = owner(&specs, &entry["item"]);
        let line = report_line(entry);
        has_line(&spec.path(), &spec.page(), &line);
        assert!(
            expected.entry(spec.stem.clone()).or_default().insert(line),
            "{}: duplicate report line",
            spec.path()
        );
    }
    for spec in &specs {
        let path = spec.path();
        let page = spec.page();
        contains(&path, &page, "docs/validation-report.json");
        contains(&path, &page, "k eps");
        if spec.fixtures() == ["all"] {
            has_line(&path, &page, ALL);
            assert!(
                !page.lines().any(|line| line.starts_with('|')),
                "{path}: unexpected table; expected line {ALL}"
            );
        } else {
            has_line(&path, &page, TABLE);
            for item in spec.fixtures() {
                for kind in ["f32", "f64"] {
                    assert!(
                        entries
                            .iter()
                            .any(|e| e["item"] == item && e["type"] == kind),
                        "{path}: missing line | {item} | {kind} | ... |"
                    );
                }
            }
            let actual: BTreeSet<_> = page
                .lines()
                .filter(|line| line.starts_with("| ") && *line != TABLE && *line != SEPARATOR)
                .map(str::to_owned)
                .collect();
            assert_eq!(
                actual, expected[&spec.stem],
                "{path}: measured lines differ from report"
            );
        }
    }
}

#[test]
fn row_counts_match_the_fixtures() {
    let specs = specs();
    for entry in reports() {
        let item = &entry["item"];
        let path = owner(&specs, item).path();
        let base = if item.starts_with("torsion_") {
            "torsion"
        } else if item == "polygon_plastic" {
            "plastic"
        } else {
            "sections"
        };
        let suffix = match entry["type"].as_str() {
            "f32" => "_f32",
            "f64" => "",
            kind => panic!("{path}: unknown type {kind}"),
        };
        let fixture = read(&format!("tests/fixtures/{base}{suffix}.tsv"));
        let mut lines = fixture
            .lines()
            .filter(|line| !line.starts_with('#') && !line.is_empty());
        let header: Vec<_> = lines.next().expect("fixture header").split('\t').collect();
        let error = header
            .iter()
            .position(|s| *s == "error")
            .expect("error column");
        let rows: Vec<_> = lines
            .map(|line| line.split('\t').collect::<Vec<_>>())
            .filter(|cols| cols[0] == item)
            .collect();
        let errors = rows.iter().filter(|cols| cols[error] != "-").count();
        assert!(
            !rows.is_empty(),
            "{path}: no fixture rows for line {}",
            report_line(&entry)
        );
        assert_eq!(
            entry["rows"],
            rows.len().to_string(),
            "{path}: wrong rows in line {}",
            report_line(&entry)
        );
        assert_eq!(
            entry["error_rows"],
            errors.to_string(),
            "{path}: wrong error_rows in line {}",
            report_line(&entry)
        );
    }
}
