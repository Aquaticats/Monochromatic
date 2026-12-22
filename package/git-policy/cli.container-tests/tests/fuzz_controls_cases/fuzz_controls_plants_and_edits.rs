//! What:
//!  Replays the captured plant tables and every edit case against the Rust port.
//! Why:
//!  The plant order,
//!  crate names,
//!  edit text and replacement refusals must stay equal to the TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert.deepEqual(plants, captured.plants);
//! // for (const testCase of editCases) compare(planted(testCase), testCase.outcome);
//! ```

use crate::fuzz_controls_support::{
    array,
    boolean,
    field,
    fixture,
    string,
};
use git_policy_cli_container_tests::fuzz_controls_plant::{
    Plant,
    PlantedEditError,
    apply_plant,
    apply_plant_edit,
};
use git_policy_cli_container_tests::fuzz_controls_plant_table::plants;
use git_policy_cli_container_tests::fuzz_controls_plants_dependent_version::DEPENDENT_VERSION_PLANTS;
use git_policy_cli_container_tests::fuzz_controls_plants_markdown::MARKDOWN_PLANTS;
use git_policy_cli_container_tests::fuzz_controls_plants_wrapper::WRAPPER_PLANTS;
use serde_json::Value;

#[test]
fn fuzz_controls_plant_tables_match_captured_tables() {
    // What: `fixture_value` is the captured plants table document.
    // Why:  It freezes every row and family in TypeScript order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(readFileSync('fixtures/fuzz-controls/plants.json', 'utf8'));
    // ```
    let fixture_value: Value = fixture("plants.json");
    // What: Compare the dependent-version rows field by field as JSON.
    // Why:  A changed name,
    //  crate,
    //  module or edit pair would alter a planted run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(dependentVersionPlants, fixture.dependentVersionPlants);
    // ```
    assert_eq!(
        serde_json::to_value(DEPENDENT_VERSION_PLANTS).expect("dependent plants serialize"),
        *field(&fixture_value, "dependentVersionPlants")
    );
    // What: Compare the Markdown rows as JSON.
    // Why:  These rows decide later evidence indices and failure order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(markdownPlants, fixture.markdownPlants);
    // ```
    assert_eq!(
        serde_json::to_value(MARKDOWN_PLANTS).expect("markdown plants serialize"),
        *field(&fixture_value, "markdownPlants")
    );
    // What: Compare the wrapper rows with the leading captured plants.
    // Why:  The combined table spreads these rows first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(wrapperPlants, fixture.plants.slice(0, wrapperPlants.length));
    // ```
    let captured_plants: Vec<Value> = array(field(&fixture_value, "plants")).to_vec();
    let wrapper_expected: Vec<Value> = captured_plants[..WRAPPER_PLANTS.len()].to_vec();
    assert_eq!(
        serde_json::to_value(WRAPPER_PLANTS).expect("wrapper plants serialize"),
        Value::Array(wrapper_expected)
    );
    // What: Compare the combined plants list with the captured complete list.
    // Why:  The runner indexes this combined order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(plants, fixture.plants);
    // ```
    assert_eq!(
        serde_json::to_value(plants()).expect("combined plants serialize"),
        Value::Array(captured_plants)
    );
}

