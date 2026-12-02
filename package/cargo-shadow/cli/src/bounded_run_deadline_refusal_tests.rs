//! What:
//! Controls of the words a manager refuses this run's scope deadline with:
//! the two phrases a launcher answers,
//! the reason built from them,
//! and the memory of it for the rest of the process.
//! Why:
//! The fallback to a process group hangs on exactly these words being read and nothing else being read as them,
//! and no host of this suite runs a manager whose scopes take no `RuntimeMaxSec=`,
//! so every launcher's answer below is a stand-in where it is not a capture of this host's own programs.
//! Where each capture is from:
//! `doc/the-words-a-refused-scope-deadline-is-answered-with-2026-12-01.md` beside this file's crate holds the invocations,
//! and what they printed,
//! and the sentences this file holds are built the way the v243 source lines the module comment names build them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('the words a refused scope deadline is read from', () => { it('the client that knows no assignment', ...) })
//! ```

/// What:
/// `use std::os::unix::process::ExitStatusExt;` imports the trait that builds a child's end out of the raw number,
/// which the kernel reports as the signal in the low byte:
/// the signal in the low byte and the exit code above it.
/// Why:
/// The controls decide on the launcher's end as well as on its words,
/// and `from_raw` is the only way to have that end without starting a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // node builds `{ code, signal }` itself; there is no raw-number form
/// ```
use std::os::unix::process::ExitStatusExt;
/// What:
/// `use std::process::ExitStatus;` imports the record of how a child ended:
/// a code,
/// a signal,
/// or neither.
/// Why:
/// A refusal is read out of a launcher that failed,
/// so each arm states the end it read the words from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `{ success: boolean, code: number | null }`
/// ```
use std::process::ExitStatus;

/// What:
/// `use crate::bounded_run_deadline_refusal::{REFUSED_BY_THE_MANAGER, forget_the_deadline_refusal,
/// remember_the_deadline_refusal, the_deadline_refusal, the_deadlines_refusal,
/// the_words_of_a_launcher_that_knows_no_assignment};` imports the reading and the memory,
/// which are what this file holds controls of.
/// Why:
/// Both halves are private to the crate,
/// so a control names the module that owns them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { refusedByTheLauncher, refusedByTheManager, forgetTheRefusal, rememberTheRefusal, theRefusal, theDeadlinesRefusal } from './bounded-run-deadline-refusal.ts'
/// ```
use crate::bounded_run_deadline_refusal::{
    REFUSED_BY_THE_MANAGER,
    forget_the_deadline_refusal,
    remember_the_deadline_refusal,
    the_deadline_refusal,
    the_deadlines_refusal,
    the_words_of_a_launcher_that_knows_no_assignment,
};
/// What:
/// `use std::process::Command;` imports the builder of a child process:
/// the program,
/// its arguments and its environment.
/// Why:
/// The whole-run control below starts a shell as the command a run contains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(program, args) from node:child_process
/// ```
use std::process::Command;
/// What:
/// `use crate::test_scratch::scratch;` imports a disposable directory beside this crate's build output.
/// Why:
/// The stand-in launcher,
/// the workspace and the markers of the whole-run control are thrown away when it ends,
/// and nothing of the control is left in the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs'
/// ```
use crate::test_scratch::scratch;

/// What:
/// `fn an_end_that_failed() -> ExitStatus` is the end of a launcher that answered a refusal:
/// exit status 1.
/// Why:
/// Every capture below is the output of a program that failed,
/// and the reading must not act on words from a start that ended well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anEndThatFailed = (): ExitStatus => ({ success: false, code: 1 })
/// ```
fn an_end_that_failed() -> ExitStatus {
    // What:     `ExitStatus::from_raw(1 << 8)` builds the status a child has when it exited with code 1: the low byte is
    //           the signal, and the exit code sits above it, so `1 << 8` is "exited, code 1".
    // Why:      The reading is about a launcher that failed, and this is that end without starting a program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return statusOf(1)
    // ```
    return ExitStatus::from_raw(1 << 8);
}

/// What:
/// `THE_LAUNCHER_S_CAPTURE` is the standard error of this host's own `systemd-run`,
/// captured 2026-12-01 by `systemd-run --user --scope --quiet --collect --property=Delegate=yes --property=BogusProp=1 -- true`:
/// `Unknown assignment: BogusProp=1`.
/// Why:
/// The launcher's phrase above is built from the field it was given,
/// so the capture holds a different field name and proves the shape of the line,
/// and its place as the whole of the output;
/// the field this run passes is held in the arm that follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLaunchersCapture = 'Unknown assignment: BogusProp=1\n'
/// ```
const THE_LAUNCHER_S_CAPTURE: &str = "Unknown assignment: BogusProp=1\n";

