//! What:
//! every arm order and the whole-run create,
//! prepare,
//! work and destroy lifecycle.
//! Why:
//! the whole run builds the handler,
//! runs every arm in design order and destroys the guest even when work refused.

/// What:
///  `AdoptionGuestTarget` pairs one resolved backend record with the backend words the guest script helpers read.
///  Its sibling `GuestBackend` is the backend record alone.
/// Why:
///  the recipe helper below reads the backend out of this record,
///  and every arm this module runs takes the whole target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// What:
///  These ten functions are the arms the whole run performs in design order,
///  from `probe_dataset_arm` through `gate_skip`,
///  with `red` and `timings` left to the single-step dispatch.
///  Their sibling `send_script` in the same module is the private helper they all call.
/// Why:
///  `every_arm` below runs exactly these ten,
///  one after another,
///  and stops at the first refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateSkip, green, m1Key, m1ReadWrite, m2Controls, m3Kill, m7Scan, m9Busy, noConfiguration, probeDatasetArm } from './check-guest-start-probe-arms.ts';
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
};
/// What:
///  `build_in_guest` pushes the checkout snapshot and builds the probe handler in the guest,
///  and `StartProbeDiagnostics` is where it reports the lines TypeScript wrote to standard error.
///  Their sibling `TerminalStartProbeDiagnostics` in the same module prints those lines to the real standard error.
/// Why:
///  the work step below builds the handler once before it runs any arm,
///  and passes the caller's diagnostic sink into that build.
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
///  `StartProbeOptions` is one parsed start-probe command line:
///  step,
///  guest name,
///  log folder and the `keep_guest` and `no_build` switches.
///  Its sibling `parse_options_with_defaults` in the same module fills the unwritten values.
/// Why:
///  `all` below builds its chosen guest and the keep-or-destroy decision from these options,
///  not from a seeded command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StartProbeOptions } from './check-guest-start-probe-options.ts';
/// ```
use crate::check_guest_start_probe_options::StartProbeOptions;
/// What:
///  `recipe` runs one step of the ZFS binding's guest recipe,
///  such as `create`,
///  `prepare` or `destroy`,
///  with the guest facts and the backend.
///  Its sibling `host` in the same module runs an arbitrary logged host command.
/// Why:
///  `run_recipe_step` below wraps it for one recipe step with no extra argument words,
///  and the run steps call that wrapper for their three recipe steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recipe } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-host-command';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
/// What:
///  `ProgramRunner` is the injectable runner that starts one program with an argument array and answers how it ended.
///  Its sibling in the same module is the production implementation over the shared program supervisor.
/// Why:
///  the arms,
///  the recipe step and the build here are all generic over it,
///  so a test can run the whole lifecycle without starting `mvm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-program-runner';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// What:
///  `GuestRunStepSet` is the trait naming the four steps of a whole run:
///  `create`,
///  `prepare`,
///  `work` and `destroy`.
///  `run_whole_guest_run` owns the lifecycle that calls those four in that order,
///  and `GuestRunReporter` is where it reports that it kept its guest for inspection,
///  that creation refused or that destruction refused.
///  Its sibling `all` below is the start-probe driver's one call into both.
/// Why:
///  the `StartProbeRunSteps` struct below implements the trait for the start-probe
///  guest and `all` hands it to the lifecycle function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestRunReporter, GuestRunStepSet } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-whole-run';
/// import { runWholeGuestRun } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-whole-run';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
/// What:
///  `GuestFacts` is the guest's `mvm` name and its host log folder as one small record.
///  Its sibling `GuestChosen` carries the same two values inside the chosen-run record.
/// Why:
///  the recipe helper below takes this narrower record,
///  built here from the chosen guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-guest-facts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// What:
///  `GuestChosen` is the host-side identity of one guest run:
///  the guest name it drives and the folder its host logs land in.
///  Its sibling `GuestFacts` is the same pair under a narrower name.
/// Why:
///  every arm and recipe step below takes that record,
///  and `all` builds it from the options it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-chosen-run';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// What:
///  `GuestScriptRefusal` is the one failure type of a guest script step:
///  the sentence it carries and which error class it stands for,
///  `GuestDriverError` or a plain `Error`.
///  Its sibling `GuestScriptRefusalKind` names those two classes alone.
/// Why:
///  every function in this module answers this failure type,
///  so a refused recipe step or arm reaches the lifecycle in one shape.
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
///  the work step below hands the caller's record to the build,
///  keeping that one command shared across starts of the same guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-shared-folder';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// What:
///  `Path` is a borrowed filesystem path slice.
///  Its sibling `PathBuf` owns and grows a path,
///  and `&str` is plain text with no path rules.
/// Why:
///  the snapshot the work step pushes reads the package folder through this borrowed path,
///  which the caller keeps for the whole run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string; // TS has no separate path type
/// ```
use std::path::Path;

