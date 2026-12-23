//! What:
//!  The adoption guest driver:
//!  its step dispatch,
//!  arm ordering and whole-run create,
//!  prepare,
//!  work and destroy lifecycle.
//! Why:
//!  The TypeScript entry creates the log folder before a step,
//!  stops a failed arm sequence,
//!  and destroys a guest even when work refused.

/// Import the adoption arm entry point.
///
/// What:
///     `run_the_adoption` runs the adoption test inside the guest and refuses a log without its markers;
///     its sibling the arm's module would carry the driver's own dispatch.
/// Why:
///     `run_arms` calls it after the crate build and store dataset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTheAdoption } from './check-guest-adoption-adoption-arm.ts';
/// ```
use crate::check_guest_adoption_adoption_arm::run_the_adoption;
/// Import the resolved adoption guest target.
///
/// What:
///     `AdoptionGuestTarget` pairs the backend record with the script words resolved for it;
///     its sibling a bare `GuestBackend` lacks the words the arms read.
/// Why:
///     every driver step passes the target to an arm or a recipe helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the guest crate builder and its suite choice.
///
/// What:
///     `build_in_guest` pushes the checkout into the guest and builds one crate suite there,
///     and `CrateBuildSuite` names which suite (adoption,
///     add or batch);
///     their sibling a host build would build the wrong platform.
/// Why:
///     `run_arms` and `sweep_only` build the adoption suite before running their arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CrateBuildSuite, buildInGuest } from './check-guest-adoption-crate-build.ts';
/// ```
use crate::check_guest_adoption_crate_build::{
    CrateBuildSuite,
    build_in_guest,
};
/// Import the delegation arm entry point.
///
/// What:
///     `delegation` runs the design's delegated-grant attempts inside the guest and refuses a log without its markers;
///     its sibling the adoption arm would answer a different question.
/// Why:
///     the driver's `delegation` step calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { delegation } from './check-guest-adoption-delegation-arm.ts';
/// ```
use crate::check_guest_adoption_delegation_arm::delegation;
/// Import the default host log folder resolver.
///
/// What:
///     `default_log_dir` resolves the driver's default host log folder beside the wrapper's target folder;
///     its sibling a literal here would drift from the fixture the option tests check.
/// Why:
///     `driver_default_log_dir` answers the package's default from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { defaultLogDir } from './check-guest-adoption-fixture.ts';
/// ```
use crate::check_guest_adoption_fixture::default_log_dir;
/// Import the holder-scan arm entry point.
///
/// What:
///     `holder_scan_arms` runs the holder-scan arms inside the guest and refuses a log without its markers;
///     its sibling the sweep arm would answer a different question.
/// Why:
///     `run_arms` calls it after the sweep arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holderScanArms } from './check-guest-adoption-holder-scan-arm.ts';
/// ```
use crate::check_guest_adoption_holder_scan_arm::holder_scan_arms;
/// Import the adoption driver's options record and its helpers.
///
/// What:
///     `AdoptionGuestOptions` holds the parsed step,
///     guest name and log folder,
///     `image_arguments` builds the recipe's image words from it,
///     `is_known_step` says whether a word names a known step,
///     and `unknown_step_refusal` is the refusal an unknown word earns;
///     their sibling hand parsing here would drift from the option tests.
/// Why:
///     the driver dispatches on the parsed options and refuses unknown steps through these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   AdoptionGuestOptions, imageArguments, isKnownStep, unknownStepRefusal,
/// } from './check-guest-adoption-options.ts';
/// ```
use crate::check_guest_adoption_options::{
    AdoptionGuestOptions,
    image_arguments,
    is_known_step,
    unknown_step_refusal,
};
/// Import the snapdir matrix arm entry point.
///
/// What:
///     `snapdir_matrix` runs the `snapdir` property matrix inside the guest and refuses a log without its markers;
///     its sibling the adoption arm would answer a different question.
/// Why:
///     the driver's `snapdir` step calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { snapdirMatrix } from './check-guest-adoption-snapdir-arm.ts';
/// ```
use crate::check_guest_adoption_snapdir_arm::snapdir_matrix;
/// Import the store dataset maker and the publication-fsync probe runner.
///
/// What:
///     `store_dataset` gives the store's path a ZFS dataset in the guest's own pool,
///     and `publication_fsync` runs the publication-fsync probe against a dataset beside it;
///     their sibling the sweep arm would create a different layout.
/// Why:
///     the driver builds the store dataset and runs the fsync probe through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { publicationFsync, storeDataset } from './check-guest-adoption-store-dataset.ts';
/// ```
use crate::check_guest_adoption_store_dataset::{
    publication_fsync,
    store_dataset,
};
/// Import the sweep arm entry point.
///
/// What:
///     `sweep_arms` runs the sweep arms inside the guest against its own pool and refuses a log without its markers;
///     its sibling the adoption arm would answer a different question.
/// Why:
///     `run_arms` and `sweep_only` call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sweepArms } from './check-guest-adoption-sweep-arm.ts';
/// ```
use crate::check_guest_adoption_sweep_arm::sweep_arms;
/// Import the unmount arm entry point.
///
/// What:
///     `unmount_arms` runs the staging and unmount arms inside the guest and refuses a log without its markers;
///     its sibling the adoption arm would answer a different question.
/// Why:
///     `run_arms` calls it last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unmountArms } from './check-guest-adoption-unmount-arm.ts';
/// ```
use crate::check_guest_adoption_unmount_arm::unmount_arms;
/// Import the visible host recipe step runner.
///
/// What:
///     `recipe` runs one guest recipe step visibly through `node` and refuses a nonzero exit status;
///     its sibling the shell wrapper would lose the shared recipe argument words.
/// Why:
///     the driver's create,
///     prepare and destroy steps and its whole-run steps call the recipe through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recipe } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
/// Import the injectable process boundary the guest commands run through.
///
/// What:
///     `ProgramRunner` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make the driver untestable without a guest.
/// Why:
///     every driver entry point takes a runner and hands it to the arms and recipe helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the whole-run lifecycle pieces a guest `all` run uses.
///
/// What:
///     `GuestRunReporter` is the interface a reporter implements,
///     `GuestRunStepSet` the trait whose create,
///     prepare,
///     work and destroy steps a driver supplies,
///     and `run_whole_guest_run` runs that lifecycle and destroys even after a refused work step;
///     their sibling calling the four steps here would repeat the destroy rule.
/// Why:
///     the driver's `all` step implements those steps and hands them to the shared lifecycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   GuestRunReporter, GuestRunStepSet, runWholeGuestRun,
/// } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
/// Import the owner-only folder mode the log folder is made with.
///
/// What:
///     `FOLDER_MODE` is the permission number a new log folder gets so only its owner may enter;
///     its sibling a literal here would drift from the shared bounds.
/// Why:
///     `make_log_folder` gives a new log folder this mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
/// Import the record of a guest's name and log folder.
///
/// What:
///     `GuestFacts` holds the guest's `mvm` name and the host log folder its commands write to;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     the recipe steps read the guest facts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestFacts } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the record of the guest name and log folder this run chose.
///
/// What:
///     `GuestChosen` holds the guest's name and the folder its host logs go in;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     every driver function builds it from the options and passes it to the arms and steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the refusal type the driver answers on a failed step or a bad log.
///
/// What:
///     `GuestScriptRefusal` carries the refusal's class name and its sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     every driver function answers its refusal in that shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the shared-folder preparation state the arms hand on.
///
/// What:
///     `PreparedGuests` records which guests already have a shared folder so it is made once;
///     its sibling passing a fresh value each arm would re-create the folder.
/// Why:
///     the driver passes one state through its arms and detached steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the standard-library filesystem constructors the log folder uses.
///
/// What:
///     `create_dir_all` makes a folder and its missing parents,
///     `set_permissions` changes an existing path's permissions,
///     and `Permissions` carries that permission set;
///     their sibling `std::fs::create_dir` would fail when a parent is missing.
/// Why:
///     `make_log_folder` makes the log folder and gives a new one its owner-only mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync } from 'node:fs';
/// ```
use std::fs::{
    Permissions,
    create_dir_all,
    set_permissions,
};
/// Import the trait that builds permissions from an octal number.
///
/// What:
///     `PermissionsExt` is the trait whose `from_mode` makes permissions from `FOLDER_MODE`'s number;
///     its sibling constructing permissions bit by bit would restate the shared mode.
/// Why:
///     `make_log_folder` builds the new folder's permissions from the number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: chmodSync(path, FOLDER_MODE)
/// ```
use std::os::unix::fs::PermissionsExt;
/// Import the borrowed and owned filesystem path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     their sibling `String` would keep the platform separator in the path text.
/// Why:
///     `make_log_folder` builds an owned path from the option word and only lends it afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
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

/// Give the adoption whole-run lifecycle its four steps and their reporter handles.
///
/// What:
///     this `impl` block makes `AdoptionRunSteps` satisfy `GuestRunStepSet`:
///     `create`,
///     `prepare` and `destroy` run the recipe's own step words with the image words,
///     and `work` runs every arm in order;
///     its sibling calling the four steps directly would skip the shared destroy-on-refusal rule.
/// Why:
///     the shared whole-run lifecycle calls these steps for the driver's `all` step.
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
