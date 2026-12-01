//! What:
//! The controls of the discovery's question to the user manager:
//! a failure that came back at once is put again and the route is found,
//! and a manager that answered nothing inside its bound is asked once and ends the discovery with its own words.
//! Why:
//! Every run and every control that needs a delegated scope asks that question before it does anything,
//! so one momentary failure fails all of them at once:
//! on 2026-11-27 one run of this package's suite failed ten controls in nine milliseconds each,
//! which is that question being answered with a failure (issue 6619).
//! The stand-ins here are stand-ins:
//! no claim about a real manager rests on them,
//! and the route in the first control is a real one,
//! found through the real `systemctl`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('the route question', () => { it('is put again when it fails at once', ...) })
//! ```

/// What:
/// `use std::fs;` imports the write of a stand-in and the read of the log it keeps.
/// Why:
/// Each control writes the program it plants and then reads what that program was asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::os::unix::fs::PermissionsExt;` imports the trait that sets a file's mode.
/// Why:
/// A stand-in that is not executable is not on the way to the manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The stand-in of a control and the log it writes are paths of that control's own scratch directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a path is a plain string in TS
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `use std::time::{Duration, Instant};` imports a span of time and a reading of the monotonic clock.
/// Why:
/// The control of a manager that answers nothing bounds its own question and times how long the discovery took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds, and Date.now()
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `use crate::cgroup_test_support::this_test_needs_a_delegated_scope;` imports the line that says a control cannot run where this
/// host has no manager.
/// Why:
/// Both controls ask a manager for a real route,
/// and a host without one must report them as not run rather than as failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { thisTestNeedsADelegatedScope } from 'crate/cgroup_test_support';
/// ```
use crate::cgroup_test_support::{
    NOT_RUN_PREFIX,
    this_test_needs_a_delegated_scope,
};
/// What:
/// `use crate::control_group::{RouteSettings, detect_route};` imports the discovery and the settings that replace the program it
/// asks.
/// Why:
/// The question under control is the discovery's own,
/// asked through a program the control wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RouteSettings, detectRoute } from 'crate/control_group';
/// ```
use crate::control_group::{
    RouteSettings,
    detect_route,
};
/// What:
/// `use crate::control_group_route_discovery::ASKING_AGAIN_ATTEMPTS;` imports how many times the question is put before a
/// failure is taken for this host's answer.
/// Why:
/// The refusal control requires the question to be put exactly that many times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ASKING_AGAIN_ATTEMPTS } from 'crate/control_group_route_discovery';
/// ```
use crate::control_group_route_discovery::ASKING_AGAIN_ATTEMPTS;
/// What:
/// `use crate::test_scratch::scratch;` imports the disposable directory of one control.
/// Why:
/// The stand-in and its log live in a fixture of the control's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch } from 'crate/test_scratch';
/// ```
use crate::test_scratch::scratch;

/// What:
/// `fn the_asks_before_the_version(calls: &str) -> usize` is how many of a stand-in manager's logged calls are the
/// discovery's own questions about the slice,
/// with the one version question a whole discovery always asks taken out.
/// Why:
/// Every control here counts asks,
/// and the version question stands once at the end of a discovery that found a slice,
/// so counting it as an ask of where the slice is would make every count one too high.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theAsksBeforeTheVersion(calls: string): number {
///   const lines = calls.split('\n').filter((line) => line !== '')
///   return lines.filter((line) => !line.includes('--property=Version')).length
/// }
/// ```
fn the_asks_before_the_version(calls: &str) -> usize {
    return calls
        .lines()
        .filter(|line| {
            return !line.contains("--property=Version");
        })
        .count();
}

/// What:
/// `fn the_asks(calls: &str) -> Vec<&str>` is the same lines as a list,
/// without the version question.
/// Why:
/// The controls of this file read a listed ask by its place,
/// and the version question is asked last,
/// so the places of the questions about the slice are the ones those controls name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theAsks(calls: string): string[] { return theAsksBeforeTheVersion(calls).split('\n').filter(Boolean) }
/// ```
fn the_asks(calls: &str) -> Vec<&str> {
    return calls
        .lines()
        .filter(|line| {
            return !line.contains("--property=Version");
        })
        .collect();
}

/// What:
/// `fn a_program(directory: &Path, name: &str, text: &str) -> PathBuf` writes an executable stand-in into a control's directory and
/// answers its path.
/// Why:
/// Both controls plant one program in place of `systemctl`,
/// and a stand-in says it is one where it is defined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aProgram(dir: string, name: string, text: string): string
/// ```
fn a_program(
    directory: &Path,
    name: &str,
    text: &str,
) -> PathBuf {
    let program: PathBuf = directory.join(name);
    fs::write(&program, text).expect("write the stand-in");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("make it executable");
    return program;
}

/// What:
/// `fn real_systemctl() -> String` is the first `systemctl` on `PATH`.
/// Why:
/// The stand-in of the first control asks the real manager for every request after the one it refuses,
/// so the route that control finds is a real one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function realSystemctl(): string
/// ```
fn real_systemctl() -> String {
    let search: String = std::env::var("PATH").unwrap_or_default();
    for directory in search.split(':') {
        if directory.is_empty() {
            continue;
        }
        let candidate: PathBuf = Path::new(directory).join("systemctl");
        if crate::control_group::is_executable_file(&candidate) {
            return candidate.display().to_string();
        }
    }
    panic!("no systemctl is on PATH, so this host has no user manager to ask");
}

