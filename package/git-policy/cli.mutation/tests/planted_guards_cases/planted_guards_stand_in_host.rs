//! An inert recorded stand-in for the Podman and filesystem host of planted guard runs.
//!
//! What:
//!  `RecordedStandInHost` answers Podman calls from one fixture case's `standIn` record,
//!  records every call and console line,
//!  and performs file reads and writes in the disposable test folder.
//! Why:
//!  The Rust replay exercises the same runner behavior without real Podman or a container.

/// Import the typed recorded response records and outcome builders.
///
/// What:
///     The values module parses start and failure responses and builds command outcomes.
///     Its sibling duplicating those records here would grow this file past its limit.
/// Why:
///     the host answers calls with typed responses from the sibling module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RecordedStartResponse, RecordedFailure, outcome_of_failure, ... } from './planted_guards_stand_in_host_values.ts';
/// ```
use crate::planted_guards_stand_in_host_values::{
    RecordedFailure,
    RecordedStartResponse,
    failure_of,
    outcome_of_failure,
    refusal_outcome,
    start_response_of,
    success_outcome,
};
/// Import fixture root normalization from the shared test support.
///
/// What:
///     `normalize_root` replaces the disposable root in captured call arguments.
///     Its sibling comparing absolute paths would differ between runs.
/// Why:
///     recorded call arguments use `<root>` for the case root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(root, '<root>')
/// ```
use crate::planted_guards_test_support::normalize_root;
/// Import the shared command outcome record.
///
/// What:
///     `CommandOutcome` holds optional status,
///     optional signal name and both streams.
///     Its sibling a tuple would hide which string is stderr.
/// Why:
///     run refusals and the outcome judge read these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status?: number; signal?: string; stdout: string; stderr: string };
/// ```
use git_policy_cli_container_tests::base_image_command_process::CommandOutcome;
/// Import the shared planted-evidence refusal type.
///
/// What:
///     `PlantedEvidenceError` keeps NativeVerificationError and Node-style IO details.
///     Its sibling a string would lose error name and code.
/// Why:
///     command and file failures compare by name,
///     code and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
/// Import the host trait implemented by this stand-in.
///
/// What:
///     `PlantedGuardHost` is the runner's typed external-effect seam.
///     Its sibling direct calls to Podman would make recorded replay impossible.
/// Why:
///     the fixture test drives the production runner with recorded inert behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface PlantedGuardHost { ... }
/// ```
use git_policy_cli_mutation::planted_guards_host::PlantedGuardHost;
/// Import parsed JSON values for reading the recorded scenario.
///
/// What:
///     `Value` reads the fixture's stand-in object.
///     Its sibling a Rust struct deserializer would add derive requirements to the test.
/// Why:
///     the scenario is already parsed from the shared fixture file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Record<string, unknown>
/// ```
use serde_json::Value;
/// Import the ordered string map for image files and indexed start responses.
///
/// What:
///     `BTreeMap` owns string-keyed lookups with deterministic iteration.
///     Its sibling `HashMap` has no stable iteration order for error diagnostics.
/// Why:
///     scenario lookup by file path and container index is direct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map<string, string>()
/// ```
use std::collections::BTreeMap;
/// Import filesystem calls for recorded copies and host file effects.
///
/// What:
///     `fs` reads and writes the disposable fixture files.
///     Its sibling `std::io::fs` does not exist.
/// Why:
///     the host trait's file methods use ordinary direct filesystem calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
/// ```
use std::fs;
/// Import the borrowed path type.
///
/// What:
///     `Path` borrows a host path for a file or copy call.
///     Its sibling `PathBuf` owns a path the stand-in only reads.
/// Why:
///     file operations take borrowed paths without allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string path
/// ```
use std::path::Path;

