//! What:
//! The re-execution that puts one control inside a private user and mount namespace of its own,
//! where a mount it makes is seen by no other namespace.
//! Why:
//! Controls of this crate need a mount:
//! the one that makes a directory whose name is not UTF-8 on a file system that refuses such a name
//! (`fixture_root_taking_any_name.rs`),
//! the one that makes a folder whose mount records reads on one that records none
//! (`a_folder_whose_mount_records_reads.rs`),
//! the one that takes a sparse length no ext4 file can hold
//! (`fixture_root_taking_a_huge_sparse_length.rs`),
//! and the one that binds a folder of the same file system below a claimed tree (issue 6891).
//! No control may mount anything in the namespace this machine's other work sees
//! (`AGENTS.md` rule `THR`),
//! and `unshare --user --map-root-user --mount --propagation private` is how they do it:
//! the mount lives in the child's namespace,
//! nothing on the host is mounted,
//! and the fixture root stays the run's own rather than `/tmp` or `/dev/shm`,
//! whose backing device and quota this suite does not choose.
//! This file owns that re-execution so the controls differ only in what they mount and why.
//! Gotcha:
//! Where this host lets no unprivileged user namespace,
//! the control panics with this package's own line for a test that did not run
//! (`cargo-shadow tests: not run [<name>]: ...`,
//! which the `test` task reads),
//! so no run counts it as one that passed.

/// What:
/// `Bound` is how long one run may take and what to print when it does not finish,
/// and `output_within` runs a program under one and hands back what it wrote.
/// The sibling a reader might expect is `Command::output`,
/// which waits forever.
/// Why:
/// The re-executed control is a program of this suite,
/// and a child that never ended would hold the whole run.
use crate::bounded_run::{
    Bound,
    output_within,
};
/// What:
/// `NOT_RUN_PREFIX` is the text this package prints before a test that could not run,
/// `cargo-shadow tests: not run [`,
/// and the `test` task reads that line to leave such a test out of its totals.
/// Why:
/// A control that failed here without that line would be read as a defect of the tool it guards.
use crate::cgroup_test_support::NOT_RUN_PREFIX;
/// What:
/// `PathBuf` is an owned file-system path.
/// Why:
/// The child is this test binary's own path,
/// which this file holds.
use std::path::PathBuf;
/// What:
/// `Command` is a recipe for starting a program,
/// `Output` is what it wrote and how it ended,
/// and `Stdio` names one of its three streams.
/// Why:
/// The same test is started again inside a namespace,
/// and what it said is the evidence that it ran.
use std::process::{
    Command,
    Output,
    Stdio,
};
/// What:
/// `Duration` is a span of time.
/// Why:
/// Each bound below is a span measured from the moment the program starts.
use std::time::Duration;

/// What:
/// The program that makes the namespace,
/// `unshare`,
/// and the switches it takes before the program it runs in it.
/// Why:
/// `--map-root-user` makes this run root inside a user namespace of its own,
/// `--mount` gives it a mount namespace whose mounts no other namespace sees,
/// and `--propagation private` keeps every mount made there from reaching the host's mount table.
pub(crate) const UNSHARE: &str = "unshare";

/// What:
/// Those switches,
/// one word each.
/// Why:
/// `Command::args` takes them as a list,
/// so they are written as one.
pub(crate) const NAMESPACE_SWITCHES: &[&str] = &[
    "--user",
    "--map-root-user",
    "--mount",
    "--propagation",
    "private",
];

/// What:
/// The line libtest prints for a run of one test that passed:
/// one passed,
/// none failed.
/// Why:
/// A name that matches no test ends successfully and runs nothing,
/// so only this line proves the child ran the test this file asked it for.
const ONE_TEST_PASSED: &str = "test result: ok. 1 passed; 0 failed";

/// What:
/// How long the re-executed control may run before this file counts it as one that did not end.
/// The sibling a reader might expect is no bound at all,
/// which is what `Command::output` gives.
/// Why:
/// A control makes its fixture and one mount in a namespace and reads what the kernel says,
/// and the case that did this on this host on 2026-11-27 finished in 0.07 s,
/// so this bound only ends a child that never ends.
const CHILD_DEADLINE: Duration = Duration::from_secs(120);

/// What:
/// How long `unshare` is given to say whether this host lets a user namespace that maps id 0 elsewhere:
/// it runs one short `/bin/sh` and nothing else.
/// Why:
/// A host that refuses the switch answers at once,
/// and one that cannot start `unshare` at all must not hold the run.
const NAMESPACE_QUESTION_DEADLINE: Duration = Duration::from_secs(30);

