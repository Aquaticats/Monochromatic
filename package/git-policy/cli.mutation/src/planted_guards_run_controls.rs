//! Run planted controls serially and write the results file before reporting failures.
//!
//! What:
//!  One serial results iterator runs each table row after the previous container is removed,
//!  collects every result,
//!  writes `planted-controls.json`,
//!  then refuses on an uncompiled or unnoticed removal.
//! Why:
//!  A failing campaign keeps its evidence and never runs two planted containers at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls.ts: plantedControlResults, runPlantedControls
//! ```

/// Import the complete planted controls table.
///
/// What:
///     `planted_controls` builds the forty-five rows in captured entry,
///     commit and landing order.
///     Its sibling taking a caller's table would miss the campaign's fixed rows.
/// Why:
///     the public serial runner plants the complete table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plantedControls } from './native-planted-controls.ts';
/// ```
use crate::planted_guards_controls::planted_controls;
/// Import the one-control runner.
///
/// What:
///     `run_planted_control` plants one row and removes its container.
///     Its sibling running all rows in parallel would break the serial contract.
/// Why:
///     each iterator step runs exactly one control and waits for its cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// yield runPlantedControl({ ...setting, control, index });
/// ```
use crate::planted_guards_run_control::run_planted_control;
/// Import the host seam used by every run.
///
/// What:
///     `PlantedGuardHost` provides Podman,
///     file and console effects.
///     Its sibling direct host calls would make recorded stand-in replay impossible.
/// Why:
///     the runner and its iterator share one injected host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface PlantedGuardHost { ... }
/// ```
use crate::planted_guards_host::PlantedGuardHost;
/// Import the result record collected for the results file.
///
/// What:
///     `PlantedControlResult` owns one control and its observations.
///     Its sibling an untyped map would lose result field order.
/// Why:
///     the collected results serialize as an ordered JSON array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const results: PlantedControlResult[] = [];
/// ```
use crate::planted_guards_result::{
    PlantedControlResult,
    results_json_value,
};
/// Import the shared setting record.
///
/// What:
///     `PlantedControlSetting` owns the image,
///     limits,
///     context and evidence paths.
///     Its sibling bare strings would lose field roles.
/// Why:
///     the serial runner passes this setting to each one-control run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedControlSetting = { base: string; limits: readonly string[]; context: string; evidence: string };
/// ```
use crate::planted_evidence_ensure::PlantedControlSetting;
/// Import the shared control record.
///
/// What:
///     `PlantedControl` owns the row fields.
///     Its sibling borrowed rows would tie the iterator to the table lifetime.
/// Why:
///     the iterator borrows a slice of controls for its steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// control: PlantedControl;
/// ```
use crate::planted_evidence_record::PlantedControl;
/// Import the shared refusal type.
///
/// What:
///     `PlantedEvidenceError` keeps NativeVerificationError and Node-style IO fields.
///     Its sibling a plain string would lose class names and codes.
/// Why:
///     writing the results file and reporting campaign failures use one error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the shared evidence JSON renderer.
///
/// What:
///     `evidence_json` renders two-space indented JSON plus one final newline.
///     Its sibling `serde_json::to_string_pretty` would sort keys and omit the captured layout.
/// Why:
///     the results file bytes must match `JSON.stringify(results, null, 2) + '\n'`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${JSON.stringify(results, null, 2)}\n`
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::evidence_json;
/// Import the Node-compatible path join helper.
///
/// What:
///     `join_path` joins the evidence directory and results file name.
///     Its sibling string concatenation would miss separators.
/// Why:
///     the results file stands at `join(evidence, 'planted-controls.json')`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(setting.evidence, 'planted-controls.json');
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
/// Import borrowed filesystem paths.
///
/// What:
///     `Path` borrows the results file path for writing.
///     Its sibling `PathBuf` would allocate another owned path.
/// Why:
///     the host write method accepts borrowed paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string path
/// ```
use std::path::Path;

/// File name of the results list inside the evidence directory.
///
/// What:
///     A borrowed fixed name because both the writer and evidence listing use it.
///     Its sibling formatting per call would repeat the literal.
/// Why:
///     the campaign evidence file has this exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'planted-controls.json'
/// ```
pub const PLANTED_CONTROLS_RESULTS_NAME: &str = "planted-controls.json";