/// What:
/// `fn an_assignment() -> String` is the argument this control's own call gives its launcher:
/// the deadline's property and one span that stands for no measurement.
/// Why:
/// The launcher's sentence carries this whole assignment,
/// so a control of the reading must hand in the same argument the run handed its launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anAssignment = (): string => runtimeMaxProperty(1810 seconds)
/// ```
fn an_assignment() -> String {
    return crate::control_group::runtime_max_property(std::time::Duration::from_secs(1810));
}

/// What:
/// `fn a_launcher_that_knows_no_assignment(assignment: &str) -> String` is what a `systemd-run` without this setting
/// prints,
/// built the way v243 builds it:
/// `"Unknown assignment: %s"` around the assignment this run passes,
/// and one line feed.
/// Why:
/// A string that stands for a program's output is built the way the producer builds it,
/// so the control reads the sentence the producer writes and not a copy of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aLauncherThatKnowsNoAssignment = (assignment: string): string =>
///   `${theWordsOfALauncherThatKnowsNoAssignment(assignment)}\n`
/// ```
fn a_launcher_that_knows_no_assignment(assignment: &str) -> String {
    // What:     `format!` adds the line feed a program writes at the end of its line,
    //           and the whole is the tail expression.
    // Why:      The reading trims each line, so the control exercises that trim rather than avoiding it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${theWordsOfALauncherThatKnowsNoAssignment(assignment)}\n`
    // ```
    return format!("{}\n", the_words_of_a_launcher_that_knows_no_assignment(assignment));
}

/// What:
/// `fn a_manager_that_knows_no_property() -> String` is what a launcher prints when the manager answers the call,
/// and that answer is its own refusal of that property,
/// built the way v243 builds it:
/// the client's sentence at line 1409 of `src/run/run.c` at v243,
/// around the manager's own sentence in `REFUSED_BY_THE_MANAGER`.
/// Why:
/// This is the other shape the same missing capability reaches a run in,
/// and a reading that knew only one of them would leave half the hosts on which a run fails every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aManagerThatKnowsNoProperty = (): string => `Failed to start transient scope unit: ${refusedByTheManager}\n`
/// ```
fn a_manager_that_knows_no_property() -> String {
    return format!("Failed to start transient scope unit: {REFUSED_BY_THE_MANAGER}\n");
}

/// What:
/// `fn both_refusals_are_read_and_the_deadline_is_named()` is the control of the reading:
/// each of the two shapes is read as the deadline's refusal,
/// the reason carries the launcher's whole line,
/// and the capture of this host's own launcher proves the shape of that line.
/// Why:
/// Without this reading a manager without the setting costs the run every command it starts,
/// which is the defect the fallback exists to prevent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('both refusals are read and the deadline is named', () => { ... })
/// ```
#[test]
fn both_refusals_are_read_and_the_deadline_is_named() {
    let assignment: String = an_assignment();
    let cases: [(&str, String, &str); 2] = [
        (
            "a launcher that knows no assignment",
            a_launcher_that_knows_no_assignment(&assignment),
            "Unknown assignment: RuntimeMaxSec=1810s",
        ),
        (
            "a manager that knows no property",
            a_manager_that_knows_no_property(),
            "Failed to start transient scope unit: Cannot set property RuntimeMaxUSec, or unknown property.",
        ),
    ];
    for (class, standard_error, the_whole_line) in cases {
        let reason: String =
            the_deadlines_refusal(&an_end_that_failed(), standard_error.as_bytes(), &assignment)
                .unwrap_or_else(|| {
                    panic!("{class}: the refusal was not read: {standard_error:?}");
                });
        assert!(
            reason.contains("RuntimeMaxSec=") && reason.contains("systemd 244"),
            "{class}: the reason does not name the setting and the release that takes it: {reason}"
        );
        assert!(
            reason.contains(&format!("{the_whole_line:?}")),
            "{class}: the reason does not carry the launcher's own line, so a person cannot see what the host said: {reason}"
        );
    }
    assert!(
        THE_LAUNCHER_S_CAPTURE.starts_with("Unknown assignment: ")
            && THE_LAUNCHER_S_CAPTURE.ends_with('\n')
            && THE_LAUNCHER_S_CAPTURE.lines().count() == 1,
        "this host's own launcher answered a shape the reading was not written for: {THE_LAUNCHER_S_CAPTURE:?}"
    );
}

