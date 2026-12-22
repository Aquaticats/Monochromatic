//! Run one planted guard removal in its own container and judge its named test.
//!
//! What:
//!  Creates a container from the tested image,
//!  copies the control's source out,
//!  applies the unique edit,
//!  copies it back,
//!  runs the attached suite,
//!  writes its log and console line,
//!  and always removes the container.
//! Why:
//!  A removable guard must make its named test fail in the image that compiles the planted source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls.ts: runPlantedControl
//! ```

/// Import the host seam that performs Podman commands,
/// files and logging.
///
/// What:
///     `PlantedGuardHost` abstracts the external effects of one planted run.
///     Its sibling direct calls to Podman would make recorded stand-in replay impossible.
/// Why:
///     production and fixture tests share the same runner body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface PlantedGuardHost { ... }
/// ```
use crate::planted_guards_host::PlantedGuardHost;
/// Import every fixed Podman argument array and context path builder.
///
/// What:
///     The command helpers own the create,
///     copy,
///     start and remove argument arrays and indexed file paths.
///     Their sibling inline formatting would let directions or order drift.
/// Why:
///     the runner sends exact argument arrays and writes the captured file names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createContainer, join, runCommand calls from native-planted-controls.ts
/// ```
use crate::planted_guards_commands::{
    copy_in_arguments,
    copy_out_arguments,
    create_arguments,
    evidence_log_path,
    image_copy_path,
    planted_copy_path,
    remove_arguments,
    start_arguments,
};
/// Import the result record returned by one control run.
///
/// What:
///     `PlantedControlResult` owns the control and its observed status,
///     noticed flag and build failure.
///     Its sibling returning only a boolean would drop evidence for the results file.
/// Why:
///     the serial runner collects these results and writes them before throwing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedControlResult = PlantedControl & { status?: number; noticed: boolean; buildFailure?: string };
/// ```
use crate::planted_guards_result::PlantedControlResult;
/// Import the shared planted-control setting record.
///
/// What:
///     `PlantedControlSetting` owns the image,
///     container limits,
///     context and evidence directories.
///     Its sibling four loose path parameters would hide the setting shape.
/// Why:
///     the runner uses these values for arguments and evidence paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedControlSetting = { base: string; limits: readonly string[]; context: string; evidence: string };
/// ```
use crate::planted_evidence_ensure::PlantedControlSetting;
/// Import the shared refusal type.
///
/// What:
///     `PlantedEvidenceError` keeps NativeVerificationError and Node-style IO error fields.
///     Its sibling a string would lose name and code.
/// Why:
///     rejected fixture cases compare errors by name,
///     code and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the shared outcome judge and its input record.
///
/// What:
///     `judge_planted_run` classifies output as noticed,
///     not noticed or build failed.
///     Its sibling a second line scanner would duplicate the outcome port.
/// Why:
///     the single runner and campaign use one verdict rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { judgePlantedRun } from './native-planted-controls-outcome.ts';
/// ```
use crate::planted_evidence_outcome::{
    PlantedRunInput,
    PlantedRunVerdict,
    judge_planted_run,
};
/// Import the shared control record.
///
/// What:
///     `PlantedControl` owns name,
///     file,
///     from,
///     to and failing.
///     Its sibling borrowed fields would not outlive the table call.
/// Why:
///     run_planted_control receives one control and stores it in the result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// control: PlantedControl;
/// ```
use crate::planted_evidence_record::PlantedControl;
/// Import the reused JavaScript-compatible edit rule.
///
/// What:
///     `apply_plant_edit` counts split occurrences and expands dollar patterns in the replacement.
///     Its sibling a plain string replacement would mishandle duplicated matches and dollar markers.
/// Why:
///     the planted text must match the TypeScript generator semantics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const occurrences = original.split(control.from).length - 1;
/// original.replace(control.from, control.to);
/// ```
use git_policy_cli_container_tests::fuzz_controls_plant::{
    PlantedEditError,
    apply_plant_edit,
};
/// Import the JavaScript trimming helper for container IDs.
///
/// What:
///     `javascript_trimmed` removes ECMAScript whitespace from both ends of the container ID output.
///     Its sibling `str::trim` differs on U+FEFF and U+0085.
/// Why:
///     the TypeScript `created.stdout.trim()` uses JavaScript's trim rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// created.stdout.trim();
/// ```
use git_policy_cli_container_tests::installation_javascript_text::javascript_trimmed;
/// Import borrowed filesystem paths.
///
/// What:
///     `Path` borrows the host path passed to a file operation.
///     Its sibling `PathBuf` would allocate a second owned path.
/// Why:
///     the host trait accepts borrowed paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string path
/// ```
use std::path::Path;