/// The marker followed by the relative package file inside a container path.
///
/// What:
///     A borrowed path text because every recorded copy uses this fixed prefix.
///     Its sibling an owned `String` would repeat the constant.
/// Why:
///     recorded container paths start with this package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '/work/package/git-policy/cli/'
/// ```
const CONTAINER_PACKAGE_PREFIX: &str = "/work/package/git-policy/cli/";
/// The image root prefix of a control file outside this package.
///
/// What:
///     A borrowed path text because a lifted package's file starts at `/work/package/`.
///     Its sibling the package prefix names this crate's folder alone.
/// Why:
///     a control may name a file of a lifted package under `/work`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '/work/'
/// ```
const CONTAINER_ROOT_PREFIX: &str = "/work/";

/// The inert recorded host used by fixture replay.
///
/// What:
///     `RecordedStandInHost` owns the scenario tables,
///     container counter,
///     recorded calls and console lines.
///     Its sibling the production host would run real Podman commands.
/// Why:
///     replay verifies the runner's order,
///     files,
///     outputs and errors without external actions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordedStandInHost implements PlantedGuardHost { ... }
/// ```
pub struct RecordedStandInHost {
    /// Relative package file path to recorded image source text.
    image_files: BTreeMap<String, String>,
    /// Container index to recorded start response.
    start_by_index: BTreeMap<String, RecordedStartResponse>,
    /// Fallback start response when no indexed one exists.
    start_default: Option<RecordedStartResponse>,
    /// Action name to recorded command failure.
    failures: BTreeMap<String, RecordedFailure>,
    /// Whether a successful copy-out deliberately leaves no destination file.
    omit_copy_out_destination: bool,
    /// Next numeric container identifier suffix.
    next_container: usize,
    /// Every recorded argument array in call order.
    calls: Vec<Vec<String>>,
    /// Every console line written through the host.
    logs: Vec<String>,
}

/// Methods that build and inspect one recorded stand-in host.
impl RecordedStandInHost {
    /// Build a stand-in host from a fixture case's `standIn` JSON object.
    ///
    /// What:
    ///     `from_scenario` reads image files,
    ///     start responses,
    ///     command failures and the omitted-destination flag.
    ///     Its sibling a constructor taking many arguments would crowd every case.
    /// Why:
    ///     fixture cases carry their complete inert behavior in one JSON record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RecordedStandInHost(input.standIn);
    /// ```
    pub fn from_scenario(scenario: &Value) -> RecordedStandInHost {
        // What: `image_files` maps relative package paths to recorded source text.
        // Why:  Copy-out answers from this map instead of a real image.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const imageFiles = new Map(Object.entries(scenario.imageFiles ?? {}));
        // ```
        let mut image_files: BTreeMap<String, String> = BTreeMap::new();
        if let Some(files) = scenario["imageFiles"].as_object() {
            for (relative, text) in files.iter() {
                image_files.insert(
                    relative.clone(),
                    text.as_str()
                        .expect("recorded image file is text")
                        .to_string(),
                );
            }
        }
        // What: `start_by_index` reads every indexed container start response.
        // Why:  Serial runs answer each control from its container index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const startByIndex = new Map(Object.entries(scenario.startByIndex ?? {}));
        // ```
        let mut start_by_index: BTreeMap<String, RecordedStartResponse> = BTreeMap::new();
        if let Some(indexed) = scenario["startByIndex"].as_object() {
            for (index, response) in indexed.iter() {
                start_by_index.insert(index.clone(), start_response_of(response));
            }
        }
        // What: `start_default` reads the optional fallback start response.
        // Why:  A scenario may specify one response for containers without an index override.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const startDefault = scenario.startDefault === undefined ? undefined : startResponseOf(scenario.startDefault);
        // ```
        let start_default: Option<RecordedStartResponse> = match scenario.get("startDefault") {
            Some(value) if value.is_object() => Some(start_response_of(value)),
            _other => None,
        };
        // What: `failures` reads each injectable command failure.
        // Why:  Refusal cases turn one Podman action nonzero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const failures = new Map(Object.entries(scenario.commandFailures ?? {}));
        // ```
        let mut failures: BTreeMap<String, RecordedFailure> = BTreeMap::new();
        if let Some(command_failures) = scenario["commandFailures"].as_object() {
            for (key, failure) in command_failures.iter() {
                failures.insert(key.clone(), failure_of(failure));
            }
        }
        // What: Build the host with fresh call, log and container counters.
        // Why:  Each case starts with container suffix zero and records its own calls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { imageFiles, startByIndex, startDefault, failures, omitCopyOutDestination: scenario.omitCopyOutDestination === true, next: 0, calls: [], logs: [] };
        // ```
        return RecordedStandInHost {
            image_files,
            start_by_index,
            start_default,
            failures,
            omit_copy_out_destination: scenario["omitCopyOutDestination"]
                .as_bool()
                .unwrap_or(false),
            next_container: 0,
            calls: Vec::new(),
            logs: Vec::new(),
        };
    }

