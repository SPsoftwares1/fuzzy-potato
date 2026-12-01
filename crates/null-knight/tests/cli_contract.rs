#[test]
fn package_has_expected_cli_contract() {
    let manifest = std::fs::read_to_string("Cargo.toml").expect("workspace manifest");
    assert!(manifest.contains("null-knight"));
    let source = std::fs::read_to_string("crates/null-knight/src/main.rs").expect("source file");
    assert!(source.contains("validate_job"));
    assert!(source.contains("coverage"));
}