/// Plant one guard removal in its own container and record whether its named control failed.
///
/// What:
///     `run_planted_control` creates the container,
///     runs the planting body,
///     removes the container on both success and failure,
///     and returns the control's result or refusal.
///     Its sibling skipping removal on body failure would leak containers.
/// Why:
///     every plant has exactly one container and leaves no container behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const container = await createContainer({ args: ['create', ...limits, base, 'cargo', 'nextest', ...] });
/// try { ... } finally { await runCommand({ command: 'podman', args: ['rm', '--force', container.id] }); }
/// ```
pub fn run_planted_control(
    host: &mut dyn PlantedGuardHost,
    setting: &PlantedControlSetting,
    control: &PlantedControl,
    index: usize,
) -> Result<PlantedControlResult, PlantedEvidenceError> {
    // What: `create_result` is the container creation outcome or refusal.
    // Why:  A failed creation has no container to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = await runCommand({ command: 'podman', args: ['create', ...] });
    // ```
    let create_args: Vec<String> = create_arguments(setting);
    // What: Run the captured creation command with no allow-failure.
    // Why:  A failed create must refuse before any copy or removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = await createContainer({ args: createArgs });
    // ```
    let created = host.run_podman(create_args.as_slice(), false)?;
    // What: `container_id` owns the trimmed ID text.
    // Why:  Copy and start arguments embed it and removal needs it after the body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id = created.stdout.trim();
    // ```
    let container_id: String = String::from(javascript_trimmed(created.stdout.as_str()));
    // What: Run the planting body while the container exists.
    // Why:  Its result or error is combined with the removal result below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = await plantAndRun(...);
    // ```
    let body: Result<PlantedControlResult, PlantedEvidenceError> =
        run_planted_control_body(host, setting, control, index, container_id.as_str());
    // What: Build the force-removal arguments for this container.
    // Why:  Both success and failure paths remove the created container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removeArgs = ['rm', '--force', container.id];
    // ```
    let remove_args: Vec<String> = remove_arguments(container_id.as_str());
    // What: Remove the container and keep its result separate from the body result.
    // Why:  The TypeScript disposal error can replace a successful return.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = await runCommand({ command: 'podman', args: removeArgs });
    // ```
    let removed: Result<git_policy_cli_container_tests::base_image_command_process::CommandOutcome, PlantedEvidenceError> =
        host.run_podman(remove_args.as_slice(), false);
    // What: Combine the body and removal outcomes without discarding a refusal.
    // Why:  A successful body with failed removal must refuse; a failed body keeps its own error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (body failed) throw bodyError; if (removed failed) throw removalError; return body;
    // ```
    return match (body, removed) {
        (Ok(result), Ok(_removed)) => Ok(result),
        (Err(error), Ok(_removed)) => Err(error),
        (Ok(_result), Err(error)) => Err(error),
        (Err(error), Err(_removed_error)) => Err(error),
    };
}