/// What:
/// `fn the_slice_the_manager_reports(real: &str) -> String` is the control group the real manager reports for the slice the
/// ordinary settings name,
/// or nothing where it reports none.
/// Why:
/// A control that plays an answer carrying a path needs a path this host really has,
/// because the discovery checks it as a directory of the cgroup file system with `cgroup.kill`;
/// reading it here keeps that read out of the stand-ins themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSliceTheManagerReports(real: string): string
/// ```
fn the_slice_the_manager_reports(real: &str) -> String {
    let slice: String = RouteSettings::default().slice;
    let answered = std::process::Command::new(real)
        .args([
            "--user",
            "show",
            &slice,
            "--property=ControlGroup",
            "--value",
        ])
        .output()
        .expect("the manager answers where its slice is");
    return String::from_utf8_lossy(&answered.stdout).trim().to_string();
}

/// The control of a question that failed once:
/// the stand-in refuses its first ask and runs the real manager for every ask after it,
/// so a discovery that puts the question again finds the real route.
#[test]
fn a_question_that_fails_at_once_is_put_again_and_the_route_is_found() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    let refused_once: PathBuf = directory.path().join("refused-once");
    // What:     `program` is the stand-in: it writes down every ask, refuses the first one, and runs the real manager for the rest.
    // Why:      The first ask is the one a momentary failure met; every ask after it has to succeed for the route to be found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = aProgram(dir, 'systemctl-fails-once', `...`)
    // ```
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-fails-once",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nif [ ! -e '{refused_once}' ]; then\n  : > '{refused_once}'\n  echo 'the stand-in refused one ask' >&2\n  exit 1\nfi\nexec '{real}' \"$@\"\n",
            log = log.display(),
            refused_once = refused_once.display(),
            real = real_systemctl()
        ),
    );
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        ..RouteSettings::default()
    };
    let wanted: String = settings.slice.clone();

    let route = detect_route(&settings).expect("one failed ask is no missing capability");

    assert_eq!(
        route.slice, wanted,
        "the discovery did not find the slice the settings name"
    );
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    assert!(
        calls.lines().count() > 1,
        "the question was asked once only, so the failed ask ended the discovery: {calls:?}"
    );
}

/// The control of a manager that answers nothing:
/// its stand-in runs until it is killed and writes down every ask,
/// so a discovery that waited for a second bound would be seen in the count and in the clock.
#[test]
fn a_manager_that_answers_nothing_is_asked_once_and_ends_the_discovery_with_its_own_words() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    // What:     `program` is the stand-in: it writes down every ask and then does nothing for ten minutes, so only the bound ends it.
    // Why:      An ask that spends its own deadline is the one failure a second ask cannot change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = aProgram(dir, 'systemctl-never-answers', `...`)
    // ```
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-never-answers",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nexec sleep 600\n",
            log = log.display()
        ),
    );
    // The bound of this control is short, so a discovery that asked again would take about twice it.
    let bound: Duration = Duration::from_millis(300);
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        question: Some(vec!["--user".to_string(), "show".to_string()]),
        discovery_bound: bound,
        ..RouteSettings::default()
    };

    let began: Instant = Instant::now();
    let refused = detect_route(&settings)
        .expect_err("a manager that answers nothing is a missing capability");
    let elapsed: Duration = began.elapsed();

    assert!(refused.to_string().contains("did not answer"), "{refused}");
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    assert_eq!(
        calls.lines().count(),
        1,
        "the question was put again after a manager spent its deadline: {calls:?}"
    );
    assert!(
        elapsed >= bound,
        "the discovery answered after {elapsed:?}, before the bound of {bound:?} it gives the manager"
    );
    assert!(
        elapsed < bound * 3,
        "the discovery answered after {elapsed:?}, so more than the one bound of {bound:?} was spent"
    );
}

/// The control of the rule that decides whether a failure is put again:
/// a program that ended inside the bound it was given is no spent deadline,
/// and one that used its bound is.
/// A discovery that timed both of its programs together would read a slow success and a fast failure as one spent deadline,
/// and this
/// asserts the rule each program is judged by on its own.
#[test]
fn a_program_that_ended_inside_its_bound_is_no_spent_deadline() {
    let settings: RouteSettings = RouteSettings {
        discovery_bound: Duration::from_millis(300),
        ..RouteSettings::default()
    };

    assert!(
        !super::spent_its_bound(&settings, Duration::from_millis(5)),
        "a program that failed at once was read as having spent its deadline"
    );
    assert!(
        !super::spent_its_bound(&settings, Duration::from_millis(250)),
        "a program that ended a twentieth of a second inside its bound was read as having spent it"
    );
    assert!(
        super::spent_its_bound(&settings, Duration::from_millis(300)),
        "a program that used its whole bound was not read as having spent it"
    );
}

/// The control of a question whose words are the refusal:
/// the stand-in refuses every ask,
/// so the discovery ends with the words of its last failure and the route is not found.
#[test]
fn a_question_that_keeps_failing_is_still_a_missing_capability_and_names_its_last_words() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    // What:     `program` is the stand-in: it writes down the ask and refuses it forever.
    // Why:      A capability that really is missing must still be refused, with the manager's own words, however many asks it
    //           took to be sure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = aProgram(dir, 'systemctl-always-refuses', `...`)
    // ```
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-always-refuses",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\necho 'the stand-in never answers a slice' >&2\nexit 1\n",
            log = log.display()
        ),
    );
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        ..RouteSettings::default()
    };

    let refused =
        detect_route(&settings).expect_err("a manager that never answers is a missing capability");

    assert!(
        refused
            .to_string()
            .contains("the user manager cannot be asked where app.slice is (")
            && refused
                .to_string()
                .contains("the stand-in never answers a slice"),
        "the refusal does not name the manager's own words: {refused}"
    );
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    // What:     `usize::try_from(ASKING_AGAIN_ATTEMPTS)` is the attempt count the records name, as a count of lines.
    // Why:      A discovery that stopped short of the attempts would pass a "more than one" check while the README's span
    //           and its cost were no longer the span and the cost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = ASKING_AGAIN_ATTEMPTS
    // ```
    let wanted: usize = usize::try_from(ASKING_AGAIN_ATTEMPTS)
        .expect("an attempt count that fits a count of lines");
    assert_eq!(
        calls.lines().count(),
        wanted,
        "the question was not put once per attempt: {calls:?}"
    );
}

