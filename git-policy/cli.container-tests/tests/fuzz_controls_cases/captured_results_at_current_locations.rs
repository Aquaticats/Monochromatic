//! What:
//!  Rewrites where a captured run planted its defects to where the table plants them now.
//! Why:
//!  `results.json` repeats each plant's file and edit text.
//!  Source files have been renamed since the capture,
//!  and every other byte of the captured results still has to match.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expected['results.json'] = expected['results.json'].replaceAll(oldPlace, currentPlace);
//! ```

use git_policy_cli_container_tests::fuzz_controls_plant_table::plants;
use serde_json::Value;

/// The table as it stood when the TypeScript runs were captured.
const CAPTURED_PLANTS: &str = include_str!("../../fixtures/fuzz-controls/plants.json");

/// The way `results.json` writes one edit.
fn edit_text(
    from: &str,
    to: &str,
) -> String {
    return format!(
        "\"from\": {},\n          \"to\": {}",
        Value::from(from),
        Value::from(to)
    );
}

/// The end of the path `results.json` writes for a planted file.
fn file_text(
    crate_name: &str,
    module: &str,
) -> String {
    return format!("/{crate_name}/src/{module}.rs\"");
}

/// Returns the captured evidence files with the current places in `results.json`.
pub fn with_current_locations(captured_evidence: &Value) -> Value {
    let mut evidence: Value = captured_evidence.clone();
    let Some(Value::String(results)) = evidence.get_mut("results.json") else {
        return evidence;
    };
    let captured: Value = serde_json::from_str(CAPTURED_PLANTS).expect("captured plants are JSON");
    let old_plants: &Vec<Value> = captured["plants"]
        .as_array()
        .expect("captured plants are a list");
    let current = plants();
    assert_eq!(
        old_plants.len(),
        current.len(),
        "one current plant per captured plant"
    );
    for (old, new) in old_plants.iter().zip(&current) {
        assert_eq!(old["name"], new.name);
        let text = |value: &Value| return String::from(value.as_str().expect("captured text"));
        *results = results.replace(
            file_text(text(&old["crate"]).as_str(), text(&old["module"]).as_str()).as_str(),
            file_text(new.crate_name, new.module).as_str(),
        );
        let old_edits: &Vec<Value> = old["edits"].as_array().expect("captured edits are a list");
        assert_eq!(old_edits.len(), new.edits.len(), "{}", new.name);
        for (old_edit, new_edit) in old_edits.iter().zip(new.edits) {
            *results = results.replace(
                edit_text(
                    text(&old_edit["from"]).as_str(),
                    text(&old_edit["to"]).as_str(),
                )
                .as_str(),
                edit_text(new_edit.from, new_edit.to).as_str(),
            );
        }
    }
    return evidence;
}
