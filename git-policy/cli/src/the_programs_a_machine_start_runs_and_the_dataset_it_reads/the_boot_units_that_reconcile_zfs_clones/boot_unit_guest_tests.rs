//! What:
//!  The units' guest arm:
//!  the plan a setup run writes is written at the paths systemd reads,
//!  every unit file is parsed by `systemd-analyze verify`,
//!  and the loaded units report the ordering,
//! the bounds and the drop-ins the owner's answers fix.
//! Why:
//!  a unit's text can be right as a string and still be refused by systemd or
//!  carry an order the manager derives differently,
//!  so the plan is proved where a manager exists and nowhere else
//!  (rule `MHX`:
//! a service manager runs in a guest,
//! never on this host).
//!  Only unit files go to the verifier:
//!  `systemd-analyze verify` refuses any drop-in path by name
//!  (`Failed to prepare filename .../x.service.d/y.conf: Invalid argument`,
//!  measured in the step 19 guest of 2026-11-27),
//! so a drop-in is proved through the manager's own view of the unit it belongs to.
//!  A unit whose `BindsTo=` names the checkout's mount unit cannot be verified offline either,
//!  because the manager learns that unit from the mount table and writes no file
//!  (measured the same day:
//! `Failed to create checkout-propagation.service/start: Unit home-....mount not found`),
//!  so the pair is proved through the manager's `Upholds=` and `UpheldBy=`.
//!  The gate is only loaded and read,
//! never started:
//!  starting it would run `boot-reconcile` against a machine's own store,
//!  which is the reboot arm's own work and not this text's proof.
//!  Every child runs with a deadline,
//!  and the files this arm writes are removed on its last line.
//!  On any other machine the arm prints `SKIPPED` and returns,
//!  which is the shape step 8's guest arms use:
//! a harness that skipped an `#[ignore]`d test would run it nowhere.
//!
//! The driver sets:
//!  `CLI_GIT_ZFS_STEP19_GUEST` to the guest's name,
//!  `CLI_GIT_ZFS_STEP19_CHECKOUT` to the checkout path its pool serves,
//!  `CLI_GIT_ZFS_STEP19_NESTED` to a dataset whose mountpoint lies under the checkout,
//!  `CLI_GIT_ZFS_STEP19_NESTED_MOUNTPOINT` to that mountpoint,
//!  and `CLI_GIT_ZFS_STEP19_NESTED_SLUG` to the short word its unit's name carries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const file of installPlan(facts, [nested])) writeFileSync(file.path, file.text);
//! expect(await systemctlShow('TimeoutStartUSec')).toBe('5min');
//! ```

use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within_at;
use std::process::{
    Command,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The variable that says this run is the step 19 guest.
pub const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_STEP19_GUEST";

/// The checkout the guest's pool serves.
pub const CHECKOUT_VARIABLE: &str = "CLI_GIT_ZFS_STEP19_CHECKOUT";

/// The nested dataset whose mountpoint lies under the checkout.
pub const NESTED_VARIABLE: &str = "CLI_GIT_ZFS_STEP19_NESTED";

/// That dataset's own mountpoint.
pub const NESTED_MOUNTPOINT_VARIABLE: &str = "CLI_GIT_ZFS_STEP19_NESTED_MOUNTPOINT";

/// The short word that dataset's unit name carries.
pub const NESTED_SLUG_VARIABLE: &str = "CLI_GIT_ZFS_STEP19_NESTED_SLUG";

/// The key provider the machine has,
/// where it has one,
/// which the gate requires and orders after.
pub const KEY_UNIT_VARIABLE: &str = "CLI_GIT_ZFS_STEP19_KEY_UNIT";

/// The manager the guest's own service manager is reached through.
pub const SYSTEMCTL: &str = "/usr/bin/systemctl";

/// How long one child may take before the arm ends it.
/// Value:
///  120 s,
/// because `systemd-analyze verify` of a handful of units answers in
///  under a second and the manager's own reload in a few.
const COMMAND_DEADLINE: Duration = Duration::from_secs(120);

/// The output one bounded child wrote.
pub(crate) struct Answer {
    /// The bytes it wrote to standard output and error,
    /// joined.
    pub said: String,
    /// Whether it exited zero.
    pub succeeded: bool,
}

/// Run one command and wait for it at most `COMMAND_DEADLINE`.
///
/// Why:
///  a hung `systemd-analyze` or manager call would hold the whole test run,
/// so the wait ends and the child is ended with it.
/// Why the output read is bounded too:
///  `try_wait` has already reaped the child,
///  so `wait_with_output` waits for no child,
///  but it reads the two pipes to their end,
///  and a descendant of the manager that keeps one of them open holds that read;
///  `finished_within_at` gives the read the same `COMMAND_DEADLINE`,
///  so neither the ending nor the bytes after it can hold the arm.
pub(crate) fn run_bounded(
    program: &str,
    arguments: &[&str],
) -> Answer {
    let mut command: Command = Command::new(program);
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child: std::process::Child =
        spawn_owned(&mut command).unwrap_or_else(|error| panic!("{program} starts: {error}"));
    let began: Instant = Instant::now();
    loop {
        match child
            .try_wait()
            .unwrap_or_else(|error| panic!("{program} answers whether it ended: {error}"))
        {
            Some(status) => {
                let output: Output = output_of_a_child_that_ended(child)
                    .unwrap_or_else(|error| panic!("{program}'s output reads: {error}"));
                let mut said: String =
                    String::from_utf8_lossy(output.stdout.as_slice()).to_string();
                said.push_str(String::from_utf8_lossy(output.stderr.as_slice()).as_ref());
                return Answer {
                    said,
                    succeeded: status.success(),
                };
            }
            None if began.elapsed() >= COMMAND_DEADLINE => {
                monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_ended_with_its_whole_group::end_with_its_group(child);
                panic!(
                    "{program} {} did not answer within {COMMAND_DEADLINE:?}",
                    arguments.join(" ")
                );
            }
            None => std::thread::sleep(Duration::from_millis(10)),
        }
    }
}

/// The two pipes of a child that has already ended,
/// read within `COMMAND_DEADLINE`.
/// Why a helper:
///  `try_wait` has reaped the child,
/// so this waits for no child,
///  but it reads the pipes to their end,
///  and a descendant of the manager that keeps one of them open holds that read;
///  the deadline is one argument list a reader and the source guard can both see.
fn output_of_a_child_that_ended(child: std::process::Child) -> std::io::Result<Output> {
    return finished_within_at(COMMAND_DEADLINE, move || return child.wait_with_output())
        .unwrap_or_else(|| panic!("the child's pipes are read within {COMMAND_DEADLINE:?}"));
}

/// The boot arm:
/// one plan written where systemd reads it,
/// the guest's own reboot between two readings of it.
/// It shares this file's bounded child and its variables,
/// because a second copy of either drifts from the first.
#[cfg(test)]
#[path = "boot_unit_reboot_guest_tests.rs"]
mod reboot_tests;
