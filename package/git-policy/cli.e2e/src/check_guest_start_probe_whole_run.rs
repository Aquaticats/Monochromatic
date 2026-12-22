//! What:
//! every arm order and the whole-run create,
//! prepare,
//! work and destroy lifecycle.
//! Why:
//! the whole run builds the handler,
//! runs every arm in design order and
//! destroys the guest even when work refused.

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
};
use crate::check_guest_start_probe_build::{
    StartProbeDiagnostics,
    build_in_guest,
};
use crate::check_guest_start_probe_options::StartProbeOptions;
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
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
pub fn all<Runner: ProgramRunner, Reporter: GuestRunReporter, Diagnostics: StartProbeDiagnostics>(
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
