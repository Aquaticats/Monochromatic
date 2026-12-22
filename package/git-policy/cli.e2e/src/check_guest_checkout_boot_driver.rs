//! What:
//!  The checkout boot guest driver:
//!  option validation,
//!  backend and provider resolution,
//!  log-folder creation and step dispatch.
//! Why:
//!  The TypeScript entry validates the step before creating the log folder
//!  and leaves the `all` step to the whole-run lifecycle.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_checkout_boot_all_run::{
    run_all,
    target_of,
};
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
use crate::check_guest_checkout_boot_migration_doctor::doctor_report_step;
use crate::check_guest_checkout_boot_migration_unmounted::unmounted_entry_step;
use crate::check_guest_checkout_boot_options::{
    CheckoutBootOptions,
    is_known_step,
    parse_options_with_defaults,
    resolve_driver_backend,
    unknown_step_refusal,
};
use crate::check_guest_checkout_boot_reporter::CheckoutBootReporter;
use crate::check_guest_checkout_boot_steps::run_one_step;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// The host facts one driver invocation reads before its first step.
#[derive(Clone, Debug)]
pub struct CheckoutBootDriverConfig {
    /// The guest name used when no `--name` flag holds a value.
    pub default_name: String,
    /// The log folder used when no `--log-dir` flag holds a value.
    pub default_log_dir: String,
    /// The package folder the snapshot copies.
    pub package_root: PathBuf,
    /// The account home for the provider record folder.
    pub process_home: String,
    /// The process environment the driver reads.
    pub environment: BTreeMap<String, String>,
}

fn make_log_folder(log_dir: &str) -> Result<(), GuestScriptRefusal> {
    let path: PathBuf = PathBuf::from(log_dir);
    let existed: bool = path.exists();
    if let Err(error) = std::fs::create_dir_all(path.as_path()) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    if !existed
        && let Err(error) = std::fs::set_permissions(
            path.as_path(),
            std::fs::Permissions::from_mode(FOLDER_MODE),
        )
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
    let records_directory = crate::measure_guest_zfs_step_22_environment::provider_records_directory(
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
