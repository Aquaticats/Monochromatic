//! What:
//!  The lost-event guest driver:
//!  its step dispatch,
//!  archive check,
//!  arm installation and whole-run lifecycle.
//! Why:
//!  The TypeScript entry checks the archive before any chargeable guest step,
//!  prints the checked digest,
//!  and runs arms then judge inside one whole run.

/// Import the resolved backend target record.
/// What:
///     `AdoptionGuestTarget` pairs a `GuestBackend` with the guest-name words and hostname rule.
/// Why:
///     The driver's judge,
///     arms and step functions take one target to build every command for the resolved backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AdoptionGuestTarget } from './adoption-guest-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the judge's bound and log name.
/// What:
///     `JUDGE_BOUND_SECONDS` is the 300 seconds the judge command is given;
///     `JUDGE_LOG` is the `lost-event-judge.log` file the host copy is written to.
/// Why:
///     `judge` runs its command under that bound and names the log in the refusal it gives when the judge did not
///     report every case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JUDGE_BOUND_SECONDS, JUDGE_LOG } from './check-guest-lost-events-fixture.ts';
/// ```
use crate::check_guest_lost_events_fixture::{
    JUDGE_BOUND_SECONDS,
    JUDGE_LOG,
};
/// Import the parsed options record and its step checks.
/// What:
///     `LostEventGuestOptions` holds the parsed step,
///     archive,
///     guest name,
///     log folder and keep flag;
///     `is_known_step` tests one step word and `unknown_step_refusal` builds the refusal for any other.
/// Why:
///     `run_the_step` checks the step word before making the log folder and dispatches on the options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isKnownStep, unknownStepRefusal, type LostEventGuestOptions } from './check-guest-lost-events-options.ts';
/// ```
use crate::check_guest_lost_events_options::{
    LostEventGuestOptions,
    is_known_step,
    unknown_step_refusal,
};
/// Import the archive check and install steps for the prebuilt test binary.
/// What:
///     `GuestTest` is the verified executable's path and digest;
///     `check_guest_test` lists,
///     extracts and hashes that one binary;
///     `install_guest_test` pushes and installs it in the guest under its digest name.
/// Why:
///     `run_with_the_checked_binary` checks the archive before any chargeable step,
///     `arms` installs the binary and the whole-run steps share it between arms and judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkGuestTest, installGuestTest, type GuestTest } from './check-guest-lost-events-prebuilt-guest-test.ts';
/// ```
use crate::check_guest_lost_events_prebuilt_guest_test::{
    GuestTest,
    check_guest_test,
    install_guest_test,
};
/// Import the lost-event case script and log helpers.
/// What:
///     `case_script` runs one bounded shell script in the guest and answers its log text;
///     `judge_arguments` builds the shell command that runs the judge test;
///     `pull_arm_log` runs the cases script detached and requires its markers.
/// Why:
///     `judge` runs the judge command through `case_script`,
///     and `arms` pulls the delivery cases' log through `pull_arm_log`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { caseScript, judgeArguments, pullArmLog } from './check-guest-lost-events-zed-arms.ts';
/// ```
use crate::check_guest_lost_events_zed_arms::{
    case_script,
    judge_arguments,
    pull_arm_log,
};
/// Import the shared recipe step runner.
/// What:
///     `recipe(runner, facts, step, extraWords, backend)` runs one ZFS guest recipe step.
/// Why:
///     The create,
///     prepare,
///     destroy and whole-run steps all run their recipe work through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recipe } from './mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries.
/// Why:
///     Every function here is generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the shared whole-run lifecycle and its two traits.
/// What:
///     `GuestRunReporter` receives whole-run events such as a kept guest;
///     `GuestRunStepSet` supplies create,
///     prepare,
///     `work` and destroy;
///     `run_whole_guest_run` runs those four in order under a label.
/// Why:
///     The `all` step hands the run to that lifecycle with the driver's own step set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWholeGuestRun, type GuestRunReporter, type GuestRunStepSet } from './mvm-guest-whole-run.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
/// Import the shared folder mode for the log folder.
/// What:
///     `FOLDER_MODE` is the octal mode `0o700` a created log folder receives.
/// Why:
///     `make_log_folder` sets a newly created log folder to it so one run's logs stay closed to other accounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
/// Import the guest facts record the recipe step takes.
/// What:
///     `GuestFacts` holds the guest's name and log folder.
/// Why:
///     The step set's create,
///     prepare and destroy and the direct recipe dispatch build one from the chosen guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     Every function here takes one to name its guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal every step answers with.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     Every function here answers `Result<_, GuestScriptRefusal>`,
///     so a refused check,
///     script or missing judge line keeps its class and words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('the judge did not report every case: see .../lost-event-judge.log');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made,
///     so a later push skips preparing it again.
/// Why:
///     The driver receives its caller's preparation state and passes it to the install and pull steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the filesystem calls that make the log folder.
/// What:
///     `Permissions` carries permission bits,
///     `create_dir_all` makes the folder and its parents and `set_permissions` sets its mode.
/// Why:
///     `make_log_folder` creates the folder,
///     sets a newly made one to `FOLDER_MODE` and leaves an existing one's mode as the person set it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmod, mkdir } from 'node:fs/promises';
/// ```
use std::fs::{
    Permissions,
    create_dir_all,
    set_permissions,
};
/// Import the Unix extension trait that turns an integer into permission bits.
/// What:
///     `PermissionsExt` is the trait whose `from_mode` makes a `Permissions` value from an octal mode number.
/// Why:
///     `make_log_folder` calls `Permissions::from_mode(FOLDER_MODE)`,
///     which does not compile unless this trait is in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await chmod(path, 0o700);
/// ```
use std::os::unix::fs::PermissionsExt;
/// Import the borrowed and owned path types.
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` is an owned one;
///     the siblings a reader might expect are `String` and `Path::join`.
/// Why:
///     `make_log_folder` builds an owned `PathBuf` for the folder and the checked-binary step creates its temporary
///     folder under the borrowed log directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Where the driver's own stdout lines go.
pub trait LostEventOutput {
    /// Print one complete line without its trailing newline.
    fn line(&mut self, text: &str);
}

/// The production output that prints each line on stdout.
pub struct TerminalLostEventOutput;

/// What:
///     `impl LostEventOutput for TerminalLostEventOutput` gives the production sink its one method:
///     `line` prints the text through `println!`,
///     which adds the newline the trait's text lacks.
/// Why:
///     The binary prints its digest and arm-log length lines to standard output,
///     while tests record them through their own sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(text);
/// ```
impl LostEventOutput for TerminalLostEventOutput {
    /// Print one line on standard output.
    fn line(&mut self, text: &str) {
        println!("{text}");
    }
}

