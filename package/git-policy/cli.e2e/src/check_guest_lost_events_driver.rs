//! What:
//!  The lost-event guest driver:
//!  its step dispatch,
//!  archive check,
//!  arm installation and whole-run lifecycle.
//! Why:
//!  The TypeScript entry checks the archive before any chargeable guest
//!  step,
//!  prints the checked digest,
//!  and runs arms then judge inside one whole run.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_lost_events_fixture::{
    JUDGE_BOUND_SECONDS,
    JUDGE_LOG,
};
use crate::check_guest_lost_events_options::{
    LostEventGuestOptions,
    is_known_step,
    unknown_step_refusal,
};
use crate::check_guest_lost_events_prebuilt_guest_test::{
    GuestTest,
    check_guest_test,
    install_guest_test,
};
use crate::check_guest_lost_events_zed_arms::{
    case_script,
    judge_arguments,
    pull_arm_log,
};
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use std::fs::{
    Permissions,
    create_dir_all,
    set_permissions,
};
use std::os::unix::fs::PermissionsExt;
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