/// Run one control's copies,
/// edit,
/// attached suite,
/// log write and console line.
///
/// What:
///     `run_planted_control_body` reads the image copy,
///     requires one exact match,
///     writes the edited copy,
///     copies it back,
///     starts the suite,
///     judges both streams,
///     writes the evidence log and prints the console line.
///     Its sibling placing removal inside would run removal before writing evidence on errors.
/// Why:
///     each step acts in the captured order while the caller owns container cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCommand({ command: 'podman', args: ['cp', `${id}:${containerSource}/${control.file}`, imageCopy] });
/// const original = await readFile(imageCopy, 'utf8');
/// ...
/// ```
fn run_planted_control_body(
    host: &mut dyn PlantedGuardHost,
    setting: &PlantedControlSetting,
    control: &PlantedControl,
    index: usize,
    container_id: &str,
) -> Result<PlantedControlResult, PlantedEvidenceError> {
    // What: `image_copy` is the host file receiving the image's own source.
    // Why:  The edit starts from the tested image copy, not the host tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const imageCopy = join(context, `image-${String(index)}.rs`);
    // ```
    let image_copy: String = image_copy_path(setting, index);
    // What: `copy_out_args` copies the control's file from the container to `image_copy`.
    // Why:  The planted file must fit the sibling sources baked into the tested image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copyOut = ['cp', `${container.id}:${containerSource}/${control.file}`, imageCopy];
    // ```
    let copy_out_args: Vec<String> =
        copy_out_arguments(container_id, control, image_copy.as_str());
    // What: Run copy-out and ignore its captured stdout and stderr on success.
    // Why:  A failed copy must refuse before reading the host file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runCommand({ command: 'podman', args: copyOut, capture: true });
    // ```
    let _copied_out = host.run_podman(copy_out_args.as_slice(), false)?;
    // What: Read the copied source text as UTF-8.
    // Why:  The occurrence check reads the image file as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const original = await readFile(imageCopy, 'utf8');
    // ```
    let original: String = host.read_text(Path::new(image_copy.as_str()))?;
    // What: Count occurrences and build the edited source text.
    // Why:  The replacement must match JavaScript split and replace semantics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const occurrences = original.split(control.from).length - 1;
    // if (occurrences !== 1) throw new NativeVerificationError(...);
    // const plantedText = original.replace(control.from, control.to);
    // ```
    let planted_text: String = match apply_plant_edit(
        control.name.as_str(),
        control.file.as_str(),
        original.as_str(),
        control.from.as_str(),
        control.to.as_str(),
    ) {
        Ok(text) => text,
        Err(PlantedEditError::MatchesWrongCount {
            occurrences,
            ..
        }) => {
            return Err(PlantedEvidenceError::verification(format!(
                "Planted control \"{}\" matches {} times in {} of the tested image; it must match exactly once.",
                control.name, occurrences, control.file
            )));
        }
    };
    // What: `planted_path` is the host file receiving the edited source.
    // Why:  Podman copies this file into the tested image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const planted = join(context, `planted-${String(index)}.rs`);
    // ```
    let planted_path: String = planted_copy_path(setting, index);
    // What: Write the edited source text to the planted host file.
    // Why:  The next copy sends this exact text into the image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(planted, plantedText);
    // ```
    host.write_text(Path::new(planted_path.as_str()), planted_text.as_str())?;
    // What: `copy_in_args` sends the planted text into the container.
    // Why:  The suite compiles and runs the planted source after this copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copyIn = ['cp', planted, `${container.id}:${containerSource}/${control.file}`];
    // ```
    let copy_in_args: Vec<String> =
        copy_in_arguments(container_id, control, planted_path.as_str());
    // What: Run copy-in and ignore its captured output on success.
    // Why:  A failed copy refuses before any suite start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runCommand({ command: 'podman', args: copyIn, capture: true });
    // ```
    let _copied_in = host.run_podman(copy_in_args.as_slice(), false)?;
    // What: `start_args` starts the created container attached for output capture.
    // Why:  The planted suite's both streams become the judged output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = await runCommand({ command: 'podman', args: ['start', '--attach', container.id], capture: true, allowFailure: true });
    // ```
    let start_args: Vec<String> = start_arguments(container_id);
    // What: Run the suite with allow-failure so its exit status is judged rather than thrown.
    // Why:  A nonzero exit is expected when the named test notices the guard removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = await runCommand({ ..., allowFailure: true });
    // ```
    let run = host.run_podman(start_args.as_slice(), true)?;
    // What: Copy the optional status before judging output.
    // Why:  The status is stored in the result after the verdict consumes a borrow of output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = run.status;
    // ```
    let status: Option<i32> = run.status;
    // What: Join both streams with exactly one newline as the TypeScript does.
    // Why:  The judge and evidence log read this combined output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = `${run.stdout}\n${run.stderr}`;
    // ```
    let output: String = format!("{}\n{}", run.stdout, run.stderr);
    // What: Judge what the suite run showed for the named test.
    // Why:  The verdict selects console text and result fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verdict = judgePlantedRun({ output, ...(run.status === undefined ? {} : { status: run.status }), failing: control.failing });
    // ```
    let verdict: PlantedRunVerdict = judge_planted_run(&PlantedRunInput {
        output: output.as_str(),
        status,
        failing: control.failing.as_str(),
    });
    // What: `log_path` is the evidence file receiving both streams.
    // Why:  The campaign keeps one log per control even when removal later fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logPath = join(evidence, `planted-${String(index)}.log`);
    // ```
    let log_path: String = evidence_log_path(setting, index);
    // What: Write the combined output to the evidence log.
    // Why:  A failing campaign keeps the evidence of each observation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(logPath, output);
    // ```
    host.write_text(Path::new(log_path.as_str()), output.as_str())?;
    // What: Build the console sentence for the verdict kind.
    // Why:  The captured output distinguishes noticed, unnoticed and uncompiled runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = verdict.kind === 'build-failed' ? `Planted control "${control.name}": the planted source did not compile, so no test ran:\n${verdict.detail}` : `Planted control "${control.name}": ${verdict.kind === 'noticed' ? 'noticed' : 'NOT noticed'} by ${control.failing}`;
    // ```
    let console_line: String = match verdict {
        PlantedRunVerdict::BuildFailed {
            ref detail,
        } => format!(
            "Planted control \"{}\": the planted source did not compile, so no test ran:\n{}",
            control.name, detail
        ),
        PlantedRunVerdict::Noticed => format!(
            "Planted control \"{}\": noticed by {}",
            control.name, control.failing
        ),
        PlantedRunVerdict::NotNoticed => format!(
            "Planted control \"{}\": NOT noticed by {}",
            control.name, control.failing
        ),
    };
    // What: Emit the console line through the host sink.
    // Why:  Every control prints one line in table order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(line);
    // ```
    host.log_line(console_line.as_str());
    // What: Split the verdict into the noticed boolean and optional build detail.
    // Why:  The result object stores both observations without a verdict tag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const noticed = verdict.kind === 'noticed';
    // const buildFailure = verdict.kind === 'build-failed' ? verdict.detail : undefined;
    // ```
    let (noticed, build_failure): (bool, Option<String>) = match verdict {
        PlantedRunVerdict::Noticed => (true, None),
        PlantedRunVerdict::NotNoticed => (false, None),
        PlantedRunVerdict::BuildFailed {
            detail,
        } => (false, Some(detail)),
    };
    // What: Return the control copy with its observed status and verdict fields.
    // Why:  The serial runner collects this record for the results file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...control, ...(status === undefined ? {} : { status }), noticed, ...(buildFailure === undefined ? {} : { buildFailure }) };
    // ```
    return Ok(PlantedControlResult {
        control: control.clone(),
        status,
        noticed,
        build_failure,
    });
}