/// What:
/// `fn a_start_that_ended_well_or_answered_something_else_is_no_deadline_refusal()` is the control's other arm:
/// the same words from a start that ended with status 0,
/// a start that failed for another reason,
/// and words that only look like the phrase,
/// are all left as what they were.
/// Why:
/// A reading that took any failed start for this one would send every failed command down the weaker path,
/// and a reading that took these words from a successful start would take a program's own output for the manager's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a start that ended well or answered something else is no deadline refusal', () => { ... })
/// ```
#[test]
fn a_start_that_ended_well_or_answered_something_else_is_no_deadline_refusal() {
    let assignment: String = an_assignment();
    let refused: String = a_launcher_that_knows_no_assignment(&assignment);
    // What:     `ExitStatus::from_raw(0)` is a child that exited with code 0.
    // Why:      A start that ended well was not refused, whatever it printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anEndThatSucceeded = { success: true, code: 0 }
    // ```
    let succeeded: ExitStatus = ExitStatus::from_raw(0);
    assert_eq!(
        the_deadlines_refusal(&succeeded, refused.as_bytes(), &assignment),
        None,
        "a start that ended with status 0 was read as a manager's refusal"
    );
    // The words below are made up: they are the boundaries of the reading, not any program's output.
    let other: &str = "Failed to start transient scope unit: delegation refused\n";
    assert_eq!(
        the_deadlines_refusal(&an_end_that_failed(), other.as_bytes(), &assignment),
        None,
        "a refusal of something else was read as the deadline's"
    );
    assert_eq!(
        the_deadlines_refusal(
            &an_end_that_failed(),
            b"Unknown assignment: BogusProp=1\n",
            &assignment
        ),
        None,
        "another property's refusal was read as the deadline's"
    );
    assert_eq!(
        the_deadlines_refusal(&an_end_that_failed(), b"error: the build failed\n", &assignment),
        None,
        "a program's own failure was read as a manager's refusal"
    );
    assert_eq!(
        the_deadlines_refusal(&an_end_that_failed(), b"", &assignment),
        None,
        "a silent failure was read as a manager's refusal"
    );
    // What:     the three cases below are a program's words, not a launcher's: one line that holds the sentence inside a
    //           longer one, the launcher's sentence over another deadline, and the manager's sentence without the
    //           launcher's opening.
    // Why:      A whole-line comparison is what keeps a program of the run's own from being taken for the manager, and each
    //           of these three is what such a program could print.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const longerLine = `the test printed: ${theWordsOfALauncherThatKnowsNoAssignment(assignment)}`
    // ```
    let longer_line: String = format!(
        "the test printed: {}",
        the_words_of_a_launcher_that_knows_no_assignment(&assignment)
    );
    assert_eq!(
        the_deadlines_refusal(&an_end_that_failed(), longer_line.as_bytes(), &assignment),
        None,
        "a sentence inside a longer line was read as the launcher's refusal"
    );
    let another_deadline: String =
        a_launcher_that_knows_no_assignment("RuntimeMaxSec=600s");
    assert_eq!(
        the_deadlines_refusal(&an_end_that_failed(), another_deadline.as_bytes(), &assignment),
        None,
        "a launcher's sentence over another deadline was read as this call's refusal"
    );
    assert_eq!(
        the_deadlines_refusal(
            &an_end_that_failed(),
            format!("{REFUSED_BY_THE_MANAGER}\n").as_bytes(),
            &assignment
        ),
        None,
        "the manager's sentence without the launcher's opening was read as a refusal"
    );
}

/// What:
/// `fn the_memory_of_the_refusal_is_kept_until_a_control_forgets_it()` is the control of the memory:
/// none is answered before one is kept,
/// the kept reason is answered afterwards,
/// and forgetting answers `None` again.
/// Why:
/// The memory is what keeps the runs after the first one in a process from starting a launcher that would be refused,
/// and a control that armed it must leave the thread as it found it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the memory of the refusal is kept until a control forgets it', () => { ... })
/// ```
#[test]
fn the_memory_of_the_refusal_is_kept_until_a_control_forgets_it() {
    forget_the_deadline_refusal();
    assert_eq!(
        the_deadline_refusal(),
        None,
        "a thread that met no refusal answered one"
    );
    let reason: &str = "a scope takes RuntimeMaxSec= only from systemd 244";
    remember_the_deadline_refusal(reason);
    assert_eq!(
        the_deadline_refusal().as_deref(),
        Some(reason),
        "the refusal that was kept was not answered"
    );
    forget_the_deadline_refusal();
    assert_eq!(
        the_deadline_refusal(),
        None,
        "a control that forgot the refusal still answered it"
    );
}