/// The control of a refusal the manager answers with itself:
/// a stand-in answers every ask of where the slice is with no value and refuses the start with the manager's own words
/// for a masked slice,
/// so the discovery must end the asking and name the refusal.
/// The words are the ones the container captured at `doc/the-route-question-that-is-asked-again-when-one-ask-fails.md`.
/// The stand-in is a stand-in:
/// it is built from that capture,
/// and no claim about a real manager rests on it here
/// (the same state was measured against a container's own manager:
/// see the package document).
#[test]
fn a_refusal_the_manager_answers_ends_the_asking() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    // What:     `program` is the stand-in: it writes down every ask, answers an ask of where the slice is with nothing, and
    //           refuses the start with the manager's words for a masked slice.
    // Why:      The manager answered the first ask, so the start's failure is its own answer and the asking must end there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = aProgram(dir, 'systemctl-with-a-masked-slice', `...`)
    // ```
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-with-a-masked-slice",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\ncase \" $* \" in\n  *\" show \"*) exit 0 ;;\nesac\necho 'Failed to start app.slice: Unit app.slice is masked.' >&2\nexit 1\n",
            log = log.display()
        ),
    );
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        ..RouteSettings::default()
    };

    let refused =
        detect_route(&settings).expect_err("a slice the manager refuses to start is no route");

    assert!(
        refused
            .to_string()
            .contains("the user manager cannot start app.slice (")
            && refused.to_string().contains("Unit app.slice is masked."),
        "the refusal does not name the manager's own words: {refused}"
    );
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    // The three asks of one answer: where the slice is, the start, and the ask that says the manager is still there.
    assert_eq!(
        the_asks_before_the_version(&calls),
        3,
        "a refusal the manager answered was put again, so the asking spent its span on one answer: {calls:?}"
    );
}

/// The control of an answer that is not a path:
/// a stand-in answers every ask of where the slice is with no value while the start is the real manager's,
/// so the manager answered twice that the slice has no control group and the asking must end there.
#[test]
fn an_answer_that_is_not_a_path_ends_the_asking() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    // What:     `program` is the stand-in: an ask of where the slice is answers nothing, and the start is handed to the real
    //           `systemctl`, so the slice is started by the manager this host has.
    // Why:      A manager that reports no control group for a slice it started is answering, and no wait changes that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = aProgram(dir, 'systemctl-with-no-control-group', `...`)
    // ```
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-with-no-control-group",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\ncase \" $* \" in\n  *\" show \"*) exit 0 ;;\nesac\nexec '{real}' \"$@\"\n",
            log = log.display(),
            real = real_systemctl()
        ),
    );
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        ..RouteSettings::default()
    };

    let refused = detect_route(&settings)
        .expect_err("a slice the manager reports no control group for is no route");

    assert!(
        refused
            .to_string()
            .contains("the user manager reports no control group for app.slice"),
        "the refusal does not say what the manager answered: {refused}"
    );
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    // The three asks of one answer: where the slice is, the start, and where it is again after that.
    assert_eq!(
        the_asks_before_the_version(&calls),
        3,
        "an answer that is not a path was put again, so the asking spent its span on one answer: {calls:?}"
    );
}

/// The control of a failed start whose reply was lost:
/// the stand-in answers the first ask with no control group,
/// fails the start with the words an in-flight request gives when the manager goes away under it,
/// and answers the ask after it with the path the real manager reports for the slice and no job queued on it.
/// The start in that state really ran,
/// so that path is the route,
/// and the control plays the answer it left behind
/// (the state itself was measured 2026-11-27 in a container:
/// the start ran and the ask after it answered the path).
#[test]
fn a_path_the_ask_after_a_failed_start_reports_is_the_route() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    let real: String = real_systemctl();
    let path: String = the_slice_the_manager_reports(&real);
    if path.is_empty() {
        println!(
            "{NOT_RUN_PREFIX}{}]: {} has no control group on this host, so a stand-in here cannot report the path a lost reply leaves",
            std::thread::current()
                .name()
                .unwrap_or("a_path_the_ask_after_a_failed_start_reports_is_the_route"),
            RouteSettings::default().slice
        );
        return;
    }
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-with-a-lost-start-reply",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nasked=$(wc --lines < '{log}')\nif [ \"$asked\" -eq 1 ]; then\n  exit 0\nfi\nif [ \"$asked\" -eq 2 ]; then\n  echo \"Failed to start app.slice: Transport endpoint is not connected See user logs and 'systemctl --user status app.slice' for details.\" >&2\n  exit 1\nfi\nif [ \"$asked\" -eq 3 ]; then\n  printf 'ControlGroup=%s\\nJob=\\n' '{path}'\n  exit 0\nfi\nexec '{real}' \"$@\"\n",
            log = log.display(),
            path = path,
            real = real
        ),
    );
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        ..RouteSettings::default()
    };
    let wanted: String = settings.slice.clone();

    let route =
        detect_route(&settings).expect("the path an ask after a failed start reports is the route");

    assert_eq!(
        route.slice, wanted,
        "the discovery did not find the slice the settings name"
    );
    assert!(
        route.slice_dir.ends_with(&wanted),
        "the route's directory is not the slice's: {}",
        route.slice_dir.display()
    );
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    // The three asks of that answer: where the slice is, the start whose reply was lost, and the path it reported.
    assert_eq!(
        the_asks_before_the_version(&calls),
        3,
        "the path the ask after a lost reply reported was thrown away, so the discovery refused a route it had: {calls:?}"
    );
}

