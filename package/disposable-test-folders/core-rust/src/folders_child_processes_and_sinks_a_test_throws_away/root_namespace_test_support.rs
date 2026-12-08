//! What:
//!  Whether a control is running inside a user and mount namespace of its own,
//!  where this run's own files are root's,
//!  and the re-execution that puts it there.
//! Why:
//!  A control that needs a file root owns cannot make one as the account the tests run as,
//!  and the store the route reads is refused unless root owns it:
//!  `unshare --user --map-root-user --mount --propagation private` makes the run
//!  root and gives it a mount namespace whose mounts stay inside it,
//!  so a fixture written there is root's,
//!  a control can mount a tmpfs that no other namespace sees,
//!  and the same test can prove both the accept and the refusal.
//!  One variable says which half a run is,
//!  and the outer half asserts the inner one really ran and passed,
//!  so a namespace that ran nothing fails rather than passing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (!inARootNamespace('SLOT_IDENTITY_STORE_ROOT_SIDE', 'worktree_clone_mount::...::tests::a_test')) { /* the child ran and passed */ }
//! ```

/// The program that makes the namespace,
/// with the user map that makes this run root inside it.
const UNSHARE: &str = "unshare";

/// The switches `unshare` takes before the program it runs in the namespace:
/// a user namespace of this run's own,
/// this run mapped to root inside it,
/// a mount namespace,
/// and mounts that stay inside that namespace,
/// which a control of a PID namespace of its own adds `--pid --fork` to.
const NAMESPACE_SWITCHES: &[&str] = &[
    "--user",
    "--map-root-user",
    "--mount",
    "--propagation",
    "private",
];

/// The one request for a child of this test binary,
/// the program that runs it,
/// and the check on its one test.
use super::child_test_process::{
    CHILD_TEST_DEADLINE,
    ChildTest,
    ProgramRunningTheTest,
    passed,
};
/// What:
///  `finished_within_at` runs work of a control on a thread of its own under a deadline the control states.
/// Why:
///  The `unshare` probe below would otherwise hold every namespace control of this library when it never answers,
///  and this is the one bound the library holds for work a control does not wait for with no end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { finishedWithinAt } from './the_bounds_a_controls_wait_gives_up_under';
/// ```
use super::the_bounds_a_controls_wait_gives_up_under::finished_within_at;
/// `OsStr` is borrowed operating-system text of raw bytes.
use std::ffi::OsStr;
/// `Duration` is a span,
///  which a control states for the child that runs its body.
use std::time::Duration;

/// What:
///  Whether the running control is the inner half,
///  inside a user namespace of its own;
///  when it is not,
///  the same test binary is started there and this test runs as root in that child,
///  within the file's own `CHILD_TEST_DEADLINE`.
/// Why:
///   The test binary is the only thing that can run the test,
///  so the outer half names the test by its own path and states which half the child is;
///  a child that ran nothing or failed makes the outer half fail,
///  and a host without user namespaces says the control did not run.
///  A control whose body is longer than that deadline states its own
///  (`in_a_root_namespace_within`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inner = inARootNamespace(variable, 'worktree_clone_mount::...::tests::a_test'); // false when skipped or after the child passed
/// ```
///
/// # Errors
/// Panics when the child half failed or ran no test,
/// because a control that did not run must not count as one that passed.
pub fn in_a_root_namespace(
    variable: &str,
    test: &str,
) -> bool {
    return in_a_root_namespace_within(variable, test, CHILD_TEST_DEADLINE);
}