/// Run one recipe step through the shared visible helper.
pub fn run_recipe_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    step: &str,
) -> Result<(), GuestScriptRefusal> {
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    return recipe(runner, &facts, step, &[], &target.backend);
}

/// Run every arm the whole run performs,
/// in design order.
pub fn every_arm<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    probe_dataset_arm(runner, target, chosen)?;
    green(runner, target, chosen)?;
    no_configuration(runner, target, chosen)?;
    m1_key(runner, target, chosen)?;
    m1_read_write(runner, target, chosen)?;
    m2_controls(runner, target, chosen)?;
    m3_kill(runner, target, chosen)?;
    m7_scan(runner, target, chosen)?;
    m9_busy(runner, target, chosen)?;
    gate_skip(runner, target, chosen)?;
    return Ok(());
}

/// The create,
/// prepare,
/// work and destroy steps of one whole run.
struct StartProbeRunSteps<'run, Runner: ProgramRunner, Diagnostics: StartProbeDiagnostics> {
    /// The runner shared by every step.
    runner: &'run mut Runner,
    /// Prepared shared-folder state.
    prepared: &'run mut PreparedGuests,
    /// Resolved backend target.
    target: &'run AdoptionGuestTarget,
    /// Package tree the snapshot reads.
    package_root: &'run Path,
    /// Diagnostic sink of the build step.
    diagnostics: &'run mut Diagnostics,
}

/// What:
///  This `impl` block makes `StartProbeRunSteps` a `GuestRunStepSet`:
///  it maps the lifecycle's four methods onto the start-probe recipe steps,
///  the guest build and the ten arms.
/// Why:
///  the shared lifecycle owns the order and the destroy-on-failure rule,
///  so this module only says what `create`,
///  `prepare`,
///  `work` and `destroy` do for this guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps: GuestRunStepSet = {
///   create: (chosen) => runRecipeStep(chosen, 'create'),
///   prepare: (chosen) => runRecipeStep(chosen, 'prepare'),
///   work: (chosen) => { buildInGuest(chosen); everyArm(chosen); },
///   destroy: (chosen) => runRecipeStep(chosen, 'destroy'),
/// };
/// ```
impl<Runner: ProgramRunner, Diagnostics: StartProbeDiagnostics> GuestRunStepSet
    for StartProbeRunSteps<'_, Runner, Diagnostics>
{
    /// Create the guest.
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_recipe_step(self.runner, self.target, chosen, "create");
    }

    /// Prepare the guest.
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_recipe_step(self.runner, self.target, chosen, "prepare");
    }

    /// Build the handler and run every arm.
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        build_in_guest(
            self.runner,
            self.prepared,
            self.target,
            chosen,
            self.package_root,
            self.diagnostics,
        )?;
        return every_arm(self.runner, self.target, chosen);
    }

    /// Destroy the guest.
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_recipe_step(self.runner, self.target, chosen, "destroy");
    }
}

/// Create,
/// prepare,
/// build,
/// run every arm and destroy.
pub fn all<
    Runner: ProgramRunner,
    Reporter: GuestRunReporter,
    Diagnostics: StartProbeDiagnostics,
>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    package_root: &Path,
    options: &StartProbeOptions,
    reporter: &mut Reporter,
    diagnostics: &mut Diagnostics,
) -> Result<(), GuestScriptRefusal> {
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    let mut steps: StartProbeRunSteps<'_, Runner, Diagnostics> = StartProbeRunSteps {
        runner,
        prepared,
        target,
        package_root,
        diagnostics,
    };
    return run_whole_guest_run(
        "git-policy probe guest",
        &chosen,
        options.keep_guest,
        &mut steps,
        reporter,
    );
}