    /// Borrow every console line recorded by the host.
    ///
    /// What:
    ///     `logs` returns the stored line slices in call order.
    ///     Its sibling returning only a count would hide the exact printed wording.
    /// Why:
    ///     fixture expected values list every console line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// host.logs
    /// ```
    pub fn logs(&self) -> &[String] {
        // What: Return the owned log lines as a borrowed slice.
        // Why:  The test compares the lines without cloning them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.logs;
        // ```
        return self.logs.as_slice();
    }

    /// Build the captured JSON array of every recorded Podman call.
    ///
    /// What:
    ///     `calls_value` wraps each argument array with the fixed program `podman` and normalizes the root path.
    ///     Its sibling returning raw paths would make expected values machine-specific.
    /// Why:
    ///     the fixture compares exact argument arrays and their order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// calls.map((args) => ({ program: 'podman', args: args.map((arg) => arg.replaceAll(root, '<root>')) }))
    /// ```
    pub fn calls_value(
        &self,
        root: &Path,
    ) -> Value {
        // What: `items` collects one object per recorded call in order.
        // Why:  Call order proves serial execution and cleanup placement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const items = [];
        // ```
        let mut items: Vec<Value> = Vec::new();
        // What: Visit every recorded argument array.
        // Why:  Each call becomes one captured object.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const args of calls) { ... }
        // ```
        for args in self.calls.iter() {
            // What: Normalize every argument's disposable root text.
            // Why:  Captured arguments use `<root>`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const normalized = args.map((arg) => arg.replaceAll(root, '<root>'));
            // ```
            let mut normalized: Vec<Value> = Vec::new();
            for argument in args.iter() {
                normalized.push(Value::String(normalize_root(root, argument.as_str())));
            }
            // What: Build the call object with program and normalized arguments.
            // Why:  The fixture shape names program and args.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // items.push({ program: 'podman', args: normalized });
            // ```
            let mut object = serde_json::Map::new();
            object.insert("program".to_string(), Value::String(String::from("podman")));
            object.insert("args".to_string(), Value::Array(normalized));
            items.push(Value::Object(object));
        }
        // What: Return the captured call array.
        // Why:  The test compares it with the expected calls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return items;
        // ```
        return Value::Array(items);
    }

