//! Every Node parity fixture, rendered through the browser entry point.
//!
//! The fixtures hold the Node input, the options and the string the Rust renderer
//! produced (`tests/fixtures/node-parity/`). The playground feeds the same inputs
//! to `render`, so it has to give the same bytes.

use runemark_wasm::render_json;
use serde_json::Value;

#[test]
fn the_playground_renders_every_node_parity_fixture_identically() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/node-parity");
    let mut checked = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let fixture: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let kind = match fixture["function"].as_str().unwrap() {
            "renderReport" => "report",
            "renderError" => "error",
            "renderDiff" => "diff",
            "renderTable" => "table",
            "renderKeyValues" => "keyValues",
            "rule" => "rule",
            // CI output, not something the playground shows.
            "renderGithubAnnotations" => continue,
            other => panic!("{}: unknown function {other}", path.display()),
        };
        let rendered = render_json(
            kind,
            &fixture["input"].to_string(),
            &fixture["options"].to_string(),
        )
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert_eq!(
            rendered,
            fixture["expected"].as_str().unwrap(),
            "{}",
            path.display()
        );
        checked += 1;
    }
    assert!(checked > 20, "only {checked} fixtures found");
}

#[test]
fn bad_input_is_reported_in_the_node_wording() {
    let error = |kind, input| render_json(kind, input, "").unwrap_err();
    assert_eq!(
        error("report", r#"{"title":"T","verdict":"great"}"#),
        "invalid verdict: great"
    );
    assert_eq!(
        error("table", r#"{"columns":[{"align":"center"}],"rows":[]}"#),
        "invalid align: center"
    );
    assert_eq!(
        error("diff", r#"{"changes":[{"action":"copied","path":"a"}]}"#),
        "invalid file action: copied"
    );
    assert_eq!(error("nope", "{}"), "invalid kind: nope");
    assert!(error("report", "{").starts_with("invalid report input:"));
    assert_eq!(
        render_json(
            "report",
            r#"{"title":"T","verdict":"passed"}"#,
            r#"{"color":"rainbow"}"#
        )
        .unwrap_err(),
        "invalid color mode: rainbow"
    );
}
