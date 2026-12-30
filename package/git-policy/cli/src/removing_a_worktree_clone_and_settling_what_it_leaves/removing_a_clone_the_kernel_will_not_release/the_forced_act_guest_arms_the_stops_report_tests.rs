//! What:
//!  The guest arm's phase for the report a stop leaves:
//!  a real service unit of the guest account's own user manager,
//!  with a mount namespace of its own that holds a clone,
//!  stopped through the act's own stop code,
//!  the worktree gone afterwards,
//!  and the journal entry the stop filed read back from the guest's own journal.
//! Why:
//!  The stop is built
//!  (`the_stops_the_act_makes.rs`),
//!  and every control of it states the manager,
//!  so no run had watched the act's own stop ask a real manager,
//!  name the unit in the line a person reads,
//!  and file the entry that line carries.
//!  The one arm this replaces asked `stop_the_unit` itself
//!  (`the_forced_act_guest_arms_locked_unit_tests.rs`),
//!  which is the manager's call and not the removal's own route to it.
//!  The entry is read back with `journalctl --user`,
//!  which no run had done before:
//!  a second-pass read of `0.6.1-alpha.60` found the controls of the entry binding a socket of their own,
//!  so nothing showed the entry in a real journal
//!  (its finding on the journal's controls).
//!  The unit's own namespace is a copy of the guest's root namespace,
//!  so the clone is mounted there and not in this phase's private one:
//!  a unit the manager starts descends from process 1 and can never see a mount this phase made for itself.
//!  Never part of the release executable.