    /// Answer one recorded Podman command before allow-failure handling.
    ///
    /// What:
    ///     `answer` checks injected failures and otherwise performs the recorded create,
    ///     copy,
    ///     start or remove behavior.
    ///     Its sibling applying allow-failure here would put refusal formatting in two places.
    /// Why:
    ///     run_podman applies one shared allow-failure rule to every answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const outcome = await answer(args);
    /// ```
    fn answer(
        &mut self,
        args: &[String],
    ) -> Result<CommandOutcome, PlantedEvidenceError> {
        // What: `action` borrows the first argument naming the Podman action.
        // Why:  Behavior and injected failure keys depend on it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const action = args[0] ?? '';
        // ```
        let action: &str = match args.first() {
            Some(word) => word.as_str(),
            None => "",
        };
        // What: Compute the failure key for copy direction and other actions.
        // Why:  Scenario failures are keyed by copy-out, copy-in, start, remove and create.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = action === 'cp' ? (args[1]?.includes(':') ? 'copy-out' : 'copy-in') : action === 'start' ? 'start' : action === 'rm' ? 'remove' : action === 'create' ? 'create' : undefined;
        // ```
        let failure_key: Option<&str> = match action {
            "cp" => {
                let first: &str = match args.get(1) {
                    Some(argument) => argument.as_str(),
                    None => "",
                };
                if first.contains(':') {
                    Some("copy-out")
                } else {
                    Some("copy-in")
                }
            }
            "start" => Some("start"),
            "rm" => Some("remove"),
            "create" => Some("create"),
            _other => None,
        };
        // What: Return the injected failure outcome when this action has one.
        // Why:  Refusal cases exercise errors before normal behavior.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (failure) return failureOutcome(failure);
        // ```
        if let Some(key) = failure_key
            && let Some(failure) = self.failures.get(key).cloned()
        {
            return Ok(outcome_of_failure(&failure));
        }
        // What: Dispatch create to its sequential identifier behavior.
        // Why:  Every control creates one new stand-in container.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (action === 'create') { ... }
        // ```
        if action == "create" {
            // What: Capture and advance the container suffix counter.
            // Why:  Calls and starts address distinct containers by number.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const number = next; next += 1;
            // ```
            let number: usize = self.next_container;
            self.next_container += 1;
            // What: Return status zero with the exact container identifier line.
            // Why:  The runner trims this stdout to its container ID.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { status: 0, signal: undefined, stdout: `standin-${number}\n`, stderr: '' };
            // ```
            return Ok(CommandOutcome {
                status: Some(0),
                signal: None,
                stdout: format!("standin-{number}\n"),
                stderr: String::new(),
            });
        }
        // What: Dispatch copy to recorded source or destination handling.
        // Why:  Copy-out reads the recorded image map and copy-in validates its destination.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (action === 'cp') { ... }
        // ```
        if action == "cp" {
            return self.answer_copy(args);
        }
        // What: Dispatch start to the indexed recorded response.
        // Why:  The scenario supplies each control's suite output and status.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (action === 'start') { ... }
        // ```
        if action == "start" {
            return Ok(self.answer_start(args));
        }
        // What: Answer removal with silent success.
        // Why:  The stand-in owns no real container to remove.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (action === 'rm') return { status: 0, signal: undefined, stdout: '', stderr: '' };
        // ```
        if action == "rm" {
            return Ok(success_outcome());
        }
        // What: Refuse an argument array that names no known action.
        // Why:  A fixture or runner change that sends unexpected arguments must not pass silently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { status: 1, signal: undefined, stdout: '', stderr: `unexpected stand-in arguments ${JSON.stringify(args)}\n` };
        // ```
        return Ok(refusal_outcome(
            format!("unexpected stand-in arguments {args:?}\n").as_str(),
        ));
    }

