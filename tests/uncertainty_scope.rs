//! Checks that `docs/uncertainty-scope.md` has a row for each public function of `src/`, with
//! "in scope" or "not in scope" and a reason. The doc is made by `tools/oracle/uncertainty_scope.py`.
mod plain_api;

fn type_name(owner: &str) -> String {
    let mut s = owner
        .rsplit(" for ")
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    if let Some(rest) = s.strip_prefix("pub trait") {
        s = rest.trim().to_string();
    } else if let Some(rest) = s.strip_prefix("impl") {
        s = rest.trim_start().to_string();
        if s.starts_with('<') {
            let mut depth = 0;
            let mut cut = 0;
            for (i, c) in s.char_indices() {
                match c {
                    '<' => depth += 1,
                    '>' => {
                        depth -= 1;
                        if depth == 0 {
                            cut = i + 1;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            s = s[cut..].trim_start().to_string();
        }
    }
    s.chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

#[test]
fn each_public_function_is_in_the_scope_table() -> Result<(), Box<dyn core::error::Error>> {
    assert!(plain_api::line_count() > 200);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc = std::fs::read_to_string(root.join("docs/uncertainty-scope.md"))?;
    let mut missing = Vec::new();
    let mut count = 0;
    for line in plain_api::rust_signatures() {
        let key = line.split('\t').nth(1).unwrap_or("");
        let (head, name) = key.rsplit_once("::").ok_or("key")?;
        let (file, owner) = head.split_once("::").ok_or("owner")?;
        // Generated number forms follow the scope row of their plain function.
        if std::path::Path::new(file).starts_with("generated") {
            continue;
        }
        let ty = type_name(owner);
        let full = if ty.is_empty() {
            name.to_string()
        } else {
            format!("{ty}::{name}")
        };
        count += 1;
        let cell = format!("| `{full}` |");
        let ok = doc.lines().any(|l| {
            l.starts_with(&cell) && {
                let cols: Vec<&str> = l.split('|').map(str::trim).collect();
                cols.get(3)
                    .is_some_and(|s| *s == "in scope" || *s == "not in scope")
                    && cols.get(4).is_some_and(|s| !s.is_empty())
            }
        });
        if !ok {
            missing.push(full);
        }
    }
    assert!(count > 50, "too few functions read: {count}");
    assert!(
        missing.is_empty(),
        "not in docs/uncertainty-scope.md: {missing:?}"
    );
    Ok(())
}

#[test]
fn every_seam_row_has_a_result() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc = std::fs::read_to_string(root.join("docs/uncertainty-scope.md"))?;
    let rows: Vec<&str> = doc
        .lines()
        .filter(|l| l.contains(" | src/") && l.contains("typical std_dev"))
        .collect();
    assert!(rows.len() >= 5, "seam rows: {}", rows.len());
    for r in rows {
        assert!(r.contains("corner (") || r.contains("jump ("), "{r}");
    }
    Ok(())
}

#[test]
fn generated_forms_are_not_separate_scope_entries() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc = std::fs::read_to_string(root.join("docs/uncertainty-scope.md"))?;
    // Generated forms follow their plain functions; handwritten functions keep their own rows.
    for line in doc.lines().filter(|line| line.starts_with("| `")) {
        let file = line.split('|').nth(2).unwrap_or("").trim();
        assert!(!file.starts_with("generated/"), "{line}");
    }
    for name in ["torsion_circle", "torsion_circle_u", "principal"] {
        assert!(doc.contains(&format!("| `{name}` |")), "missing {name}");
    }
    Ok(())
}
