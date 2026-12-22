//! Reusable entry point,
//! failure type and log-folder validation of the ZFS doctor driver.

use crate::check_guest_doctor_constants::DEFAULT_GUEST_NAME;
use crate::check_guest_doctor_context::CheckGuestDoctorRunContext;
use crate::check_guest_doctor_environment::CheckGuestDoctorEnvironment;
use crate::check_guest_doctor_lifecycle::run_check_guest_doctor_all_step;
use crate::check_guest_doctor_options::{
    CheckGuestDoctorStep,
    check_guest_doctor_backend,
    check_guest_doctor_step,
    default_check_guest_doctor_log_directory,
    read_check_guest_doctor_options,
    unknown_check_guest_doctor_step_message,
};
use crate::check_guest_doctor_steps::{
    run_check_guest_doctor_arm_step,
    run_check_guest_doctor_build_step,
    run_check_guest_doctor_create_step,
    run_check_guest_doctor_destroy_step,
    run_check_guest_doctor_prepare_step,
};
use crate::check_guest_doctor_stdout::CheckGuestDoctorStdout;
use crate::check_guest_shutdown_unmount_environment::supervisor_runner_from_environment;
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_backend_resolution::GuestBackendChoiceError;
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use std::fmt;
use std::fs::DirBuilder;
use std::io::Write;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;

/// The failure of one run:
/// backend resolution or a guest step.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckGuestDoctorFailure {
    /// Backend resolution refused the word or its absence.
    Backend(GuestBackendChoiceError),
    /// A validation,
    /// folder or guest step refused.
    Guest(GuestScriptRefusal),
}

impl CheckGuestDoctorFailure {
    /// The JavaScript error class name this failure prints.
    pub fn name(&self) -> &str {
        return match self {
            CheckGuestDoctorFailure::Backend(error) => error.name(),
            CheckGuestDoctorFailure::Guest(refusal) => refusal.name(),
        };
    }

    /// The refusal sentence this failure carries.
    pub fn message(&self) -> &str {
        return match self {
            CheckGuestDoctorFailure::Backend(error) => error.message(),
            CheckGuestDoctorFailure::Guest(refusal) => refusal.message(),
        };
    }
}

impl fmt::Display for CheckGuestDoctorFailure {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}: {}", self.name(), self.message());
    }
}

impl std::error::Error for CheckGuestDoctorFailure {}

/// Create the log folder recursively with owner-only mode.
fn create_log_directory(log_directory: &str) -> Result<(), GuestScriptRefusal> {
    let mut builder: DirBuilder = DirBuilder::new();
    builder.recursive(true);
    builder.mode(FOLDER_MODE);
    return builder
        .create(log_directory)
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()));
}

/// Run one ZFS doctor driver step from argv and the inherited environment.
pub fn run_check_guest_doctor<
    Writer: Write,
    ErrorWriter: Write,
>(
    argv: &[String],
    env_word: Option<&str>,
    cli_package_directory: &Path,
    package_root: &Path,
    environment: &CheckGuestDoctorEnvironment,
    inherited_environment: &[(String, String)],
    stdout: &mut Writer,
    stderr: &mut ErrorWriter,
) -> Result<(), CheckGuestDoctorFailure> {
    let backend: GuestBackend = check_guest_doctor_backend(argv, env_word)
        .map_err(CheckGuestDoctorFailure::Backend)?;
    let default_log_dir: String =
        default_check_guest_doctor_log_directory(cli_package_directory);
    let options: GuestDriverOptions = read_check_guest_doctor_options(
        argv,
        DEFAULT_GUEST_NAME,
        default_log_dir.as_str(),
    );
    create_log_directory(options.log_dir.as_str())
        .map_err(CheckGuestDoctorFailure::Guest)?;
    let step: CheckGuestDoctorStep =
        match check_guest_doctor_step(options.step.as_str()) {
            Some(found) => found,
            None => {
                let message: String =
                    unknown_check_guest_doctor_step_message(options.step.as_str());
                return Err(CheckGuestDoctorFailure::Guest(
                    GuestScriptRefusal::plain(message),
                ));
            }
        };
    let context: CheckGuestDoctorRunContext<'_> = CheckGuestDoctorRunContext {
        backend: &backend,
        package_root,
        environment,
    };
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    let shared_stdout: CheckGuestDoctorStdout<'_, Writer> =
        CheckGuestDoctorStdout::new(stdout);
    if step == CheckGuestDoctorStep::Destroy && options.keep_guest {
        let kept_line: String = format!("kept {}\n", chosen.name);
        return shared_stdout
            .write_text(kept_line.as_str())
            .map_err(CheckGuestDoctorFailure::Guest);
    }
    let mut runner: SupervisorProgramRunner =
        match supervisor_runner_from_environment(inherited_environment) {
            Ok(built) => built,
            Err(error) => {
                return Err(CheckGuestDoctorFailure::Guest(
                    GuestScriptRefusal::plain(error.to_string()),
                ));
            }
        };
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let result: Result<(), GuestScriptRefusal> = match step {
        CheckGuestDoctorStep::Create => {
            run_check_guest_doctor_create_step(&mut runner, &context, &chosen)
        }
        CheckGuestDoctorStep::Prepare => {
            run_check_guest_doctor_prepare_step(&mut runner, &context, &chosen)
        }
        CheckGuestDoctorStep::Build => run_check_guest_doctor_build_step(
            &mut runner,
            &mut prepared,
            &context,
            &chosen,
        ),
        CheckGuestDoctorStep::Arm => run_check_guest_doctor_arm_step(
            &mut runner,
            &mut prepared,
            &context,
            &chosen,
            &shared_stdout,
        ),
        CheckGuestDoctorStep::Destroy => run_check_guest_doctor_destroy_step(
            &mut runner,
            &context,
            &chosen,
            false,
            &shared_stdout,
        ),
        CheckGuestDoctorStep::All => run_check_guest_doctor_all_step(
            &mut runner,
            &mut prepared,
            &context,
            &chosen,
            options.keep_guest,
            &shared_stdout,
            stderr,
        ),
    };
    return match result {
        Ok(()) => Ok(()),
        Err(refusal) => Err(CheckGuestDoctorFailure::Guest(refusal)),
    };
}