/// Serial iterator producing one planted control result at a time.
///
/// What:
///     `PlantedControlResults` borrows the host,
///     setting and controls slice and keeps the next index.
///     Its sibling collecting eagerly would run every control before a caller reads the first result.
/// Why:
///     the TypeScript async generator yields each control after the previous container is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function* plantedControlResults(setting) {
///   for (const [index, control] of plantedControls.entries()) yield runPlantedControl({ ...setting, control, index });
/// }
/// ```
pub struct PlantedControlResults<'state> {
    /// Host performing each control's Podman commands,
    /// files and console lines.
    host: &'state mut dyn PlantedGuardHost,
    /// Shared image,
    /// limits,
    /// context and evidence inputs.
    setting: &'state PlantedControlSetting,
    /// Borrowed control slice run in order.
    controls: &'state [PlantedControl],
    /// Index of the next control to run.
    next_index: usize,
}

/// Build one serial iterator over a control slice.
///
/// What:
///     `planted_control_results` starts an iterator at table index zero.
///     Its sibling exposing struct fields would let callers skip rows.
/// Why:
///     the serial runner iterates every row in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantedControlResults(setting);
/// ```
pub fn planted_control_results<'state>(
    host: &'state mut dyn PlantedGuardHost,
    setting: &'state PlantedControlSetting,
    controls: &'state [PlantedControl],
) -> PlantedControlResults<'state> {
    // What: Return an iterator holding the borrowed inputs and a zero index.
    // Why:  The next call runs the first control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { host, setting, controls, nextIndex: 0 };
    // ```
    return PlantedControlResults {
        host,
        setting,
        controls,
        next_index: 0,
    };
}

/// Produce one control result per iterator call,
/// serially and in table order.
impl Iterator for PlantedControlResults<'_> {
    /// One control's result or its refusal.
    type Item = Result<PlantedControlResult, PlantedEvidenceError>;

    /// Run the next control or stop after the last row.
    ///
    /// What:
    ///     `next` advances the index and calls `run_planted_control` once.
    ///     Its sibling returning all remaining results would run them without the caller's loop.
    /// Why:
    ///     each step completes its container removal before the next row starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// yield runPlantedControl({ ...setting, control, index });
    /// ```
    fn next(&mut self) -> Option<Self::Item> {
        // What: Stop when every control row already ran.
        // Why:  An exhausted iterator yields no more results.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (index >= controls.length) return;
        // ```
        if self.next_index >= self.controls.len() {
            return None;
        }
        // What: Copy the current index and advance the stored next index.
        // Why:  The current row keeps its own index for file names and console order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = nextIndex; nextIndex += 1;
        // ```
        let index: usize = self.next_index;
        self.next_index += 1;
        // What: Borrow the control row at this index.
        // Why:  The runner needs its name, file, edit and failing test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const control = controls[index];
        // ```
        let control: &PlantedControl = self.controls.get(index)?;
        // What: Run exactly one control with the borrowed host and setting.
        // Why:  The caller receives its result or refusal before the next row starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await runPlantedControl({ ...setting, control, index });
        // ```
        return Some(run_planted_control(
            self.host,
            self.setting,
            control,
            index,
        ));
    }
}

