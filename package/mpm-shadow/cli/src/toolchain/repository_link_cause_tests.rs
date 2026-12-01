//! Unit tests of the repository link cause:
//! nothing is asked without an identity file or for a path elsewhere,
//! the check's message comes through,
//! and a check that hangs is killed at the deadline and then waited for under a bound.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

use super::{
    CHECK_RELATIVE_PATH,
    IDENTITY_RELATIVE_PATH,
    LinkVerdict,
    THE_BOUND_ON_ENDING_THE_CHECK,
    repository_link_verdict,
    repository_link_verdict_with_the_clock_given,
    under_repository_link,
};
use crate::toolchain::fixture_programs::write_program;

/// A disposable home with the repository's link path inside it.
struct Home {
    directory: tempfile::TempDir,
}

impl Home {
    fn new() -> Home {
        return Home {
            directory: crate::test_scratch::scratch(),
        };
    }

    fn path(&self) -> &Path {
        return self.directory.path();
    }

    /// The repository's link path in this home.
    fn link(&self) -> PathBuf {
        return self.path().join("Monochromatic");
    }

    /// Records an identity naming this home's link path and a canonical root on a drive that is not there.
    fn record_identity(&self) {
        let file: PathBuf = self.path().join(IDENTITY_RELATIVE_PATH);
        fs::create_dir_all(file.parent().expect("parent")).expect("config folder");
        fs::write(
            file,
            format!(
                "{{\"linkPath\":\"{}\",\"canonicalRoot\":\"{}\",\"phase\":\"after\"}}",
                self.link().display(),
                self.path().join("drive/repository/Monochromatic").display()
            ),
        )
        .expect("identity file");
    }

    /// Installs a check program that runs `body` with a shell.
    fn install_check(
        &self,
        body: &str,
    ) -> PathBuf {
        let program: PathBuf = self.path().join(CHECK_RELATIVE_PATH);
        // What:     The check is a shell script this test starts.
        // Why:      A write descriptor this process held would be inherited by a child
        //           another thread forked, and the start would be refused with `ETXTBSY`
        //           (issue 6527), so a child process writes it.
        write_program(&program, format!("#!/bin/sh\n{body}\n").as_bytes());
        return program;
    }

    /// The file a check program writes when it starts.
    fn started_marker(&self) -> PathBuf {
        return self.path().join("check-started");
    }
}

const DEADLINE: Duration = Duration::from_secs(5);

/// Without an identity file nothing is asked,
/// and the check program is not started.
#[test]
fn without_an_identity_file_nothing_is_asked() {
    let home = Home::new();
    home.install_check(&format!("touch {}", home.started_marker().display()));
    assert_eq!(
        repository_link_verdict(
            home.path(),
            home.link().join("toolchain.lock.json").as_path(),
            DEADLINE
        ),
        LinkVerdict::NotConfigured
    );
    assert!(!home.started_marker().exists(), "the check was started");
}

/// A path elsewhere is not asked about either.
#[test]
fn a_path_elsewhere_is_not_asked_about() {
    let home = Home::new();
    home.record_identity();
    home.install_check(&format!("touch {}", home.started_marker().display()));
    assert_eq!(
        repository_link_verdict(
            home.path(),
            home.path().join("elsewhere/toolchain.lock.json").as_path(),
            DEADLINE
        ),
        LinkVerdict::NotConfigured
    );
    assert!(!home.started_marker().exists(), "the check was started");
}

/// A ready repository is ready.
#[test]
fn a_check_that_exits_zero_is_ready() {
    let home = Home::new();
    home.record_identity();
    home.install_check("echo the repository is ready");
    assert_eq!(
        repository_link_verdict(home.path(), home.link().join("x").as_path(), DEADLINE),
        LinkVerdict::Ready
    );
}

/// The check's own message is the verdict when it says no,
/// and it is given the home it should read.
#[test]
fn a_check_that_fails_gives_its_message() {
    let home = Home::new();
    home.record_identity();
    home.install_check("echo \"the 860 drive is not mounted yet (home $HOME)\" >&2\nexit 75");
    let verdict: LinkVerdict =
        repository_link_verdict(home.path(), home.link().join("x").as_path(), DEADLINE);
    let LinkVerdict::NotReady {
        message,
    } = verdict
    else {
        panic!("not ready expected, got {verdict:?}")
    };
    assert_eq!(
        message,
        format!(
            "the 860 drive is not mounted yet (home {})",
            home.path().display()
        )
    );
}

