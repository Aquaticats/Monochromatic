//! What:
//!  Self-exclusion and recursion-prevention controls through the built executable.
//! Why:
//!  The wrapper is installed as `git` ahead of real Git.
//!  It must never forward to itself,
//!  to a link to itself,
//!  to a copy of itself earlier or later on PATH,
//!  or to the TypeScript wrapper's launcher,
//!  and it must stop instead of looping when a different wrapper build is all that PATH offers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(run(join(fixture, 'bin/git'), ['--version'], { PATH: wrappersThenGit }).stdout).toBe(gitVersionLine());
//! // expect(run(join(fixture, 'bin/git'), ['--version'], { PATH: wrappersThenGit }).stderr).toBe(banner);
//! ```

use super::support::{
    bounded,
    bounded_for,
    link_real_git,
};
/// What:
///  `crate::supervisor` is the hang guard of the binary tests:
///  the limits it judges a command by (`Limits`),
///  and the shared limits themselves (`SHARED`),
///  whose window and backstop this control keeps and whose processor budget it replaces.
/// Why:
///   The processor budget of the shared limits is sized for one Git command's work,
///  and one start of this control's wrapper reads more than that figure allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Limits, SHARED } from './binary_supervisor.ts';
/// ```
use crate::supervisor_limits::{
    Limits,
    SHARED,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::support_fixture_directories::{
    copy_executable,
    fixture,
    remove,
};
/// Import the shared fixtures and bounded process helpers.
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::direct;
use crate::support_observation::{
    Observed,
    TIMED_OUT_SIGNAL,
    observe,
    observe_under,
};
use crate::support_program_names_and_time_bound::{
    REAL_GIT,
    TIME_BOUND_SECONDS,
};
/// The crate's command wait that keeps a ceiling.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::process::ExitStatusExt;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  The processor time one start of this control's wrapper may use,
///  thirty seconds.
/// Why:
///  A start here makes the wrapper's self-exclusion read its own image once for every PATH candidate
///  whose bytes could be a copy of it,
///  and the seven forms of the wrapper this control plants put four such candidates on PATH,
///  so one start as `copy-early/git` or `copy-late/git` reads its own 161,674,320-byte image eight times,
///  1,293,394,560 bytes,
///  before it can answer.
///  Measured on 2026-11-27 on this host at load average 79.6 on ten threads:
///  one such start used 0.72 s of processor time inside its reads and 1.0 s in all,
///  and the same command through the real Git in that fixture 0.002 s.
///  Issue 6547 records the same start using 10.0 s of processor time on the loaded host of 2026-11-26,
///  where the shared processor budget of ten seconds ended it and reported a loop.
///  Thirty seconds is three times the slowest figure on record,
///  and a start that really loops through the copies is still ended by it.
const SELF_EXCLUSION_CPU_BUDGET: Duration = Duration::from_secs(30);

/// The bound the self-executing `git` this file plants is given by its own command line,
/// in seconds.
/// Why one second:
///  the value is the relation this control proves and not a figure of the host:
///  the command's own `timeout` word is this constant,
///  so a command that really forwards to itself is ended by it while a real one finishes in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOPING_BOUND_SECONDS = '1';
/// ```
const LOOPING_BOUND_SECONDS: &str = "1";

/// How many times the command's own bound this control's wait takes,
/// so the inner `timeout` answers first.
/// Why thirty:
///  the rule the package states for a control's own window is that it is a multiple of the bound the code owes
///  (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
/// "Every wait has a deadline",
///  which sizes one such window at thirty times its command's own bound),
///  so a host that wakes this control's thread late spends this window and never the command's promise.
///  A wait of exactly the command's own second raced it and lost on the rented machine:
/// it answered its own `TimedOut` instead of the status the control reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOPING_CEILING_MULTIPLE = 30;
/// ```
const LOOPING_CEILING_MULTIPLE: u32 = 30;

/// What:
///  The limits this control states for each start it observes:
///  the window the shared limits give a command to show movement,
///  the shared ten-minute backstop,
///  and the processor budget above.
/// Why:
///  A window sized from a quiet host ends a start this control's own work makes slow,
///  and a figure sized from what one start reads does not (issue 6547).
///  The command is still watched,
///  and still ended by the monitor,
///  with this control's figures.
const SELF_EXCLUSION: Limits = Limits {
    no_progress: SHARED.no_progress,
    cpu_budget: SELF_EXCLUSION_CPU_BUDGET,
    backstop: SHARED.backstop,
};

/// Join fixture-relative directories (and absolute ones) into one PATH value.
fn path_of(
    fixture: &Fixture,
    entries: &[&str],
) -> OsString {
    let mut path: OsString = OsString::new();
    for entry in entries {
        if !path.is_empty() {
            path.push(":");
        }
        if entry.starts_with('/') {
            path.push(entry);
        } else {
            path.push(fixture.root.join(entry));
        }
    }
    return path;
}

/// The line the Git under test prints for `--version`,
///  which is the first line the wrapper passes on.
///  The query runs under `bound` seconds,
///  so a Git that never answers ends this control with a verdict that names the query and the bound.
fn git_version_line(
    fixture: &Fixture,
    program: &Path,
    bound: &str,
) -> String {
    let observed: Observed = observe(
        bounded_for(fixture, program, OsStr::new("/usr/bin:/bin"), bound).arg("--version"),
        b"",
    );
    // `observe` answers the bound itself, naming the whole command line (the bound among its words) and the directory.
    assert_eq!(
        observed.code,
        Some(0),
        "the `git --version` query failed: {:?}",
        String::from_utf8_lossy(&observed.stderr)
    );
    return String::from_utf8(observed.stdout).expect("Git's version line is text");
}

/// Assert that standard output is the Git under test's own version line and standard error is exactly one banner line.
fn assert_banner_follows_git_line(
    fixture: &Fixture,
    observed: &Observed,
) {
    let stdout: String = String::from_utf8_lossy(&observed.stdout).into_owned();
    let version: String = git_version_line(fixture, Path::new(REAL_GIT), TIME_BOUND_SECONDS);
    assert_eq!(
        stdout, version,
        "Git's standard output must be the version line alone"
    );
    let text: String = String::from_utf8_lossy(&observed.stderr).into_owned();
    assert!(
        text.starts_with(concat!(
            "monochromatic-git-policy-cli ",
            env!("CARGO_PKG_VERSION"),
            ", shadowing git at /"
        )),
        "{text}"
    );
    assert_eq!(text.matches('\n').count(), 1, "{text}");
    assert!(text.ends_with('\n'), "{text}");
}

/// A Git that never answers ends the version query at its bound,
///  and the verdict names the query and the bound:
/// the shared wait says the bound ended the command (`binary_support_observation_bound.rs`,
/// `Answer::refuse_a_second_ending`),
/// lists the whole command line,
///  which carries the bound (`1`) and the query (`--version`),
/// and names the directory it ran in.
///  The script sleeps five seconds,
/// past the bound of one,
/// so the control against a query without a bound fails with a verdict of its own instead of hanging.
#[test]
fn a_version_query_that_never_answers_ends_at_its_bound() {
    let fixture: Fixture = fixture("version-query-bound");
    let hanging: PathBuf = fixture.root.join("hanging-git");
    executable(hanging.as_path(), b"#!/bin/sh\nsleep 5\n");
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return git_version_line(&fixture, hanging.as_path(), "1");
    }));
    let payload = caught.expect_err("the bound must end the query");
    let message: String = match payload.downcast_ref::<String>() {
        Some(text) => text.clone(),
        None => String::from("<the verdict was not text>"),
    };
    // The wait that says the bound ended the command words that ending itself, so the verdict names the bound in
    //  the wait's own sentence (`1s wall-clock bound`) rather than in a quoted argument list: the sentence that read
    //  "the command hit its wall-clock bound" over `{:?}` of the arguments was the shared wait's before
    //  `binary_support_observation_bound.rs` kept the bound and the ending itself. Both the wait of `main` before it
    //  and the wait after it carry these three, which is what this control states.
    assert!(message.contains("wall-clock bound"), "{message}");
    assert!(message.contains("--version"), "{message}");
    assert!(message.contains("1s wall-clock bound"), "{message}");
    remove(&fixture);
}