/// Plant every control of a given slice serially and write their results before failing.
///
/// What:
///     `run_planted_controls_of` iterates the slice,
///     writes `planted-controls.json`,
///     then reports uncompiled controls first and unnoticed controls second.
///     Its sibling throwing before writing would lose a failing campaign's evidence.
/// Why:
///     the complete table runner and fixture replay share this exact failure order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for await (const result of plantedControlResults(setting)) results.push(result);
/// await writeFile(join(evidence, 'planted-controls.json'), `${JSON.stringify(results, null, 2)}\n`);
/// if (unbuilt.length > 0) throw ...;
/// if (unnoticed.length > 0) throw ...;
/// ```
pub fn run_planted_controls_of(
    host: &mut dyn PlantedGuardHost,
    setting: &PlantedControlSetting,
    controls: &[PlantedControl],
) -> Result<(), PlantedEvidenceError> {
    // What: `results` collects each result in the iterator's table order.
    // Why:  The results file and failure lists read this collected list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const results: PlantedControlResult[] = [];
    // ```
    let mut results: Vec<PlantedControlResult> = Vec::new();
    // What: Visit every control serially until the iterator ends or one run fails.
    // Why:  A failed run keeps its own error and stops later controls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for await (const result of plantedControlResults(setting)) results.push(result);
    // ```
    for result in planted_control_results(host, setting, controls) {
        results.push(result?);
    }
    // What: `results_path` is the evidence file receiving the result list.
    // Why:  It is written before either failure check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resultsPath = join(setting.evidence, 'planted-controls.json');
    // ```
    let results_path: String =
        join_path(setting.evidence.as_str(), PLANTED_CONTROLS_RESULTS_NAME);
    // What: Render the result array as pretty JSON with one final newline.
    // Why:  The file bytes must match the captured formatting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = `${JSON.stringify(results, null, 2)}\n`;
    // ```
    let results_text: String = evidence_json(&results_json_value(results.as_slice()));
    // What: Write the results file through the host before checking failures.
    // Why:  A thrown campaign keeps its evidence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(resultsPath, text);
    // ```
    host.write_text(Path::new(results_path.as_str()), results_text.as_str())?;
    // What: `unbuilt` collects control names whose planted source did not compile.
    // Why:  Build failures are reported before unnoticed removals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unbuilt = results.filter((result) => result.buildFailure !== undefined);
    // ```
    let mut unbuilt: Vec<String> = Vec::new();
    for result in results.iter() {
        if result.build_failure.is_some() {
            unbuilt.push(result.control.name.clone());
        }
    }
    // What: Refuse when any planted source failed to compile.
    // Why:  No test ran for those controls, so their guards were never observed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (unbuilt.length > 0) throw new NativeVerificationError(`Planted guard removals did not compile, so no test could notice them: ${unbuilt.map(...).join('; ')}. The edit applies to the tested image's source; inspect ${setting.evidence}.`);
    // ```
    if !unbuilt.is_empty() {
        return Err(PlantedEvidenceError::verification(format!(
            "Planted guard removals did not compile, so no test could notice them: {}. The edit applies to the tested image's source; inspect {}.",
            unbuilt.join("; "),
            setting.evidence
        )));
    }
    // What: `unnoticed` collects control names whose removal no test noticed.
    // Why:  These removals show the campaign cannot be trusted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unnoticed = results.filter((result) => !result.noticed);
    // ```
    let mut unnoticed: Vec<String> = Vec::new();
    for result in results.iter() {
        if !result.noticed {
            unnoticed.push(result.control.name.clone());
        }
    }
    // What: Refuse when any control remained unnoticed.
    // Why:  Mutation results over such a suite cannot be trusted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (unnoticed.length > 0) throw new NativeVerificationError(`Planted guard removals were not noticed: ${unnoticed.map(...).join('; ')}. Mutation results cannot be trusted; inspect ${setting.evidence}.`);
    // ```
    if !unnoticed.is_empty() {
        return Err(PlantedEvidenceError::verification(format!(
            "Planted guard removals were not noticed: {}. Mutation results cannot be trusted; inspect {}.",
            unnoticed.join("; "),
            setting.evidence
        )));
    }
    // What: Return success after every control was noticed and the results file was written.
    // Why:  The campaign can trust removals this suite observed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// Plant the complete forty-five-control table serially.
///
/// What:
///     `run_planted_controls` builds `planted_controls` and delegates to the slice runner.
///     Its sibling taking a slice would not expose the campaign's fixed table entry point.
/// Why:
///     this is the Rust equivalent of the TypeScript `runPlantedControls(setting)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runPlantedControls(setting);
/// ```
pub fn run_planted_controls(
    host: &mut dyn PlantedGuardHost,
    setting: &PlantedControlSetting,
) -> Result<(), PlantedEvidenceError> {
    // What: Build the complete table in captured order.
    // Why:  The campaign runs all three families in spread order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controls = plantedControls;
    // ```
    let controls: Vec<PlantedControl> = planted_controls();
    // What: Delegate the serial run, results write and failure checks to the slice runner.
    // Why:  Both entry points keep the same behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runControls(controls);
    // ```
    return run_planted_controls_of(host, setting, controls.as_slice());
}