/// What:
///  Whether this host lets an unprivileged process make a user and mount namespace with the given switches,
///  asked by running `/bin/true` in one;
///  a host that refuses the attempt fails the control unless the run states that it has no user namespaces,
///  and then says which control did not run.
/// Why:
///  A control that needs a namespace and quietly returns passes a run in which it never ran,
///  and the gate's verdict then says nothing about it;
///  the repository's btrfs controls fail unless the run acknowledges the missing capability,
///  and this is the same rule for the kernel's namespaces.
///  The namespace is asked about before a control's own child starts:
///  a child started on a host that refuses it is an `unshare` whose refusal reaches a control reading a pipe
///  as nothing at all.
///  A probe the crate's own bound ends before it answers is read as that same refusal,
///  and never as a panic:
///  every namespace control of this crate reads this one answer,
///  so a panic here would fail all of them on a host that would have skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisHostMakesUserNamespaces(test: string, switches = NAMESPACE_SWITCHES): boolean; // throws unless CLI_GIT_TEST_NO_USER_NAMESPACES is set
/// ```
pub fn this_host_makes_user_namespaces(
    test: &str,
    switches: &[&str],
) -> bool {
    // What: a `Command` names the program and the words it is started with, and a `mut` binding lets the wait below
    //       take it by value.
    // Why:  `unshare` is started through the library's own bound so a probe that never answers ends at a deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command('unshare');
    // command.args([...switches, '/bin/true']);
    // ```
    let mut command: std::process::Command = std::process::Command::new(UNSHARE);
    command.args(switches).arg("/bin/true");
    // What: `finished_within_at(CHILD_TEST_DEADLINE, move || return command.output())` runs the probe on a thread of its
    //       own under this library's deadline for a child of a test, and answers its ending and both of its streams,
    //       or nothing when the deadline passed before the host answered.
    // Why:  a bare `.output()` waits with no end, and a deadline that runs out here is the host refusing a namespace, so
    //       it takes the refusal's path below instead of failing every namespace control of this library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const probe = finishedWithinAt(CHILD_TEST_DEADLINE, () => command.output());   // undefined at the deadline
    // ```
    let probe: Option<std::io::Result<std::process::Output>> =
        finished_within_at(CHILD_TEST_DEADLINE, move || {
            return command.output();
        });
    // What: the host allowed the namespace when the probe ended successfully before its bound.
    // Why:  `unshare` answers 0 only when `/bin/true` really ran inside the namespace it made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (probe.ok && probe.status.success) return true;
    // ```
    if let Some(Ok(answered)) = &probe
        && answered.status.success()
    {
        return true;
    }
    // What: what the refusal says: the probe's own standard error, or the crate's sentence naming the bound that ran out.
    // Why:  the reader of the message has to know whether the host refused or never answered in time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = probe.ok ? probe.stderr.trim() : probe.error.message;
    // ```
    let said: String = match &probe {
        Some(Ok(answered)) => String::from_utf8_lossy(answered.stderr.as_slice())
            .trim()
            .to_string(),
        Some(Err(unanswered)) => unanswered.to_string(),
        None => format!(
            "unshare did not answer within {CHILD_TEST_DEADLINE:?}, the deadline this library gives a child of a test, so the probe was given up"
        ),
    };
    let acknowledged: bool = super::the_statements_of_the_run::no_user_namespaces_acknowledged();
    assert!(
        acknowledged,
        "the control {test} needs an unprivileged user namespace, and this host refused one: {said}; this run states that this host has none"
    );
    eprintln!(
        "NAMESPACE CONTROL NOT RUN: {test} (this host lets no unprivileged user namespace: {said})"
    );
    return false;
}

/// What:
///  `in_a_root_namespace` with `deadline` as the window the child that runs the inner half is given.
/// Why:
///  The child's body is the whole control,
///  so the window has to cover what that control does,
///  and a control that lands change lists past `MAX_CHANGES` does minutes of Git's work on a loaded host
///  where a control of a few files does seconds;
///  a window sized on a quiet host fails such a control for the host's load and not for its code
///  (`AGENTS.md` rule `SLW`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inner = inARootNamespaceWithin(variable, 'service_landing_state::...::tests::a_control', 240_000);
/// ```
pub fn in_a_root_namespace_within(
    variable: &str,
    test: &str,
    deadline: Duration,
) -> bool {
    if std::env::var_os(variable).is_some() {
        return true;
    }
    if !this_host_makes_user_namespaces(test, NAMESPACE_SWITCHES) {
        return false;
    }
    let environment: [(&str, &OsStr); 1] = [(variable, OsStr::new("1"))];
    let done = passed(ChildTest {
        exact_test: test,
        environment: environment.as_slice(),
        running_program: Some(ProgramRunningTheTest {
            program: UNSHARE,
            arguments_before_the_test_binary: NAMESPACE_SWITCHES,
        }),
        deadline,
        ..ChildTest::default()
    });
    // What: the inner half's own error lines, printed here when it passed.
    // Why:
    //  A control that could not do what it is for prints one line naming itself, as the btrfs and ZFS controls do,
    //  and a line written inside the namespace would otherwise die in this child's captured output;
    //  the gate asks nextest for a passing test's output (`--success-output=final`), so this line reaches its log.
    let inner_errors: String = String::from_utf8_lossy(done.stderr.as_slice())
        .trim()
        .to_string();
    if !inner_errors.is_empty() {
        eprintln!("{inner_errors}");
    }
    return false;
}
