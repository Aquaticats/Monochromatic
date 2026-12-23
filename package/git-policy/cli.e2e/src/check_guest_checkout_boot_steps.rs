//! What:
//!  The ordered arm run and the non-`all` step dispatch.
//! Why:
//!  The step table keeps the TypeScript map's order and each arm's exact
//!  calls while the driver owns validation and lifecycle.

/// Import the eight arms the step table dispatches to.
/// What:
///     `the_units_read_back` runs the units arm,
///     `the_refusals` the two offline-verifier refusals,
///     `the_immutable_entry` the immutable folder arm,
///     `the_snapdir_inheritance` the snapdir arm,
///     `the_enclosed_unit_arm` the enclosed-unit arm,
///     `the_refused_removal_arm` the refused-removal arm,
///     `the_built_removal_arm` the real-pool removal arm and `the_claim_owner_control` the claim-owner control.
/// Why:
///     `every_arm` and `run_one_step` run each of these arms for its own step word,
///     so the step table calls them by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theBuiltRemovalArm, theClaimOwnerControl, theEnclosedUnitArm, theImmutableEntry, theRefusals, theRefusedRemovalArm, theSnapdirInheritance, theUnitsReadBack } from './arms.ts';
/// ```
use crate::check_guest_checkout_boot_arms::{
    the_built_removal_arm,
    the_claim_owner_control,
    the_enclosed_unit_arm,
    the_immutable_entry,
    the_refusals,
    the_refused_removal_arm,
    the_snapdir_inheritance,
    the_units_read_back,
};
/// Import the six boot plan steps.
/// What:
///     `install_the_plan` writes and installs the boot plan;
///     `make_the_clone` makes one managed clone with durable intent at its slot;
///     `read_the_boot` reads what the boot did and judges its markers;
///     `reboot_the_guest` sends the reboot and proves the boot id changed;
///     `remove_the_plan` takes the plan out of the boot;
///     `the_failing_boots` breaks,
///     reboots,
///     reads and restores each provider in turn.
/// Why:
///     The `boot` and `boot-*` step words each run one of these,
///     and the whole `all` run walks them in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installThePlan, makeTheClone, readTheBoot, rebootTheGuest, removeThePlan, theFailingBoots } from './boot.ts';
/// ```
use crate::check_guest_checkout_boot_boot::{
    install_the_plan,
    make_the_clone,
    read_the_boot,
    reboot_the_guest,
    remove_the_plan,
    the_failing_boots,
};
/// Import the five build and install steps.
/// What:
///     `build_and_install` builds the release,
///     installs it and records the checkout;
///     `build_in_guest` pushes the snapshot and builds detached,
///     removing the crate directory first when `fresh`;
///     `harness_in_guest` builds only the library test harness;
///     `install_the_program` installs a built binary at the root-owned path;
///     `record_the_checkout` runs the wrapper's root mode to record the checkout.
/// Why:
///     The `build`,
///     `rebuild`,
///     `harness` and `record` step words each call one of these,
///     and the `all` run builds and installs the program first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildAndInstall, buildInGuest, harnessInGuest, installTheProgram, recordTheCheckout } from './build.ts';
/// ```
use crate::check_guest_checkout_boot_build::{
    build_and_install,
    build_in_guest,
    harness_in_guest,
    install_the_program,
    record_the_checkout,
};
/// Import the release binary's path inside the guest.
/// What:
///     `RELEASE_BINARY` is `/opt/git-policy-cli-step19/package/git-policy/cli/target/release/monochromatic-git-policy-cli`,
///     where `build_in_guest` leaves the release binary.
/// Why:
///     The `rebuild` step word installs that built binary after its rebuild.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { releaseBinary } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::RELEASE_BINARY;
/// Import the shared handle of one checkout boot guest run.
/// What:
///     `CheckoutBootGuest` holds the runner,
///     the target,
///     the chosen guest name and log folder,
///     and the reporter,
///     and every arm runs its commands through it.
/// Why:
///     `every_arm` and `run_one_step` take that handle and pass it to each arm they call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '../../bin/mvm-guest-guest-facts.ts';
/// ```
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
/// Import the layout step.
/// What:
///     `guest_layout` runs the captured script that lays the datasets and units out in the guest.
/// Why:
///     The `layout` step word calls it and returns when it succeeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestLayout } from './layout.ts';
/// ```
use crate::check_guest_checkout_boot_layout::guest_layout;
/// Import the migration sequence and the boot-plan choice it reads.
/// What:
///     `migrate_and_roll_back(guest, plan, doctor_fault, unmounted_fault)` lays out the disposable home,
///     runs the ordered migration steps with the optional faults and then rolls back;
///     `MigrationBootPlan` says whether the installed handler wrote the plan or the reboot harness installs it itself.
/// Why:
///     The `migration` step word runs the sequence with `Installed`,
///     and the whole `all` run runs it with `Reboot` in its own place in the arm order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MigrationBootPlan, migrateAndRollBack } from './migration.ts';
/// ```
use crate::check_guest_checkout_boot_migration::{
    MigrationBootPlan,
    migrate_and_roll_back,
};
/// Import the parsed driver options and their recipe image words.
/// What:
///     `CheckoutBootOptions` holds the parsed step,
///     guest name,
///     log folder,
///     `--keep-guest`,
///     `--image` and `--kernel-release` values;
///     `image_arguments(options)` returns those two image words in the recipe's order.
/// Why:
///     `run_one_step` matches the step word from the options,
///     and the `create`,
///     `prepare` and `destroy` words pass the image arguments to the recipe step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CheckoutBootOptions, imageArguments } from './options.ts';
/// ```
use crate::check_guest_checkout_boot_options::{
    CheckoutBootOptions,
    image_arguments,
};
/// Import the shutdown stop-line arm.
/// What:
///     `the_stops_pass_in_a_real_shutdown` rebuilds and installs the program,
///     reboots,
///     runs the scene and reading phases and ends the holder it started.
/// Why:
///     The `shutdown` step word runs that arm,
///     and the whole `all` run includes it in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theStopsPassInARealShutdown } from './shutdown.ts';
/// ```
use crate::check_guest_checkout_boot_shutdown::the_stops_pass_in_a_real_shutdown;
/// Import the injectable program boundary every guest command runs through.
/// What:
///     `ProgramRunner` is the trait a guest runner implements to run one step with both streams in its log,
///     run a quiet step and run a host query;
///     a production runner starts real `mvm`,
///     and a stand-in records the commands instead.
/// Why:
///     `every_arm` and `run_one_step` are generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '../../bin/mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the typed refusal the guest helpers return.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     `every_arm` and `run_one_step` answer `Result<(), GuestScriptRefusal>`,
///     so a failed arm or an unknown step word reaches the driver with the class and words the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error("unknown step 'no-such-step'; use create, prepare, ...");
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// The arms in the boot's order,
/// as the `all` step runs them.
pub fn every_arm<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
    doctor_fault: Option<&str>,
    unmounted_fault: &str,
) -> Result<(), GuestScriptRefusal> {
    let _pulled: String = the_units_read_back(guest)?;
    let _refusals: String = the_refusals(guest)?;
    let _underlay: String = the_immutable_entry(guest)?;
    let _snapdir: String = the_snapdir_inheritance(guest)?;
    let _installed: String = install_the_plan(guest)?;
    reboot_the_guest(guest)?;
    let _healthy: String = read_the_boot(guest, "healthy")?;
    let _clone: String = make_the_clone(guest)?;
    reboot_the_guest(guest)?;
    let _healthy_again: String = read_the_boot(guest, "healthy")?;
    let _failing: Vec<String> = the_failing_boots(guest)?;
    let _stopped: String = the_stops_pass_in_a_real_shutdown(guest)?;
    let _migrated: Vec<String> = migrate_and_roll_back(
        guest,
        MigrationBootPlan::Reboot,
        doctor_fault,
        unmounted_fault,
    )?;
    let _removed: String = remove_the_plan(guest)?;
    let _refused: String = the_refused_removal_arm(guest)?;
    let _enclosed: String = the_enclosed_unit_arm(guest)?;
    return Ok(());
}

