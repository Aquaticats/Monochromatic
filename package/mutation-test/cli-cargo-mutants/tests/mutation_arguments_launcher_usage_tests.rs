//! Fixture control for the exact launcher usage text.

use monochromatic_empty_home as _;

use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_usage::launcher_usage;
use serde_json::Value;

#[test]
fn captured_launcher_usage_matches_byte_for_byte() {
    let root: Value = serde_json::from_str(include_str!(
        "../fixtures/mutation-arguments/launcher-usage.json"
    ))
    .expect("the launcher usage fixture is JSON");
    let expected: &str = root
        .get("launcherUsage")
        .and_then(Value::as_str)
        .expect("launcher usage fixture text");
    assert_eq!(launcher_usage(), expected);
}
