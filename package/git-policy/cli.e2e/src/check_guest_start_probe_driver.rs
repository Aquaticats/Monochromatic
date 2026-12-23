//! What:
//! the start-probe driver's step dispatch and whole-run lifecycle.
//! Why:
//! it keeps the captured step words,
//! log folder creation,
//! arm order,
//! marker checks and create,
//! prepare,
//! work and destroy order.

/// What:
///  `AdoptionGuestTarget` pairs one resolved backend record with the backend words the guest script helpers read.
///  Its sibling `GuestBackend` is the backend record alone.
/// Why:
///  the step function below hands this one record to every arm and build helper,
///  so the guest's backend and its `mvm` words travel together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// What:
///  These twelve functions are the probe arms,
///  one per step word the driver dispatches:
///  `red`,
///  `probe_dataset_arm`,
///  `green`,
///  `no_configuration`,
///  `m1_key`,
///  `m1_read_write`,
///  `m2_controls`,
///  `m3_kill`,
///  `m7_scan`,
///  `m9_busy`,
///  `gate_skip` and `timings`.
///  Their sibling in the same module is `send_script`,
///  the private helper they all call.
/// Why:
///  the dispatch below picks one of them by the step word the command line named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateSkip, green, m1Key, m1ReadWrite, m2Controls, m3Kill, m7Scan, m9Busy, noConfiguration, probeDatasetArm, red, timings } from './check-guest-start-probe-arms.ts';
/// ```
use crate::check_guest_start_probe_arms::{
    gate_skip,
    green,
    m1_key,
    m1_read_write,
    m2_controls,
    m3_kill,
    m7_scan,
    m9_busy,
    no_configuration,
    probe_dataset_arm,
    red,
    timings,
};
/// What:
///  `build_in_guest` pushes the checkout snapshot and builds the probe handler in the guest,
///  and `StartProbeDiagnostics` is where it reports the lines TypeScript wrote to standard error.
///  Their sibling `TerminalStartProbeDiagnostics` in the same module prints those lines to the real standard error.
/// Why:
///  every arm step except `--no-build` builds the handler first,
///  and this module passes the caller's diagnostic sink through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StartProbeDiagnostics } from './check-guest-start-probe-build.ts';
/// import { buildInGuest } from './check-guest-start-probe-build.ts';
/// ```
use crate::check_guest_start_probe_build::{
    StartProbeDiagnostics,
    build_in_guest,
};
/// What:
///  `GREEN_LOG` and `NO_CONFIGURATION_LOG` name the two guest files that the green
///  arm and the no-configuration arm write,
///  and `green_markers` and `no_configuration_markers` copy the marker lists those logs must hold into owned strings.
///  Their sibling `TIMINGS_LOG` in the same module names the timing arm's log.
/// Why:
///  after a run,
///  the proof below reads exactly these two host copies and checks their markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GREEN_LOG, NO_CONFIGURATION_LOG, greenMarkers, noConfigurationMarkers } from './check-guest-start-probe-fixture.ts';
/// ```
use crate::check_guest_start_probe_fixture::{
    GREEN_LOG,
    NO_CONFIGURATION_LOG,
    green_markers,
    no_configuration_markers,
};
/// What:
///  `StartProbeOptions` is one parsed start-probe command line:
///  step,
///  guest name,
///  log folder and the `keep_guest` and `no_build` switches.
///  `is_known_step` says whether a word names a step this driver knows,
///  and `unknown_step_refusal` builds the plain error a mistyped step earns.
///  Its sibling `KNOWN_STEPS` in the same module lists those step words in refusal order.
/// Why:
///  the step function below refuses an unknown step before doing any work and reads
///  the rest of its decisions from these options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type StartProbeOptions, isKnownStep, unknownStepRefusal } from './check-guest-start-probe-options.ts';
/// ```
use crate::check_guest_start_probe_options::{
    StartProbeOptions,
    is_known_step,
    unknown_step_refusal,
};
/// What:
///  `timings_boot_first` reboots the guest,
///  polls until it answers and then runs the boot-first timing script,
///  pausing for real between polls.
///  Its sibling `timings_boot_first_with_waits` in the same module takes the pause
///  function as an argument so a test does not sleep.
/// Why:
///  the dispatch below runs it for the one step word `timings-boot-first`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { timingsBootFirst } from './check-guest-start-probe-timings.ts';
/// ```
use crate::check_guest_start_probe_timings::timings_boot_first;
/// What:
///  `run_recipe_step` runs one create,
///  prepare or destroy recipe step on the guest,
///  and `all` runs the whole run:
///  create,
///  prepare,
///  build,
///  every arm and destroy.
///  Their sibling `every_arm` in the same module runs the arms alone in design
///  order without the create and destroy around them.
/// Why:
///  the dispatch below uses the first for those three step words and the second for `all`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { all, runRecipeStep } from './check-guest-start-probe-whole-run.ts';
/// ```
use crate::check_guest_start_probe_whole_run::{
    all,
    run_recipe_step,
};
/// What:
///  `ProgramRunner` is the injectable runner that starts one program with an argument array and answers how it ended.
///  Its sibling in the same module is the production implementation over the shared program supervisor.
/// Why:
///  the step function below is generic over it so a test can drive the whole driver without starting `mvm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-program-runner';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// What:
///  `read_log` reads one host log file back as UTF-8 text by its own path.
///  Its sibling `run_required_step_command` in the same module writes such a log by running a command.
/// Why:
///  the marker proof below must read the pulled arm log before checking what it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readLog } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-step-commands';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::read_log;
/// What:
///  `GuestRunReporter` is the trait where a run reports that it kept its guest for inspection,
///  that creation refused so no guest was destroyed,
///  and that destruction refused beside the work's refusal.
///  Its sibling `TerminalGuestRunReporter` in the same module prints those lines.
/// Why:
///  the step function below passes the caller's reporter through to the whole run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestRunReporter } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-whole-run';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
/// What:
///  `FOLDER_MODE` is the owner-only permission mode `0o700` that a driver's folders get,
///  so no other account may list or read the guest credentials and logs inside.
///  Its sibling `KEPT_FAILED_LOG_MODE` in another module is the `0o600` mode of one kept log file.
/// Why:
///  the log folder this module makes is set to this mode when it is new.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-bounds';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
/// What:
///  `require_markers` refuses a pulled log that lacks any of the marker lines an arm performs,
///  naming the first missing marker beside a reason.
///  Its sibling `missing_markers` in the same module only lists the markers a text lacks.
/// Why:
///  a green exit status alone does not prove an arm ran,
///  so the proof below checks these markers on the pulled log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireMarkers } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-arm-log';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
/// What:
///  `GuestChosen` is the host-side identity of one guest run:
///  the guest name it drives and the folder its host logs land in.
///  Its sibling `GuestFacts` is the same pair under a narrower name.
/// Why:
///  every arm and recipe helper below takes that record,
///  which this module builds from the parsed options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-chosen-run';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// What:
///  `join_posix` joins path parts with Node's POSIX `node:path` rules.
///  Its sibling `basename_posix` takes the last component alone.
/// Why:
///  the host copy of an arm log is addressed inside the chosen log folder,
///  and the path must join the way the TypeScript driver joined it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { joinPosix } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-host-paths';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
/// What:
///  `GuestScriptRefusal` is the one failure type of a guest script step:
///  the sentence it carries and which error class it stands for,
///  `GuestDriverError` or a plain `Error`.
///  Its sibling `GuestScriptRefusalKind` names those two classes alone.
/// Why:
///  every function in this module answers this failure type,
///  so a failed folder,
///  step or marker check reaches the caller in one shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-refusal';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// What:
///  `PreparedGuests` records the guests a process has already prepared its shared folder for,
///  so the folder-making command runs once per guest name.
/// Why:
///  the step function below hands the caller's record to the build and the whole run,
///  keeping that one command shared across starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-shared-folder';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// What:
///  `Permissions` is the stored permission bits of one directory entry,
///  `create_dir_all` makes a folder and all missing parents,
///  and `set_permissions` writes new permission bits onto an existing path.
///  Their siblings are `DirBuilder` with a mode at creation time and `File::create`,
///  which make the path and its permissions in one call.
/// Why:
///  the log folder is made by these three and then narrowed to `FOLDER_MODE`,
///  which is the same order the TypeScript driver used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, chmod, stat } from 'node:fs/promises';
/// ```
use std::fs::{
    Permissions,
    create_dir_all,
    set_permissions,
};
/// What:
///  `PermissionsExt` is the Unix-only trait that gives `Permissions` its
///  `from_mode` constructor and the mode bits as a number.
///  Its sibling on the standard trait is `Permissions::readonly`,
///  which only answers whether writing is allowed.
/// Why:
///  the log folder's mode is a numeric `0o700` value and needs `from_mode` to become a `Permissions`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmod(path, 0o700);
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  `Path` is a borrowed filesystem path slice and `PathBuf` is an owned,
///  growable path.
///  Their sibling `String` is plain text with no path rules.
/// Why:
///  the log folder is built as an owned `PathBuf` to be checked and created,
///  while the package folder is borrowed `Path` from the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string; // TS has no separate path type
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Make the run's log folder with its owner-only mode.
fn make_log_folder(log_dir: &str) -> Result<(), GuestScriptRefusal> {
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

/// Build the handler unless told not to,
/// then run one arm.
fn armed<Runner: ProgramRunner, Diagnostics: StartProbeDiagnostics>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    package_root: &Path,
    no_build: bool,
    diagnostics: &mut Diagnostics,
) -> Result<(), GuestScriptRefusal> {
    if !no_build {
        build_in_guest(
            runner,
            prepared,
            target,
            chosen,
            package_root,
            diagnostics,
        )?;
    }
    return Ok(());
}

