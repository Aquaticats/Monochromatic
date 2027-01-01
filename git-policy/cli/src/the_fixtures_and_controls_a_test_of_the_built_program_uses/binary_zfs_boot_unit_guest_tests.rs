//! What:
//!  The units' guest arm:
//!  the plan a setup run writes is written at the paths systemd reads,
//!  every unit file is parsed by `systemd-analyze verify`,
//!  and the loaded units report the ordering,
//!  the bounds and the drop-ins the owner's answers fix.
//! Why:
//!  A GitHub runner has systemd as the first program and a mounted checkout,
//!  so the plan is proved where a manager exists and nowhere else
//!  (`MHX`).
//!  Moving this arm into the `native_binary` test program lets the add suite's archive run it on a fresh runner share,
//!  with no restart and no container.
//!  Its bounded child and checks stand in `binary_zfs_boot_unit_guest_command.rs`,
//!  so this file stays within the source line budget.
//!  The library's `reboot_tests` child stays where it stands for the restart branch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const file of installPlan(facts, [nested])) writeFileSync(file.path, file.text);
//! expect(await systemctlShow('TimeoutStartUSec')).toBe('5min');
//! ```

#[path = "binary_zfs_boot_unit_guest_command.rs"]
mod command;

/// The plan written where systemd reads it,
/// parsed by the verifier and read back from the manager.
#[test]
fn the_plan_parses_and_reports_the_owner_s_order_in_a_guest() {
    command::run_the_units_arm();
}