//region the whole run a refused deadline is learned in
// What the region covers: the fallback a refused deadline ends a run in, the one line it prints, the records it leaves, and the
// runs after it in the same process.

/// What:
/// `fn a_bound() -> Bound` is the bound of the runs this region starts:
/// twenty seconds,
/// and the words the errors would use.
/// Why:
/// A run needs a bound,
/// and nothing here is about how long the work takes,
/// so one bound serves every run of the region.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aBound = (): Bound => ({ limit: 20_000, what: 'the contained command', rerun: 'contained-command' })
/// ```
fn a_bound() -> crate::bounded_run::Bound {
    return crate::bounded_run::Bound {
        limit: std::time::Duration::from_secs(20),
        what: "the contained command".to_string(),
        rerun: "contained-command".to_string(),
    };
}

/// What:
/// `fn a_launcher_the_manager_refuses(directory, log) -> PathBuf` writes the stand-in for `systemd-run` this region runs with:
/// it notes that it was started and with which arguments,
/// answers the manager's own refusal of the deadline's property,
/// and exits 1 without becoming the program.
/// Why:
/// No host of this suite runs a systemd whose scopes take no `RuntimeMaxSec=`,
/// so the refusal is staged.
/// The words it answers are built from `REFUSED_BY_THE_MANAGER`,
/// which is the manager's sentence at v243,
/// and the line around them is the launcher's own opening from `src/run/run.c` at v243,
/// line 1409;
/// the capture of this host's own launcher in `THE_LAUNCHER_S_CAPTURE` is the same shape.
/// It is a stand-in:
/// no claim about a real manager rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLauncherTheManagerRefuses(dir: string, log: string): string
/// ```
fn a_launcher_the_manager_refuses(
    directory: &std::path::Path,
    log: &std::path::Path,
) -> std::path::PathBuf {
    let program: std::path::PathBuf = directory.join("systemd-run-the-manager-refuses");
    let text: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nprintf '%s\\n' 'Failed to start transient scope unit: {refusal}' >&2\nexit 1\n",
        log = log.display(),
        refusal = REFUSED_BY_THE_MANAGER
    );
    std::fs::write(&program, text).expect("write the stand-in launcher");
    std::fs::set_permissions(&program, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .expect("make the stand-in launcher executable");
    return program;
}

