//! What:
//! the start-probe driver's step dispatch and whole-run lifecycle.
//! Why:
//! it keeps the captured step words,
//! log folder creation,
//! arm order,
//! marker checks and create,
//! prepare,
//! work and destroy order.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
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
use crate::check_guest_start_probe_build::{
    StartProbeDiagnostics,
    build_in_guest,
};
use crate::check_guest_start_probe_fixture::{
    GREEN_LOG,
    NO_CONFIGURATION_LOG,
    green_markers,
    no_configuration_markers,
};
use crate::check_guest_start_probe_options::{
    StartProbeOptions,
    is_known_step,
    unknown_step_refusal,
};
use crate::check_guest_start_probe_timings::timings_boot_first;
use crate::check_guest_start_probe_whole_run::{
    all,
    run_recipe_step,
};
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::read_log;
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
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
