//! Whole-run lifecycle and step dispatch of the forced-act guest driver.
//!
//! What:
//!  Runs the four guest steps beside the container build and dispatches one named step to its operation.
//! Why:
//!  The driver operations stay small while the whole-run order and the ten step names remain one typed dispatch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const building = buildTheLibtestBinary({ chosen });
//! await steps[chosen.step](chosen);
//! ```

/// Import the parsed forced-act options record.
/// What:
///     `ForcedActOptions` holds the shared driver options and the `--image` and `--kernel-release` words.
/// Why:
///     `run_all` and `run_named_step` take it to read the step,
///     the guest name and the recipe's extra flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ForcedActOptions } from './check-guest-forced-act-cli-options.ts';
/// ```
use crate::check_guest_forced_act_cli_options::ForcedActOptions;
/// Import the builder of the recipe's extra image words.
/// What:
///     `recipe_extra_arguments(image, kernelRelease)` answers the `--image` and `--kernel-release` pairs that are set.
/// Why:
///     The whole run and the named dispatch pass those words to every recipe step they take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recipeExtraArguments } from './check-guest-forced-act-driver.ts';
/// ```
use crate::check_guest_forced_act_driver::recipe_extra_arguments;
/// Import the driver's recipe step runner.
/// What:
///     `run_recipe_step(runner, backend, options, step, extraArguments)` runs one named ZFS recipe step with the run's
///     options and extra words.
/// Why:
///     The step set's create,
///     prepare and destroy methods and the named dispatch's same three steps call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runRecipeStep } from './check-guest-forced-act-driver.ts';
/// ```
use crate::check_guest_forced_act_driver::run_recipe_step;
/// Import the driver's plain arm step.
/// What:
///     `run_the_arm` starts the arm script detached,
///     pulls its log and checks its markers.
/// Why:
///     The named dispatch's `arm` step calls it without pushing the binary first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTheArm } from './check-guest-forced-act-driver.ts';
/// ```
use crate::check_guest_forced_act_driver::run_the_arm;
/// Import the driver's push-then-arm step.
/// What:
///     `run_the_guest_arm` pushes the built libtest archive and then runs the arm.
/// Why:
///     The `run` step word and the step set's `work` method call it with a fresh preparation state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTheGuestArm } from './check-guest-forced-act-driver.ts';
/// ```
use crate::check_guest_forced_act_driver::run_the_guest_arm;
/// Import the driver's release-phase step.
/// What:
///     `run_the_release_phases` starts the release script detached,
///     pulls its log and checks its markers.
/// Why:
///     The named dispatch's `release` step calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTheReleasePhases } from './check-guest-forced-act-driver.ts';
/// ```
use crate::check_guest_forced_act_driver::run_the_release_phases;
/// Import this driver's error type.
/// What:
///     `CheckGuestForcedActError` is the driver's failure value,
///     carrying the original error class name and the refusal sentence.
/// Why:
///     The named dispatch answers it,
///     converts the step set's refusals back into it,
///     and builds the unknown-step plain-error refusal with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error("unknown step 'no-such-step'; use create, prepare, build, user-manager, stops-report, run, arm, release, destroy or all");
/// ```
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
/// Import the builder of the chosen guest record.
/// What:
///     `chosen_of(options)` answers the chosen guest record from parsed driver options.
/// Why:
///     `run_all` builds one to pass the whole-run lifecycle the guest name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = { name: options.name, logDir: options.logDir };
/// ```
use crate::check_guest_forced_act_execution::chosen_of;
/// Import the container libtest build and pack step.
/// What:
///     `build_the_libtest_binary(runner, options, packageRoot, environment)` builds the library test target in the
///     measured container image,
///     packs it as one archive and answers the archive's path.
/// Why:
///     The `build` step word and the `all` run's build thread start it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildTheLibtestBinary } from './check-guest-forced-act-libtest-binary.ts';
/// ```
use crate::check_guest_forced_act_libtest_binary::build_the_libtest_binary;
/// Import the user-manager measurement step.
/// What:
///     `measure_the_stop` runs the guest script that reads what the kernel answers a locked holder's copy before and
///     after a user-manager stop,
///     requires its markers and copies its log as evidence.
/// Why:
///     The `user-manager` step word and the step set's `work` method run it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { measureTheStop } from './check-guest-forced-act-measurement.ts';
/// ```
use crate::check_guest_forced_act_measurement::measure_the_stop;
/// Import the stops-report phase step.
/// What:
///     `run_the_stops_report_phase` runs the stop's own arm phase on a machine the run owns,
///     checks its markers and copies its log as evidence.
/// Why:
///     The named dispatch's `stops-report` step calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTheStopsReportPhase } from './check-guest-forced-act-stops-report.ts';
/// ```
use crate::check_guest_forced_act_stops_report::run_the_stops_report_phase;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries;
///     a production runner starts real `mvm`,
///     and a scripted runner records the commands instead.
/// Why:
///     `run_all` and `run_named_step` are generic in their two runners,
///     so tests pass recording stand-ins and run no guest or container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the shared whole-run lifecycle and its terminal reporter.
/// What:
///     `GuestRunStepSet` is the trait the step set implements with create,
///     prepare,
///     `work` and destroy;
///     `TerminalGuestRunReporter` prints the lifecycle's keep and failure lines to the terminal;
///     `run_whole_guest_run` runs those four steps in order under a label.
/// Why:
///     `run_all` delegates the whole run to that lifecycle while the build thread works beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWholeGuestRun, TerminalGuestRunReporter, type GuestRunStepSet } from './mvm-guest-whole-run.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunStepSet,
    TerminalGuestRunReporter,
    run_whole_guest_run,
};
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words and its hostname rule.
/// Why:
///     The step set and both dispatch functions hand the resolved backend to every step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the shared parsed driver options record.
/// What:
///     `GuestDriverOptions` holds the parsed step,
///     guest name,
///     log folder and `--keep-guest` flag.
/// Why:
///     The step set stores the shared options record and each step reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestDriverOptions = { step: string; name: string; logDir: string; keepGuest: boolean };
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     `run_all` builds one for the whole-run lifecycle,
///     and the lifecycle passes one to each step method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal the shared whole-run lifecycle carries.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     The step set's four methods answer it and convert this driver's error back into it,
///     and `run_all` converts the lifecycle's refusal into the driver's error at its end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('the build result was already read');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made,
///     so a later push skips preparing it again.
/// Why:
///     The step set owns one for the whole run and passes it to the push and arm step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the ordered string map the build environment is held in.
/// What:
///     `BTreeMap<String, String>` is a growable map kept in key order,
///     whose sibling `HashMap` orders its keys unpredictably;
///     `run_all` clones one as the optional environment for the container build.
/// Why:
///     The build thread needs an owned copy of the environment to carry into the scope,
///     and the map keeps the variable names in a deterministic order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readonly environment?: ReadonlyMap<string, string>;
/// ```
use std::collections::BTreeMap;
/// Import the borrowed path type of the package root.
/// What:
///     `Path` is a borrowed filesystem path,
///     whose owned sibling is `PathBuf`;
///     the two dispatch functions borrow the package root from their caller.
/// Why:
///     `run_all` clones it into an owned `PathBuf` for the build thread,
///     while the named dispatch passes the borrowed path straight to the build step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
use std::path::Path;
/// Import the channel a build thread sends its result back through.
/// What:
///     `channel()` makes a sender and a `Receiver` for one result,
///     and `Receiver::recv` blocks until that result arrives;
///     the sibling approach shares a value directly or joins a thread to read its return value.
/// Why:
///     `run_all` runs the container build on a separate thread beside the guest lifecycle,
///     and the step set's `work` method reads the build's answer from the receiver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const building = buildTheLibtestBinary({ chosen }); // a promise awaited in work
/// ```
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

/// What:
///     `impl<Runner: ProgramRunner> GuestRunStepSet for AllGuestRunSteps<'_, Runner>` supplies the four steps the whole-run
///     lifecycle calls:
///     create,
///     prepare,
///     `work` (wait for the build,
///     measure the stop,
///     run the guest arm) and destroy,
///     converting this driver's errors into the shared refusal type.
/// Why:
///     The shared lifecycle runs those four in order and destroys the guest after a refused preparation or arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work, destroy };
/// ```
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