/// What:
/// `fn a_manager_that_refuses_the_deadline_ends_the_run_in_the_weaker_path()` is the control of the fallback itself:
/// one run whose launcher refuses the deadline runs its command in a process group of its own,
/// says so in one line naming the manager's words,
/// records the refused scope as settled before the group it went on in,
/// and a second run of the same thread starts no launcher at all.
/// Why:
/// This is the behaviour the whole change exists for:
/// without the reading of the refusal,
/// such a host fails every command a run starts,
/// instead of running it in the weaker path;
/// and without the memory,
/// every command of the process would pay the refused start again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a manager that refuses the deadline ends the run in the weaker path', () => { ... })
/// ```
#[test]
fn a_manager_that_refuses_the_deadline_ends_the_run_in_the_weaker_path() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    forget_the_deadline_refusal();
    let directory = scratch();
    let launcher_log: std::path::PathBuf = directory.path().join("launcher-calls");
    let program: std::path::PathBuf =
        a_launcher_the_manager_refuses(directory.path(), &launcher_log);
    let settings: crate::control_group::RouteSettings = crate::control_group::RouteSettings {
        systemd_run: program.display().to_string(),
        ..crate::control_group::RouteSettings::default()
    };
    let root = scratch();
    let crate_dir: &str = "package/k/one";
    std::fs::create_dir_all(root.path().join(crate_dir)).expect("the crate root");
    std::fs::write(root.path().join(crate_dir).join("Cargo.lock"), "original\n").expect("the lock");
    let transaction = crate::journal::begin(
        root.path(),
        &[crate::crates::LockSnapshot {
            crate_dir: crate_dir.to_string(),
            source: "original\n".to_string(),
        }],
        false,
    )
    .expect("a journal");
    let journal: std::path::PathBuf = crate::journal_support::journal_dirs(root.path())
        .into_iter()
        .next()
        .expect("a journal directory");
    let first_marker: std::path::PathBuf = directory.path().join("the-first-program-ran");
    let second_marker: std::path::PathBuf = directory.path().join("the-second-program-ran");

    crate::bounded_run::use_route_settings_for_test(Some(settings));
    let _ = crate::bounded_run::take_trace_for_test();
    let first = crate::bounded_run::output_within(
        Command::new("sh").args([
            "-c",
            &format!("echo ran; : > '{}'", first_marker.display()),
        ]),
        None,
        &a_bound(),
    );
    let trace: Vec<String> = crate::bounded_run::take_trace_for_test();
    let second = crate::bounded_run::output_within(
        Command::new("sh").args([
            "-c",
            &format!("echo ran-again; : > '{}'", second_marker.display()),
        ]),
        None,
        &a_bound(),
    );
    crate::bounded_run::use_route_settings_for_test(None);
    forget_the_deadline_refusal();
    drop(transaction);

    let ran = first.unwrap_or_else(|error| {
        panic!("a refused deadline failed the run instead of taking the weaker path: {error}");
    });
    assert!(
        ran.status.success(),
        "the command did not run in the weaker path: {ran:?}"
    );
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout).trim(),
        "ran",
        "the output of the run is not the command's own"
    );
    assert!(
        first_marker.exists(),
        "the command never ran after the manager refused the deadline"
    );
    let notices: Vec<String> = trace
        .into_iter()
        .filter(|event| {
            return event.starts_with("notice ");
        })
        .collect();
    assert_eq!(
        notices.len(),
        1,
        "the run gave {} notices where the weaker path is named once: {notices:?}",
        notices.len()
    );
    assert!(
        notices[0].contains("RuntimeMaxSec=")
            && notices[0].contains(REFUSED_BY_THE_MANAGER)
            && notices[0].contains("quiescence is not shown")
            && notices[0].contains("cargo-shadow acknowledge"),
        "the notice does not name the setting, the host's own words and what the weaker path cannot show: {}",
        notices[0]
    );
    let records: String = std::fs::read_to_string(journal.join("groups")).expect("the records");
    // What:     `kinds` is the first five records of the journal as their kinds: one name per `Record` variant, so a reader of
    //           the failure sees the order without the paths and process numbers.
    // Why:      The refused scope's records come first, and the run that followed appends its own group to them;
    //           the first five are what shows the scope settled before the group the command ran in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kinds = records.split('\n').slice(0, 5).map((line) => parseRecord(line).kind)
    // ```
    let kinds: Vec<&'static str> = records
        .lines()
        .map(|line| {
            return match crate::control_group::parse_record(line).expect("a record") {
                crate::control_group::Record::Scope {
                    ..
                } => "scope",
                crate::control_group::Record::Launcher {
                    ..
                } => "launcher",
                crate::control_group::Record::Settled {
                    ..
                } => "settled",
                crate::control_group::Record::ProcessGroupStarting => "pgroup-starting",
                crate::control_group::Record::ProcessGroup(_) => "pgroup",
            };
        })
        .take(5)
        .collect();
    assert_eq!(
        kinds,
        ["scope", "launcher", "settled", "pgroup-starting", "pgroup"],
        "the journal does not show a refused scope settled before the group the run went on in: {records:?}"
    );
    let calls: String = std::fs::read_to_string(&launcher_log).expect("the launcher's log");
    assert_eq!(
        calls.lines().count(),
        1,
        "a run after the first one started a launcher this manager refuses again: {calls:?}"
    );
    let again = second.unwrap_or_else(|error| {
        panic!("the run after a refused deadline did not take the weaker path at once: {error}");
    });
    assert!(
        again.status.success() && second_marker.exists(),
        "the run after a refused deadline did not run its command in the weaker path: {again:?}"
    );
}

//region the descriptors a caller already holds when a refused start is made
// What the region covers: the two states a caller's own descriptors leave the mark in — one number of the range the mark may be
// given already held, and every number of that range held — in a run whose launcher refuses the deadline, which is the state
// issue 6879 names.