/// Place every form of "this wrapper" in the fixture:
///  hard link,
///  byte copies,
///  link chains.
fn plant_wrapper_forms(fixture: &Fixture) {
    for directory in ["hard", "copy-early", "copy-late", "chain", "nested"] {
        std::fs::create_dir(fixture.root.join(directory)).expect("directory");
    }
    std::fs::hard_link(&fixture.wrapper, fixture.root.join("hard/git")).expect("hard link");
    // Copies are made by a child process so no control can inherit them open for writing.
    copy_executable(
        fixture.wrapper.as_path(),
        fixture.root.join("copy-early/git").as_path(),
    );
    copy_executable(
        fixture.wrapper.as_path(),
        fixture.root.join("copy-late/git").as_path(),
    );
    // A link to the link: two hops to the same file.
    std::os::unix::fs::symlink(fixture.root.join("bin/git"), fixture.root.join("chain/git"))
        .expect("chained link");
    // A directory link: the same `bin` directory under another name.
    std::os::unix::fs::symlink(
        fixture.root.join("bin"),
        fixture.root.join("nested/bin-link"),
    )
    .expect("directory link");
}

/// The bound itself detects a forwarding loop:
///  a self-executing `git` is killed and reported.
#[test]
fn time_bound_detects_a_forwarding_loop() {
    let fixture: Fixture = fixture("loop-control");
    std::fs::create_dir(fixture.root.join("loop")).expect("directory");
    let looping: PathBuf = fixture.root.join("loop/git");
    executable(looping.as_path(), b"#!/bin/sh\nexec \"$0\" \"$@\"\n");
    // One second is ample to prove the bound fires; real commands finish in milliseconds.
    // What: the bounded command, built here so the wait below can take it.
    // Why:  `output_of_within_bound` waits for the command it is handed,
    //  and the command's own `timeout` line keeps the same second this wait does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = boundedFor(fixture, looping, pathOf(fixture, ['loop']), '1').arg('--version');
    // ```
    let mut command: std::process::Command = bounded_for(
        &fixture,
        looping.as_path(),
        path_of(&fixture, &["loop"]).as_os_str(),
        LOOPING_BOUND_SECONDS,
    );
    command.arg("--version");
    // What: this control's own wait, which is the command's own bound times `LOOPING_CEILING_MULTIPLE`.
    // Why:  a wait of exactly the command's bound raced the inner `timeout` and answered first on the rented machine,
    //  so the control's window is the multiple the package's own rule states.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = Number(LOOPING_BOUND_SECONDS) * LOOPING_CEILING_MULTIPLE * 1000;
    // ```
    let bound: Duration = Duration::from_secs(
        LOOPING_BOUND_SECONDS
            .parse()
            .expect("the loop's bound is a count of seconds"),
    ) * LOOPING_CEILING_MULTIPLE;
    // What: `output_of_within_bound` waits for the bounded command and ends it at `bound`.
    // Why:  `.status()` waits with no end, and the loop this control plants is exactly the command
    //  that would otherwise hold the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = outputOfWithinBound(command, bound);
    // ```
    let ended: std::process::Output =
        output_of_within_bound(&mut command, bound).expect("the bounded loop answers");
    // What: the status the bounded command ended with.
    // Why:  the control's claim is about the signal that came back, not about the bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = ended.status;
    // ```
    let status: std::process::ExitStatus = ended.status;
    assert_eq!(
        status.signal(),
        Some(TIMED_OUT_SIGNAL),
        "a forwarding loop must be killed at the bound"
    );
    remove(&fixture);
}

