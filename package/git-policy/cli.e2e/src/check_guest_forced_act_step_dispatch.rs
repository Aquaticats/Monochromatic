//! Whole-run lifecycle and step dispatch of the forced-act guest driver.
//!
//! What:
//!  Runs the four guest steps beside the container build and dispatches one
//!  named step to its operation.
//! Why:
//!  The driver operations stay small while the whole-run order and the ten
//!  step names remain one typed dispatch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const building = buildTheLibtestBinary({ chosen });
//! await steps[chosen.step](chosen);
//! ```

use crate::check_guest_forced_act_cli_options::ForcedActOptions;
use crate::check_guest_forced_act_driver::recipe_extra_arguments;
use crate::check_guest_forced_act_driver::run_recipe_step;
use crate::check_guest_forced_act_driver::run_the_arm;
use crate::check_guest_forced_act_driver::run_the_guest_arm;
use crate::check_guest_forced_act_driver::run_the_release_phases;
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
use crate::check_guest_forced_act_execution::chosen_of;
use crate::check_guest_forced_act_libtest_binary::build_the_libtest_binary;
use crate::check_guest_forced_act_measurement::measure_the_stop;
use crate::check_guest_forced_act_stops_report::run_the_stops_report_phase;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunStepSet,
    TerminalGuestRunReporter,
    run_whole_guest_run,
};
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::mpsc::{
    Receiver,
    channel,
};

/// The four steps of one `all` run,
/// with the build running beside them.
struct AllGuestRunSteps<'steps, Runner: ProgramRunner> {
    /// The runner the guest steps use.
    runner: &'steps mut Runner,
    /// The backend every step drives.
    backend: &'steps GuestBackend,
    /// The run's parsed options.
    options: &'steps GuestDriverOptions,
    /// The recipe's extra flags.
    extra_arguments: Vec<String>,
    /// The guests whose shared folder this process prepared.
    prepared: PreparedGuests,
    /// The channel carrying the build thread's answer.
    build_result: Option<Receiver<Result<String, CheckGuestForcedActError>>>,
}

impl<Runner: ProgramRunner> GuestRunStepSet for AllGuestRunSteps<'_, Runner> {
    /// Run the recipe's create step.
    fn create(
        &mut self,
        _chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_recipe_step(
            self.runner,
            self.backend,
            self.options,
            "create",
            self.extra_arguments.as_slice(),
        )
        .map_err(|error| return error.into_refusal());
    }

    /// Run the recipe's prepare step.
    fn prepare(
        &mut self,
        _chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_recipe_step(
            self.runner,
            self.backend,
            self.options,
            "prepare-zfs",
            self.extra_arguments.as_slice(),
        )
        .map_err(|error| return error.into_refusal());
    }

    /// Wait for the build and run the measurement and arm.
    fn work(
        &mut self,
        _chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        let receiver = match self.build_result.take() {
            Some(found) => found,
            None => return Err(GuestScriptRefusal::plain(String::from(
                "the build result was already read",
            ))),
        };
        let built = match receiver.recv() {
            Ok(answer) => answer,
            Err(error) => {
                return Err(GuestScriptRefusal::plain(error.to_string()));
            }
        };
        built.map_err(|error| return error.into_refusal())?;
        measure_the_stop(self.runner, self.backend, self.options)
            .map_err(|error| return error.into_refusal())?;
        return run_the_guest_arm(
            self.runner,
            &mut self.prepared,
            self.backend,
            self.options,
        )
        .map_err(|error| return error.into_refusal());
    }

    /// Run the recipe's destroy step.
    fn destroy(
        &mut self,
        _chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_recipe_step(
            self.runner,
            self.backend,
            self.options,
            "destroy",
            self.extra_arguments.as_slice(),
        )
        .map_err(|error| return error.into_refusal());
    }
}