/// Run one known step other than `all`.
pub fn run_one_step<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
    options: &CheckoutBootOptions,
    doctor_fault: Option<&str>,
    unmounted_fault: &str,
) -> Result<(), GuestScriptRefusal> {
    match options.step.as_str() {
        "create" | "prepare" | "destroy" => {
            let words: Vec<String> = image_arguments(options);
            return guest.recipe(options.step.as_str(), words.as_slice());
        }
        "layout" => {
            let _laid: String = guest_layout(guest)?;
            return Ok(());
        }
        "build" => return build_and_install(guest),
        "rebuild" => {
            let _built: String = build_in_guest(guest, false)?;
            let _installed: String = install_the_program(guest, RELEASE_BINARY)?;
            return record_the_checkout(guest);
        }
        "harness" => {
            let _pulled: String = harness_in_guest(guest)?;
            return Ok(());
        }
        "record" => return record_the_checkout(guest),
        "units" => {
            let _pulled: String = the_units_read_back(guest)?;
            return Ok(());
        }
        "refusals" => {
            let _pulled: String = the_refusals(guest)?;
            return Ok(());
        }
        "underlay" => {
            let _pulled: String = the_immutable_entry(guest)?;
            return Ok(());
        }
        "snapdir" => {
            let _pulled: String = the_snapdir_inheritance(guest)?;
            return Ok(());
        }
        "boot" => {
            let _installed: String = install_the_plan(guest)?;
            reboot_the_guest(guest)?;
            let _healthy: String = read_the_boot(guest, "healthy")?;
            let _clone: String = make_the_clone(guest)?;
            reboot_the_guest(guest)?;
            let _healthy_again: String = read_the_boot(guest, "healthy")?;
            let _failing: Vec<String> = the_failing_boots(guest)?;
            return Ok(());
        }
        "boot-install" => {
            let _pulled: String = install_the_plan(guest)?;
            return Ok(());
        }
        "boot-clone" => {
            let _pulled: String = make_the_clone(guest)?;
            return Ok(());
        }
        "boot-reboot" => return reboot_the_guest(guest),
        "boot-read" => {
            let _pulled: String = read_the_boot(guest, "healthy")?;
            return Ok(());
        }
        "boot-read-failed" => {
            let _pulled: String = read_the_boot(guest, "failed")?;
            return Ok(());
        }
        "migration" => {
            let _logs: Vec<String> = migrate_and_roll_back(
                guest,
                MigrationBootPlan::Installed,
                doctor_fault,
                unmounted_fault,
            )?;
            return Ok(());
        }
        "shutdown" => {
            let _pulled: String = the_stops_pass_in_a_real_shutdown(guest)?;
            return Ok(());
        }
        "refused-removal" => {
            let _pulled: String = the_refused_removal_arm(guest)?;
            return Ok(());
        }
        "enclosed-unit" => {
            let _pulled: String = the_enclosed_unit_arm(guest)?;
            return Ok(());
        }
        "claim-owner" => {
            let _pulled: String = the_claim_owner_control(guest)?;
            return Ok(());
        }
        "built-removal" => {
            let _pulled: String = the_built_removal_arm(guest)?;
            return Ok(());
        }
        "remove" => {
            let _pulled: String = remove_the_plan(guest)?;
            return Ok(());
        }
        other => {
            return Err(crate::check_guest_checkout_boot_options::unknown_step_refusal(
                other,
            ));
        }
    }
}