/// Whichever wrapper form is started,
///  with wrapper forms before and after real Git on PATH (repeated,
///  relative,
///  linked and copied),
///  exactly real Git answers.
#[test]
fn wrapper_never_selects_itself_or_a_copy_of_itself() {
    let fixture: Fixture = fixture("self-exclusion");
    plant_wrapper_forms(&fixture);
    link_real_git(&fixture);
    let expected: Observed = observe(
        direct(&fixture).args(["rev-parse", "--sq-quote", "reached real git"]),
        b"",
    );
    assert_eq!(expected.code, Some(0));
    assert!(expected.stdout.ends_with(b"reached real git'\n"));
    let path: OsString = path_of(
        &fixture,
        &[
            "bin",
            "bin",
            "chain",
            "hard",
            "copy-early",
            "nested/bin-link",
            "missing",
            "real",
            "copy-late",
            "bin",
        ],
    );
    for started in [
        "bin/git",
        "chain/git",
        "hard/git",
        "copy-early/git",
        "copy-late/git",
        "nested/bin-link/git",
        "wrapper/monochromatic-git-policy-cli",
    ] {
        // What: one start under the limits this control states for it, `bounded` giving the command its
        //       own `timeout` and the shared ten-minute backstop.
        // Why:  the monitor watches this start with the budget above, so a loaded host's slower reads of the
        //       copies are not reported as a loop.
        let observed: Observed = observe_under(
            bounded(
                &fixture,
                fixture.root.join(started).as_path(),
                path.as_os_str(),
            )
            .args(["rev-parse", "--sq-quote", "reached real git"]),
            b"",
            SELF_EXCLUSION,
        );
        assert_eq!(observed, expected, "{started}");
    }
    // A relative PATH entry naming the wrapper's own directory is excluded the same way.
    let relative: Observed = observe(
        bounded(
            &fixture,
            fixture.root.join("bin/git").as_path(),
            OsString::from("bin:copy-early::real").as_os_str(),
        )
        .arg("--version"),
        b"",
    );
    assert_banner_follows_git_line(&fixture, &relative);
    assert_eq!(relative.code, Some(0));
    remove(&fixture);
}