/// Create,
/// prepare,
/// run and destroy while the container build runs beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const building = buildTheLibtestBinary({ chosen });
/// const [guestRun] = await Promise.allSettled([runWholeGuestRun(...), building]);
/// if (guestRun.status === 'rejected') throw guestRun.reason;
/// ```
pub fn run_all<GuestRunner: ProgramRunner, BuildRunner: ProgramRunner + Send>(
    guest_runner: &mut GuestRunner,
    build_runner: &mut BuildRunner,
    backend: &GuestBackend,
    options: &ForcedActOptions,
    package_root: &Path,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<(), CheckGuestForcedActError> {
    let (sender, receiver) = channel::<Result<String, CheckGuestForcedActError>>();
    let build_options: ForcedActOptions = options.clone();
    let build_package = package_root.to_path_buf();
    let build_environment: Option<BTreeMap<String, String>> = environment.cloned();
    let chosen: GuestChosen = chosen_of(options);
    let extra_arguments: Vec<String> =
        recipe_extra_arguments(options.image.as_str(), options.kernel_release.as_str());
    return std::thread::scope(|scope| {
        // Start the build before the guest exists, as the TypeScript does.
        let build_thread = scope.spawn(move || {
            let built: Result<String, CheckGuestForcedActError> = build_the_libtest_binary(
                build_runner,
                &build_options,
                build_package.as_path(),
                build_environment.as_ref(),
            );
            let _sent = sender.send(built);
        });
        // Run the whole guest lifecycle on this thread while the build works.
        let driver_options: &GuestDriverOptions = options;
        let mut steps = AllGuestRunSteps {
            runner: guest_runner,
            backend,
            options: driver_options,
            extra_arguments,
            prepared: PreparedGuests::new(),
            build_result: Some(receiver),
        };
        let mut reporter = TerminalGuestRunReporter;
        let guest_result: Result<(), GuestScriptRefusal> = run_whole_guest_run(
            "forced act guest",
            &chosen,
            options.keep_guest,
            &mut steps,
            &mut reporter,
        );
        // Wait for the build thread to settle even when the guest run refused.
        let _joined = build_thread.join();
        return match guest_result {
            Ok(()) => Ok(()),
            Err(refusal) => Err(CheckGuestForcedActError::from_refusal(refusal)),
        };
    });
}

/// Dispatch one named step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await steps[chosen.step](chosen);
/// ```
pub fn run_named_step<GuestRunner: ProgramRunner, BuildRunner: ProgramRunner + Send>(
    step: &str,
    guest_runner: &mut GuestRunner,
    build_runner: &mut BuildRunner,
    backend: &GuestBackend,
    options: &ForcedActOptions,
    package_root: &Path,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<(), CheckGuestForcedActError> {
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let extra_arguments: Vec<String> =
        recipe_extra_arguments(options.image.as_str(), options.kernel_release.as_str());
    match step {
        "create" => {
            return run_recipe_step(
                guest_runner,
                backend,
                options,
                "create",
                extra_arguments.as_slice(),
            );
        }
        "prepare" => {
            return run_recipe_step(
                guest_runner,
                backend,
                options,
                "prepare-zfs",
                extra_arguments.as_slice(),
            );
        }
        "build" => {
            let _archive: String = build_the_libtest_binary(
                build_runner,
                options,
                package_root,
                environment,
            )?;
            return Ok(());
        }
        "user-manager" => {
            return measure_the_stop(guest_runner, backend, options);
        }
        "stops-report" => {
            return run_the_stops_report_phase(guest_runner, backend, options);
        }
        "run" => {
            return run_the_guest_arm(guest_runner, &mut prepared, backend, options);
        }
        "arm" => {
            return run_the_arm(guest_runner, &mut prepared, backend, options);
        }
        "release" => {
            return run_the_release_phases(guest_runner, &mut prepared, backend, options);
        }
        "destroy" => {
            return run_recipe_step(
                guest_runner,
                backend,
                options,
                "destroy",
                extra_arguments.as_slice(),
            );
        }
        "all" => {
            return run_all(
                guest_runner,
                build_runner,
                backend,
                options,
                package_root,
                environment,
            );
        }
        unknown => {
            return Err(CheckGuestForcedActError::plain(format!(
                "unknown step '{unknown}'; use create, prepare, build, user-manager, stops-report, run, arm, release, destroy or all"
            )));
        }
    }
}