/// The control of a start that never reached the manager:
/// the stand-in answers the first ask with no control group,
/// fails the start with the words of a transport that is not there,
/// answers the ask after it with no control group too,
/// and hands every ask after that to the real manager,
/// so the asking must be put again rather than ended on the start's words.
#[test]
fn a_start_that_never_reached_the_manager_is_put_again() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-that-cannot-reach-the-manager",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nasked=$(wc --lines < '{log}')\ncase \"$asked\" in\n  1) exit 0 ;;\n  2) echo 'Failed to connect to user scope bus via local transport: Connection refused' >&2; exit 1 ;;\n  3) exit 0 ;;\nesac\nexec '{real}' \"$@\"\n",
            log = log.display(),
            real = real_systemctl()
        ),
    );
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        ..RouteSettings::default()
    };
    let wanted: String = settings.slice.clone();

    let route = detect_route(&settings)
        .expect("a start that never reached the manager is a moment, not the manager's answer");

    assert_eq!(
        route.slice, wanted,
        "the discovery did not find the slice the settings name"
    );
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    // More than the three asks of the attempt that met the moment: the whole question was put again. How many asks the
    // second attempt takes depends on whether the slice has a control group by then, so it is not pinned here.
    assert!(
        the_asks_before_the_version(&calls) > 3,
        "a start that never reached the manager ended the asking, so a moment was read as the manager's refusal: {calls:?}"
    );
}

/// The control of a start that failed and an ask after it that failed too:
/// the stand-in fails the first ask of where the slice is,
/// the start,
/// and the ask after the start,
/// and hands every ask after those to the real manager,
/// so the whole question must be put again.
#[test]
fn a_start_that_failed_and_the_ask_after_it_failing_too_is_put_again() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-that-loses-the-start-and-the-ask-after-it",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nasked=$(wc --lines < '{log}')\ncase \"$asked\" in\n  1) exit 0 ;;\n  2) echo \"Failed to start app.slice: Transport endpoint is not connected See user logs and 'systemctl --user status app.slice' for details.\" >&2; exit 1 ;;\n  3) echo 'Failed to get properties: Transport endpoint is not connected' >&2; exit 1 ;;\nesac\nexec '{real}' \"$@\"\n",
            log = log.display(),
            real = real_systemctl()
        ),
    );
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        ..RouteSettings::default()
    };

    let route = detect_route(&settings)
        .expect("a start and the ask after it failing is a transport, not the manager's answer");

    assert_eq!(
        route.slice, settings.slice,
        "the discovery did not find the slice the settings name"
    );
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    assert!(
        the_asks_before_the_version(&calls) > 3,
        "a failed start followed by a failed ask ended the asking: {calls:?}"
    );
}

/// The control of a slice with a stop job queued:
/// the stand-in answers the first ask with the path the real manager reports for the slice and a job queued on it,
/// answers the start,
/// and hands the ask after the start to the real manager,
/// so the discovery must ask the start through before it takes the path as its route.
#[test]
fn a_stop_job_queued_on_the_slice_is_asked_through_before_the_route_is_taken() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    let real: String = real_systemctl();
    let reported: String = the_slice_the_manager_reports(&real);
    if reported.is_empty() {
        println!(
            "{NOT_RUN_PREFIX}{}]: app.slice has no control group on this host, so a stand-in here cannot plant a slice that holds a path and a queued job at once",
            std::thread::current().name().unwrap_or(
                "a_stop_job_queued_on_the_slice_is_asked_through_before_the_route_is_taken"
            )
        );
        return;
    }
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-with-a-stop-job-queued",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nasked=$(wc --lines < '{log}')\ncase \"$asked\" in\n  1) printf 'ControlGroup=%s\\nJob=42\\n' '{reported}'; exit 0 ;;\n  2) exit 0 ;;\nesac\nexec '{real}' \"$@\"\n",
            log = log.display(),
            reported = reported,
            real = real
        ),
    );
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        ..RouteSettings::default()
    };
    let wanted: String = settings.slice.clone();

    let route = detect_route(&settings)
        .expect("a slice with a stop job queued is a route the call waits out");

    assert_eq!(
        route.slice, wanted,
        "the discovery did not find the slice the settings name"
    );
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    let asked: Vec<&str> = the_asks(&calls);
    assert_eq!(
        asked.len(),
        3,
        "a slice with a job queued was taken as the route without asking the start through: {calls:?}"
    );
    assert!(
        asked[1].contains("--user start app.slice"),
        "the discovery did not ask the start through a slice that has a job queued: {calls:?}"
    );
}