/// Read one pulled arm log and refuse missing markers.
fn prove_log_markers(
    log_dir: &str,
    log: &str,
    markers: &[String],
    subject: &str,
) -> Result<(), GuestScriptRefusal> {
    let path: String = join_posix(&[log_dir.to_owned(), log.to_owned()]);
    let text: String = read_log(path.as_str())?;
    return require_markers(
        text.as_str(),
        markers,
        subject,
        "the guest ran the arm without proving it",
    );
}

/// Prove the arms whose pulled logs this step wrote.
fn prove_the_arm_ran(options: &StartProbeOptions) -> Result<(), GuestScriptRefusal> {
    if options.step == "no-configuration" || options.step == "all" {
        prove_log_markers(
            options.log_dir.as_str(),
            NO_CONFIGURATION_LOG,
            &no_configuration_markers(),
            "the no-configuration log",
        )?;
    }
    if options.step == "green" || options.step == "all" {
        prove_log_markers(
            options.log_dir.as_str(),
            GREEN_LOG,
            &green_markers(),
            "the green log",
        )?;
    }
    return Ok(());
}

/// Run one arm step directly with the build controlled by `no_build`.
fn run_arm_step<Runner: ProgramRunner, Diagnostics: StartProbeDiagnostics>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    package_root: &Path,
    step: &str,
    no_build: bool,
    diagnostics: &mut Diagnostics,
) -> Result<(), GuestScriptRefusal> {
    armed(
        runner,
        prepared,
        target,
        chosen,
        package_root,
        no_build,
        diagnostics,
    )?;
    return match step {
        "red" => red(runner, target, chosen),
        "green" => green(runner, target, chosen),
        "no-configuration" => no_configuration(runner, target, chosen),
        "m1-key" => m1_key(runner, target, chosen),
        "m1-read-write" => m1_read_write(runner, target, chosen),
        "m2-controls" => m2_controls(runner, target, chosen),
        "m3-kill" => m3_kill(runner, target, chosen),
        "m7-scan" => m7_scan(runner, target, chosen),
        "m9-busy" => m9_busy(runner, target, chosen),
        "gate-skip" => gate_skip(runner, target, chosen),
        "timings" => timings(runner, target, chosen),
        _ => Err(unknown_step_refusal(step)),
    };
}