#[test]
fn fuzz_controls_edit_cases_match_capture() {
    // What: `fixture_value` holds every accepted and rejected edit case.
    // Why:  The cases pin JavaScript split counts and replacement expansion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(readFileSync('fixtures/fuzz-controls/edit-cases.json', 'utf8'));
    // ```
    let fixture_value: Value = fixture("edit-cases.json");
    for case_value in array(field(&fixture_value, "cases")) {
        // What: `case_id` names one captured edit case.
        // Why:  Assertions name the failing case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const id = testCase.id;
        // ```
        let case_id: &str = string(field(case_value, "id"));
        let file: &str = string(field(case_value, "file"));
        let original: &str = string(field(case_value, "original"));
        let plant_value: &Value = field(case_value, "plant");
        let plant_name: &str = string(field(plant_value, "name"));
        // What: `text` starts as the original and advances through the edit list.
        // Why:  Sequential edits feed the next edit's text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let text = testCase.original;
        // ```
        let mut text: String = String::from(original);
        // What: `caught` stores the first edit refusal when one occurs.
        // Why:  The captured outcome names its error class and message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let caught: PlantedEditError | undefined;
        // ```
        let mut caught: Option<PlantedEditError> = None;
        for edit_value in array(field(plant_value, "edits")) {
            let from: &str = string(field(edit_value, "from"));
            let to: &str = string(field(edit_value, "to"));
            // What: Apply one captured edit and keep its result or refusal.
            // Why:  The edit loop mirrors the TypeScript reduce.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const next = applyPlantEdit({ name, file, original: text, from, to });
            // ```
            match apply_plant_edit(plant_name, file, text.as_str(), from, to) {
                Ok(next) => {
                    text = next;
                }
                Err(error) => {
                    caught = Some(error);
                    break;
                }
            }
        }
        let outcome_value: &Value = field(case_value, "outcome");
        if boolean(field(outcome_value, "ok")) {
            // What: Accepted cases must have no error and the captured replacement text.
            // Why:  A changed occurrence or replacement differs from TypeScript.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assert.equal(caught, undefined);
            // assert.equal(text, testCase.outcome.value);
            // ```
            assert!(caught.is_none(), "{case_id} must accept");
            assert_eq!(text, string(field(outcome_value, "value")), "{case_id}");
        } else {
            // What: Rejected cases must carry the captured error name and sentence.
            // Why:  The refusal text is user-facing and fixture-frozen.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assert.equal(caught.name, testCase.outcome.error.name);
            // assert.equal(caught.message, testCase.outcome.error.message);
            // ```
            let Some(error) = caught else {
                panic!("{case_id} must reject");
            };
            let expected_error: &Value = field(outcome_value, "error");
            assert_eq!(
                error.name(),
                string(field(expected_error, "name")),
                "{case_id}"
            );
            assert_eq!(
                error.to_string(),
                string(field(expected_error, "message")),
                "{case_id}"
            );
        }
    }
}

#[test]
fn fuzz_controls_apply_plant_matches_sequential_edits_for_every_row() {
    // What: `table` is the complete planted table from the port.
    // Why:  Every row must run through `apply_plant` with its edits in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = plants;
    // ```
    let table: Vec<Plant> = plants();
    for plant in &table {
        // What: `body` holds every edit source for this plant's module exactly once.
        // Why:  The table's own module fixture satisfies each plant separately.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let body = `// Fixture module for ${plant.module}\n`;
        // ```
        let mut body: String =
            format!("// Fixture module for {}\n", plant.module);
        for other in &table {
            if other.crate_name != plant.crate_name || other.module != plant.module {
                continue;
            }
            for edit in other.edits {
                body.push_str(edit.from);
                body.push('\n');
            }
        }
        // What: `actual` applies all of this plant's edits in table order.
        // Why:  The planted runner calls this function before writing the copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = planted({ plant, file: 'fixture.rs', original: body });
        // ```
        let actual: String = match apply_plant(plant, "fixture.rs", body.as_str()) {
            Ok(text) => text,
            Err(error) => panic!("{} must apply: {error}", plant.name),
        };
        // What: `expected` applies the same edits one call at a time.
        // Why:  It gives an independent statement of sequential ordering.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let expected = body;
        // for (const edit of plant.edits) expected = applyPlantEdit({ plant, file: 'fixture.rs', original: expected, ...edit });
        // ```
        let mut expected: String = body;
        for edit in plant.edits {
            expected = match apply_plant_edit(
                plant.name,
                "fixture.rs",
                expected.as_str(),
                edit.from,
                edit.to,
            ) {
                Ok(text) => text,
                Err(error) => panic!("{} must apply each edit: {error}", plant.name),
            };
        }
        assert_eq!(actual, expected, "{}", plant.name);
    }
}

#[test]
fn fuzz_controls_apply_plant_refuses_an_absent_source() {
    // What: `first` is the first wrapper plant whose source text is absent from an empty file.
    // Why:  `apply_plant` must propagate the exact zero-match refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = plants[0];
    // ```
    let table: Vec<Plant> = plants();
    let first: &Plant = match table.first() {
        Some(plant) => plant,
        None => panic!("planted table is not empty"),
    };
    // What: Call `apply_plant` on empty text and inspect the typed refusal.
    // Why:  A plant that cannot match must never write partial text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // planted({ plant: first, file: 'empty.rs', original: '' });
    // ```
    let outcome: Result<String, PlantedEditError> =
        apply_plant(first, "empty.rs", "");
    let error: PlantedEditError = match outcome {
        Ok(_) => panic!("empty source must refuse"),
        Err(caught) => caught,
    };
    assert_eq!(error.name(), "NativeVerificationError");
    assert!(
        error
            .to_string()
            .starts_with(&format!("Planted control \"{}\" matches 0 times", first.name)),
        "unexpected refusal {error}"
    );
}
