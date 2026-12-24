//! What:
//!  The checkout boot guest driver:
//!  option validation,
//!  backend and provider resolution,
//!  log-folder creation and step dispatch.
//! Why:
//!  The TypeScript entry validates the step before creating the log folder
//!  and leaves the `all` step to the whole-run lifecycle.

/// Import the resolved backend target record the checkout boot driver hands each step.
/// What:
///     `AdoptionGuestTarget` pairs a `GuestBackend` with the guest-name words and hostname rule,
///     so every command names the guest and checks its hostname the same way.
/// Why:
///     The driver resolves the backend once and builds one target for the whole run,
///     which the step runner and the guest handle then share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AdoptionGuestTarget } from './adoption-guest-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the whole-run lifecycle the `all` step hands over to.
/// What:
///     `run_all` runs every step of the driver in the captured order with one guest,
///     and `target_of` builds the backend target record from the resolved backend,
///     the guest name and the provider records folder.
/// Why:
///     The driver leaves the `all` step to that lifecycle before any log folder exists,
///     and every single step runs against the target `target_of` builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runAll, targetOf } from './run-every-arm.ts';
/// ```
use crate::check_guest_checkout_boot_all_run::{
    run_all,
    target_of,
};
/// Import the shared handle of one checkout boot guest run.
/// What:
///     `CheckoutBootGuest` holds the runner,
///     the target,
///     the chosen guest,
///     the prepared-folder state,
///     the package root and the reporter,
///     and its methods run one script,
///     one detached script,
///     one snapshot push,
///     one recipe step and one library test.
/// Why:
///     The driver builds one such handle for a single step and hands it to `run_one_step`,
///     so the step's arms run through the driver's own runner and settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckoutBootGuest } from './guest-ops.ts';
/// ```
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
/// Import the doctor-report step the driver validates its fault variable against.
/// What:
///     `doctor_report_step(fault)` answers the shell script or refusal of the migration doctor's report step,
///     with one of the named captured faults applied.
/// Why:
///     The driver checks `STEP19_MIGRATION_DOCTOR_FAULT` before creating any log folder,
///     so an unknown fault name refuses the run up front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { doctorReportStep } from './migration-doctor-report.ts';
/// ```
use crate::check_guest_checkout_boot_migration_doctor::doctor_report_step;
/// Import the unmounted-entry step the driver validates its fault variable against.
/// What:
///     `unmounted_entry_step(fault)` answers the step's script or refusal for one of the captured faults of the
///     unmounted checkout entry.
/// Why:
///     The driver checks `STEP19_MIGRATION_UNMOUNTED_FAULT` before creating any log folder,
///     so an unknown field refuses the run up front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unmountedEntryStep } from './migration-unmounted-entry.ts';
/// ```
use crate::check_guest_checkout_boot_migration_unmounted::unmounted_entry_step;
/// Shared host configuration for individual steps and the complete run.
pub use crate::check_guest_checkout_boot_options::CheckoutBootDriverConfig;
/// Import the driver's option parsing and step validation.
/// What:
///     `CheckoutBootOptions` is the parsed name,
///     log folder,
///     backend and step;
///     `parse_options_with_defaults` parses the command line over the configured defaults;
///     `resolve_driver_backend` reads `--backend` or `MVM_BACKEND` and refuses an unknown one;
///     `is_known_step` tests one step word against the captured step table;
///     `unknown_step_refusal` is the refusal sentence for an unknown step.
/// Why:
///     The driver validates the backend,
///     the step and the two fault variables before it creates its log folder,
///     exactly as the TypeScript entry did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isKnownStep, parseOptionsWithDefaults, resolveDriverBackend, unknownStepRefusal } from './options.ts';
/// ```
use crate::check_guest_checkout_boot_options::{
    CheckoutBootOptions,
    is_known_step,
    parse_options_with_defaults,
    resolve_driver_backend,
    unknown_step_refusal,
};
/// Import the interface the driver prints its lines through.
/// What:
///     `CheckoutBootReporter` is the trait with one `line` method,
///     whose production type writes to standard output and whose test type records the lines.
/// Why:
///     The driver prints its step-finished line through the passed reporter rather than `console.log`,
///     so tests read the exact lines without capturing the process's output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface CheckoutBootReporter { line(text: string): void }
/// ```
use crate::check_guest_checkout_boot_reporter::CheckoutBootReporter;
/// Import the dispatcher of one named step.
/// What:
///     `run_one_step` matches the parsed step word and runs that step's arm function against the guest handle,
///     with the two fault variables applied.
/// Why:
///     The driver parses and validates the step itself and leaves the dispatch table to this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOneStep } from './steps.ts';
/// ```
use crate::check_guest_checkout_boot_steps::run_one_step;
/// Import the injectable program boundary every guest command runs through.
/// What:
///     `ProgramRunner` is the trait a guest runner implements to run one step with both streams in its log,
///     run a quiet step and run a host query;
///     a production runner starts real `mvm`,
///     and a stand-in records the commands instead.
/// Why:
///     `run_driver` is generic in `Runner: ProgramRunner` so tests drive every step against a stand-in and run no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '../../bin/mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend (`libvirt`,
///     `behind` or `beam`),
///     its `mvm` argument words,
///     its hostname rule and the account its root words run as.
/// Why:
///     The driver resolves one backend from the command line or the environment and passes it to every step and target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from '../../bin/mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the permission bits a log folder the driver creates is given.
/// What:
///     `FOLDER_MODE` is the octal permission mode
///     (`0o700`) the driver's log folder is created with.
/// Why:
///     `make_log_folder` sets the newly created folder to this mode,
///     so one run's logs stay closed to other accounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderMode } from '../../bin/mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and the folder its logs go in,
///     the two values every guest command and log path is built from.
/// Why:
///     The driver builds one `GuestChosen` from the parsed options and hands it to the guest handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '../../bin/mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal every guest helper returns.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     `run_driver` answers `Result<(), GuestScriptRefusal>`,
///     so a refused step keeps the exact class and sentence the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('unknown step ...');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers which guest names already had the shared folder made,
///     so a second step of the same run does not prepare it again.
/// Why:
///     The driver makes one such record per single-step run and hands a borrowed reference to the guest handle,
///     so the step's arms share one preparation state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedGuests } from '../../bin/mvm-guest-shared-folder.ts';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the Unix extension trait that turns an integer into permission bits.
/// What:
///     `PermissionsExt` is the trait whose `from_mode` makes a `Permissions` value out of an octal mode number;
///     `std::fs::Permissions` itself carries the mode only through this trait on Unix.
/// Why:
///     `make_log_folder` needs `Permissions::from_mode(FOLDER_MODE)`,
///     which does not compile unless this trait is in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(path, { recursive: true, mode: folderMode });
/// ```
use std::os::unix::fs::PermissionsExt;
/// Import the owned path type the log folder is built as.
/// What:
///     `PathBuf` is a heap-allocated owned filesystem path,
///     whose sibling `&Path` is a borrowed path the standard library functions take.
/// Why:
///     `make_log_folder` builds the folder path from the option's text and passes it to `create_dir_all`,
///     which takes a borrowed `&Path` obtained from this owned value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = logDir;
/// ```
use std::path::PathBuf;