/// A check program that is not installed is told apart from a check that says no.
#[test]
fn a_missing_check_program_is_unavailable() {
    let home = Home::new();
    home.record_identity();
    let verdict: LinkVerdict =
        repository_link_verdict(home.path(), home.link().join("x").as_path(), DEADLINE);
    assert!(
        matches!(verdict, LinkVerdict::CheckUnavailable { .. }),
        "{verdict:?}"
    );
}

/// A check that never answers is killed at the deadline and the verdict says so.
#[test]
fn a_check_that_hangs_is_given_up_on_at_the_deadline() {
    let home = Home::new();
    home.record_identity();
    home.install_check("exec sleep 30");
    let started = Instant::now();
    let verdict: LinkVerdict = repository_link_verdict(
        home.path(),
        home.link().join("x").as_path(),
        Duration::from_millis(300),
    );
    let LinkVerdict::NotReady {
        message,
    } = verdict
    else {
        panic!("not ready expected, got {verdict:?}")
    };
    assert!(message.contains("did not answer"), "{message}");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "the wait took {:?}",
        started.elapsed()
    );
}

/// Every spelling of the repository is under it,
/// and a neighbour is not.
#[test]
fn every_spelling_of_the_repository_is_under_it_and_no_neighbour_is() {
    let home = Home::new();
    home.record_identity();
    let alias: PathBuf = home.path().join("alias");
    std::os::unix::fs::symlink(home.path(), alias.as_path()).expect("alias of the home");
    for under in [
        home.link(),
        home.link().join("toolchain.lock.json"),
        home.path()
            .join("drive/repository/Monochromatic/.cache/launchers"),
        alias.join("Monochromatic/.cache"),
    ] {
        assert!(
            under_repository_link(home.path(), under.as_path()),
            "{} is under the repository",
            under.display()
        );
    }
    for outside in [
        home.path().join("Monochromatic2"),
        home.path().join("elsewhere"),
        PathBuf::from("/usr/bin"),
    ] {
        assert!(
            !under_repository_link(home.path(), outside.as_path()),
            "{} is not under it",
            outside.display()
        );
    }
}

/// A repository the check said is usable is asked about once per process,
/// so an install that makes many launchers starts the check once.
#[test]
fn a_ready_answer_is_not_asked_for_again() {
    let home = Home::new();
    home.record_identity();
    home.install_check(&format!(
        "echo started >> {}",
        home.started_marker().display()
    ));
    for _ in 0..3 {
        assert_eq!(
            repository_link_verdict(home.path(), home.link().join("x").as_path(), DEADLINE),
            LinkVerdict::Ready
        );
    }
    let starts: String = fs::read_to_string(home.started_marker()).expect("the marker");
    assert_eq!(starts.lines().count(), 1, "{starts}");
}

/// What:
/// A clock that moves itself forward by `by` on every reading,
/// so a control can say "the stop has had its bound" without waiting a tenth of a second for it.
/// Why:
/// The wait after a stop reads the clock before each ask and once at the stop itself,
/// so a clock that advances per reading lets the bound run out while the check program is real.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aClockThatJumpsBy(by: number): () => Instant { let elapsed = 0; const base = Instant.now(); return () => { elapsed += by; return base.add(elapsed); }; }
/// ```
fn a_clock_that_jumps_by(by: Duration) -> impl Fn() -> Instant {
    // What:
    // the moment this clock began,
    // and how far it has moved since.
    // Why:
    // Every reading has to be later than the one before it,
    // and `Instant` cannot be built from a number on this machine's standard library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = Instant.now(); let elapsed = 0;
    // ```
    let base: Instant = Instant::now();
    let elapsed: std::cell::Cell<Duration> = std::cell::Cell::new(Duration::ZERO);
    return move || {
        let next: Duration = elapsed.get() + by;
        elapsed.set(next);
        return base + next;
    };
}