/// The control of a start that spent its bound and left a job on the slice:
/// the stand-in answers the first ask with no control group,
/// makes the start spend the bound it is given,
/// and answers the ask after that start with the path the real manager reports and a job queued on it.
/// The path beside that job is the stop the start was waiting out,
/// so the discovery must refuse rather than plan a scope the launcher would wait for,
/// and the refusal names the program and the bound
/// (the state itself was measured 2026-11-27:
/// a slice held by a stop of 30 s took 29.8 s to 29.9 s of a call,
/// under `doc/the-route-question-that-is-asked-again-when-one-ask-fails.md`).
#[test]
fn a_start_that_spent_its_bound_leaves_no_route_beside_the_job_it_left_queued() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    let real: String = real_systemctl();
    let reported: String = the_slice_the_manager_reports(&real);
    if reported.is_empty() {
        println!(
            "{NOT_RUN_PREFIX}{}]: {} has no control group on this host, so a stand-in here cannot report the path a job stands beside",
            std::thread::current().name().unwrap_or(
                "a_start_that_spent_its_bound_leaves_no_route_beside_the_job_it_left_queued"
            ),
            RouteSettings::default().slice
        );
        return;
    }
    // The bound of this control is short, so the start spends it in a moment and a discovery that took the path would say so
    // by answering at once instead of by refusing.
    let bound: Duration = Duration::from_millis(300);
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-whose-start-spends-the-bound",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nasked=$(wc --lines < '{log}')\ncase \"$asked\" in\n  1) exit 0 ;;\n  2) exec sleep 600 ;;\n  3) printf 'ControlGroup=%s\\nJob=42\\n' '{reported}'; exit 0 ;;\nesac\nexec '{real}' \"$@\"\n",
            log = log.display(),
            reported = reported,
            real = real
        ),
    );
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        discovery_bound: bound,
        ..RouteSettings::default()
    };

    let refused = detect_route(&settings)
        .expect_err("the path beside the job a spent start left is not the route");

    assert!(
        refused.stops_the_call,
        "the refusal of a start that spent its bound is not one that stops the call: {refused}"
    );
    assert!(
        refused.to_string().contains("cannot start app.slice")
            && refused.to_string().contains("did not answer within 300ms"),
        "the refusal does not name the program and the bound: {refused}"
    );
    assert!(
        refused.to_string().contains("job"),
        "the refusal does not say that a job stands on the slice: {refused}"
    );
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    let asked: Vec<&str> = calls.lines().collect();
    // The three asks of that answer: where the slice is, the start that spent its bound, and the path beside the job.
    assert_eq!(
        asked.len(),
        3,
        "the discovery asked more than the answer that refused it: {calls:?}"
    );
}

/// The control of a start that lost its client before its bound and left the job it queued (Medium 1 of the alpha.19 read):
/// the stand-in answers the first ask with no control group,
/// fails the start with the words an in-flight request gives when the manager goes away under it,
/// and answers the ask after that start with the slice's path and a job queued on it.
/// The start reached the manager,
/// so the job it queued is the one the ask after it reports,
/// and the path beside that job is no more a route than the path beside a spent start's job:
/// a scope made there waits for that job with no bound of this tool's,
/// which is the wait the refusal exists to end.
/// Why it is a control and not a comment:
/// the refusal is asked where the start did not succeed at all,
/// so an edit that kept it for a start that spent its bound alone reddens here and nowhere else
/// (a same-vendor second read of `0.1.5-alpha.19` named that edit,
/// E1 of Low 4,
/// 2026-11-28).
/// The lost reply is the state the asking again was written for,
/// and its words are the container capture the list of transports holds.
#[test]
fn a_start_that_lost_its_client_before_its_bound_leaves_no_route_beside_the_job_it_left_queued() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    let real: String = real_systemctl();
    let reported: String = the_slice_the_manager_reports(&real);
    if reported.is_empty() {
        println!(
            "{NOT_RUN_PREFIX}{}]: {} has no control group on this host, so a stand-in here cannot report the path a job stands beside",
            std::thread::current().name().unwrap_or(
                "a_start_that_lost_its_client_before_its_bound_leaves_no_route_beside_the_job_it_left_queued"
            ),
            RouteSettings::default().slice
        );
        return;
    }
    // What:     `program` is the stand-in: the first ask answers no control group, the start loses its client at once, and the ask
    //           after it answers the slice's path with a job queued on it.
    // Why:      That is the state a reexec leaves in the middle of a start: the manager keeps the job the request made, and the
    //           program's words name a transport rather than answering about the slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = aProgram(dir, 'systemctl-whose-start-loses-its-client', `...`)
    // ```
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-whose-start-loses-its-client",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nasked=$(wc --lines < '{log}')\ncase \"$asked\" in\n  1) exit 0 ;;\n  2) echo \"Failed to start app.slice: Transport endpoint is not connected See user logs and 'systemctl --user status app.slice' for details.\" >&2; exit 1 ;;\n  3) printf 'ControlGroup=%s\\nJob=42\\n' '{reported}'; exit 0 ;;\nesac\nexec '{real}' \"$@\"\n",
            log = log.display(),
            reported = reported,
            real = real
        ),
    );
    // The settings of this control, asking through the stand-in under the ordinary bound.
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        ..RouteSettings::default()
    };

    // What:     `refused` is the discovery's refusal, which a path beside the job this start left must be.
    // Why:      An answer here would be a route the scope launcher waits out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let refused: GroupUnavailable
    // try { detectRoute(settings); throw new Error('the path beside the job was taken') } catch (error) { refused = error }
    // ```
    let refused = detect_route(&settings)
        .expect_err("the path beside the job a start that lost its client left is not the route");

    assert!(
        refused.stops_the_call,
        "the refusal of a start that lost its client beside its own queued job is not one that stops the call: {refused}"
    );
    assert!(
        refused.to_string().contains("cannot start app.slice")
            && refused.to_string().contains("Transport endpoint is not connected"),
        "the refusal does not carry the start's own words: {refused}"
    );
    assert!(
        refused.to_string().contains("job"),
        "the refusal does not say that a job stands on the slice: {refused}"
    );
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    // The three asks of that answer: where the slice is, the start that lost its client, and the path beside the job.
    assert_eq!(
        the_asks_before_the_version(&calls),
        3,
        "the discovery asked more than the answer that refused it: {calls:?}"
    );
}

