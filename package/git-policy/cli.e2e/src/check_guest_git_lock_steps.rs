//! What:
//!  The pool,
//!  arm,
//!  recipe and whole-run steps of the managed-Git-lock guest driver.
//! Why:
//!  Each step runs through the shared guest execution seams,
//!  with the recorded virtual-provider hostname and the captured script text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await guest({ chosen, script, log, timeoutMilliseconds });
//! await recipe({ chosen, step, backend });
//! ```

/// What:
///  The shared guest script and step helpers for one managed-lock run.
///  `GuestChosen` owns the guest name and log folder (sibling
///  `GuestDriverOptions` also carries the step word and keep flag).
/// Why:
///  Every operation takes the same chosen guest and the driver's context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// ```
use crate::check_guest_git_lock_constants::{
    ARM_LOG,
    ARM_TIMEOUT_MS,
    CRATE_BUILD_TIMEOUT_MS,
    EXPECTED_MARKERS,
    LABEL,
    SKIP_WORD,
};

/// What:
///  The driver's output sink trait and whole-run reporter adapter.
///  `DriverOutput` receives each complete line (sibling `String` would lose
///  the timing of lines relative to child output) and `SinkGuestRunReporter` turns whole-run events into lines.
/// Why:
///  The reporter writes kept-guest and destruction warnings through this sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line);
/// ```
use crate::check_guest_git_lock_output::{
    DriverOutput,
    SinkGuestRunReporter,
};

/// What:
///  The three guest script builders.
///  Each returns an owned `String` script (sibling `&str` would borrow a dropped local).
/// Why:
///  The pool,
///  build and arm steps send these exact scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { poolScript, buildScript, armScript } from './managed-git-lock-guest.ts';
/// ```
use crate::check_guest_git_lock_scripts::{
    arm_script,
    build_script,
    pool_script,
};

/// What:
///  The shared backend-words builder that applies a recorded virtual provider.
///  `GuestScriptBackendWords` owns the words and hostname rule (sibling
///  `GuestBackend` carries the kind and source record).
/// Why:
///  A virtual-provider guest's hostname check reads its provider record,
///  which the shared hook without a provider does not carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// executionBackendWordsWithProvider(backend, provider);
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::execution_backend_words_with_provider;

/// What:
///  The shared snapshot push and recipe step operations.
///  `push_worktree_snapshot` takes an owned package root path (sibling
///  `push_worktree_snapshot_in_checkout` resolves the test-fixed manifest path,
///  which a library test cannot replace).
/// Why:
///  The driver pushes the wrapper snapshot and runs the recipe's create,
///  prepare and destroy steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushWorktreeSnapshot, recipe } from './mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::{
    push_worktree_snapshot,
    recipe,
};

/// What:
///  The program runner trait the steps borrow.
///  A generic runner lets production use the shared supervisor and tests
///  supply an isolated environment (sibling concrete runner would fix one).
/// Why:
///  Every step command and pull uses the runner's `run_step` and `run_quiet`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(program, argumentWords, { env });
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;

/// What:
///  The shared step command helpers and log reader.
///  `run_step_command` returns the exit status of a logged command (sibling
///  `run_required_step_command` keeps failed output and throws its own refusal,
///  which the guest script step does not do).
/// Why:
///  Guest script steps and the pull's guest probe use these wrappers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runStepCommand, readLog } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::{
    read_log,
    run_quiet_step_command,
    run_step_command,
};

/// What:
///  The shared whole-run lifecycle and its step-set trait.
///  `run_whole_guest_run` takes one mutable step set and one reporter (sibling
///  free functions would repeat its destruction order).
/// Why:
///  The driver's `all` step creates,
///  prepares,
///  works and destroys in the shared order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWholeGuestRun } from './mvm-guest-whole-run.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunStepSet,
    run_whole_guest_run,
};

/// What:
///  The resolved backend and virtual-provider record helpers.
///  `GuestBackend` owns the backend words and `recorded_provider_of` returns
///  the record's provider word (sibling `GuestBackendKind` is the closed enum).
/// Why:
///  The driver resolves the hostname and provider records from these shared
///  operations instead of repeating backend tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordedProviderOf, providerRecordsFolder } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    provider_records_folder,
    recorded_provider_of,
};