/// What:
/// `fn a_holder_of_the_numbers_a_mark_may_be_given() -> OwnedFd` is one open descriptor of `/dev/null` at a number above the nine a
/// POSIX shell may name in a redirection, and every number a control holds is taken from it.
/// Why:
/// `F_DUPFD` answers the lowest free number at or above the one it is asked for, so a control that took its source descriptor at
/// 3 would first have to make 3 free again before it could hold numbers a mark may be given.
/// Doing that in the wrong order is how a control ends up asserting about a number it never held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aHolderOfTheNumbersAMarkMayBeGiven(): FileHandle   // open('/dev/null'), then fcntl(F_DUPFD, 10)
/// ```
fn a_holder_of_the_numbers_a_mark_may_be_given() -> std::os::fd::OwnedFd {
    // What:     `opened` is `/dev/null`, which is a descriptor of this process for as long as the variable lives.
    // Why:      The numbers the controls hold point at something readable, so nothing they do to them is refused for a reason other
    //           than the one under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = openSync('/dev/null', 'r')
    // ```
    let opened: std::fs::File = std::fs::File::open("/dev/null").expect("/dev/null opens");
    // What:     `high` is a second descriptor of the same file at the lowest number at or above the one asked for, which is above every
    //           number a POSIX shell can name.
    // Why:      The source of every number a control holds must sit outside the range under test, or holding 3 would take the very
    //           number the control is trying to leave free.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const high = fcntlDupFdCloexec(opened, theHighestANameMayReach + 1)
    // ```
    let high: std::os::fd::OwnedFd = rustix::io::fcntl_dupfd_cloexec(
        &opened,
        crate::scope_start_mark::THE_MARKERS_FIRST_DESCRIPTOR_NUMBER + 1,
    )
    .expect("a descriptor above the nine a shell may name can be had");
    // What:     the statement ends and `opened` is dropped here, closing the number it held.
    // Why:      That number is below the one `high` sits at, and a control that held it would have taken a number a mark may be given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // opened.close()
    // ```
    drop(opened);
    // What:     `high` is the answer, and the tail expression is the return value.
    // Why:      Every held number is a duplicate of it, so the file stays open as long as the caller keeps any of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return high
    // ```
    return high;
}

/// What:
/// `fn the_numbers_a_mark_may_be_given() -> RangeInclusive<i32>` is the range of descriptor numbers a POSIX shell can name in a
/// redirection and no process holds when it starts: 3 to 9.
/// Why:
/// A control of the state issue 6879 names holds one of these, or all of them, and it must name the range the run itself can use;
/// 0, 1 and 2 are the three streams every process holds, and the highest is the number the crate names as the top one a shell's
/// redirection may reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theNumbersAMarkMayBeGiven = (): number[] => [3, 4, 5, 6, 7, 8, 9]
/// ```
fn the_numbers_a_mark_may_be_given() -> std::ops::RangeInclusive<i32> {
    // What:     `above_the_three_streams` is the first number after 0, 1 and 2, which every process holds.
    // Why:      A mark cannot be given a stream's number, so the range starts above them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aboveTheThreeStreams = 3
    // ```
    let above_the_three_streams: i32 = 3;
    // What:     the tail expression is the range from that number to the highest a shell may name.
    // Why:      The two ends are the whole state: one number in it held is one state, all of them held is the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return range(aboveTheThreeStreams, THE_MARKERS_FIRST_DESCRIPTOR_NUMBER)
    // ```
    return above_the_three_streams..=crate::scope_start_mark::THE_MARKERS_FIRST_DESCRIPTOR_NUMBER;
}

/// What:
/// `fn hold(source, wanted) -> OwnedFd` takes descriptor `wanted` in this process and answers it, failing the control where the kernel
/// answered another number.
/// Why:
/// The state under test is this process's own descriptor table, so a control that asked for a number and got a different one would
/// assert about a state it never made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hold(source: FileHandle, wanted: number): FileHandle {
///   const taken = fcntlDupFdCloexec(source, wanted)
///   if (taken.fd !== wanted) throw new Error(`wanted ${wanted}, got ${taken.fd}`)
///   return taken
/// }
/// ```
fn hold(
    source: &std::os::fd::OwnedFd,
    wanted: i32,
) -> std::os::fd::OwnedFd {
    // What:     `taken` is the number the kernel gave the duplicate, which is `wanted` where nothing else of this process holds it.
    // Why:      The number itself is the state, so the control reads it instead of assuming it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const taken = fcntlDupFdCloexec(source, wanted)
    // ```
    let taken: std::os::fd::OwnedFd =
        rustix::io::fcntl_dupfd_cloexec(source, wanted).expect("a descriptor number can be taken");
    // What:     `number` is that duplicate's number.
    // Why:      It is compared with the one asked for, and nothing else reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = taken.fd
    // ```
    let number: i32 = <std::os::fd::OwnedFd as std::os::fd::AsRawFd>::as_raw_fd(&taken);
    assert_eq!(
        number, wanted,
        "this control could not take descriptor {wanted} in its own process: the kernel answered {number}, so something else of this process holds it and the state under test was not made"
    );
    // What:     the tail expression is the duplicate, still open, which is the number held.
    // Why:      The caller keeps it alive: dropping it would free the number again, which is the state's whole content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return taken
    // ```
    return taken;
}

