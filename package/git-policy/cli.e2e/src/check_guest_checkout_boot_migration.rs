//! What:
//!  The migration and rollback sequence and its step runner.
//! Why:
//!  Each migration step runs in its own guest command,
//!  one after another,
//!  and the page restores its boot plan before rollback.

use crate::check_guest_checkout_boot_boot::install_the_plan;
use crate::check_guest_checkout_boot_constants::{
    CHECKOUT_PATH,
    INSTALLED_PROGRAM,
};
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
use crate::check_guest_checkout_boot_migration_layout::{
    lay_out_disposable_home_script,
    require_loaded_checkout,
    shell_header,
};
use crate::check_guest_checkout_boot_migration_step::MigrationStep;
use crate::check_guest_checkout_boot_migration_table::{
    MIGRATION_STEP_TIMEOUT_MILLISECONDS,
    migration_steps,
};
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Which boot plan the migration reads and restores.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MigrationBootPlan {
    /// The installed handler writes the plan and preserves other files.
    Installed,
    /// The reboot harness installs the plan through its own arm.
    Reboot,
}

/// Run the migration's layout step alone.
pub fn lay_out_the_disposable_home<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    return guest.guest(
        lay_out_disposable_home_script().as_str(),
        "guest-step19-migration-layout.log",
        600_000,
    );
}

/// Run the migration steps in order,
/// collecting each log.
pub fn run_the_steps<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
    remaining: &[MigrationStep],
    said: Vec<String>,
) -> Result<Vec<String>, GuestScriptRefusal> {
    let mut logs: Vec<String> = said;
    for step in remaining {
        let mut lines: Vec<String> = shell_header();
        lines.push(format!(
            "echo \"STEP19-MIGRATION section={} step={}\"",
            step.section, step.name
        ));
        lines.push(String::from("set -x"));
        lines.extend(step.commands.iter().cloned());
        let log: String = match &step.log {
            Some(named) => named.clone(),
            None => format!("guest-step19-migration-{}.log", step.name),
        };
        let timeout: i64 = step
            .timeout_milliseconds
            .unwrap_or(MIGRATION_STEP_TIMEOUT_MILLISECONDS);
        let wrote: String =
            guest.guest(lines.join("\n").as_str(), log.as_str(), timeout)?;
        if let Some(markers) = &step.markers {
            require_markers(
                wrote.as_str(),
                markers.as_slice(),
                format!(
                    "the pulled log of the migration's {} step",
                    step.name
                )
                .as_str(),
                "the guest ran the step without printing every line the step is named for",
            )?;
        }
        logs.push(wrote);
    }
    return Ok(logs);
}

/// Run the migration and rollback with the named faults,
/// absent when none.
pub fn migrate_and_roll_back<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
    boot_plan: MigrationBootPlan,
    doctor_fault: Option<&str>,
    unmounted_fault: &str,
) -> Result<Vec<String>, GuestScriptRefusal> {
    let laid_out: String = lay_out_the_disposable_home(guest)?;
    let installed: String = match boot_plan {
        MigrationBootPlan::Reboot => install_the_plan(guest)?,
        MigrationBootPlan::Installed => {
            let mut lines: Vec<String> = shell_header();
            // The boot arm's plan names two mounts more than this one,
            // so on a guest that ran it the file stands with other bytes.
            lines.push(format!(
                "{INSTALLED_PROGRAM} monochromatic-git-policy-cli zfs-root write-boot-units --checkout {CHECKOUT_PATH} --replace"
            ));
            lines.push(String::from("systemctl daemon-reload"));
            lines.extend(require_loaded_checkout(CHECKOUT_PATH));
            guest.guest(
                lines.join("\n").as_str(),
                "guest-step19-migration-existing-checkout.log",
                MIGRATION_STEP_TIMEOUT_MILLISECONDS,
            )?
        }
    };
    let remaining: Vec<MigrationStep> =
        migration_steps(doctor_fault, unmounted_fault)?;
    return run_the_steps(guest, remaining.as_slice(), vec![laid_out, installed]);
}