/// What:
///  The guest facts record passed to the shared recipe and snapshot helpers.
///  `GuestFacts` owns the name and log folder (sibling `GuestChosen` is the same pair under another module's name).
/// Why:
///  The shared host commands accept that record for the guest they act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestFacts = { name: string; logDir: string };
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;

/// What:
///  The pulled-log marker and `SKIP` checks.
///  Both functions borrow the whole log text (sibling `String` would copy it)
///  and return a typed refusal when the log lacks a claim or holds a skip.
/// Why:
///  The driver rejects an arm that returned without performing its markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsLineStartingWith, requireMarkers } from './mvm-guest-arm-log.ts';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};

/// What:
///  The backend-words record the script helpers consume.
///  It owns the words and hostname rule (sibling `GuestBackend` also owns
///  provider-record access this record leaves to its caller).
/// Why:
///  The guest command line and `mvm` arguments are built from this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestBackendWords = { mvmArgumentWords; rootWords; guestSharedFolder; ... };
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;

/// What:
///  The chosen guest name and log folder.
///  `GuestChosen` owns both strings (sibling `&str` would borrow from the parsed command line).
/// Why:
///  Every step names the guest and the folder its logs land in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestChosen = { name: string; logDir: string };
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

/// What:
///  The shared guest log pull with its absent/held/unknown probe.
///  `pull_guest_log` borrows the chosen guest and reads the pulled file
///  (sibling `host` runs a required logged command that throws a tail).
/// Why:
///  The arm log is pulled back through `mvm pull` and an absent log reads as empty text while a failed copy refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pullGuestLog } from './mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_detached_log_files::pull_guest_log;

/// What:
///  The Node-compatible POSIX path join for host log paths.
///  `join_posix` returns an owned `String` because the TypeScript `join`
///  never lets an absolute log name replace the folder (sibling `Path::join` would replace it).
/// Why:
///  The pulled log path is `<logDir>/lock-arm.log`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// What:
///  The typed refusal of every guest driver step.
///  `GuestScriptRefusal` carries the class name and sentence (sibling
///  `io::Error` cannot express the captured `GuestDriverError` name).
/// Why:
///  Every step returns this refusal and the driver prints its name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError(message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///  The guest command line builder with hostname check and timeout.
///  It takes the backend words record and returns an owned `String` line
///  (sibling `String` manual join would repeat the quoting).
/// Why:
///  One `mvm exec` argument carries the whole bounded script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestCommandLine } from './mvm-guest-command-line.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::guest_command_line;

/// What:
///  The `mvm exec` argument builder and its nonzero-status refusal.
///  Both borrow the backend words and guest name for one build (sibling
///  `Vec<String>` manual push would repeat their order).
/// Why:
///  The script step passes these words to `mvm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestStepArgumentWords, guestExitStatus } from './mvm-guest-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_single_command::{
    guest_command_exit_refusal,
    guest_step_argument_words,
};

/// What:
///  The typed step and quiet request records.
///  Both records own their program,
///  argument words,
///  log and bound (sibling borrowed `&str` fields would tie them to callers).
/// Why:
///  The runner seams accept these records for logged and quiet commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestStepCommandRequest = { logDirectory; program; argumentWords; log; timeoutMilliseconds };
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};

/// What:
///  Interior mutability for the two pull closures that share one runner.
///  `RefCell` borrows `&mut R` for each call (sibling `&mut R` in both
///  closures at once is rejected by the borrow checker).
/// Why:
///  `pull_guest_log` hands the pull command and its guest probe separate closures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = sharedRunner;
/// ```
use std::cell::RefCell;

/// What:
///  The environment map keyed by variable name.
///  `BTreeMap` gives deterministic iteration and lookup by borrowed `&str`
///  (sibling `HashMap` is unordered and `Vec` needs linear lookup).
/// Why:
///  Backend and provider-record resolution read the driver's own environment
///  values without touching process-wide state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.MVM_BACKEND;
/// ```
use std::collections::BTreeMap;

