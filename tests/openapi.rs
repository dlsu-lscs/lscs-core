use lscs_core::app::openapi;

#[test]
fn openapi_json_matches_the_code() {
    let saved = std::fs::read_to_string("openapi.json").unwrap_or_default();
    let current = openapi().expect("valid JSON");
    assert!(
        saved == current,
        "The API changed. Run: cargo run -- openapi > openapi.json"
    );
}
