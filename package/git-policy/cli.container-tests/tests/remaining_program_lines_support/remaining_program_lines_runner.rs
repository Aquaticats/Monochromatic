//! What:
//!  One committed program dependency case replayed against both round
//!  thirteen and round eleven.
//! Why:
//!  The TypeScript test reads both rounds from one tree,
//!  while the earlier corpus runner compared only round thirteen.
//!  This runner invokes round eleven too and compares both captured readings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const answered = await readBothLines(root);
//! // expect(answered.thirteen).toEqual(expected.thirteen);
//! // expect(answered.eleven).toEqual(expected.eleven);
//! ```

/// Import the fixture materializer and mode restorer.
use super::remaining_program_lines_outcomes::{
    eleven_outcome,
    thirteen_outcome,
};
/// Import the outcome normalization and envelope comparison helpers.
use super::split_program_dependencies_fixture_tree::{
    materialize_case,
    restore_modes,
};
/// Import the outcome comparison helper.
use super::split_program_dependencies_normalization::{
    compare_envelope,
    normalize_value,
};
/// Import JSON values for captured outcome envelopes.
use serde_json::Value;
/// Import the borrowed path type for the disposable root.
use std::path::Path;

/// What:
///  Replay one committed fixture case through both rounds and compare every
///  captured field.
/// Why:
///  The TypeScript test asserts the round thirteen reading and the round
///  eleven reading on one tree,
///  so a mismatch in either round fails this case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it({ name: caseName, fn() { const answered = await readBothLines(root); ... } });
/// ```
pub fn run_both_lines(case_name: &str) {
    // What: `materialize_case` copies the base tree, overlay, removals and
    // modes into a fresh disposable folder and parses its case.json.
    // Why: Each case needs its own tree so it never reads another case's state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const materialized = materializeCase(caseName);
    // ```
    let materialized = materialize_case(case_name);
    // What: The borrowed root path inside the disposable folder.
    // Why: Both rounds and the normalization name paths under this root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = materialized.root;
    // ```
    let root: &Path = materialized.root.as_path();
    // What: The round thirteen outcome envelope read from this tree.
    // Why: The TypeScript test asserts the thirteen reading first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thirteen = await roundThirteen({ root });
    // ```
    let thirteen_raw: Value = thirteen_outcome(root);
    // What: The round eleven outcome envelope read from the same tree.
    // Why: The TypeScript test asserts the eleven reading beside round
    // thirteen on that same tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const eleven = await roundEleven({ root, sources });
    // ```
    let eleven_raw: Value = eleven_outcome(root);
    restore_modes(root, &materialized.case_json);
    // What: The disposable root as text, replaced inside normalized readings.
    // Why: Captured envelopes name `<root>` instead of the temporary path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootText = materialized.root;
    // ```
    let root_text: String = materialized.root.to_string_lossy().into_owned();
    // What: The normalized round thirteen outcome.
    // Why: It is compared directly with the captured thirteen envelope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thirteen = normalizeValue(thirteenRaw, rootText);
    // ```
    let thirteen: Value = normalize_value(&thirteen_raw, root_text.as_str());
    // What: The normalized round eleven outcome.
    // Why: It is compared directly with the captured eleven envelope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const eleven = normalizeValue(elevenRaw, rootText);
    // ```
    let eleven: Value = normalize_value(&eleven_raw, root_text.as_str());
    // What: The captured object holding both expected readings.
    // Why: Both expected envelopes live under one case's `expected` member.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = materialized.caseJson.expected;
    // ```
    let expected: &Value = &materialized.case_json["expected"];
    // What: The captured round thirteen envelope.
    // Why: The comparison requires the field rather than falling back to the
    // whole case record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedThirteen = expected.thirteen;
    // ```
    let expected_thirteen: &Value = match expected.get("thirteen") {
        Some(found) => found,
        None => panic!("case {case_name} carries no captured round thirteen outcome"),
    };
    // What: The captured round eleven envelope.
    // Why: The comparison requires the field that the earlier runner ignored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedEleven = expected.eleven;
    // ```
    let expected_eleven: &Value = match expected.get("eleven") {
        Some(found) => found,
        None => panic!("case {case_name} carries no captured round eleven outcome"),
    };
    // What: `compare_envelope` asserts the actual envelope equals the expected
    // one after dropping refusal fields the capture omits.
    // Why: Round thirteen is compared exactly as the earlier corpus runner did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(thirteen).toEqual(expectedThirteen);
    // ```
    compare_envelope(
        &thirteen,
        expected_thirteen,
        format!("{case_name} round thirteen").as_str(),
    );
    // What: The same full comparison for round eleven.
    // Why: This closes the gap where the earlier runner never invoked round
    // eleven.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(eleven).toEqual(expectedEleven);
    // ```
    compare_envelope(
        &eleven,
        expected_eleven,
        format!("{case_name} round eleven").as_str(),
    );
    drop(materialized.temporary);
}
