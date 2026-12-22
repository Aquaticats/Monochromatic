//! What:
//!  Replay of the committed campaign resume fixture cases.
//! Why:
//!  Every captured attempt open,
//!  seed,
//!  protocol record and rejection is compared against the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of resumeFixture.cases) await replay(testCase);
//! ```

/// What:
///  `JsObject` and `JsValue` build the returned resume record for comparison.
/// Why:
///  The fixture compares the attempt number,
///  report directory,
///  earlier names and seeded count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // return { number, reportDirectory, scoredBefore, seededMutants };
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// What:
///  `open_attempt` is the production resume record reader and writer.
/// Why:
///  Each case runs the real opening and seeding flow on its disposable directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await openAttempt({ evidence, inherited });
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_resume::open_attempt;
/// What:
///  Input helpers read the evidence path and optional inherited scored names.
/// Why:
///  Resume cases name the evidence directory and may carry pass-one names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // input.evidence.replaceAll('<root>', root)
/// ```
use super::input_fields::{
    input_string,
    optional_input_scored_names,
    scored_names_value,
};
/// What:
///  `OperationOutcome` and `replay_fixture` drive cases and compare outcomes.
/// Why:
///  Every resume case shares setup,
///  result,
///  error and filesystem comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(resumeFixture, operations);
/// ```
use super::replay_support::{
    OperationOutcome,
    replay_fixture,
};
/// What:
///  `Path` names the disposable case root.
/// Why:
///  Evidence paths replace their `<root>` token with this directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const root = await mkdtempDisposable(...);
/// ```
use std::path::Path;

/// What:
///  `replay()` runs every committed resume fixture case.
/// Why:
///  The fixture test calls one entry point for this record kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(fixture, operations);
/// ```
pub fn replay() {
    replay_fixture(
        include_str!("../../fixtures/mutation-records/campaign-resume.json"),
        &[("openAttempt", open)],
    );
}

/// What:
///  `open(input, root)` replays one `openAttempt` case.
/// Why:
///  First attempts,
///  resumed attempts,
///  inherited names and stale entries are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const prepared = await openAttempt({ evidence, inherited });
/// ```
fn open(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let evidence = input_string(input, "evidence", root);
    let inherited = optional_input_scored_names(input, "inherited");
    match open_attempt(&evidence, inherited.as_ref()) {
        Ok(attempt) => {
            // What: Create the ordered JSON object that mirrors the TypeScript return fields.
            // Why:  Fixture expected values name these fields in camelCase.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const record = {};
            // ```
            let mut record = JsObject::new();
            record.set(
                "number".to_string(),
                JsValue::number_from_integer(attempt.number as i64),
            );
            record.set(
                "reportDirectory".to_string(),
                JsValue::string(&attempt.report_directory),
            );
            record.set(
                "scoredBefore".to_string(),
                scored_names_value(&attempt.scored_before),
            );
            record.set(
                "seededMutants".to_string(),
                JsValue::number_from_integer(attempt.seeded_mutants as i64),
            );
            return OperationOutcome::Value(JsValue::object(record));
        }
        Err(error) => {
            return OperationOutcome::Error(error);
        }
    }
}
