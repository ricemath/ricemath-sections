//! The names of the plain public functions: each one is in the pins, in the edge test and in the validation report.
//! A name that is not there needs a line `// not here: NAME: REASON` in the test, or a row in `docs/validation-gaps.tsv`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The start of each function name of the C header.
const PREFIX: &str = "rm_sections_";
/// Endings of a second form of a function. The plain function has the test.
const FORMS: [&str; 7] = [
    "_u",
    "_propagate",
    "_f32",
    "_batch",
    "_exact",
    "_ratio",
    "_i64",
];

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(path).unwrap_or_default()
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
}

/// The text of the register: the joined file and each piece of `functions.d`.
fn register() -> String {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/bibliography/functions.d");
    let mut pieces: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|file| Some(file.ok()?.path()))
        .collect();
    pieces.sort();
    let mut text = read("docs/bibliography/functions.toml");
    for piece in pieces {
        text.push('\n');
        text.push_str(&fs::read_to_string(piece).unwrap_or_default());
    }
    text
}

/// The plain functions of the C header and of the register of the sources; empty in the crate package.
fn plain_functions() -> BTreeSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/include");
    let header: String = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
        .collect();
    let register = register();
    let exports = header
        .split(PREFIX)
        .skip(1)
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name));
    let entries = register
        .lines()
        .filter_map(|line| line.strip_prefix("[\"")?.strip_suffix("\"]"));
    let all: BTreeSet<&str> = exports
        .chain(entries)
        .map(|name| name.rsplit("::").next().unwrap_or(name))
        .map(|name| name.strip_prefix(PREFIX).unwrap_or(name))
        .filter(|name| words(name).count() == 1)
        .collect();
    let second = |name: &str| {
        FORMS.iter().any(|form| {
            name.strip_suffix(form)
                .is_some_and(|base| all.contains(base))
        })
    };
    all.iter()
        .filter(|name| !second(name))
        .map(ToString::to_string)
        .collect()
}

/// `HollowRectangle` as `hollow_rectangle`: the C name of a constructor is the snake form of the type.
fn snake(word: &str) -> String {
    let mut out = String::new();
    for (i, c) in word.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// The names that the text uses: its words, the snake form of its type names, and the names of its
/// own `// not here: NAME: REASON` lines.
fn names_in(text: &str) -> BTreeSet<String> {
    let mut there: BTreeSet<String> = words(text).map(snake).collect();
    there.extend(words(text).map(ToString::to_string));
    // A method `Type::method` is the C function `type_method`.
    let all: Vec<&str> = words(text).filter(|w| w.len() > 1).collect();
    for pair in all.windows(2) {
        if pair[0].starts_with(char::is_uppercase) {
            there.insert(format!("{}_{}", snake(pair[0]), pair[1]));
        }
    }
    // A name with a line `// not here: NAME: REASON` in this file has no number to test here.
    there.extend(read("tests/api_names.rs").lines().filter_map(|line| {
        line.trim()
            .strip_prefix("// not here: ")?
            .split(':')
            .next()
            .map(str::to_string)
    }));
    there
}

fn missing(text: &str) -> Vec<String> {
    let there = names_in(text);
    plain_functions()
        .into_iter()
        .filter(|name| !there.contains(name.as_str()))
        .collect()
}

#[test]
fn each_function_has_a_pin_an_edge_test_and_a_place_in_the_report() {
    let report = read("docs/validation-report.json") + &read("docs/validation-gaps.tsv");
    let pins = read("tests/plain_api/mod.rs") + &read("tests/data/plain_api.txt");
    for (what, text) in [
        ("the plain-call pins (tests/data/plain_api.txt)", pins),
        ("tests/edge_inputs.rs", read("tests/edge_inputs.rs")),
        ("the validation report", report),
    ] {
        let lost = missing(&text);
        assert!(lost.is_empty(), "{what} lacks {lost:?}");
    }
}

#[test]
fn a_function_that_is_absent_is_named() {
    let all = plain_functions();
    let Some(first) = all.first() else {
        return;
    };
    let rest: Vec<String> = all.iter().skip(1).cloned().collect();
    assert_eq!(missing(&rest.join(" ")), core::slice::from_ref(first));
}

// not here: error_kind: C only, decodes an error code to a kind number; no number of a section
// not here: error_kind_name: C only, gives a text
// not here: note_text: C only, gives a text
// not here: status_name: C only, gives a text
// not here: version: C only, gives the version text
// not here: fem_shear_areas_cowper: C name of shear_areas_cowper, pinned and edge-tested under the Rust name
// not here: fem_shear_areas_pilkey: C name of shear_areas_pilkey, pinned and edge-tested under the Rust name
// not here: fem_shear_centre: C name of shear_centre_trefftz, pinned under the Rust name
// not here: fem_torsion_constant: C name of torsion_constant_fem, pinned under the Rust name
// not here: fem_warping_constant: C name of warping_constant_fem, pinned under the Rust name