/// What:
/// A check that does not answer and whose program the system then reports gone
/// is still reported as a check that did not answer,
/// and the sentence says nothing about a program that is still there.
/// Why:
/// This is the ordinary hanging check on an ordinary host:
/// the stop is answered at once,
/// and the sentence must not claim the program may still be running,
/// or every hanging check would be worded as a state no control produced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(sentence).toContain('did not answer'); expect(sentence).not.toContain('still there');
/// ```
#[test]
fn a_check_the_stop_ends_is_reported_as_a_check_that_did_not_answer() {
    let home = Home::new();
    home.record_identity();
    home.install_check("exec sleep 30");
    let verdict: LinkVerdict = repository_link_verdict(
        home.path(),
        home.link().join("x").as_path(),
        Duration::from_millis(100),
    );
    let LinkVerdict::NotReady {
        message,
    } = verdict
    else {
        panic!("not ready expected, got {verdict:?}")
    };
    assert!(message.contains("did not answer"), "{message}");
    assert!(
        !message.contains("still there"),
        "the check ended when this command stopped it, so the sentence must not say it may still be running: {message}"
    );
}

/// What:
/// A check program the system does not report gone is not waited for:
/// the launcher answers within the bound after its stop,
/// and its sentence says the check may still be running.
/// Why:
/// This is M-1 of the second pass of `0.2.7-alpha.31`:
/// the released wait sent `SIGKILL` and then called `wait(2)`,
/// which takes no timeout,
/// so a check the kernel was holding inside an uninterruptible call held the launcher too,
/// printing nothing and never starting the person's program.
/// No control on this machine can put a program in that state (`doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
/// section "What was not reproduced,
/// and why"),
/// so this control moves the clock instead and reads the two facts the bound buys:
/// the wait returns at its bound,
/// and the sentence says the program may still be there.
/// The check program is real and is really stopped,
/// and the clock is what makes the system's answer arrive after the bound,
/// so the control needs no state this machine cannot produce and no waiting of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = Instant.now(); const verdict = repositoryLinkVerdictWithTheClockGiven(home, path, deadline, clock); expect(started.elapsed()).toBeLessThan(1 s); expect(sentence).toContain('still there');
/// ```
#[test]
fn a_check_the_system_does_not_report_gone_is_not_waited_for() {
    let home = Home::new();
    home.record_identity();
    home.install_check("exec sleep 30");
    // What:
    // the clock the wait reads,
    // which passes the bound on the first reading after the stop is sent.
    // Why:
    // The state under test is the system not reporting the program gone,
    // and no program on this machine stays unreported for a measured bound;
    // the clock is the only part of that state a control can state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clock = aClockThatJumpsBy(THE_BOUND_ON_ENDING_THE_CHECK + 1);
    // ```
    let clock = a_clock_that_jumps_by(THE_BOUND_ON_ENDING_THE_CHECK);
    let started: Instant = Instant::now();
    let verdict: LinkVerdict = repository_link_verdict_with_the_clock_given(
        home.path(),
        home.link().join("x").as_path(),
        Duration::from_millis(100),
        &clock,
    );
    let took: Duration = started.elapsed();
    // What:
    // how long the launcher waited on the wall clock,
    // which must stay well inside the bound the sentence names.
    // Why:
    // The bound is what a person's wait is measured against,
    // and a wait that did not return would pass every assertion about the sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(took).toBeLessThan(1_000);
    // ```
    assert!(
        took < Duration::from_secs(1),
        "the wait after the stop returned inside its bound: {took:?}"
    );
    let LinkVerdict::NotReady {
        message,
    } = verdict
    else {
        panic!("not ready expected, got {verdict:?}")
    };
    assert!(message.contains("did not answer"), "{message}");
    assert!(
        message.contains("still there") && message.contains("may still be in the process table"),
        "the sentence says the check program may still be running: {message}"
    );
    // What:
    // the figure the sentence gives for how long it waited after the stop,
    // written from the constant rather than typed here.
    // Why:
    // The sentence's number and the bound that ends the wait are one figure,
    // and a reader who reads 300 ms in the message and a millisecond in the source has two.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(message).toContain(`${THE_BOUND_ON_ENDING_THE_CHECK.asMilliseconds()} ms`);
    // ```
    let the_bound_the_sentence_names: String =
        format!("{} ms", THE_BOUND_ON_ENDING_THE_CHECK.as_millis());
    assert!(
        message.contains(&the_bound_the_sentence_names),
        "the sentence gives the bound that ends this wait ({the_bound_the_sentence_names}): {message}"
    );
}