/// What:
///     `fn make_log_folder(log_dir: &str) -> Result<(), GuestScriptRefusal>` makes the log folder and every parent of it,
///     and when it created the folder itself,
///     sets its mode to `FOLDER_MODE`.
/// Why:
///     Every step's logs are written there,
///     so the folder must exist before the first command runs;
///     a folder that already existed is left with its permissions as the person set them,
///     and a failed make or mode change is refused with the operating system's own message as a plain error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeLogFolder(logDir: string): void { /* mkdir recursive; chmod folderMode only when new */ }
/// ```
fn make_log_folder(log_dir: &str) -> Result<(), GuestScriptRefusal> {
    let path: PathBuf = PathBuf::from(log_dir);
    let existed: bool = path.exists();
    if let Err(error) = std::fs::create_dir_all(path.as_path()) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    if !existed
        && let Err(error) =
            std::fs::set_permissions(path.as_path(), std::fs::Permissions::from_mode(FOLDER_MODE))
    {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    return Ok(());
}

/// Resolve the environment,
/// validate the step and faults,
/// and run one driver command.
pub fn run_driver<Runner: ProgramRunner, Reporter: CheckoutBootReporter>(
    argv: &[String],
    config: &CheckoutBootDriverConfig,
    runner: &mut Runner,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    let backend: GuestBackend = resolve_driver_backend(
        argv,
        config.environment.get("MVM_BACKEND").map(String::as_str),
    )?;
    let doctor_fault: Option<String> = config
        .environment
        .get("STEP19_MIGRATION_DOCTOR_FAULT")
        .cloned();
    if let Some(name) = doctor_fault.as_deref() {
        let _step = doctor_report_step(Some(name))?;
    }
    let unmounted_fault: String = config
        .environment
        .get("STEP19_MIGRATION_UNMOUNTED_FAULT")
        .cloned()
        .unwrap_or_default();
    let _unmounted = unmounted_entry_step(unmounted_fault.as_str())?;
    let options: CheckoutBootOptions = parse_options_with_defaults(
        argv,
        config.default_name.as_str(),
        config.default_log_dir.as_str(),
    );
    let records_directory =
        crate::measure_guest_zfs_step_22_environment::provider_records_directory(
            config.process_home.as_str(),
            config
                .environment
                .get("MVM_PROVIDER_RECORDS_DIR")
                .map(String::as_str),
        );
    if options.step == "all" {
        return run_all(
            runner,
            backend,
            config,
            &options,
            records_directory.as_path(),
            doctor_fault,
            unmounted_fault,
            reporter,
        );
    }
    if !is_known_step(options.step.as_str()) {
        return Err(unknown_step_refusal(options.step.as_str()));
    }
    make_log_folder(options.log_dir.as_str())?;
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    let target: AdoptionGuestTarget =
        target_of(backend, options.name.as_str(), records_directory.as_path());
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let outcome: Result<(), GuestScriptRefusal> = {
        let mut guest = CheckoutBootGuest {
            runner,
            target: &target,
            chosen: &chosen,
            prepared: &mut prepared,
            package_root: config.package_root.as_path(),
            reporter,
        };
        run_one_step(
            &mut guest,
            &options,
            doctor_fault.as_deref(),
            unmounted_fault.as_str(),
        )
    };
    outcome?;
    reporter.line(
        format!(
            "zfs step 19 guest: step '{}' finished; logs in {}",
            options.step, options.log_dir
        )
        .as_str(),
    );
    return Ok(());
}