/// The control of a start that spent its bound beside no job at all:
/// the stand-in answers the first ask with no control group,
/// makes the start spend the bound it is given,
/// and answers the ask after that start with the slice's path and an empty `Job=` line.
/// Nothing is queued on the slice,
/// so there is nothing for a scope launcher to wait for,
/// and the path is the route.
/// Why it is a control and not a comment:
/// no control answered a spent start with a path and no job before 2026-11-28,
/// so an edit that refused the path of any failed start reddened no test (E2 of Low 4,
/// a same-vendor second read of `0.1.5-alpha.19`).
#[test]
fn a_path_beside_no_job_after_a_start_that_spent_its_bound_is_the_route() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    let real: String = real_systemctl();
    let reported: String = the_slice_the_manager_reports(&real);
    if reported.is_empty() {
        println!(
            "{NOT_RUN_PREFIX}{}]: {} has no control group on this host, so a stand-in here cannot report the path an empty job line stands beside",
            std::thread::current().name().unwrap_or(
                "a_path_beside_no_job_after_a_start_that_spent_its_bound_is_the_route"
            ),
            RouteSettings::default().slice
        );
        return;
    }
    // The bound of this control is short, so the start spends it in a moment.
    let bound: Duration = Duration::from_millis(300);
    // What:     `program` is the stand-in: the first ask answers no control group, the start runs until it is killed, and the ask
    //           after it answers the slice's path and no job.
    // Why:      A job that ended inside the bound is the one state where a path after a failed start is still a route.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = aProgram(dir, 'systemctl-whose-start-spends-the-bound-and-leaves-no-job', `...`)
    // ```
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-whose-start-spends-the-bound-and-leaves-no-job",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nasked=$(wc --lines < '{log}')\ncase \"$asked\" in\n  1) exit 0 ;;\n  2) exec sleep 600 ;;\n  3) printf 'ControlGroup=%s\\nJob=\\n' '{reported}'; exit 0 ;;\nesac\nexec '{real}' \"$@\"\n",
            log = log.display(),
            reported = reported,
            real = real
        ),
    );
    // The settings of this control, asking through the stand-in under that bound.
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        discovery_bound: bound,
        ..RouteSettings::default()
    };
    let wanted: String = settings.slice.clone();

    // What:     `route` is the discovery's answer, which a path beside no job must be.
    // Why:      A refusal here would refuse a slice nothing stands on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const route = detectRoute(settings)
    // ```
    let route = detect_route(&settings)
        .expect("a path beside no job, after a start that spent its bound, is the route");

    assert_eq!(
        route.slice, wanted,
        "the discovery did not find the slice the settings name"
    );
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    // The three asks of that answer: where the slice is, the start that spent its bound, and the path beside no job.
    assert_eq!(
        the_asks_before_the_version(&calls),
        3,
        "the discovery asked more than the answer it took as the route: {calls:?}"
    );
}

/// The control of a start that spent the bound the ask gave it:
/// the stand-in answers the first ask with no control group,
/// runs past the bound the discovery gave it so that only the bound ends it,
/// and answers the ask after it with no control group too.
/// The asking must end there,
/// because a manager that answered nothing inside its bound is what a host without one looks like,
/// and four more attempts would spend four more bounds.
/// Why it is a control and not a comment:
/// no control made a start spend its bound before 2026-11-28
/// (the bound controls asked `show` only),
/// so making `spent` false in `ask_once` left the whole suite green
/// (a same-vendor second read of `0.1.5-alpha.18`).
#[test]
fn a_start_that_spent_its_bound_is_not_put_again() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    // What:     `program` is the stand-in: the first ask of where the slice is answers nothing, the start runs until it is killed, and
    //           the ask after it answers nothing as well.
    // Why:      Only the bound ends a start like that, and the third ask is the answer the discovery reads after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = aProgram(dir, 'systemctl-whose-start-never-answers', `...`)
    // ```
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-whose-start-never-answers",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nasked=$(wc --lines < '{log}')\ncase \"$asked\" in\n  1) exit 0 ;;\n  2) exec sleep 600 ;;\nesac\nexit 0\n",
            log = log.display()
        ),
    );
    // The bound of this control is short, so a discovery that asked again would be seen in the count and in the clock.
    let bound: Duration = Duration::from_millis(300);
    // The settings of this control, asking through the stand-in under that bound.
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        discovery_bound: bound,
        ..RouteSettings::default()
    };

    // What:     `refused` is the discovery's failure, which a start that never answered inside its bound must be.
    // Why:      An answer would mean the start was not the one this control staged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let refused: string
    // try { detectRoute(settings); throw new Error('the start answered') } catch (error) { refused = String(error) }
    // ```
    let refused = detect_route(&settings)
        .expect_err("a start that answered nothing inside its bound is a missing capability");
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    // The three asks of one attempt: where the slice is, the start that spent the bound, and the ask after it.
    assert_eq!(
        the_asks_before_the_version(&calls),
        3,
        "a start that spent its bound was put again, so the asking spent four more bounds on one program: {calls:?}"
    );
    assert!(
        refused.to_string().contains("did not answer within"),
        "the refusal does not name the bound the start spent: {refused}"
    );
}

