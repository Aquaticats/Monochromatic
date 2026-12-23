//! What:
//!  The adoption guest driver:
//!  its step dispatch,
//!  arm ordering and whole-run
//!  create,
//!  prepare,
//!  work and destroy lifecycle.
//! Why:
//!  The TypeScript entry creates the log folder before a step,
//!  stops a failed
//!  arm sequence,
//!  and destroys a guest even when work refused.

use crate::check_guest_adoption_adoption_arm::run_the_adoption;
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_crate_build::{
    CrateBuildSuite,
    build_in_guest,
};
use crate::check_guest_adoption_delegation_arm::delegation;
use crate::check_guest_adoption_fixture::default_log_dir;
use crate::check_guest_adoption_holder_scan_arm::holder_scan_arms;
use crate::check_guest_adoption_options::{
    AdoptionGuestOptions,
    image_arguments,
    is_known_step,
    unknown_step_refusal,
};
use crate::check_guest_adoption_snapdir_arm::snapdir_matrix;
use crate::check_guest_adoption_store_dataset::{
    publication_fsync,
    store_dataset,
};
use crate::check_guest_adoption_sweep_arm::sweep_arms;
use crate::check_guest_adoption_unmount_arm::unmount_arms;
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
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

/// Build the test target and run every arm in the driver's order.
pub fn run_arms<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    package_root: &Path,
) -> Result<(), GuestScriptRefusal> {
    build_in_guest(
        runner,
        prepared,
        target,
        chosen,
        package_root,
        CrateBuildSuite::Adoption,
    )?;
    store_dataset(runner, target, chosen)?;
    let _adoption_log: String = run_the_adoption(runner, prepared, target, chosen)?;
    let _fsync_log: String = publication_fsync(runner, prepared, target, chosen)?;
    let _sweep_log: String = sweep_arms(runner, prepared, target, chosen)?;
    let _scan_log: String = holder_scan_arms(runner, prepared, target, chosen)?;
    let _unmount_log: String = unmount_arms(runner, prepared, target, chosen)?;
    return Ok(());
}

/// Build the test target,
/// make the store dataset and run only the sweep arms.
pub fn sweep_only<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    package_root: &Path,
) -> Result<(), GuestScriptRefusal> {
    build_in_guest(
        runner,
        prepared,
        target,
        chosen,
        package_root,
        CrateBuildSuite::Adoption,
    )?;
    store_dataset(runner, target, chosen)?;
    let _sweep_log: String = sweep_arms(runner, prepared, target, chosen)?;
    return Ok(());
}

/// The whole-run steps of the adoption driver.
struct AdoptionRunSteps<'run, Runner: ProgramRunner> {
    /// The program runner shared by every step.
    runner: &'run mut Runner,
    /// The shared-folder preparation state.
    prepared: &'run mut PreparedGuests,
    /// The resolved backend of this run.
    target: &'run AdoptionGuestTarget,
    /// The package tree the snapshot reads.
    package_root: &'run Path,
    /// The recipe image words the command line gave.
    extra_words: Vec<String>,
}

impl<Runner: ProgramRunner> GuestRunStepSet for AdoptionRunSteps<'_, Runner> {
    /// Create the guest with the driver's image words.
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        return recipe(
            self.runner,
            &facts,
            "create",
            self.extra_words.as_slice(),
            &self.target.backend,
        );
    }

    /// Prepare the guest with OpenZFS and the Rust toolchain.
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        return recipe(
            self.runner,
            &facts,
            "prepare",
            self.extra_words.as_slice(),
            &self.target.backend,
        );
    }

    /// Run every arm inside the prepared guest.
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_arms(
            self.runner,
            self.prepared,
            self.target,
            chosen,
            self.package_root,
        );
    }

    /// Destroy the guest with the driver's image words.
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        return recipe(
            self.runner,
            &facts,
            "destroy",
            self.extra_words.as_slice(),
            &self.target.backend,
        );
    }
}

/// Create,
/// prepare,
/// run every arm and destroy,
/// destroying even after a refusal.
pub fn all<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    package_root: &Path,
    options: &AdoptionGuestOptions,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    let mut steps: AdoptionRunSteps<'_, Runner> = AdoptionRunSteps {
        runner,
        prepared,
        target,
        package_root,
        extra_words: image_arguments(options),
    };
    return run_whole_guest_run(
        "git-policy adoption guest",
        &chosen,
        options.keep_guest,
        &mut steps,
        reporter,
    );
}

/// Run one named step after making the log folder the command line named.
pub fn run_the_step<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    package_root: &Path,
    options: &AdoptionGuestOptions,
    reporter: &mut Reporter,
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
            let facts: GuestFacts = GuestFacts {
                name: options.name.clone(),
                log_dir: options.log_dir.clone(),
            };
            return recipe(
                runner,
                &facts,
                options.step.as_str(),
                image_arguments(options).as_slice(),
                &target.backend,
            );
        }
        "build-add" => {
            return build_in_guest(
                runner,
                prepared,
                target,
                &chosen,
                package_root,
                CrateBuildSuite::Add,
            );
        }
        "build-batch" => {
            return build_in_guest(
                runner,
                prepared,
                target,
                &chosen,
                package_root,
                CrateBuildSuite::Batch,
            );
        }
        "run" => {
            return run_arms(runner, prepared, target, &chosen, package_root);
        }
        "sweep" => {
            return sweep_only(runner, prepared, target, &chosen, package_root);
        }
        "delegation" => {
            let _pulled: String = delegation(runner, target, &chosen)?;
            return Ok(());
        }
        "snapdir" => {
            let _pulled: String = snapdir_matrix(runner, target, &chosen)?;
            return Ok(());
        }
        "all" => {
            return all(
                runner,
                prepared,
                target,
                package_root,
                options,
                reporter,
            );
        }
        _ => {
            return Err(unknown_step_refusal(options.step.as_str()));
        }
    }
}

/// The default log folder of this package's driver.
pub fn driver_default_log_dir() -> String {
    return default_log_dir();
}