/// The JavaScript string length of one UTF-16 text,
/// in code units.
fn utf16_length(text: &str) -> usize {
    // UTF-16 code units match the JavaScript string length property.
    return text.encode_utf16().count();
}

/// Make the run's log folder with its owner-only mode.
pub fn make_log_folder(log_dir: &str) -> Result<(), GuestScriptRefusal> {
    // The existing folder keeps its mode, as Node's recursive mkdir does.
    let path: PathBuf = PathBuf::from(log_dir);
    let existed: bool = path.exists();
    if let Err(error) = create_dir_all(path.as_path()) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    if !existed
        && let Err(error) = set_permissions(path.as_path(), Permissions::from_mode(FOLDER_MODE))
    {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    return Ok(());
}

/// Judge every case from the deliveries and the receipts the run left.
pub fn judge<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<String, GuestScriptRefusal> {
    // The judge reads the guest's hostname and runs the exact judge test.
    let script: String = judge_arguments();
    let printed: String = case_script(
        runner,
        target,
        chosen,
        script.as_str(),
        JUDGE_LOG,
        JUDGE_BOUND_SECONDS,
    )?;
    if !printed.contains("LOST-EVENTS every case held") {
        return Err(GuestScriptRefusal::plain(format!(
            "the judge did not report every case: see {}/{JUDGE_LOG}",
            chosen.log_dir
        )));
    }
    return Ok(printed);
}

/// Install the verified binary and run the delivery cases.
pub fn arms<Runner: ProgramRunner, Output: LostEventOutput>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    binary: &GuestTest,
    output: &mut Output,
) -> Result<String, GuestScriptRefusal> {
    // Install the verified executable before the guest runs the arm.
    install_guest_test(runner, prepared, target, chosen, binary)?;
    // The pulled case log carries every marker or the arm is a refusal.
    let pulled: String = pull_arm_log(runner, prepared, target, chosen)?;
    // The line reports the JavaScript string length, named bytes by the TS.
    let line: String = format!("lost-event arm log: {} bytes", utf16_length(pulled.as_str()));
    output.line(line.as_str());
    return Ok(pulled);
}

/// The whole-run steps of the lost-event driver.
struct LostEventRunSteps<'run, Runner: ProgramRunner, Output: LostEventOutput> {
    /// The program runner shared by every step.
    runner: &'run mut Runner,
    /// The shared-folder preparation state.
    prepared: &'run mut PreparedGuests,
    /// The resolved backend of this run.
    target: &'run AdoptionGuestTarget,
    /// The verified test executable shared by arms and judge.
    binary: &'run GuestTest,
    /// Where the arm log length line is printed.
    output: &'run mut Output,
}