/// Validate the step,
/// make its log folder,
/// run it and prove its pulled logs.
pub fn run_the_step<Runner: ProgramRunner, Reporter: GuestRunReporter, Diagnostics: StartProbeDiagnostics>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    package_root: &Path,
    options: &StartProbeOptions,
    reporter: &mut Reporter,
    diagnostics: &mut Diagnostics,
) -> Result<(), GuestScriptRefusal> {
    if !is_known_step(options.step.as_str()) {
        return Err(unknown_step_refusal(options.step.as_str()));
    }
    make_log_folder(options.log_dir.as_str())?;
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    match options.step.as_str() {
        "create" | "prepare" | "destroy" => {
            run_recipe_step(runner, target, &chosen, options.step.as_str())?;
        }
        "probe-dataset" => {
            probe_dataset_arm(runner, target, &chosen)?;
        }
        "timings-boot-first" => {
            timings_boot_first(runner, target, &chosen)?;
        }
        "all" => {
            all(
                runner,
                prepared,
                target,
                package_root,
                options,
                reporter,
                diagnostics,
            )?;
        }
        "red" | "green" | "no-configuration" | "m1-key" | "m1-read-write"
        | "m2-controls" | "m3-kill" | "m7-scan" | "m9-busy" | "gate-skip"
        | "timings" => {
            run_arm_step(
                runner,
                prepared,
                target,
                &chosen,
                package_root,
                options.step.as_str(),
                options.no_build,
                diagnostics,
            )?;
        }
        _ => {
            return Err(unknown_step_refusal(options.step.as_str()));
        }
    }
    return prove_the_arm_ran(options);
}
