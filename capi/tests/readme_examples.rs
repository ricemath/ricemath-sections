//! Checks the examples of `docs/c-api.md`: each complete program of the Quick start and each function
//! example is compiled with `cc`, run, and its output is compared with the text block after it.
#[cfg(all(unix, not(target_env = "musl")))]
#[path = "tool_present/mod.rs"]
mod tool_present;

#[cfg(test)]
mod tests {

    use core::fmt::Write as _;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    #[cfg(all(unix, not(target_env = "musl")))]
    use super::tool_present::tool_present;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("repository root")
            .to_path_buf()
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    /// Finds the static library of the C crate; builds it when it is missing.
    fn static_library() -> PathBuf {
        let name = "libricemath_sections_capi.a";
        for profile in ["release", "debug"] {
            let path = root().join("target").join(profile).join(name);
            if path.is_file() {
                return path;
            }
        }
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let status = Command::new(cargo)
            .args([
                "build",
                "--offline",
                "--locked",
                "-p",
                "ricemath-sections-capi",
            ])
            .current_dir(root())
            .status()
            .expect("cargo runs");
        assert!(status.success(), "cargo build of the C crate failed");
        root().join("target").join("debug").join(name)
    }

    /// A code block and the text block that follows it: (title, code, expected).
    struct Example {
        title: String,
        code: String,
        expected: String,
    }

    fn strip(lines: &[&str], indent: usize) -> String {
        lines
            .iter()
            .map(|l| l.get(indent..).unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn block_end(lines: &[&str], open: usize, fence: &str) -> usize {
        (open + 1..lines.len())
            .find(|&i| lines[i] == fence)
            .expect("a closed code block")
    }

    /// Complete programs of the Quick start: a c code block, "The program prints:", then a text block.
    fn programs(lines: &[&str]) -> Vec<Example> {
        let start = lines
            .iter()
            .position(|l| *l == "## Quick start")
            .expect("Quick start");
        let end = lines
            .iter()
            .position(|l| *l == "## Functions")
            .expect("Functions");
        let mut out = Vec::new();
        let mut i = start;
        while i < end {
            if lines[i] == "```c" {
                let close = block_end(lines, i, "```");
                let text = (close + 1..end).find(|&j| lines[j] == "```text");
                if let Some(t) = text.filter(|&t| t <= close + 4) {
                    let stop = block_end(lines, t, "```");
                    out.push(Example {
                        title: format!("Quick start line {}", i + 1),
                        code: strip(&lines[i + 1..close], 0),
                        expected: strip(&lines[t + 1..stop], 0),
                    });
                    i = stop;
                }
            }
            i += 1;
        }
        out
    }

    /// Function examples: "- **Example:**", an indented c code block, then an indented text block.
    fn function_examples(lines: &[&str]) -> Vec<Example> {
        let mut out = Vec::new();
        let mut title = String::new();
        for (i, line) in lines.iter().enumerate() {
            if let Some(h) = line.strip_prefix("### ") {
                title = h.to_string();
            }
            if *line != "- **Example:**" {
                continue;
            }
            let open = i + 2;
            assert_eq!(lines[open], "  ```c", "{title}: no c block after Example");
            let close = block_end(lines, open, "  ```");
            assert_eq!(
                lines[close + 2],
                "  ```text",
                "{title}: no text block after the example"
            );
            let stop = block_end(lines, close + 2, "  ```");
            out.push(Example {
                title: title.clone(),
                code: strip(&lines[open + 1..close], 2),
                expected: strip(&lines[close + 3..stop], 2),
            });
        }
        out
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    fn compile(source: &Path, binary: &Path, lib: &Path) {
        let status = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-I"])
            .arg(root().join("capi/include"))
            .arg(source)
            .arg(lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(binary)
            .status()
            .expect("cc runs");
        assert!(status.success(), "cc failed on {}", source.display());
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    fn run(binary: &Path) -> String {
        let out = Command::new(binary).output().expect("the program runs");
        assert!(out.status.success(), "{} failed", binary.display());
        String::from_utf8(out.stdout)
            .expect("utf-8 output")
            .trim_end()
            .to_string()
    }

    fn page() -> String {
        std::fs::read_to_string(root().join("docs/c-api.md")).expect("docs/c-api.md")
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    #[test]
    fn quick_start_programs_print_the_text_after_them() {
        if !tool_present("cc", "--version") {
            return;
        }
        let text = page();
        let lines: Vec<&str> = text.lines().collect();
        let examples = programs(&lines);
        assert!(
            examples.len() >= 2,
            "the Quick start needs a result program and an error program"
        );
        let dir = std::env::temp_dir().join(format!("ricemath-c-api-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let lib = static_library();
        for (n, example) in examples.iter().enumerate() {
            let source = dir.join(format!("p{n}.c"));
            std::fs::write(&source, &example.code).expect("write source");
            let binary = dir.join(format!("p{n}"));
            compile(&source, &binary, &lib);
            assert_eq!(run(&binary), example.expected, "{}", example.title);
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    #[test]
    fn every_function_example_prints_the_text_after_it() {
        if !tool_present("cc", "--version") {
            return;
        }
        let text = page();
        let lines: Vec<&str> = text.lines().collect();
        let examples = function_examples(&lines);
        let header = std::fs::read_to_string(root().join("capi/include/ricemath_sections.h"))
            .expect("header");
        // Every function of the header that is not an f32 form has a section with an example.
        let mut names = Vec::new();
        for line in header.lines() {
            if let Some(rest) = line
                .strip_prefix("int32_t rm_sections_")
                .or_else(|| line.strip_prefix("const char *rm_sections_"))
            {
                let name = rest.split('(').next().unwrap_or("");
                if !name.ends_with("_f32") {
                    names.push(name.to_string());
                }
            }
        }
        assert!(names.len() >= 35, "the header lists the functions");
        for name in &names {
            // Number forms have index examples in number_forms_generated.rs.
            if ["_ratio", "_i64"].iter().any(|ending| {
                name.strip_suffix(ending)
                    .is_some_and(|plain| names.iter().any(|n| n == plain))
            }) {
                continue;
            }
            let full = format!("`rm_sections_{name}`");
            assert!(
                examples.iter().any(|e| e.title.contains(&full)),
                "no example for {name}"
            );
        }
        // One program: each example is a function; main prints a marker, then calls it.
        let mut source = String::from(
            "#include <math.h>\n#include <stdio.h>\n#include \"ricemath_sections.h\"\n",
        );
        for (i, e) in examples.iter().enumerate() {
            let _ = writeln!(source, "static void ex_{i}(void) {{\n{}\n}}", e.code);
        }
        source.push_str("int main(void) {\n");
        for i in 0..examples.len() {
            let _ = writeln!(source, "    printf(\"@@{i}\\n\"); ex_{i}();");
        }
        source.push_str("    return 0;\n}\n");
        let dir = std::env::temp_dir().join(format!("ricemath-c-api-fn-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let file = dir.join("examples.c");
        std::fs::write(&file, source).expect("write source");
        let binary = dir.join("examples");
        compile(&file, &binary, &static_library());
        let output = run(&binary);
        let mut parts = output.split("@@").skip(1);
        for (i, e) in examples.iter().enumerate() {
            let part = parts.next().expect("output of each example");
            let (index, body) = part.split_once('\n').unwrap_or((part, ""));
            assert_eq!(index.trim(), i.to_string());
            assert_eq!(body.trim_end(), e.expected, "{}", e.title);
        }
        std::fs::remove_dir_all(&dir).ok();
    }
}
