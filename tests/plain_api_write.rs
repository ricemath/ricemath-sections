//! Writes `tests/data/plain_api.txt` again. Ignored: run it only on purpose, with
//! `cargo test --offline --locked --test plain_api_write -- --ignored --nocapture`
mod plain_api;

#[test]
#[ignore = "writes tests/data/plain_api.txt"]
fn write_plain_api_data() -> Result<(), Box<dyn core::error::Error>> {
    assert!(plain_api::line_count() > 200);
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/plain_api.txt");
    std::fs::write(path, plain_api::render())?;
    Ok(())
}