/// With only wrapper forms on PATH nothing is forwarded:
///  a diagnostic and exit status 2.
#[test]
fn only_wrappers_on_path_is_a_reported_failure() {
    let fixture: Fixture = fixture("no-real-git");
    plant_wrapper_forms(&fixture);
    let observed: Observed = observe(
        bounded(
            &fixture,
            fixture.root.join("bin/git").as_path(),
            path_of(&fixture, &["bin", "hard", "copy-early", "chain", "missing"]).as_os_str(),
        )
        .arg("--version"),
        b"",
    );
    let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    assert_eq!(observed.code, Some(2), "{text}");
    assert!(observed.stdout.is_empty());
    // The head keeps the counts; every candidate follows with its verdict, and the fix names the PATH.
    assert!(
        text.starts_with(
            "monochromatic-git-policy-cli: Could not find a real Git executable after examining 5 PATH candidates and skipping 4 monochromatic-git-policy-cli wrappers, \
             so no Git command was run. PATH is "
        ),
        "{text}"
    );
    for form in ["bin", "hard", "copy-early", "chain"] {
        assert!(
            text.contains(
                fixture
                    .root
                    .join(form)
                    .join("git")
                    .to_string_lossy()
                    .as_ref()
            ),
            "{form}: {text}"
        );
    }
    assert!(text.contains("To fix it, install Git"), "{text}");
    remove(&fixture);
}

