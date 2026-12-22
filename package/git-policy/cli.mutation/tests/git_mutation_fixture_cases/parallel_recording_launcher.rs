//! What:
//!  Recording launcher stand-in for the parallel launch fixture cases.
//! Why:
//!  The wrapper's effect order and option hand-offs are checked without starting a unit or container.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const calls = []; const launcher = { planUnits(options) { ... }, ensureUnitImages(input) { ... } };
//! ```

/// Import the launcher functions and records under test.
use git_policy_cli_mutation::git_mutation_parallel_launch::{
    GitMutationLaunchOutcome,
    GitMutationParallelLauncher,
    GitMutationPlantedLaunch,
};
/// Import the shared mutation tooling error type.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the shared launcher options record.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherOptions;
/// Import the interior-mutability container recording calls.
use std::cell::RefCell;

/// Launcher stand-in that records every effect and returns the configured results.
pub struct RecordingLauncher {
    /// Effect names in call order.
    pub calls: RefCell<Vec<String>>,
    /// Options passed to each `plan_units` call.
    pub plan_options: RefCell<Vec<LauncherOptions>>,
    /// Inputs of the image check.
    pub ensure_input: RefCell<Option<(LauncherOptions, Vec<String>, Option<String>)>>,
    /// Inputs of the planted-controls step.
    pub planted_input: RefCell<Option<(LauncherOptions, Vec<String>)>>,
    /// Inputs of the unit launch.
    pub launch_input: RefCell<Option<(Vec<String>, Vec<String>)>>,
    /// Lines the image check returns.
    pub ensure_lines: Vec<String>,
    /// Tooling error the image check returns.
    pub ensure_error: Option<String>,
    /// Directory error the directory creation returns.
    pub directory_error: Option<String>,
    /// Result of the planted-controls step.
    pub planted: GitMutationPlantedLaunch,
    /// Result of the unit launch.
    pub launch: GitMutationLaunchOutcome,
}

/// Implement the launcher integration point with recorded effects.
impl GitMutationParallelLauncher for RecordingLauncher {
    /// Dummy plans are named by their call index.
    type UnitPlans = Vec<String>;

    /// Record the options and return one plan named by the call index.
    fn plan_units(
        &self,
        options: &LauncherOptions,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        let index: usize = self.plan_options.borrow().len();
        self.plan_options.borrow_mut().push(options.clone());
        self.calls.borrow_mut().push(format!("plan-{index}"));
        return Ok(vec![format!("plan-{index}")]);
    }

    /// Record the image-check inputs and return the configured result.
    fn ensure_unit_images(
        &self,
        options: &LauncherOptions,
        plans: &Vec<String>,
        runtime_directory: Option<&str>,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        self.calls.borrow_mut().push(String::from("ensure"));
        *self.ensure_input.borrow_mut() = Some((
            options.clone(),
            plans.clone(),
            runtime_directory.map(String::from),
        ));
        if let Some(message) = &self.ensure_error {
            return Err(CargoMutantsToolingError::new(message.clone()));
        }
        return Ok(self.ensure_lines.clone());
    }

    /// Record directory creation and return the configured failure.
    fn make_directories(
        &self,
        _options: &LauncherOptions,
    ) -> Result<(), String> {
        self.calls.borrow_mut().push(String::from("mkdir"));
        if let Some(message) = &self.directory_error {
            return Err(message.clone());
        }
        return Ok(());
    }

    /// Record the planted-controls inputs and return the configured result.
    fn start_planted_controls(
        &self,
        options: &LauncherOptions,
        plans: &Vec<String>,
    ) -> Result<GitMutationPlantedLaunch, CargoMutantsToolingError> {
        self.calls.borrow_mut().push(String::from("planted"));
        *self.planted_input.borrow_mut() = Some((options.clone(), plans.clone()));
        return Ok(self.planted.clone());
    }

    /// Record the launch inputs and return the configured result.
    fn launch_units(
        &self,
        plans: &Vec<String>,
        also_wait_for: &[String],
    ) -> Result<GitMutationLaunchOutcome, CargoMutantsToolingError> {
        self.calls.borrow_mut().push(String::from("launch"));
        *self.launch_input.borrow_mut() = Some((plans.clone(), also_wait_for.to_vec()));
        return Ok(self.launch.clone());
    }
}

/// Build an empty recording launcher with the given results.
pub fn recording_launcher(
    ensure_lines: Vec<String>,
    ensure_error: Option<String>,
    directory_error: Option<String>,
    planted: GitMutationPlantedLaunch,
    launch: GitMutationLaunchOutcome,
) -> RecordingLauncher {
    return RecordingLauncher {
        calls: RefCell::new(Vec::new()),
        plan_options: RefCell::new(Vec::new()),
        ensure_input: RefCell::new(None),
        planted_input: RefCell::new(None),
        launch_input: RefCell::new(None),
        ensure_lines,
        ensure_error,
        directory_error,
        planted,
        launch,
    };
}

/// Replace the fixture placeholders with fixed synthetic paths.
pub fn case_argv(
    args: &[String],
    log_directory: &str,
) -> Vec<String> {
    return args
        .iter()
        .map(|argument| {
            return argument
                .replace("<FAKE>", "/work")
                .replace("<LOG>", log_directory);
        })
        .collect();
}