/// The control of a start that spent its bound whose ask after it failed at once:
/// the stand-in answers the first ask with no control group,
/// runs the start past the bound the discovery gave it,
/// and fails the ask after that start at once with a transport's words.
/// The asking must end there rather than be put again,
/// because the start spent its bound and no second attempt can wait it out any better;
/// so the whole discovery is three asks,
/// and the refusal is the start's own words.
/// Why it is a control and not a comment:
/// no stand-in made a start spend its bound and the ask after it fail before 2026-11-28,
/// so an edit that put that question again reddened no test (E7 of Low 4,
/// a same-vendor second read of `0.1.5-alpha.19`).
#[test]
fn a_start_that_spent_its_bound_and_the_ask_after_it_failing_is_not_put_again() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    // What:     `program` is the stand-in: the first ask answers no control group, the start runs until it is killed, and every ask
    //           after it fails at once.
    // Why:      The third ask's own failure is what the `!spent &&` of the failed ask's answer turns on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = aProgram(dir, 'systemctl-whose-start-spends-the-bound-and-then-refuses', `...`)
    // ```
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-whose-start-spends-the-bound-and-then-refuses",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nasked=$(wc --lines < '{log}')\ncase \"$asked\" in\n  1) exit 0 ;;\n  2) exec sleep 600 ;;\nesac\necho 'Failed to get properties: Transport endpoint is not connected' >&2\nexit 1\n",
            log = log.display()
        ),
    );
    // The bound of this control is short, so a discovery that asked again would be seen in the count.
    let bound: Duration = Duration::from_millis(300);
    // The settings of this control, asking through the stand-in under that bound.
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        discovery_bound: bound,
        ..RouteSettings::default()
    };

    // What:     `refused` is the discovery's failure, which a start that spent its bound must be.
    // Why:      An answer would mean the start was not the one this control staged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let refused: GroupUnavailable
    // try { detectRoute(settings); throw new Error('the start answered') } catch (error) { refused = error }
    // ```
    let refused = detect_route(&settings)
        .expect_err("a start that spent its bound is a missing capability, whatever the ask after it said");
    assert!(
        !refused.stops_the_call,
        "a start that spent its bound beside no job takes the weaker path rather than stopping the call: {refused}"
    );
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    // The three asks of one attempt: where the slice is, the start that spent the bound, and the ask after it.
    assert_eq!(
        the_asks_before_the_version(&calls),
        3,
        "the question was put again after a start that spent its bound, so the span was spent four more times on one program: {calls:?}"
    );
}

/// The control of a path the manager reports beside a job queued on the slice,
/// after a start that succeeded:
/// the stand-in answers the first ask with no control group,
/// answers the start,
/// and answers the ask after it with the slice's path and a job queued on it.
/// The path is the route,
/// which is what the code does where the start ended inside its bound:
/// a scope made in the slice while that job stands is refused as destructive,
/// so the call that takes the path fails later,
/// and whether that should be a refusal here instead is open
/// (`doc/the-route-question-that-is-asked-again-when-one-ask-fails.md`,
/// the Open list).
/// The refusal that stands beside it
/// (`a_start_that_spent_its_bound_leaves_no_route_beside_the_job_it_left_queued`,
/// and,
/// for a start that lost its client before its bound,
/// `a_start_that_lost_its_client_before_its_bound_leaves_no_route_beside_the_job_it_left_queued`)
/// is asked in the failed-start branch,
/// so the two controls hold the two sides of that question:
/// a start that ran answers a path,
/// and a start that did not succeed beside a job answers a refusal.
/// Why it is a control and not a comment:
/// the only control of that final ask before 2026-11-28 got its answer from the real manager with no job,
/// so an edit that refused a path beside a job there stayed green
/// (a same-vendor second read of `0.1.5-alpha.18`).
#[test]
fn a_path_beside_a_job_after_a_successful_start_is_taken_as_the_route() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let log: PathBuf = directory.path().join("calls");
    let real: String = real_systemctl();
    let reported: String = the_slice_the_manager_reports(&real);
    if reported.is_empty() {
        println!(
            "{NOT_RUN_PREFIX}{}]: {} has no control group on this host, so a stand-in here cannot report the path a successful start leaves",
            std::thread::current().name().unwrap_or(
                "a_path_beside_a_job_after_a_successful_start_is_taken_as_the_route"
            ),
            RouteSettings::default().slice
        );
        return;
    }
    // What:     `program` is the stand-in: the first ask answers no control group, the start answers, and the ask after it answers the
    //           slice's path with a job queued on it.
    // Why:      That is the shape a stop of the slice looks like when it lands in the milliseconds between the start's return and
    //           the last ask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = aProgram(dir, 'systemctl-with-a-stop-job-queued-after-the-start', `...`)
    // ```
    let program: PathBuf = a_program(
        directory.path(),
        "systemctl-with-a-stop-job-queued-after-the-start",
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nasked=$(wc --lines < '{log}')\ncase \"$asked\" in\n  1) exit 0 ;;\n  2) exit 0 ;;\n  3) printf 'ControlGroup=%s\\nJob=42\\n' '{reported}'; exit 0 ;;\nesac\nexec '{real}' \"$@\"\n",
            log = log.display(),
            reported = reported,
            real = real
        ),
    );
    // The settings of this control, asking through the stand-in.
    let settings: RouteSettings = RouteSettings {
        systemctl: program.display().to_string(),
        ..RouteSettings::default()
    };
    let wanted: String = settings.slice.clone();

    let route = detect_route(&settings)
        .expect("a path the manager reports beside a job, after a start that ran, is the route");

    assert_eq!(
        route.slice, wanted,
        "the discovery did not find the slice the settings name"
    );
    let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
    let asked: Vec<&str> = the_asks(&calls);
    assert_eq!(
        asked.len(),
        3,
        "the path a successful start's last ask reported beside a job was not taken as the route: {calls:?}"
    );
    assert!(
        asked[1].contains("--user start app.slice"),
        "the discovery did not start the slice the first ask reported no control group for: {calls:?}"
    );
}