/// What:
///  The borrowed filesystem path view for the wrapper package root.
///  `Path` borrows the caller's path (sibling `PathBuf` would own a copy for one snapshot copy).
/// Why:
///  The snapshot copy reads the wrapper crate entries below this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packageRoot = resolve(import.meta.dirname, '../../..');
/// ```
use std::path::Path;

/// What:
///  The values every step reads besides its runner and chosen guest.
///  All fields borrow the run's backend,
///  environment map and package root (sibling owned values would copy records
///  for every step).
/// Why:
///  One context keeps the provider record folder,
///  hostname and snapshot source the same across the steps of a run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// ```
pub struct ManagedLockGuestContext<'a> {
    /// The resolved backend the run drives.
    pub backend: &'a GuestBackend,
    /// The driver environment used for provider records and the environment default.
    pub environment: &'a BTreeMap<String, String>,
    /// The package folder above the wrapper crate's relative packages.
    pub package_root: &'a Path,
}

/// The provider word a virtual-provider machine's record names,
/// or empty text.
fn recorded_provider_for(
    context: &ManagedLockGuestContext<'_>,
    name: &str,
) -> String {
    // Only the virtual provider reads a record to choose its hostname.
    // Why: Concrete backends answer from their own kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (backend.kind !== 'local-beam-gcloud') return '';
    // ```
    if context.backend.kind != GuestBackendKind::LocalBeamGcloud {
        return String::new();
    }
    let override_value: Option<&str> = context
        .environment
        .get("MVM_PROVIDER_RECORDS_DIR")
        .map(String::as_str);
    let home_text: &str = context
        .environment
        .get("HOME")
        .map(String::as_str)
        .unwrap_or("");
    let folder: std::path::PathBuf =
        provider_records_folder(Path::new(home_text), override_value);
    return recorded_provider_of(name, folder.as_path());
}

/// The backend words with the virtual provider's recorded hostname applied.
fn backend_words_for(
    context: &ManagedLockGuestContext<'_>,
    name: &str,
) -> GuestScriptBackendWords {
    let provider: String = recorded_provider_for(context, name);
    return execution_backend_words_with_provider(context.backend, provider.as_str());
}

/// Run one guest script through `mvm exec` and answer its log text.
fn run_managed_script<R: ProgramRunner>(
    runner: &mut R,
    context: &ManagedLockGuestContext<'_>,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<String, GuestScriptRefusal> {
    let words: GuestScriptBackendWords = backend_words_for(context, chosen.name.as_str());
    let line: String = guest_command_line(
        chosen.name.as_str(),
        timeout_milliseconds,
        script,
        &words,
    );
    let argument_words: Vec<String> =
        guest_step_argument_words(&words, chosen.name.as_str(), line.as_str());
    let request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: chosen.log_dir.clone(),
        program: String::from("mvm"),
        argument_words,
        log: log.to_owned(),
        timeout_milliseconds,
    };
    let status: i32 = run_step_command(runner, &request)?;
    if status != 0 {
        return Err(guest_command_exit_refusal(status, log));
    }
    let log_path: String = join_posix(&[chosen.log_dir.clone(), log.to_owned()]);
    return read_log(log_path.as_str());
}

/// Run the file-backed pool guest script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pool({ chosen });
/// ```
pub fn run_pool_step<R: ProgramRunner>(
    runner: &mut R,
    context: &ManagedLockGuestContext<'_>,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = pool_script();
    run_managed_script(
        runner,
        context,
        chosen,
        script.as_str(),
        "guest-pool.log",
        ARM_TIMEOUT_MS,
    )?;
    return Ok(());
}

/// Run one recipe step with the shared host command operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step, backend });
/// ```
pub fn run_recipe_step<R: ProgramRunner>(
    runner: &mut R,
    context: &ManagedLockGuestContext<'_>,
    chosen: &GuestChosen,
    step: &str,
) -> Result<(), GuestScriptRefusal> {
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    return recipe(runner, &facts, step, &[], context.backend);
}