    /// Answer one recorded `cp` argument array.
    ///
    /// What:
    ///     `answer_copy` serves a copy out of the image from the recorded map or checks a copy into it.
    ///     Its sibling a real filesystem container would require Podman or directories.
    /// Why:
    ///     copied text reaches the runner's file reads and writes through this behavior.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (source.includes(':')) { ... } else { ... }
    /// ```
    fn answer_copy(
        &mut self,
        args: &[String],
    ) -> Result<CommandOutcome, PlantedEvidenceError> {
        // What: `source` and `destination` borrow the two copy operands.
        // Why:  Their colon and prefix distinguish directions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const source = args[1] ?? ''; const destination = args[2] ?? '';
        // ```
        let source: &str = match args.get(1) {
            Some(argument) => argument.as_str(),
            None => "",
        };
        let destination: &str = match args.get(2) {
            Some(argument) => argument.as_str(),
            None => "",
        };
        // What: Handle copy out of the recorded image when the source carries a container prefix.
        // Why:  The runner reads the image's own source text from the produced host file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (source.includes(':')) { ... }
        // ```
        if source.contains(':') {
            // What: Skip writing the destination when the case asks for a missing image copy.
            // Why:  This exercises the runner's host read refusal path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (omitCopyOutDestination) return { status: 0, signal: undefined, stdout: '', stderr: '' };
            // ```
            if self.omit_copy_out_destination {
                return Ok(success_outcome());
            }
            // What: Split the container identifier from its container path.
            // Why:  Only the relative package path selects a recorded image file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const containerPath = source.slice(source.indexOf(':') + 1);
            // ```
            let container_path: &str = match source.split_once(':') {
                Some((_identifier, path)) => path,
                None => "",
            };
            // What: Take the recorded image key after either allowed container prefix.
            // Why:  This crate's recordings name files from `src/`,
            //       and a lifted package's recording names its repository-relative path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (containerPath.startsWith('/work/package/git-policy/cli/')) return containerPath.slice(prefix.length);
            // if (containerPath.startsWith('/work/')) return containerPath.slice('/work/'.length);
            // return failure(`unexpected container source path ${containerPath}\n`);
            // ```
            let relative: &str = if container_path.starts_with(CONTAINER_PACKAGE_PREFIX) {
                &container_path[CONTAINER_PACKAGE_PREFIX.len()..]
            } else if container_path.starts_with(CONTAINER_ROOT_PREFIX) {
                &container_path[CONTAINER_ROOT_PREFIX.len()..]
            } else {
                return Ok(refusal_outcome(
                    format!("unexpected container source path {container_path}\n").as_str(),
                ));
            };
            // What: Find the recorded source text for that relative path.
            // Why:  Missing image files answer a deterministic refusal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const content = imageFiles.get(relative);
            // if (content === undefined) return failure(`recorded image holds no file ${relative}\n`);
            // ```
            let content: String = match self.image_files.get(relative) {
                Some(text) => text.clone(),
                None => {
                    return Ok(refusal_outcome(
                        format!("recorded image holds no file {relative}\n").as_str(),
                    ));
                }
            };
            // What: Create the host destination's parent directory when needed.
            // Why:  The fake Podman copy writes the destination file directly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // mkdirSync(dirname(destination), { recursive: true });
            // ```
            let destination_path: &Path = Path::new(destination);
            if let Some(parent) = destination_path.parent()
                && let Err(error) = fs::create_dir_all(parent)
            {
                return Err(PlantedEvidenceError::from_io(&error));
            }
            // What: Write the recorded image text to the host destination.
            // Why:  The runner reads this file next.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // writeFileSync(destination, content);
            // ```
            if let Err(error) = fs::write(destination_path, content.as_bytes()) {
                return Err(PlantedEvidenceError::from_io(&error));
            }
            // What: Return silent success for copy-out.
            // Why:  The runner ignores copy output on success.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { status: 0, signal: undefined, stdout: '', stderr: '' };
            // ```
            return Ok(success_outcome());
        }
        // What: Read the host source file for copy-in.
        // Why:  A real Podman copy would refuse a missing source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // readFileSync(source, 'utf8');
        // ```
        let _content: Vec<u8> = match fs::read(Path::new(source)) {
            Ok(bytes) => bytes,
            Err(error) => return Err(PlantedEvidenceError::from_io(&error)),
        };
        // What: Extract the container path after the destination's colon.
        // Why:  Copy-in must target the recorded package location.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const colon = destination.indexOf(':');
        // const containerPath = colon < 0 ? '' : destination.slice(colon + 1);
        // ```
        let container_path: &str = match destination.find(':') {
            Some(position) => &destination[position + 1..],
            None => "",
        };
        // What: Refuse a destination outside this crate's folder or the image root.
        // Why:  The stand-in accepts only control files of the tested image copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!containerPath.startsWith(prefix) && !containerPath.startsWith('/work/')) return failure(`unexpected container destination path ${containerPath}\n`);
        // ```
        if !container_path.starts_with(CONTAINER_PACKAGE_PREFIX)
            && !container_path.starts_with(CONTAINER_ROOT_PREFIX)
        {
            return Ok(refusal_outcome(
                format!("unexpected container destination path {container_path}\n").as_str(),
            ));
        }
        // What: Return silent success for copy-in.
        // Why:  The runner only needs the refusal boundary here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { status: 0, signal: undefined, stdout: '', stderr: '' };
        // ```
        return Ok(success_outcome());
    }

