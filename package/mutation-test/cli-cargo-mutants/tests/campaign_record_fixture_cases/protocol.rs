//! What:
//!  Replay of the committed campaign protocol fixture cases.
//! Why:
//!  Every captured write and rejection of `recordStartedMarkerProtocol` is compared against the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of protocolFixture.cases) await replay(testCase);
//! ```

/// What:
///  `JsValue` is the JSON result tree the replay helpers compare.
/// Why:
///  A successful protocol write returns no value,
///  represented by JSON null in fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // return;
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;
/// What:
///  `record_started_marker_protocol` writes the protocol record under test.
/// Why:
///  Each case runs the real production writer on its disposable directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await recordStartedMarkerProtocol(attemptDirectory);
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_protocol::record_started_marker_protocol;
/// What:
///  `input_string` fills the case root into the attempt directory path.
/// Why:
///  Captured input paths keep `<root>` for replay anywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // input.attemptDirectory.replaceAll('<root>', root)
/// ```
use super::input_fields::input_string;
/// What:
///  `OperationOutcome` and `replay_fixture` drive the captured cases and compare values,
///  errors and filesystem state.
/// Why:
///  One shared replay checks every protocol case against the corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(protocolFixture, operations);
/// ```
use super::replay_support::{
    OperationOutcome,
    replay_fixture,
};
/// What:
///  `Path` names the disposable case root.
/// Why:
///  Each case runs in its own directory under the target temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const root = await mkdtempDisposable(...);
/// ```
use std::path::Path;

/// What:
///  `replay()` runs every committed protocol fixture case.
/// Why:
///  The fixture test calls one entry point for this record kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(fixture, operations);
/// ```
pub fn replay() {
    replay_fixture(
        include_str!("../../fixtures/mutation-records/campaign-protocol.json"),
        &[("recordStartedMarkerProtocol", record_protocol)],
    );
}

/// What:
///  `record_protocol(input, root) -> OperationOutcome` invokes `recordStartedMarkerProtocol` for one case.
///       `&serde_json::Value` borrows the case input and `&Path` borrows the case root.
/// Why:
///  The fixture operation name maps to the production writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fn = async (input, root) => recordStartedMarkerProtocol(input.attemptDirectory.replaceAll('<root>', root));
/// ```
fn record_protocol(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    // What: Read the case attempt directory with its root token filled in.
    // Why:  The writer creates the record in the disposable case tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attemptDirectory = input.attemptDirectory.replaceAll('<root>', root);
    // ```
    let attempt_directory = input_string(input, "attemptDirectory", root);
    // What: Run the production writer and classify its result.
    // Why:  Fixtures compare either success with no value or the exact error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await recordStartedMarkerProtocol(attemptDirectory); return { ok: true, value: null }; }
    // ```
    match record_started_marker_protocol(&attempt_directory) {
        Ok(()) => {
            // What: `OperationOutcome::Value(JsValue::Null)` records a void success.
            // Why:  The captured expected value for this operation is null.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { ok: true, value: null };
            // ```
            return OperationOutcome::Value(JsValue::Null);
        }
        Err(error) => {
            // What: `OperationOutcome::Error(error)` records the production failure.
            // Why:  Replay compares its class name and Node error code.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch (error) { return { ok: false, error }; }
            // ```
            return OperationOutcome::Error(error);
        }
    }
}
