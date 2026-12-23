//! What:
//!  The migration and rollback sequence and its step runner.
//! Why:
//!  Each migration step runs in its own guest command,
//!  one after another,
//!  and the page restores its boot plan before rollback.

/// Import the boot-plan install step the reboot harness plan runs.
/// What:
///     `install_the_plan` writes and installs the boot plan in the guest and returns the pulled install log.
/// Why:
///     The migration's `MigrationBootPlan::Reboot` path installs that plan itself instead of reading an installed plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installThePlan } from './boot.ts';
/// ```
use crate::check_guest_checkout_boot_boot::install_the_plan;
/// Import the two fixture names the migration steps spell.
/// What:
///     `CHECKOUT_PATH` is the original checkout path the migration moves away from;
///     `INSTALLED_PROGRAM` is the root-owned handler the migration runs for its root-mode steps.
/// Why:
///     The rollback checks the checkout path still holds its `.git/HEAD`,
///     and the runner prints the handler's installed path in its step lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkoutPath, installedProgram } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    CHECKOUT_PATH,
    INSTALLED_PROGRAM,
};
/// Import the shared handle of one checkout boot guest run.
/// What:
///     `CheckoutBootGuest` holds the runner,
///     the target,
///     the chosen guest name and log folder,
///     and the reporter;
///     its methods run one script,
///     one library test and one snapshot push.
/// Why:
///     The migration arm runs each of its steps through that handle,
///     so the steps share the driver's runner and log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '../../bin/mvm-guest-guest-facts.ts';
/// ```
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
/// Import the three migration layout builders the arm's steps use.
/// What:
///     `lay_out_disposable_home_script` is the shell text that creates the disposable migration pool,
///     home dataset,
///     checkout and its linked worktree;
///     `shell_header` answers the OpenZFS path exports and `set -eu` every migration step starts with;
///     `require_loaded_checkout` answers the lines that assert the manager still requires the expected checkout.
/// Why:
///     `lay_out_the_disposable_home` runs the layout script,
///     and each migration step's command list opens with the header and checks the loaded checkout around its work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { layOutDisposableHomeScript, requireLoadedCheckout, shellHeader } from './migration-layout.ts';
/// ```
use crate::check_guest_checkout_boot_migration_layout::{
    lay_out_disposable_home_script,
    require_loaded_checkout,
    shell_header,
};
/// Import the record of one named migration step.
/// What:
///     `MigrationStep` holds a step's name,
///     section heading,
///     command lines,
///     optional markers,
///     optional log name and optional timeout.
/// Why:
///     `run_the_steps` runs one guest command per record,
///     printing its section and name first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface MigrationStep { name: string; section: string; commands: string[]; markers?: string[]; log?: string; timeoutMilliseconds?: number }
/// ```
use crate::check_guest_checkout_boot_migration_step::MigrationStep;
/// Import the ordered step table and its per-step timeout.
/// What:
///     `migration_steps` builds the whole migration table in the page's order,
///     honouring the two optional fault words;
///     `MIGRATION_STEP_TIMEOUT_MILLISECONDS` is the 900-second bound one migration step may take.
/// Why:
///     The migration arm walks the table and gives each step's guest command that bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { migrationStepTimeoutMilliseconds, migrationSteps } from './migration-the-migration-steps.ts';
/// ```
use crate::check_guest_checkout_boot_migration_table::{
    MIGRATION_STEP_TIMEOUT_MILLISECONDS,
    migration_steps,
};
/// Import the injectable program boundary every guest command runs through.
/// What:
///     `ProgramRunner` is the trait a guest runner implements to run one step with both streams in its log,
///     run a quiet step and run a host query;
///     a production runner starts real `mvm`,
///     and a stand-in records the commands instead.
/// Why:
///     The migration arm is generic in `Runner: ProgramRunner` so tests drive every step against a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '../../bin/mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the shared pulled-log marker check.
/// What:
///     `require_markers` answers a `GuestScriptRefusal` naming the first captured marker a step's log lacks,
///     its subject and the reason a missing marker matters.
/// Why:
///     A step with markers must print every one of them,
///     so a step that ran without doing what its marker names refuses the migration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireMarkers } from '../../bin/mvm-guest-arm-log.ts';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
/// Import the typed refusal the guest helpers return.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     The migration arm answers `Result<_, GuestScriptRefusal>`,
///     so a refused step or missing marker reaches the caller with the class and words the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('the pulled switch-the-mounts log lacks ...; the step ran without its marker');
/// ```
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