/// What:
/// The script the question runs inside the fresh user namespace:
/// it reads the kernel's mapping of user ids and succeeds only where inside id 0 stands for some id other than 0 outside.
/// Why:
/// This account's own id 0,
/// as root on the machine,
/// maps inside id 0 to outside id 0,
/// so a mount made in that namespace would be made on the machine (issue 7132).
const NAMESPACE_QUESTION_SCRIPT: &str = "read inside outside rest < /proc/self/uid_map && [ \"$outside\" != 0 ] || { echo \"the fresh user namespace maps inside id $inside to outside id $outside\"; exit 1; }";

/// What:
/// Whether this process is the half the outer one started inside a user namespace of its own:
/// the variable the outer half sets is there,
/// and the kernel's mapping of user ids puts this process's id 0 somewhere other than 0 outside.
/// Why:
/// A variable can be inherited from anything,
/// and a process that read one as "I am inside" without being inside
/// would mount in the namespace it shares with the rest of the machine,
/// over a folder other tests use;
/// the kernel's mapping is the answer to which namespace this is,
/// and a user namespace of this account's own maps 0 to another id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisProcessIsTheInnerHalf(variable: string): boolean {
///   if (process.env[variable] === undefined) return false;
///   const [inside, outside] = readFileSync('/proc/self/uid_map', 'utf8').split('\n')[0].trim().split(/\s+/);
///   if (inside !== '0' || outside === '0') throw new Error(`${variable} is set outside a namespace of its own`);
///   return true;
/// }
/// ```
pub(crate) fn this_process_is_the_inner_half(variable: &str) -> bool {
    if std::env::var_os(variable).is_none() {
        return false;
    }
    // What: the kernel's mapping of this process's user ids, one line per range of ids.
    // Why: its first line says which id inside this namespace stands for which id outside it.
    let map: String = std::fs::read_to_string("/proc/self/uid_map")
        .expect("the kernel's mapping of this process's user ids");
    let first: &str = map
        .lines()
        .next()
        .expect("a process always has one line of user-id mapping");
    let mut fields = first.split_whitespace();
    let inside: &str = fields
        .next()
        .expect("the mapping names the id inside the namespace");
    let outside: &str = fields
        .next()
        .expect("the mapping names the id it stands for outside");
    assert_eq!(
        inside, "0",
        "the variable {variable} is set in a process that is not id 0 of a namespace, and this file sets it only for the root \
         of one: /proc/self/uid_map holds {first}"
    );
    assert_ne!(
        outside, "0",
        "the variable {variable} is set in a process whose id 0 is this machine's own id 0, so this is no user namespace of \
         its own and a mount made here would be made on the machine: /proc/self/uid_map holds {first}"
    );
    return true;
}

/// What:
/// The name this control runs under,
/// as the runner gave it:
/// `lean_removal_tests::a_folder_bound_below_a_claimed_tree_is_left_and_named` and the like.
/// Why:
/// The child is started for exactly this test,
/// so the name comes from the running thread instead of a second copy of it in the source,
/// which could go stale when a test is renamed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRunningTest(): string { const name = currentThreadName(); if (name === undefined) throw new Error('the runner named no thread'); return name; }
/// ```
fn the_running_test() -> String {
    // What: `current()` is the thread this test runs in, kept in a binding so its name may be read from it.
    // Why: `name()` lends a view of that thread, and the thread has to outlive the view.
    let running: std::thread::Thread = std::thread::current();
    // What: `name()` is the name the runner gave this thread, or none when it gave none.
    // Why: libtest starts each test in a thread named after its path, which is what `--exact` matches.
    let given: Option<&str> = running.name();
    match given {
        // What: `name.to_string()` copies the borrowed name into an owned `String`.
        // Why: the name outlives the thread handle it was read from.
        Some(name) => return name.to_string(),
        None => panic!(
            "the runner named no thread for this control, so the test binary cannot be started for exactly this test"
        ),
    }
}

