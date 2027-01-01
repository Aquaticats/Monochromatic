use crate::gate_manifest_fixture_support::apply_setup;
use crate::gate_manifest_fixture_support::cases;
use crate::gate_manifest_fixture_support::manifest_from_value;
use crate::gate_manifest_fixture_support::object_value;
use crate::gate_manifest_fixture_support::read_fixture;
use crate::gate_manifest_fixture_support::scratch;
use crate::gate_manifest_fixture_support::tree_rows;
use git_policy_cli_container_tests::gate_manifest::write_gate_manifest;
use serde_json::Value;

#[test]
fn gate_manifest_write_cases_match_captured_bytes_and_refusals() {
    let fixture: Value = read_fixture("manifest-writes.json");
    for case in cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name is text");
        let directory = scratch(name);
        let base = directory.path();
        if let Some(setup) = case["input"]["setup"].as_array() {
            apply_setup(base, setup.as_slice());
        }
        let manifest = manifest_from_value(&case["input"]["manifest"], base);
        let result_value = match write_gate_manifest(&manifest) {
            Ok(()) => object_value(vec![("ok", Value::Bool(true))]),
            Err(error) => {
                let mut error_object = serde_json::Map::new();
                error_object.insert("name".to_string(), Value::String(error.name().to_string()));
                if let Some(code) = error.code() {
                    error_object.insert("code".to_string(), Value::String(code.to_string()));
                }
                object_value(vec![
                    ("ok", Value::Bool(false)),
                    ("error", Value::Object(error_object)),
                ])
            }
        };
        assert_eq!(
            result_value, case["expected"]["result"],
            "case {name} result"
        );
        let rows: Value = tree_rows(base, base);
        assert_eq!(rows, case["expected"]["files"], "case {name} files");
    }
}