    /// Answer one recorded `start` argument array.
    ///
    /// What:
    ///     `answer_start` parses the container suffix and returns the indexed or default recorded response.
    ///     Its sibling always returning success would skip the noticed and build failure paths.
    /// Why:
    ///     suite output and exit state drive the verdict and results.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const response = startByIndex.get(index) ?? startDefault ?? { status: 0 };
    /// ```
    fn answer_start(
        &mut self,
        args: &[String],
    ) -> CommandOutcome {
        // What: Borrow the container identifier from the third argument.
        // Why:  Start arguments are `start --attach <id>`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const id = args[2] ?? '';
        // ```
        let id: &str = match args.get(2) {
            Some(argument) => argument.as_str(),
            None => "",
        };
        // What: Extract and validate the numeric suffix after `standin-`.
        // Why:  The index selects the recorded response.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const match = /^standin-(\d+)$/.exec(id);
        // if (!match) return failure(`unknown container id ${id}\n`);
        // ```
        let index_text: &str = match id.strip_prefix("standin-") {
            Some(rest) => rest,
            None => {
                return refusal_outcome(format!("unknown container id {id}\n").as_str());
            }
        };
        if index_text.parse::<usize>().is_err() {
            return refusal_outcome(format!("unknown container id {id}\n").as_str());
        }
        // What: Choose the indexed response or the default recorded response.
        // Why:  Serial runs index by container number and single cases usually use index zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chosen = startByIndex.get(String(index)) ?? startDefault;
        // ```
        let chosen: RecordedStartResponse = match self.start_by_index.get(index_text) {
            Some(response) => response.clone(),
            None => match self.start_default.as_ref() {
                Some(response) => response.clone(),
                None => RecordedStartResponse {
                    status: Some(0),
                    signal: None,
                    stdout: String::new(),
                    stderr: String::new(),
                },
            },
        };
        // What: Choose absent status when the response names a signal.
        // Why:  A signaled child has no exit code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = chosen.signal === undefined ? (chosen.status ?? 0) : undefined;
        // ```
        let status: Option<i32> = if chosen.signal.is_some() {
            None
        } else {
            Some(chosen.status.unwrap_or(0))
        };
        // What: Return the recorded outcome with its streams.
        // Why:  The runner judges this response and writes its log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { status, signal: chosen.signal, stdout: chosen.stdout, stderr: chosen.stderr };
        // ```
        return CommandOutcome {
            status,
            signal: chosen.signal,
            stdout: chosen.stdout,
            stderr: chosen.stderr,
        };
    }
}