/// What:
/// `fn a_refused_start_where_descriptor_nine_is_held_runs_the_command_once()` is the control of issue 6879:
/// a caller that holds descriptor 9 (the ordinary `( flock 9; cargo build ) 9>/path/to/lock` idiom) starts a bounded call whose
/// launcher is refused the scope's deadline, and the command of that call must run once.
/// Why:
/// The mark is written on a descriptor a POSIX shell can name, and 9 was the one number it was given before this round.
/// A caller that already holds it left the start with no mark at all, and a start with no mark that is refused is answered as one
/// that cannot be told: the run printed one line and gave the launcher's failure back, so the command ran no time although the
/// weaker path exists for exactly this host.
/// The command must run once here, in that weaker path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a refused start where descriptor 9 is held runs the command once', () => {
///   const nine = hold(source, 9)
///   expect(run(command)).toRunOnce()
/// })
/// ```
#[test]
fn a_refused_start_where_descriptor_nine_is_held_runs_the_command_once() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    forget_the_deadline_refusal();
    let directory: tempfile::TempDir = scratch();
    let launcher_log: std::path::PathBuf = directory.path().join("launcher-calls");
    let program: std::path::PathBuf =
        a_launcher_the_manager_refuses(directory.path(), &launcher_log);
    let settings: crate::control_group::RouteSettings = crate::control_group::RouteSettings {
        systemd_run: program.display().to_string(),
        ..crate::control_group::RouteSettings::default()
    };
    let marks: std::path::PathBuf = directory.path().join("every-run-of-the-command");
    // What:     `holder` is the descriptor every held number is taken from, above the range a mark may be given.
    // Why:      The state is this process's own table, and the source of the held numbers must not sit in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holder = aHolderOfTheNumbersAMarkMayBeGiven()
    // ```
    let holder: std::os::fd::OwnedFd = a_holder_of_the_numbers_a_mark_may_be_given();
    // What:     `nine` is descriptor 9 itself, held for as long as this control lives.
    // Why:      That is the caller's own idiom, and it is the state issue 6879 names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nine = hold(holder, THE_MARKERS_FIRST_DESCRIPTOR_NUMBER)
    // ```
    let nine: std::os::fd::OwnedFd = hold(
        &holder,
        crate::scope_start_mark::THE_MARKERS_FIRST_DESCRIPTOR_NUMBER,
    );
    // What:     `script` is the command: it appends one line to the marks file for every run of itself and exits 0.
    // Why:      The count of lines is the only evidence of how often the command ran, and the status says whether the run gave the
    //           command's own answer back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `printf 'ran\\n' >> '${marks}'`
    // ```
    let script: String = format!("printf 'ran\\n' >> '{marks}'\n", marks = marks.display());
    crate::bounded_run::use_route_settings_for_test(Some(settings));
    let run = crate::bounded_run::output_within(
        Command::new("sh").args(["-c", &script]),
        None,
        &a_bound(),
    );
    crate::bounded_run::use_route_settings_for_test(None);
    forget_the_deadline_refusal();
    // What:     the statement ends the caller's own hold of descriptor 9, which it needed only while the call ran.
    // Why:      The state is not needed past the run, and a descriptor kept to the end of the control would be one this control
    //           holds for nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // nine.close()
    // ```
    drop(nine);
    // What:     `answered` is what the run gave back, and a run that failed instead of ending is a failure of this control.
    // Why:      A refusal inside its bound is not an error of the tool: the weaker path ends the command's own way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = run  // a thrown RunError fails the control
    // ```
    let answered: std::process::Output = run.unwrap_or_else(|error| {
        panic!("a refused start where descriptor 9 is held failed the run instead of ending it: {error}");
    });
    // What:     `count` is how many times the command ran.
    // Why:      One is the claim: the weaker path exists so that this host still runs the command, and it runs it once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = readFileSync(marks, 'utf8').split('\n').length - 1
    // ```
    let count: usize = std::fs::read_to_string(&marks)
        .map(|text| {
            return text.lines().count();
        })
        .unwrap_or(0);
    assert_eq!(
        count, 1,
        "the command ran {count} times where descriptor 9 was held by the caller and the launcher refused the deadline: the weaker path must run it once; the run answered {answered:?}"
    );
    assert!(
        answered.status.success(),
        "the run did not end with the command's own status after the weaker path ran it: {answered:?}"
    );
    // What:     `calls` is the launcher's own log: one line of arguments for every start it was given.
    // Why:      The refused start is expected once, and a second one would be the retry this reading exists to prevent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls = readFileSync(launcherLog, 'utf8')
    // ```
    let calls: String = std::fs::read_to_string(&launcher_log).expect("the launcher's log");
    assert_eq!(
        calls.lines().count(),
        1,
        "the run started the launcher {} times where one refused start is the whole point: {calls:?}",
        calls.lines().count()
    );
}

