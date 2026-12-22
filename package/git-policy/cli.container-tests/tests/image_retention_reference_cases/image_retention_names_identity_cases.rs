//! What:
//!  Replays the image store and gate identity groups of the committed corpus.
//! Why:
//!  Line parsing,
//!  unnamed-image refusal of foreign tags,
//!  replaced-image selection and every identity line must match TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // replay imageNames, isUnnamedImage, imagesToRemove and gate identity cases
//! ```

/// Import the gate identity functions under test.
use git_policy_cli_container_tests::image_retention_gate_identity::{
    GATE_RUN_LABEL_NAME,
    GateContainerIdentity,
    GateContainerRole,
    gate_container_arguments_of,
    gate_container_id_line_of,
    gate_container_identity_of,
    gate_container_line_of,
    gate_container_no_id_line_of,
    gate_container_not_created_line_of,
    gate_run_id_of,
    gate_run_line_of,
};
/// Import the image retention functions under test.
use git_policy_cli_container_tests::image_retention_image_names::{
    ImageName,
    image_names,
    images_to_remove,
    is_unnamed_image,
};
/// Import JSON values for expected and actual comparisons.
use serde_json::Value;
/// Import the shared corpus helpers.
use crate::image_retention_corpus_values::{
    assert_ok,
    field,
    group_cases,
    integer,
    object,
    strings_value,
    text,
};

/// Convert owned image name records into their captured JSON shape.
///
/// What:
///     builds an array of objects with `id`,
///     `repository` and `tag`.
/// Why:
///     both the image-name replay and the stand-in listing replay compare this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// names.map((entry) => ({ id: entry.id, repository: entry.repository, tag: entry.tag }));
/// ```
pub fn image_names_value(names: &[ImageName]) -> Value {
    // What: `items` collects one JSON object per image name record.
    // Why:  each object matches the fixture's field names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items: Value[] = [];
    // ```
    let mut items: Vec<Value> = Vec::new();
    for entry in names {
        items.push(object(vec![
            ("id", Value::String(entry.id.clone())),
            ("repository", Value::String(entry.repository.clone())),
            ("tag", Value::String(entry.tag.clone())),
        ]));
    }
    return Value::Array(items);
}

/// Turn one captured role word into the typed role enum.
///
/// What:
///     maps `suite` and `clippy` and panics on any other fixture word.
/// Why:
///     the fixtures only hold the two captured roles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function roleOf(word: string): GateContainerRole {
///   if (word === 'suite' || word === 'clippy') return word;
///   throw new Error(word);
/// }
/// ```
fn role_of(word: &str) -> GateContainerRole {
    return match word {
        "suite" => GateContainerRole::Suite,
        "clippy" => GateContainerRole::Clippy,
        other => panic!("fixture role {other} is suite or clippy"),
    };
}

/// Convert one gate container identity into its captured JSON shape.
///
/// What:
///     builds an object with `role`,
///     `name` and `label`.
/// Why:
///     identity cases compare all three fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ role: identity.role, name: identity.name, label: identity.label });
/// ```
fn identity_value(identity: &GateContainerIdentity) -> Value {
    return object(vec![
        (
            "role",
            Value::String(identity.role.as_str().to_owned()),
        ),
        ("name", Value::String(identity.name.clone())),
        ("label", Value::String(identity.label.clone())),
    ]);
}

/// Replay the image name,
/// unnamed image and image removal groups.
///
/// What:
///     runs every case of the three groups and asserts exact equality with the corpus.
/// Why:
///     these cases cover malformed lines,
///     foreign tags,
///     reused tags,
///     duplicate IDs and rejected removals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases) assert.deepEqual(run(testCase), testCase.expected);
/// ```
#[test]
fn replays_image_names_unnamed_decisions_and_removal_cases() {
    // What: `name_cases` holds every imageNames parsing case.
    // Why:  the test verifies each accepted and dropped line shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nameCases = groupCases('image-names');
    // ```
    let name_cases: Vec<Value> = group_cases("image-names");
    for case in &name_cases {
        let output: &str = text(field(field(case, "input"), "output"));
        let actual: Value = image_names_value(image_names(output).as_slice());
        assert_ok(text(field(case, "id")), field(case, "expected"), actual);
    }
    // What: `unnamed_cases` holds each isUnnamedImage decision.
    // Why:  a foreign tag and a missing ID must both keep the image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unnamedCases = groupCases('unnamed-image');
    // ```
    let unnamed_cases: Vec<Value> = group_cases("unnamed-image");
    for case in &unnamed_cases {
        let input: &Value = field(case, "input");
        let names: Vec<ImageName> = image_names(text(field(input, "listing")));
        let actual: Value =
            Value::Bool(is_unnamed_image(names.as_slice(), text(field(input, "id"))));
        assert_ok(text(field(case, "id")), field(case, "expected"), actual);
    }
    // What: `removal_cases` holds each imagesToRemove vector.
    // Why:  exact order and duplicates of removable IDs are part of the oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removalCases = groupCases('images-to-remove');
    // ```
    let removal_cases: Vec<Value> = group_cases("images-to-remove");
    for case in &removal_cases {
        let input: &Value = field(case, "input");
        let before: Vec<ImageName> = image_names(text(field(input, "beforeOutput")));
        let after: Vec<ImageName> = image_names(text(field(input, "afterOutput")));
        let removable: Vec<String> = images_to_remove(
            before.as_slice(),
            after.as_slice(),
            text(field(input, "name")),
        );
        let actual: Value = strings_value(removable.as_slice());
        assert_ok(text(field(case, "id")), field(case, "expected"), actual);
    }
}