/// A launcher script of the TypeScript wrapper ahead of real Git is skipped,
///  never executed.
#[test]
fn typescript_wrapper_launcher_is_skipped() {
    let fixture: Fixture = fixture("typescript-shim");
    link_real_git(&fixture);
    std::fs::create_dir(fixture.root.join("shim")).expect("directory");
    executable(
        fixture.root.join("shim/git").as_path(),
        b"#!/bin/sh\n# node_modules/@monochromatic-dev/git-policy-cli/dist/final/node/index.mjs\ntouch \"$(dirname \"$0\")/executed\"\nexit 99\n",
    );
    let observed: Observed = observe(
        bounded(
            &fixture,
            fixture.root.join("bin/git").as_path(),
            path_of(&fixture, &["bin", "shim", "real"]).as_os_str(),
        )
        .arg("--version"),
        b"",
    );
    assert_banner_follows_git_line(&fixture, &observed);
    assert_eq!(observed.code, Some(0));
    assert!(!fixture.root.join("shim/executed").exists());
    remove(&fixture);
}

/// A different wrapper build cannot be recognised by file identity or content;
///  the marker every real-Git start carries makes it stop on arrival instead of forwarding back.
#[test]
fn different_wrapper_build_stops_instead_of_looping() {
    let fixture: Fixture = fixture("other-build");
    std::fs::create_dir(fixture.root.join("other")).expect("directory");
    let other: PathBuf = fixture.root.join("other/git");
    // One trailing byte changes length and content while the program still runs.
    let mut bytes: Vec<u8> = std::fs::read(&fixture.wrapper).expect("wrapper bytes");
    bytes.push(0);
    executable(other.as_path(), bytes.as_slice());
    // The modified build must answer on its own, so the bound of one fixture command covers it:
    // a build that waited without end would hold this control instead of failing it.
    let ran: Observed = observe(
        bounded(&fixture, other.as_path(), OsStr::new("/usr/bin")).arg("--version"),
        b"",
    );
    assert_eq!(
        ran.code,
        Some(0),
        "the modified build ended at the bound of {TIME_BOUND_SECONDS} s before it printed a version line ({:?})",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_banner_follows_git_line(&fixture, &ran);
    let observed: Observed = observe(
        bounded(
            &fixture,
            fixture.root.join("bin/git").as_path(),
            path_of(&fixture, &["bin", "other"]).as_os_str(),
        )
        .arg("--version"),
        b"",
    );
    // The other build is the Git the wrapper started, so it is started with the marker and stops on arrival.
    let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    assert_eq!(observed.code, Some(2), "{text}");
    assert!(observed.stdout.is_empty());
    assert!(text.contains(other.to_string_lossy().as_ref()), "{text}");
    assert!(
        text.contains("was started as Git by a monochromatic-git-policy-cli wrapper"),
        "{text}"
    );
    assert!(text.contains("never runs itself as Git"), "{text}");
    // Known limitation: real Git later on PATH does not rescue the command, because the
    // other build is the first candidate that is not provably this wrapper.
    link_real_git(&fixture);
    let with_git: Observed = observe(
        bounded(
            &fixture,
            fixture.root.join("bin/git").as_path(),
            path_of(&fixture, &["bin", "other", "real"]).as_os_str(),
        )
        .arg("--version"),
        b"",
    );
    assert_eq!(with_git.code, Some(2));
    assert_eq!(with_git.stdout, Vec::<u8>::new());
    // Real Git at a conventional location is promoted ahead of every other entry and is reached.
    let conventional: Observed = observe(
        bounded(
            &fixture,
            fixture.root.join("bin/git").as_path(),
            path_of(&fixture, &["bin", "other", "/usr/bin"]).as_os_str(),
        )
        .arg("--version"),
        b"",
    );
    assert_banner_follows_git_line(&fixture, &conventional);
    assert_eq!(conventional.code, Some(0));
    remove(&fixture);
}
