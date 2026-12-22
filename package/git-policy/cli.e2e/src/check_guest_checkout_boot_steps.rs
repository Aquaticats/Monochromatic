//! What:
//!  The ordered arm run and the non-`all` step dispatch.
//! Why:
//!  The step table keeps the TypeScript map's order and each arm's exact
//!  calls while the driver owns validation and lifecycle.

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
use crate::check_guest_checkout_boot_boot::{
    install_the_plan,
    make_the_clone,
    read_the_boot,
    reboot_the_guest,
    remove_the_plan,
    the_failing_boots,
};
use crate::check_guest_checkout_boot_build::{
    build_and_install,
    build_in_guest,
    harness_in_guest,
    install_the_program,
    record_the_checkout,
};
use crate::check_guest_checkout_boot_changeover::the_changeover;
use crate::check_guest_checkout_boot_constants::RELEASE_BINARY;
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
use crate::check_guest_checkout_boot_layout::guest_layout;
use crate::check_guest_checkout_boot_migration::{
    MigrationBootPlan,
    migrate_and_roll_back,
};
use crate::check_guest_checkout_boot_options::{
    CheckoutBootOptions,
    image_arguments,
};
use crate::check_guest_checkout_boot_shutdown::the_stops_pass_in_a_real_shutdown;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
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
    the_changeover(guest)?;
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
        "changeover" => return the_changeover(guest),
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
