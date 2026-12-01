//! Emit native ABI bits for every generated fixture row.
use ricemath_sections::{Error, Float};
use ricemath_sections_capi::error_status;
use ricemath_sections_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

fn bits(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".into();
    }
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn error_text(error: &Error) -> String {
    match error {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::TooFewVertices { .. } => "TooFewVertices".into(),
        Error::ZeroArea => "ZeroArea".into(),
        Error::OutOfRange { .. } => "OutOfRange".into(),
        other => format!("{other:?}"),
    }
}

fn replay<T: Float>(
    files: [&str; 3],
    kind: &str,
) -> Result<(usize, usize), Box<dyn core::error::Error>> {
    let (mut count, mut failed) = (0, 0);
    let mut stdout = io::stdout().lock();
    for file in files {
        for line in file.lines().filter(|line| !line.starts_with('#')).skip(1) {
            let mut fields = line.split('\t');
            let item = fields.next().ok_or("missing item")?;
            let case = fields.next().ok_or("missing case")?;
            let params = fields.next().ok_or("missing params")?;
            let expected = fields.nth(1).ok_or("missing error")?;
            let mut args = if params == "-" {
                Vec::new()
            } else {
                params
                    .split(',')
                    .map(str::parse::<f64>)
                    .collect::<Result<Vec<_>, _>>()?
            };
            if item == "composite" {
                args = args
                    .chunks_exact(6)
                    .flat_map(|p| {
                        let [width, height, dx, dy, angle, weight] = p else {
                            return Vec::new();
                        };
                        vec![
                            0.0, *width, *height, 0.0, 0.0, 0.0, 0.0, *dx, *dy, *angle, *weight,
                        ]
                    })
                    .collect();
            }
            let function = FUNCTION_NAMES
                .iter()
                .position(|name| name.to_bytes() == item.as_bytes())
                .ok_or("unknown fixture item")?;
            let mut out = Vec::new();
            let result = call::<T>(u32::try_from(function)?, &args, &mut out);
            let (actual, status, name) = match result {
                Ok(()) => ("-".into(), 0, "-"),
                Err(Fault::Core(error)) => {
                    let name = match error {
                        Error::InvalidInput { name, .. } | Error::OutOfRange { name } => name,
                        _ => "-",
                    };
                    (error_text(&error), error_status(&error), name)
                }
                Err(Fault::BadCall(text)) => (format!("BadCall:{text}"), 100, "-"),
            };
            if actual != expected {
                writeln!(
                    io::stderr(),
                    "{kind} {item} {case}: expected {expected}, got {actual}"
                )?;
                failed += 1;
            }
            writeln!(
                stdout,
                "R\t{kind}\t{item}\t{case}\t{}\t{status}\t{}\t{name}",
                bits(&args),
                bits(&out)
            )?;
            count += 1;
        }
    }
    assert_eq!(count, 666, "{kind} fixture count");
    Ok((count, failed))
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let (a, af) = replay::<f64>(
        [
            include_str!("../../../tests/fixtures/sections.tsv"),
            include_str!("../../../tests/fixtures/torsion.tsv"),
            include_str!("../../../tests/fixtures/plastic.tsv"),
        ],
        "f64",
    )?;
    let (b, bf) = replay::<f32>(
        [
            include_str!("../../../tests/fixtures/sections_f32.tsv"),
            include_str!("../../../tests/fixtures/torsion_f32.tsv"),
            include_str!("../../../tests/fixtures/plastic_f32.tsv"),
        ],
        "f32",
    )?;
    writeln!(io::stdout(), "END {}", a + b)?;
    if af + bf != 0 {
        return Err("fixture error mismatch".into());
    }
    Ok(())
}