/// Replay every gate identity,
/// argument array and printed line case.
///
/// What:
///     dispatches each captured operation to its ported function and compares exact text.
/// Why:
///     the printed lines and podman identity options are visible compatibility terms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of groupCases('gate-identity')) assert.deepEqual(run(testCase), testCase.expected);
/// ```
#[test]
fn replays_gate_identity_arguments_and_lines() {
    // What: `cases` holds every identity group case.
    // Why:  the operation field selects one function per case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = groupCases('gate-identity');
    // ```
    let cases: Vec<Value> = group_cases("gate-identity");
    // What: `processed` counts handled operations so an unknown one is caught.
    // Why:  every fixture case must be replayed by this test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let processed = 0;
    // ```
    let mut processed: usize = 0;
    for case in &cases {
        let id: &str = text(field(case, "id"));
        let operation: &str = text(field(case, "operation"));
        let input: &Value = field(case, "input");
        let actual: Value = match operation {
            "gateRunLabelName" => Value::String(GATE_RUN_LABEL_NAME.to_owned()),
            "gateRunIdOf" => {
                Value::String(gate_run_id_of(text(field(input, "evidenceDirectory"))))
            }
            "gateContainerIdentityOf" => {
                let identity = gate_container_identity_of(
                    text(field(input, "runId")),
                    role_of(text(field(input, "role"))),
                );
                identity_value(&identity)
            }
            "gateContainerArgumentsOf" => {
                let identity = gate_container_identity_of(
                    text(field(input, "runId")),
                    role_of(text(field(input, "role"))),
                );
                strings_value(gate_container_arguments_of(&identity).as_slice())
            }
            "gateRunLineOf" => {
                Value::String(gate_run_line_of(text(field(input, "runId"))))
            }
            "gateContainerLineOf" => {
                let identity = gate_container_identity_of(
                    text(field(input, "runId")),
                    role_of(text(field(input, "role"))),
                );
                Value::String(gate_container_line_of(
                    &identity,
                    text(field(input, "cidFile")),
                ))
            }
            "gateContainerIdLineOf" => {
                let identity = gate_container_identity_of(
                    text(field(input, "runId")),
                    role_of(text(field(input, "role"))),
                );
                Value::String(gate_container_id_line_of(
                    &identity,
                    text(field(input, "id")),
                ))
            }
            "gateContainerNotCreatedLineOf" => {
                let identity = gate_container_identity_of(
                    text(field(input, "runId")),
                    role_of(text(field(input, "role"))),
                );
                Value::String(gate_container_not_created_line_of(
                    &identity,
                    text(field(input, "cidFile")),
                ))
            }
            "gateContainerNoIdLineOf" => {
                let identity = gate_container_identity_of(
                    text(field(input, "runId")),
                    role_of(text(field(input, "role"))),
                );
                Value::String(gate_container_no_id_line_of(
                    &identity,
                    text(field(input, "cidFile")),
                    integer(field(input, "waitedMilliseconds")),
                ))
            }
            other => panic!("case {id}: unknown gate identity operation {other}"),
        };
        processed += 1;
        assert_ok(id, field(case, "expected"), actual);
    }
    assert_eq!(processed, cases.len(), "every gate identity case replays");
}

/// Prove two runs and two roles own distinct names while one run shares its label.
///
/// What:
///     checks that a foreign run id never shares a name or label with this run,
///     and that suite and clippy share the label but not the name.
/// Why:
///     a label filter must list only this run's containers and a stop by name must hit one check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(suite.name).not.toBe(clippy.name);
/// expect(suite.label).toBe(clippy.label);
/// expect(suite.label).not.toBe(otherRun.label);
/// ```
#[test]
fn foreign_run_identities_keep_distinct_names_and_labels() {
    let run_id: &str = "native-HZPg8O";
    let foreign_run_id: &str = "native-OTHER1";
    let suite: GateContainerIdentity =
        gate_container_identity_of(run_id, GateContainerRole::Suite);
    let clippy: GateContainerIdentity =
        gate_container_identity_of(run_id, GateContainerRole::Clippy);
    let foreign: GateContainerIdentity =
        gate_container_identity_of(foreign_run_id, GateContainerRole::Suite);
    assert_ne!(suite.name, clippy.name, "the two checks have distinct names");
    assert_eq!(suite.label, clippy.label, "the two checks share one run label");
    assert_ne!(suite.name, foreign.name, "a foreign run id is not this run");
    assert_ne!(suite.label, foreign.label, "a foreign run label lists no container of this run");
}