/// Run the whole arm:
/// snapshot push,
/// crate build,
/// pool,
/// arm,
/// pull and marker checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pushWorktreeSnapshot({ chosen });
/// await guest({ chosen, script: build, ... });
/// await pool({ chosen });
/// await guest({ chosen, script: arm, ... });
/// const pulled = await pullGuestLog({ chosen, file: ARM_LOG, log: 'host-pull-lock-arm.log' });
/// ```
pub fn run_work_step<R: ProgramRunner>(
    runner: &mut R,
    context: &ManagedLockGuestContext<'_>,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    push_worktree_snapshot(runner, context.backend, &facts, context.package_root)?;
    let build: String = build_script();
    run_managed_script(
        runner,
        context,
        chosen,
        build.as_str(),
        "guest-crate-build.log",
        CRATE_BUILD_TIMEOUT_MS,
    )?;
    run_pool_step(runner, context, chosen)?;
    let provider: String = recorded_provider_for(context, chosen.name.as_str());
    let hostname: String = context
        .backend
        .hostname_of_with_provider(chosen.name.as_str(), provider.as_str());
    let arm: String = arm_script(hostname.as_str());
    run_managed_script(
        runner,
        context,
        chosen,
        arm.as_str(),
        "guest-lock-arm.log",
        ARM_TIMEOUT_MS,
    )?;
    let words: GuestScriptBackendWords = backend_words_for(context, chosen.name.as_str());
    let pulled: String = {
        let handle = RefCell::new(runner);
        pull_guest_log(
            chosen,
            ARM_LOG,
            "host-pull-lock-arm.log",
            &words,
            |request: &GuestStepCommandRequest| {
                return run_step_command(&mut **handle.borrow_mut(), request);
            },
            |request: &GuestQuietCommandRequest| {
                return run_quiet_step_command(&mut **handle.borrow_mut(), request);
            },
        )?
    };
    let markers: Vec<String> = EXPECTED_MARKERS
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
    require_markers(
        pulled.as_str(),
        markers.as_slice(),
        "the pulled arm log",
        "the guest ran the arm without performing it",
    )?;
    if holds_line_starting_with(pulled.as_str(), SKIP_WORD) {
        return Err(GuestScriptRefusal::guest_driver(format!(
            "the pulled arm log holds a {SKIP_WORD} line, so the lock arm did not run"
        )));
    }
    return Ok(());
}

/// The shared step-set adapter for the `all` step.
struct ManagedLockRunSteps<'runner, 'context, Runner: ProgramRunner> {
    /// The runner the recipe and arm steps borrow.
    runner: &'runner mut Runner,
    /// The driver context shared by every step.
    context: &'context ManagedLockGuestContext<'context>,
}

/// What:
///     `impl<Runner: ProgramRunner> GuestRunStepSet for ManagedLockRunSteps<'_, '_, Runner>` supplies the four steps the
///     whole-run lifecycle calls:
///     create and prepare through the recipe step,
///     `work` through the arm work step,
///     and destroy through the recipe step.
/// Why:
///     The shared lifecycle runs those four in order and destroys the guest after a refused preparation or arm,
///     with the driver's runner and context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work, destroy };
/// ```
impl<Runner: ProgramRunner> GuestRunStepSet for ManagedLockRunSteps<'_, '_, Runner> {
    /// Create the guest through its recipe step.
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_recipe_step(self.runner, self.context, chosen, "create");
    }

    /// Prepare the guest through its recipe step.
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_recipe_step(self.runner, self.context, chosen, "prepare");
    }

    /// Perform the arm through its work step.
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_work_step(self.runner, self.context, chosen);
    }

    /// Take the guest away through its recipe step.
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_recipe_step(self.runner, self.context, chosen, "destroy");
    }
}

/// Create,
/// prepare,
/// work and destroy through the shared whole-run order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await all({ chosen });
/// ```
pub fn run_all_step<'context, Runner: ProgramRunner, Output: DriverOutput>(
    runner: &mut Runner,
    context: &'context ManagedLockGuestContext<'context>,
    chosen: &GuestChosen,
    keep_guest: bool,
    output: &mut Output,
) -> Result<(), GuestScriptRefusal> {
    let mut steps = ManagedLockRunSteps {
        runner,
        context,
    };
    let mut reporter = SinkGuestRunReporter {
        output,
    };
    return run_whole_guest_run(LABEL, chosen, keep_guest, &mut steps, &mut reporter);
}
