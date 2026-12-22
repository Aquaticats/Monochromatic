//! What:
//!  The checkout boot guest driver executable.
//! Why:
//!  It keeps the TypeScript driver's step words,
//!  flags,
//!  defaults,
//!  backend resolution and output while running the shared program
//!  supervisor.

use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::TerminalGuestRunReporter;
use git_policy_cli_e2e::check_guest_checkout_boot_constants::DEFAULT_GUEST_NAME;
use git_policy_cli_e2e::check_guest_checkout_boot_driver::{
    CheckoutBootDriverConfig,
    run_driver,
};
use git_policy_cli_e2e::check_guest_checkout_boot_migration_doctor::doctor_report_step;
use git_policy_cli_e2e::check_guest_checkout_boot_migration_unmounted::unmounted_entry_step;
use git_policy_cli_e2e::check_guest_checkout_boot_options::{
    clap_checked_words,
    default_log_folder,
    is_known_step,
    parse_options,
    resolve_driver_backend,
};
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use std::collections::BTreeMap;
use std::process::ExitCode;

fn process_environment() -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in std::env::vars() {
        environment.insert(name, value);
    }
    return environment;
}

fn validate_before_children(
    argv: &[String],
    environment: &BTreeMap<String, String>,
) -> Result<(), GuestScriptRefusal> {
    let _backend: GuestBackend = resolve_driver_backend(
        argv,
        environment.get("MVM_BACKEND").map(String::as_str),
    )?;
    if let Some(name) = environment.get("STEP19_MIGRATION_DOCTOR_FAULT") {
        let _step = doctor_report_step(Some(name.as_str()))?;
    }
    let unmounted: String = environment
        .get("STEP19_MIGRATION_UNMOUNTED_FAULT")
        .cloned()
        .unwrap_or_default();
    let _unmounted = unmounted_entry_step(unmounted.as_str())?;
    let options = parse_options(argv);
    if options.step != "all" && !is_known_step(options.step.as_str()) {
        return Err(
            git_policy_cli_e2e::check_guest_checkout_boot_options::unknown_step_refusal(
                options.step.as_str(),
            ),
        );
    }
    return Ok(());
}

fn run_command_line(
    raw_args: &[String],
    environment: &BTreeMap<String, String>,
) -> Result<(), GuestScriptRefusal> {
    let words: Vec<String> = match clap_checked_words(raw_args) {
        Ok(parsed) => parsed,
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    };
    validate_before_children(words.as_slice(), environment)?;
    let check_home: Option<String> = environment.get("CHECK_HOME").cloned();
    let inherited: Vec<(String, String)> = environment
        .iter()
        .map(|(name, value)| return (name.clone(), value.clone()))
        .collect();
    let child_variables = match git_policy_cli_e2e::check_guest_zfs_step_21_environment::guest_child_environment(
        check_home.as_deref(),
        inherited.as_slice(),
    ) {
        Ok(Some(variables)) => variables,
        Ok(None) => Vec::new(),
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    };
    let mut runner: SupervisorProgramRunner = if child_variables.is_empty() {
        SupervisorProgramRunner::new()
    } else {
        SupervisorProgramRunner::with_environment(child_variables)
    };
    let package_root =
        git_policy_cli_e2e::measure_guest_zfs_step_22::checkout_package_root()?;
    let process_home: String = git_policy_cli_e2e::measure_guest_zfs_step_22_environment::process_home_directory(
        environment,
    )?;
    let config: CheckoutBootDriverConfig = CheckoutBootDriverConfig {
        default_name: DEFAULT_GUEST_NAME.to_owned(),
        default_log_dir: default_log_folder(),
        package_root,
        process_home,
        environment: environment.clone(),
    };
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    return run_driver(words.as_slice(), &config, &mut runner, &mut reporter);
}

fn main() -> ExitCode {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let environment: BTreeMap<String, String> = process_environment();
    return match run_command_line(raw_args.as_slice(), &environment) {
        Ok(()) => ExitCode::from(0),
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            ExitCode::from(1)
        }
    };
}