/// What:
///     `impl<Runner: ProgramRunner, Output: LostEventOutput> GuestRunStepSet for LostEventRunSteps<'_, Runner, Output>`
///     supplies the four steps the whole-run lifecycle calls:
///     create and destroy through the recipe,
///     prepare through the recipe's `prepare-zfs`,
///     and `work` running the delivery cases and then the judge.
/// Why:
///     The shared lifecycle runs those four in order and destroys the guest after a refused preparation or arm,
///     while `arms` prints its length line through the driver's output before the judge reads its log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work, destroy };
/// ```
impl<Runner: ProgramRunner, Output: LostEventOutput> GuestRunStepSet
    for LostEventRunSteps<'_, Runner, Output>
{
    /// Create the guest with the shared recipe.
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // The recipe receives this run's guest name and log folder.
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        let no_extra_words: Vec<String> = Vec::new();
        return recipe(
            self.runner,
            &facts,
            "create",
            no_extra_words.as_slice(),
            &self.target.backend,
        );
    }

    /// Prepare OpenZFS for the checked executable without a Rust installation.
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // The lost-event driver's prepare step is the recipe's prepare-zfs.
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        let no_extra_words: Vec<String> = Vec::new();
        return recipe(
            self.runner,
            &facts,
            "prepare-zfs",
            no_extra_words.as_slice(),
            &self.target.backend,
        );
    }

    /// Run the delivery cases and then judge their receipts.
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Arms prints its length line before the judge runs.
        let _pulled: String = arms(
            self.runner,
            self.prepared,
            self.target,
            chosen,
            self.binary,
            self.output,
        )?;
        let _printed: String = judge(self.runner, self.target, chosen)?;
        return Ok(());
    }

    /// Destroy the guest with the shared recipe.
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // The recipe receives this run's guest name and log folder.
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        let no_extra_words: Vec<String> = Vec::new();
        return recipe(
            self.runner,
            &facts,
            "destroy",
            no_extra_words.as_slice(),
            &self.target.backend,
        );
    }
}

/// Inspect the build on the host first,
/// then run the step's guest work.
pub fn run_with_the_checked_binary<Runner: ProgramRunner, Reporter: GuestRunReporter, Output: LostEventOutput>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    options: &LostEventGuestOptions,
    reporter: &mut Reporter,
    output: &mut Output,
) -> Result<(), GuestScriptRefusal> {
    // The private extraction folder is removed when this call ends.
    let directory = match tempfile::Builder::new()
        .prefix("zed-test-")
        .tempdir_in(Path::new(options.log_dir.as_str()))
    {
        Ok(created) => created,
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    };
    // The chosen guest facts are shared by the check and later steps.
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    // The archive check selects, lists and hashes one executable.
    let directory_text: String = directory.path().to_string_lossy().into_owned();
    let binary: GuestTest = check_guest_test(
        runner,
        &chosen,
        options.archive.as_str(),
        directory_text.as_str(),
    )?;
    // The digest line is printed after the check passes, even for check.
    output.line(
        format!(
            "Verified {} for both ZED tests. Test executable SHA-256 {}",
            options.archive, binary.digest
        )
        .as_str(),
    );
    if options.step == "check" {
        return Ok(());
    }
    if options.step == "arms" {
        // The arms step installs the binary and pulls its log.
        let _pulled: String = arms(
            runner,
            prepared,
            target,
            &chosen,
            &binary,
            output,
        )?;
        return Ok(());
    }
    // The all step performs the whole guest lifecycle around arms and judge.
    let mut steps: LostEventRunSteps<'_, Runner, Output> = LostEventRunSteps {
        runner,
        prepared,
        target,
        binary: &binary,
        output,
    };
    return run_whole_guest_run(
        "lost-event triggers guest",
        &chosen,
        options.keep_guest,
        &mut steps,
        reporter,
    );
}

/// Run one named step after making the log folder the command line named.
pub fn run_the_step<Runner: ProgramRunner, Reporter: GuestRunReporter, Output: LostEventOutput>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    options: &LostEventGuestOptions,
    reporter: &mut Reporter,
    output: &mut Output,
) -> Result<(), GuestScriptRefusal> {
    if !is_known_step(options.step.as_str()) {
        return Err(unknown_step_refusal(options.step.as_str()));
    }
    // The log folder is made only after the step word is known.
    make_log_folder(options.log_dir.as_str())?;
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    match options.step.as_str() {
        "create" | "prepare" | "destroy" => {
            // The three guest lifecycle steps run only the shared recipe.
            let facts: GuestFacts = GuestFacts {
                name: options.name.clone(),
                log_dir: options.log_dir.clone(),
            };
            let step_word: &str = if options.step == "prepare" {
                "prepare-zfs"
            } else {
                options.step.as_str()
            };
            let no_extra_words: Vec<String> = Vec::new();
            return recipe(
                runner,
                &facts,
                step_word,
                no_extra_words.as_slice(),
                &target.backend,
            );
        }
        "check" | "arms" | "all" => {
            return run_with_the_checked_binary(
                runner,
                prepared,
                target,
                options,
                reporter,
                output,
            );
        }
        "judge" => {
            // The judge step runs without checking an archive first.
            let _printed: String = judge(runner, target, &chosen)?;
            return Ok(());
        }
        _ => return Err(unknown_step_refusal(options.step.as_str())),
    }
}