/// Inert host effects for replay through the production planted runner.
impl PlantedGuardHost for RecordedStandInHost {
    /// Record,
    /// answer and enforce allow-failure for one Podman call.
    ///
    /// What:
    ///     `run_podman` records the argument array,
    ///     gets the recorded outcome,
    ///     and formats a nonzero refusal unless failure is allowed.
    ///     Its sibling skipping recording on failure would miss cleanup calls.
    /// Why:
    ///     replay compares every call including removals after errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// calls.push(args); const outcome = await answer(args); if (!allowFailure && outcome.status !== 0) throw ...; return outcome;
    /// ```
    fn run_podman(
        &mut self,
        args: &[String],
        allow_failure: bool,
    ) -> Result<CommandOutcome, PlantedEvidenceError> {
        // What: Record the complete argument array before answering it.
        // Why:  Failed calls also appear in the recorded call order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // calls.push([...args]);
        // ```
        self.calls.push(args.to_vec());
        // What: Get the recorded outcome or an IO refusal from copy handling.
        // Why:  Only a refused file operation propagates before outcome formatting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = await answer(args);
        // ```
        let outcome: CommandOutcome = self.answer(args)?;
        // What: Refuse a nonzero or signaled outcome when allow-failure is false.
        // Why:  The TypeScript runCommand formats one NativeVerificationError sentence here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!allowFailure && outcome.status !== 0) throw new NativeVerificationError(`${step} failed (status ${status}, signal ${signal}). ${stderr}`);
        // ```
        if !allow_failure && outcome.status != Some(0) {
            // What: Build the step name from program and first argument.
            // Why:  Refusal sentences name the action only, not every argument.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const step = args[0] === undefined ? 'podman' : `podman ${args[0]}`;
            // ```
            let step: String = match args.first() {
                Some(first) => format!("podman {first}"),
                None => String::from("podman"),
            };
            // What: Return the captured refusal sentence carrying status, signal and stderr.
            // Why:  Fixture cases compare its exact words.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeVerificationError(sentence);
            // ```
            return Err(PlantedEvidenceError::verification(format!(
                "{step} failed (status {}, signal {}). {}",
                outcome.status_text(),
                outcome.signal_text(),
                outcome.stderr
            )));
        }
        // What: Return the recorded outcome.
        // Why:  Allowed failures and successes reach the runner's verdict logic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return outcome;
        // ```
        return Ok(outcome);
    }

    /// Read one fixture file with Node-like lossy UTF-8 decoding.
    ///
    /// What:
    ///     `read_text` reads bytes and converts invalid UTF-8 to replacement characters.
    ///     Its sibling `read_to_string` would refuse bytes Node accepts.
    /// Why:
    ///     host reading mirrors the production host's decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readFile(path, 'utf8');
    /// ```
    fn read_text(
        &mut self,
        path: &Path,
    ) -> Result<String, PlantedEvidenceError> {
        // What: Read all bytes from the fixture path.
        // Why:  Decoding happens after the read so invalid bytes are replaced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = readFileSync(path);
        // ```
        let bytes: Vec<u8> = match fs::read(path) {
            Ok(content) => content,
            Err(error) => return Err(PlantedEvidenceError::from_io(&error)),
        };
        // What: Return the lossy UTF-8 string.
        // Why:  The occurrence check reads text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bytes.toString('utf8');
        // ```
        return Ok(String::from_utf8_lossy(bytes.as_slice()).into_owned());
    }

    /// Write one fixture file through the standard library.
    ///
    /// What:
    ///     `write_text` creates or truncates the path and writes UTF-8 bytes.
    ///     Its sibling atomic writing would add a temporary file absent from the capture.
    /// Why:
    ///     context copies,
    ///     logs and results use plain direct writes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeFileSync(path, text);
    /// ```
    fn write_text(
        &mut self,
        path: &Path,
        text: &str,
    ) -> Result<(), PlantedEvidenceError> {
        // What: Write bytes and map any failure to the shared Node-style error fields.
        // Why:  Directory destinations and missing parents keep captured codes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { writeFileSync(path, text); } catch (error) { throw error; }
        // ```
        return match fs::write(path, text.as_bytes()) {
            Ok(()) => Ok(()),
            Err(error) => Err(PlantedEvidenceError::from_io(&error)),
        };
    }

    /// Store one console line for later comparison.
    ///
    /// What:
    ///     `log_line` appends the line text to the recorded log list.
    ///     Its sibling printing to process stdout would pollute the test output.
    /// Why:
    ///     fixture cases compare console lines in order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// logs.push(line);
    /// ```
    fn log_line(
        &mut self,
        line: &str,
    ) {
        // What: Append an owned copy of the line.
        // Why:  The borrowed line may not outlive the runner call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // logs.push(line);
        // ```
        self.logs.push(String::from(line));
    }
}