use super::the_forced_act_guest_arms::{
    AHolder,
    a_job_of_the_callers_session,
    mount_the_checkout,
};
use super::the_forced_act_guest_fixture::{
    Fixture,
    variables,
};
use super::the_forced_act_guest_fixture::{
    SLOT,
    holds_the_copy_at,
    phase_line,
    the_table_of_the_process,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::AHeldMount;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_locked_holders_own_unit::the_unit_of_the_accounts_manager;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::Blocker;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::AHolderProvedEndable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::namespace_owner::{
    NamespaceOwner,
    read_the_owner,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ReadOutcome,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_acts_journal_lines::TheActsJournal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_seams_of_a_stop::TheSeamsOfAStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_stop_of_one_locked_unit::{
    TheStopsTheActMakes,
    stop_the_units,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::HowItHolds;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_weighing_the_act_makes::AHolderTheActWeighed;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::path::Path;
use std::path::PathBuf;
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// The account's own runtime directory in the guest,
/// which the manager's bus listens in.
const THE_ACCOUNTS_RUNTIME_DIRECTORY: &str = "/run/user/0";

/// The account's own session bus,
/// as its address spells it.
const THE_ACCOUNTS_SESSION_BUS: &str = "unix:path=/run/user/0/bus";

/// The socket that bus listens on.
const THE_ACCOUNTS_BUS_SOCKET: &str = "/run/user/0/bus";

/// The transient unit this phase starts,
/// which no unit file on the guest names.
const THE_UNITS_NAME: &str = "forced-act-report";

/// The wait this phase gives the manager's stop,
/// which is the harness's own and not a shipped value.
const A_HARNESSES_STOP_WAIT: Duration = Duration::from_secs(10);

/// The wait this phase gives each command it runs in the guest,
/// which only stops a hang:
///  the guest's own `systemctl` and `journalctl` answer at once,
///  and no promise of the release's sizes this wait.
const A_HARNESSES_COMMAND_DEADLINE: Duration = Duration::from_secs(30);

/// The identifier every entry of the wrapper's own client carries,
/// which `journalctl` is asked for.
const THE_CLIENTS_IDENTIFIER: &str = "monochromatic-git-policy-cli";

/// What:
///  One command run inside the guest's root mount namespace,
///  which is the namespace the account's own user manager descends from.
/// Why:
///  A mount this phase made for itself is invisible to a unit the manager starts,
///  so the clone is mounted where the manager's tree can see it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = inTheRootNamespace(fixture, 'mount', ['-t', 'zfs', dataset, path]);
/// ```
fn in_the_root_namespace(
    fixture: &Fixture,
    program: &str,
    arguments: &[&str],
) -> (bool, String) {
    let mut words: Vec<&str> = vec!["--target", "1", "--mount", "--", program];
    words.extend_from_slice(arguments);
    return fixture.ask("nsenter", words.as_slice());
}

/// What:
///  One command that asks the account's own user manager something,
///  given the two places the manager listens on.
/// Why:
///  The guest's account is never logged in,
///  so nothing in this process's own environment names that manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = aSessionCommand(fixture, 'systemctl', ['--user', 'is-system-running']);
/// ```
fn a_session_command(
    fixture: &Fixture,
    program: &str,
    arguments: &[&str],
) -> (bool, String) {
    let mut command: std::process::Command = std::process::Command::new(program);
    command
        .args(arguments)
        .env("PATH", fixture.search_path())
        .env("XDG_RUNTIME_DIR", THE_ACCOUNTS_RUNTIME_DIRECTORY)
        .env("DBUS_SESSION_BUS_ADDRESS", THE_ACCOUNTS_SESSION_BUS);
    // What: the manager's answer, waited for under the harness's own deadline.
    // Why:  a manager that never answers holds the arm with no verdict, and a control waits for its child with a
    //       bound of its own (`every_test_wait_is_bounded_tests.rs`), so the wait is the helper's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = outputOfWithinBound(command, A_HARNESSES_COMMAND_DEADLINE);
    // ```
    let answer: std::io::Result<std::process::Output> =
        output_of_within_bound(&mut command, A_HARNESSES_COMMAND_DEADLINE);
    return match answer {
        Ok(output) => (
            output.status.success(),
            format!(
                "{}{}",
                String::from_utf8_lossy(output.stdout.as_slice()).trim(),
                String::from_utf8_lossy(output.stderr.as_slice()).trim()
            ),
        ),
        Err(error) => (
            false,
            format!("`{program}` gave no answer within the harness's deadline: {error}"),
        ),
    };
}

/// What:
///  Start the transient unit that holds the slot's copy,
///  and answer the number of the task it runs.
/// Why:
///  The unit is the shape this round stops:
///  a service unit of the account's own manager with `PrivateMounts=yes`,
///  whose mount namespace the kernel then locks.
///  `PrivateUsers=yes` asks for the user namespace that locks it:
///  the manager of root adds one by itself under systemd 255 and none under systemd 259.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pid = startTheUnit(fixture);  // the unit's MainPID
/// ```
fn start_the_unit(fixture: &Fixture) -> i32 {
    let (started, said) = a_session_command(
        fixture,
        "systemd-run",
        &[
            "--user",
            "--unit",
            THE_UNITS_NAME,
            // The manager answers a unit of this type once its program runs,
            // so the namespace and the working directory the phase reads are the program's own by then.
            "--service-type=exec",
            "--property=PrivateMounts=yes",
            "--property=PrivateUsers=yes",
            "/usr/bin/sleep",
            "infinity",
        ],
    );
    assert!(started, "the manager starts the unit: {said}");
    let mut pid: i32 = 0;
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let (read, text) = a_session_command(
            fixture,
            "systemctl",
            &[
                "--user",
                "show",
                "--property=MainPID",
                "--value",
                THE_UNITS_NAME,
            ],
        );
        if read {
            pid = text.trim().parse::<i32>().unwrap_or(0);
        }
        if pid > 0 {
            return pid;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("the manager started the unit and named no task of it: {said}");
}

/// What:
///  The entries the wrapper's client filed in the guest's own journal since the stop was asked,
///  as `journalctl --user` answers them,
///  or what the read answered when it found none.
/// Why:
///  A control of the entry binds a socket of its own,
///  so nothing had shown the entry in a journal a person reads,
///  and the fields are what a reader searches for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = journalctlUser(['--identifier=' + IDENTIFIER, '--since', since, '--output=cat', '--no-hostname', '--lines=20']);
/// ```
fn the_journal_entries_since(since: &str) -> (bool, String) {
    let mut command: std::process::Command = std::process::Command::new("journalctl");
    command
        .args([
            "--user",
            format!("--identifier={THE_CLIENTS_IDENTIFIER}").as_str(),
            "--since",
            since,
            "--lines",
            "20",
            "--output=cat",
            "--no-hostname",
            "--no-pager",
        ])
        .env("XDG_RUNTIME_DIR", THE_ACCOUNTS_RUNTIME_DIRECTORY);
    // What: the journal's answer, waited for under the harness's own deadline.
    // Why:  a journal read that never answers holds the arm with no verdict, and a control waits for its child with a
    //       bound of its own (`every_test_wait_is_bounded_tests.rs`), so the wait is the helper's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = outputOfWithinBound(command, A_HARNESSES_COMMAND_DEADLINE);
    // ```
    return output_of_within_bound(&mut command, A_HARNESSES_COMMAND_DEADLINE)
        .map(|output| {
            return (
                output.status.success(),
                format!(
                    "{}{}",
                    String::from_utf8_lossy(output.stdout.as_slice()).trim(),
                    String::from_utf8_lossy(output.stderr.as_slice()).trim()
                ),
            );
        })
        .unwrap_or_else(|error| {
            return (
                false,
                format!("`journalctl` gave no answer within the harness's deadline: {error}"),
            );
        });
}

/// What:
///  The fields of the entries the client filed,
///  as `journalctl --output=json` answers them.
/// Why:
///  A line a person reads and the entry behind it are one record,
///  and the phase compares the line's own facts with the entry's fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = journalctlUser(['--identifier=' + IDENTIFIER, '--since', since, '--output=json', '--lines=20']);
/// ```
fn the_journal_fields_since(since: &str) -> String {
    let mut command: std::process::Command = std::process::Command::new("journalctl");
    command
        .args([
            "--user",
            format!("--identifier={THE_CLIENTS_IDENTIFIER}").as_str(),
            "--since",
            since,
            "--lines",
            "20",
            "--output=json",
            "--no-hostname",
            "--no-pager",
        ])
        .env("XDG_RUNTIME_DIR", THE_ACCOUNTS_RUNTIME_DIRECTORY);
    // What: the journal's answer, waited for under the harness's own deadline.
    // Why:  a journal read that never answers holds the arm with no verdict, and a control waits for its child with a
    //       bound of its own (`every_test_wait_is_bounded_tests.rs`), so the wait is the helper's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields = outputOfWithinBound(command, A_HARNESSES_COMMAND_DEADLINE);
    // ```
    let answer: std::io::Result<std::process::Output> =
        output_of_within_bound(&mut command, A_HARNESSES_COMMAND_DEADLINE);
    return match answer {
        Ok(output) => {
            format!(
                "{}{}",
                String::from_utf8_lossy(output.stdout.as_slice()),
                String::from_utf8_lossy(output.stderr.as_slice())
            )
        }
        Err(error) => {
            format!("`journalctl` gave no answer within the harness's deadline: {error}")
        }
    };
}

/// What:
///  The phase:
///  the act's own stop of a real unit of the guest account's own manager,
///  the two lines it leaves,
///  the entry the journal took,
///  and the removal's own unmount and the head destroy after it.
/// Why:
///  This is the arm the owner's answer of 2026-12-02 asks for:
///  a stop watched on a real manager,
///  with the unit named in the report and the worktree gone afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theStopsTheReportNamesPhase(fixture);
/// ```
pub(crate) fn the_stops_the_report_names_phase(fixture: &Fixture) -> String {
    let mut fields: Vec<(&str, &str)> = Vec::new();
    let caller_job: AHolder = a_job_of_the_callers_session();
    // What: the pool, its checkout dataset and the snapshot every clone stands on, built for this phase.
    // Why:  this arm runs alone on a machine of its own, so nothing before it built the pool,
    //       and every phase of the arm assumes the snapshot is there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fixture.buildThePool(); fixture.aFreshClone();
    // ```
    fixture.build_the_pool();
    fixture.a_fresh_clone();
    let checkout: PathBuf = mount_the_checkout(fixture);
    let slot: PathBuf = checkout.join(SLOT);
    std::fs::create_dir_all(slot.as_path()).expect("the slot's underlay");
    // What: any mount an earlier run of this phase left in the root namespace, taken away first.
    // Why:  the pool was rebuilt under it, and the kernel refuses a second mount of one dataset at one path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // inTheRootNamespace(fixture, 'umount', [checkout]);   // ignore a path nothing mounted
    // ```
    let _was_mounted: (bool, String) = in_the_root_namespace(
        fixture,
        "umount",
        &[checkout.to_str().expect("the checkout path is text")],
    );
    let (checkout_mounted, checkout_said) = in_the_root_namespace(
        fixture,
        "mount",
        &[
            "-t",
            "zfs",
            fixture.checkout().as_str(),
            checkout.to_str().expect("the checkout path is text"),
        ],
    );
    assert!(
        checkout_mounted,
        "the root namespace mounts the checkout: {checkout_said}"
    );
    let (clone_mounted, clone_said) = in_the_root_namespace(
        fixture,
        "mount",
        &[
            "-t",
            "zfs",
            fixture.clone().as_str(),
            slot.to_str().expect("the slot path is text"),
        ],
    );
    assert!(
        clone_mounted,
        "the root namespace mounts the clone at the slot: {clone_said}"
    );
    // What: the manager's own word for its state, whatever status the question ended with.
    // Why:  `systemctl is-system-running` ends with a failure for `degraded` too,
    //       which is a manager that runs beside another unit of the account that failed, as on a GitHub runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fields.push(['manager', managerSaid === '' ? 'absent' : managerSaid]);
    // ```
    let (_ended_well, manager_said) =
        a_session_command(fixture, "systemctl", &["--user", "is-system-running"]);
    fields.push((
        "manager",
        if manager_said.is_empty() {
            "absent"
        } else {
            manager_said.as_str()
        },
    ));
    let pid: i32 = start_the_unit(fixture);
    let cgroup: String =
        std::fs::read_to_string(format!("/proc/{pid}/cgroup")).expect("the unit's line is read");
    let unit: String = the_unit_of_the_accounts_manager(cgroup.as_str(), 0)
        .expect("the holder runs in a service unit of this account's own manager");
    let started: u64 = match read_process_record(Path::new("/proc"), pid) {
        ReadOutcome::Found(record) => record.started,
        _other => panic!("the unit's task has a record"),
    };
    fields.push(("unit", unit.as_str()));
    // What: the request every line of this act repeats, and the holder the act weighed before the plan.
    // Why:  the stop names the unit it read again from that task's line, and the lines carry the clone and the request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nonce = RequestNonce.parse('...'); const weighed = [{ namespace, proved: { kind: 'locked-unit-holder', pid, started }, ... }];
    // ```
    let nonce: RequestNonce =
        RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a canonical nonce");
    let owner: NamespaceOwner = read_the_owner(Path::new(format!("/proc/{pid}/ns/mnt").as_str()))
        .expect("the holder's namespace owner is read");
    fields.push(("owner", if owner.locked() { "another" } else { "ours" }));
    let weighed: Vec<AHolderTheActWeighed> = vec![AHolderTheActWeighed {
        at: format!("namespace mnt:[.0] holds it at {}", slot.display()),
        namespace: owner.namespace.clone(),
        mounts: vec![AHeldMount {
            mount_id: 0,
            mount_point: slot.clone(),
        }],
        proved: AHolderProvedEndable {
            kind: HolderKind::LockedUnitHolder,
            pid,
            started,
        },
        command: String::from("sleep"),
        session: pid,
        how: HowItHolds::LockedNamespace,
        protected: false,
        spared: None,
        spared_by_group: unit.clone(),
    }];
    let requester: Blocker =
        Blocker::read(std::process::id() as i32).expect("this process has a record");
    // What: the clone's dataset name, which the journal's lines repeat, kept alive for the lines.
    // Why:  `fixture.clone()` answers an owned name, and a line that borrowed a temporary would not outlive it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dataset = fixture.clone();
    // ```
    let dataset: String = fixture.clone();
    let journal: TheActsJournal<'_> = TheActsJournal {
        dataset: dataset.as_str(),
        nonce: &nonce,
    };
    // What: the moment the stop is asked, as the journal's own clock spells it.
    // Why:  the read must not take an entry another phase filed before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const since = `@${Math.floor((Date.now() - 1000) / 1000)}`;
    // ```
    let since: String = format!(
        "@{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| return elapsed.as_secs().saturating_sub(1))
            .unwrap_or(0)
    );
    // What: whether the unit's namespace still held the clone before the stop, read while its task lives.
    // Why:  the read is of the task's own table, and the stop ends the task that answers it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fields.push(['holders-copy', holdsTheCopyAt(theTableOfTheProcess(pid), slot, fixture.clone()) ? 'stays' : 'gone']);
    // ```
    fields.push((
        "holders-copy",
        if holds_the_copy_at(
            the_table_of_the_process(pid).rows.as_slice(),
            slot.as_path(),
            fixture.clone().as_str(),
        ) {
            "stays"
        } else {
            "gone"
        },
    ));
    let lines: Vec<String> = stop_the_units(
        &TheStopsTheActMakes {
            slot: slot.to_str().expect("the slot path is text"),
            weighed: weighed.as_slice(),
            journal,
            requester,
        },
        &TheSeamsOfAStop::of_the_release(
            Path::new(THE_ACCOUNTS_BUS_SOCKET),
            A_HARNESSES_STOP_WAIT,
            requester,
        ),
    )
    .expect("the act's own stop ends the unit");
    assert_eq!(
        lines.len(),
        2,
        "one sentence and one journal line: {lines:?}"
    );
    fields.push(("report", lines[0].as_str()));
    fields.push(("journal-line", lines[1].as_str()));
    // What: the entries the client filed since the stop was asked, read from the guest's own journal.
    // Why:  a control that bound a socket of its own could not show that a journal a person reads holds the line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [read, entries] = theJournalEntriesSince(since);
    // ```
    // The journal takes an entry some time after it was sent, so the read is made again until the entry is there.
    let deadline: Instant = Instant::now() + A_HARNESSES_COMMAND_DEADLINE;
    let (mut read, mut entries) = the_journal_entries_since(since.as_str());
    while !entries.contains(unit.as_str()) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
        (read, entries) = the_journal_entries_since(since.as_str());
    }
    fields.push(("journal-read", if read { "yes" } else { "no" }));
    fields.push((
        "journal-entry",
        if entries.contains("forced-removal unit-stopped") && entries.contains(unit.as_str()) {
            "found"
        } else if entries.is_empty() {
            "none"
        } else {
            "another"
        },
    ));
    let fields_text: String = the_journal_fields_since(since.as_str());
    fields.push((
        "journal-unit-field",
        if fields_text.contains("CLI_GIT_FORCED_UNIT") {
            "found"
        } else {
            "none"
        },
    ));
    fields.push((
        "namespace-after",
        super::the_forced_act_guest_arms_locked_unit::what_is_left_of_the_holder(
            format!("/proc/{pid}/ns/mnt").as_str(),
        ),
    ));
    fields.push((
        "tasks-after",
        super::the_forced_act_guest_arms_locked_unit::what_is_left_of_the_holder(
            format!("/proc/{pid}/cgroup").as_str(),
        ),
    ));
    fields.push((
        "hosts-copy",
        if holds_the_copy_at(
            the_table_of_the_process(1).rows.as_slice(),
            slot.as_path(),
            fixture.clone().as_str(),
        ) {
            "stays"
        } else {
            "gone"
        },
    ));
    let (unmounted, unmount_said) = in_the_root_namespace(
        fixture,
        "umount",
        &[slot.to_str().expect("the slot path is text")],
    );
    fields.push((
        "unmount-after",
        if unmounted {
            "accepted"
        } else {
            unmount_said.as_str()
        },
    ));
    let (destroyed, _destroy_said) =
        fixture.ask("zfs", &["destroy", "-r", fixture.clone().as_str()]);
    fields.push(("destroy-after", if destroyed { "gone" } else { "refused" }));
    let (checkout_unmounted, said_of_the_unmount) = in_the_root_namespace(
        fixture,
        "umount",
        &[checkout.to_str().expect("the checkout path is text")],
    );
    fields.push((
        "checkout-after",
        if checkout_unmounted {
            "unmounted"
        } else {
            said_of_the_unmount.as_str()
        },
    ));
    let alive: bool = caller_job.alive();
    fields.push(("caller-job", if alive { "alive" } else { "gone" }));
    caller_job.end();
    assert!(
        lines[0].contains("systemctl --user start"),
        "the sentence names the line that starts the unit again: {}",
        lines[0]
    );
    return phase_line("locked-unit-report-names-the-stop", fields.as_slice());
}

/// What:
///  The phase on its own,
///  as the arm a machine of this round's own runs:
///  the pool built there,
///  the account's own manager running,
///  and the stop watched through the act's own code.
/// Why:
///  The arm's whole test runs ten phases of kernel work and needs a guest of its own,
///  so a machine this round rents for the one phase names this test and no other,
///  and a machine where the arm's own variable names no guest prints `SKIPPED`
///  instead of running kernel work on a person's computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = Fixture.fromEnvironment('the_stops_report_phase_alone') ?? return skipped();
/// const line = theStopsTheReportNamesPhase(fixture);
/// expect(line).toContain('journal-unit-field=found');
/// ```
#[test]
fn the_stops_report_phase_alone() {
    let Some(fixture): Option<Fixture> =
        Fixture::from_environment("the_stops_report_phase_alone", &variables())
    else {
        return;
    };
    let line: String = the_stops_the_report_names_phase(&fixture);
    println!("{line}");
    assert!(
        line.contains("journal-unit-field=found"),
        "the journal a person reads holds the entry's own unit field: {line}"
    );
}