/// What:
/// Ask this host whether it lets an unprivileged user namespace that maps id 0 elsewhere,
/// and where it does not panic with this package's line for a test that did not run.
/// Why:
/// The question is asked of the kernel,
/// by running one short shell script inside the namespace,
/// so the answer is the one the child would get;
/// and the line names the test and says why,
/// which the `test` task reads,
/// so a run on such a host counts this control as one that did not run instead of as a defect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askThisHostForAUserNamespace(test: string, why: string): void; // throws with the not-run line
/// ```
fn ask_this_host_for_a_user_namespace(
    test: &str,
    why: &str,
) {
    let mut command: Command = Command::new(UNSHARE);
    command
        .args(NAMESPACE_SWITCHES)
        .arg("/bin/sh")
        .arg("-c")
        .arg(NAMESPACE_QUESTION_SCRIPT);
    let bound: Bound = Bound {
        limit: NAMESPACE_QUESTION_DEADLINE,
        what: format!("{UNSHARE} asked whether this host lets a user namespace"),
        rerun: format!(
            "{UNSHARE} {} /bin/sh -c '{}'",
            NAMESPACE_SWITCHES.join(" "),
            NAMESPACE_QUESTION_SCRIPT
        ),
    };
    // What: `output_within` starts the program and hands back what it wrote, or the error that it could not be run.
    // Why: a host where `unshare` cannot be started at all answers the same question with the same answer.
    let asked: Output = match output_within(&mut command, None, &bound) {
        Ok(output) => output,
        Err(error) => panic!(
            "{NOT_RUN_PREFIX}{test}]: this control mounts {why}, and this suite could not ask this host for a user namespace \
             to mount anything in ({error})"
        ),
    };
    if asked.status.success() {
        return;
    }
    // What: what `unshare` or the script said when it refused, as text, with its line ends taken off.
    // Why: the refusal is the reason this control cannot run, and the person reading the log needs it.
    let said: String = String::from_utf8_lossy(asked.stderr.as_slice())
        .trim()
        .to_string();
    if said.contains("the fresh user namespace maps") {
        panic!(
            "{NOT_RUN_PREFIX}{test}]: this control mounts {why}, and this account's own id 0 is the machine's id 0, so a user namespace maps inside id 0 to the machine's id 0 and a mount made in it would be made on the machine ({said}); it runs where an unprivileged account starts `{UNSHARE} {}`",
            NAMESPACE_SWITCHES.join(" ")
        );
    }
    panic!(
        "{NOT_RUN_PREFIX}{test}]: this control mounts {why}, and this host lets no unprivileged user namespace to mount \
         anything in ({said}); it runs where this account may run `{UNSHARE} {}`",
        NAMESPACE_SWITCHES.join(" ")
    );
}

/// What:
/// Start this test binary again for this test inside a user and mount namespace of its own,
/// and require it to end with that one test passed.
/// Why:
/// The test binary is the only program that can run the test,
/// and the inner half makes the mount before the test's own body reads what the mount means;
/// a child that ran nothing,
/// failed or did not end fails this call with everything the child said,
/// which is the guard against the control quietly skipping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheSameTestInsideANamespace(variable: string, why: string): void; // throws when the child did not pass that one test
/// ```
pub(crate) fn start_the_same_test_inside_a_namespace(
    variable: &str,
    why: &str,
) {
    let test: String = the_running_test();
    ask_this_host_for_a_user_namespace(test.as_str(), why);
    // What: this test binary's own path, as the runner started it.
    // Why: the child is the same program, so it can run the same test.
    let executable: PathBuf = std::env::current_exe().expect("this test binary's own path");
    let mut command: Command = Command::new(UNSHARE);
    command.args(NAMESPACE_SWITCHES).arg(executable.as_path());
    // What: `--exact` runs only the named test, `--nocapture` lets its own prints reach the pipe read below,
    //  and one thread keeps the child's body the only test it runs.
    // Why: a child that ran other tests would report their work as this control's.
    command.args(["--exact", test.as_str(), "--nocapture", "--test-threads=1"]);
    command.env(variable, "1");
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let bound: Bound = Bound {
        limit: CHILD_DEADLINE,
        what: format!("the test {test} inside a user and mount namespace of its own"),
        rerun: format!(
            "{UNSHARE} {} {} --exact {test} --nocapture --test-threads=1",
            NAMESPACE_SWITCHES.join(" "),
            executable.display()
        ),
    };
    let done: Output = match output_within(&mut command, None, &bound) {
        Ok(output) => output,
        Err(error) => panic!(
            "the control {test} needs a private mount namespace to mount {why}, and the test could not be run inside one: \
             {error}"
        ),
    };
    // What: the child's two streams as text, a byte that is not text replaced rather than refused.
    // Why: the two lines below quote what the child said, and a harness line may hold any byte.
    let said: String = String::from_utf8_lossy(done.stdout.as_slice()).into_owned();
    let heard: String = String::from_utf8_lossy(done.stderr.as_slice()).into_owned();
    assert!(
        done.status.success(),
        "the control {test} ran inside a user and mount namespace of its own, mounting {why}, and it failed with {:?}:\n\
         {said}\n{heard}",
        done.status.code()
    );
    assert!(
        said.contains(ONE_TEST_PASSED),
        "the control {test} was started inside a namespace of its own to mount {why}, and the child ran no single passing \
         test (a name that matches no test ends successfully and runs nothing):\n{said}\n{heard}"
    );
    eprintln!(
        "the control {test} ran inside a user and mount namespace of its own, mounting {why}, which no other namespace sees"
    );
}