/// The control of an answer about another unit:
/// the stand-in answers the ask of where the slice is with the control group of a group other than the slice,
/// and hands the start to the real manager,
/// so the discovery must refuse rather than plan a scope under a group it was not told about.
/// Both answers are the ones a same-vendor second read of `0.1.5-alpha.18` staged on 2026-11-28:
/// `/system.slice` (a group of the host's own system manager) and `/init.scope` (a unit of this account's manager that is not
/// its slice),
/// each of which that release accepted as the route.
/// The stand-in is a stand-in:
/// the answers are paths this host really has,
/// and no claim about a real manager rests on it here.
#[test]
fn an_answer_about_a_group_that_is_not_the_slice_is_no_route() {
    this_test_needs_a_delegated_scope();
    let real: String = real_systemctl();
    for another_group in ["/system.slice", "/init.scope"] {
        let directory = scratch();
        let log: PathBuf = directory.path().join("calls");
        let program: PathBuf = a_program(
            directory.path(),
            "systemctl-answering-about-another-group",
            &format!(
                "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\ncase \" $* \" in\n  *\"--property=Version\"*) printf 'Version={version}\\n'; exit 0 ;;\n  *\" show \"*) printf 'ControlGroup=%s\\nJob=\\n' '{another_group}'; exit 0 ;;\nesac\nexec '{real}' \"$@\"\n",
                log = log.display(),
                another_group = another_group,
                real = real,
                // What: the manager's version this stand-in states; only the group its other answer names is under test.
                // Why: the version question is asked before the group's name is judged, so a stand-in that answered it with
                //  a group would be refused for a reason this control is not about.
                version = crate::control_group_route_manager_version::FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE
            ),
        );
        let settings: RouteSettings = RouteSettings {
            systemctl: program.display().to_string(),
            ..RouteSettings::default()
        };

        let refused = detect_route(&settings).expect_err(
            "a control group of another name than the slice's is not the slice's route",
        );

        assert!(
            refused.to_string().contains(another_group),
            "{another_group}: the refusal does not name the group the manager reported: {refused}"
        );
        assert!(
            refused.to_string().contains("not"),
            "{another_group}: the refusal does not say what is wrong with the answer: {refused}"
        );
        let calls: String = fs::read_to_string(&log).expect("the stand-in's log");
        // One ask is the whole answer: a group of another name is no route, and no start is made under it.
        assert_eq!(
            the_asks_before_the_version(&calls),
            1,
            "{another_group}: the discovery went on asking and starting through an answer that names another group: {calls:?}"
        );
    }
}

/// The control of the reading of a reported group's name:
/// the name of the unit is the last component of the control group the manager reports,
/// so an answer that carries it only as the end of a longer component,
/// or only somewhere on the way,
/// is an answer about another unit.
/// Why it is a control and not a comment:
/// `names_the_slice` was read by one control with two planted answers before 2026-11-28,
/// so a reading that compared the whole answer for the name,
/// or took any answer containing it,
/// stayed green (E5 of Low 4,
/// a same-vendor second read of `0.1.5-alpha.19`).
/// The paths are built from the slice the ordinary settings name,
/// so a change to that name moves them with it.
#[test]
fn a_reported_group_is_the_slice_only_where_its_last_component_is_the_slice_s_name() {
    // The slice the ordinary settings ask about, which is the name a reported group must end with.
    let slice: String = RouteSettings::default().slice;
    // What:     `cases` holds one answer of the manager, and whether that answer is the slice's own control group.
    // Why:      A trailing slash, a component that merely ends with the name, a name that only appears on the way, the root group
    //           and another unit's group are the shapes the last-component reading has to tell apart,
    //           and they are laid out together so a reader sees every branch in one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases: [string, boolean][] = [...]
    // ```
    let cases: [(String, bool); 6] = [
        (
            format!("/user.slice/user-1000.slice/user@1000.service/{slice}"),
            true,
        ),
        (
            format!("/user.slice/user-1000.slice/user@1000.service/{slice}/"),
            true,
        ),
        (
            format!("/user.slice/user-1000.slice/user@1000.service/my-{slice}"),
            false,
        ),
        (
            format!("/user.slice/user-1000.slice/user@1000.service/{slice}.backup"),
            false,
        ),
        ("/".to_string(), false),
        ("/system.slice".to_string(), false),
    ];
    for (reported, wanted) in cases {
        // What:     `named` is that answer read by the check under control.
        // Why:      The whole check is this one comparison, and every caller of it turns on the bool.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const named = namesTheSlice(reported, slice)
        // ```
        let named: bool = super::names_the_slice(&reported, &slice);
        assert_eq!(
            named, wanted,
            "the answer {reported:?} was read as {} own control group, where this control expects it {}",
            if named { "the slice's" } else { "another unit's" },
            if wanted { "to be" } else { "not to be" }
        );
    }
}