/// What:
/// `fn a_refused_start_where_every_number_a_mark_may_be_given_is_held_runs_the_command_no_time()` is the control of the one state
/// the run cannot mark: every descriptor number from 3 to 9 is held by the caller.
/// Why:
/// A POSIX shell names a redirection's descriptor with one digit, so no number is left to write the mark on, and the run has no
/// evidence about the command.
/// That is the state the README and the two doc comments beside `THE_MARKERS_FIRST_DESCRIPTOR_NUMBER` now say the command runs no
/// time in, so the words and this control have to be the same sentence: the command did not run, and the line says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a refused start where every number a mark may be given is held runs the command no time', () => {
///   const held = [3, 4, 5, 6, 7, 8, 9].map((n) => hold(holder, n))
///   expect(run(command)).toRunNoTime()
/// })
/// ```
#[test]
fn a_refused_start_where_every_number_a_mark_may_be_given_is_held_runs_the_command_no_time() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    forget_the_deadline_refusal();
    let directory: tempfile::TempDir = scratch();
    let launcher_log: std::path::PathBuf = directory.path().join("launcher-calls");
    let program: std::path::PathBuf =
        a_launcher_the_manager_refuses(directory.path(), &launcher_log);
    let settings: crate::control_group::RouteSettings = crate::control_group::RouteSettings {
        systemd_run: program.display().to_string(),
        ..crate::control_group::RouteSettings::default()
    };
    let marks: std::path::PathBuf = directory.path().join("every-run-of-the-command");
    // What:     `holder` is the descriptor every held number is taken from, above the range a mark may be given.
    // Why:      Holding every number of that range must not first be broken by the source of the held numbers sitting in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holder = aHolderOfTheNumbersAMarkMayBeGiven()
    // ```
    let holder: std::os::fd::OwnedFd = a_holder_of_the_numbers_a_mark_may_be_given();
    // What:     `held` is every number from 3 to 9, held for as long as this control lives.
    // Why:      That is the one state left in which the mark cannot be written at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = [3, 4, 5, 6, 7, 8, 9].map((n) => hold(holder, n))
    // ```
    let held: Vec<std::os::fd::OwnedFd> = the_numbers_a_mark_may_be_given()
        .map(|wanted| {
            return hold(&holder, wanted);
        })
        .collect();
    // What:     `script` is the command: it appends one line to the marks file for every run of itself and exits 0.
    // Why:      The absence of that file is this control's claim: the command ran no time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `printf 'ran\\n' >> '${marks}'`
    // ```
    let script: String = format!("printf 'ran\\n' >> '{marks}'\n", marks = marks.display());
    let _ = crate::bounded_run::take_trace_for_test();
    crate::bounded_run::use_route_settings_for_test(Some(settings));
    let run = crate::bounded_run::output_within(
        Command::new("sh").args(["-c", &script]),
        None,
        &a_bound(),
    );
    let trace: Vec<String> = crate::bounded_run::take_trace_for_test();
    crate::bounded_run::use_route_settings_for_test(None);
    forget_the_deadline_refusal();
    drop(held);
    // What:     `answered` is what the run gave back, which is the launcher's own failure.
    // Why:      No channel means no evidence, so the run does not start the command again and hands the first start's answer on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = run  // a thrown RunError fails the control
    // ```
    let answered: std::process::Output = run.unwrap_or_else(|error| {
        panic!("a refused start with no mark failed the run instead of ending it: {error}");
    });
    assert!(
        !marks.exists(),
        "the command ran although every number a mark may be given was held: the run answered {answered:?}"
    );
    assert_eq!(
        answered.status.code(),
        Some(1),
        "the run did not end with the launcher's own failure where its start had no mark: {answered:?}"
    );
    // What:     `said` is every line the run gave about a start it did not repeat.
    // Why:      The state's own sentence is that one line: it has to say that the start cannot be told, or a person would read the
    //           launcher's failure as the tool's refusal to run their command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = trace.filter((event) => event.startsWith('start not run again '))
    // ```
    let said: Vec<String> = trace
        .into_iter()
        .filter(|event| {
            return event.starts_with("start not run again ");
        })
        .collect();
    assert_eq!(
        said.len(),
        1,
        "the run gave {} lines about a start it did not repeat where it should give one: {said:?}",
        said.len()
    );
    assert!(
        said[0].contains("cannot be told"),
        "the line does not say that whether the command started cannot be told: {}",
        said[0]
    );
}
//endregion
